//! Unix socket transport and bounded line framing.
//!
//! This crate moves UTF-8 lines between a socket and the engine. It does not
//! parse JSON-RPC or dispatch methods.

use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const MAX_LINE_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransportError {
    LineTooLong { limit: usize },
    EmptyLine,
    Io(String),
}

impl fmt::Display for TransportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LineTooLong { limit } => {
                write!(formatter, "line exceeds {limit} bytes")
            }
            Self::EmptyLine => write!(formatter, "empty line is not a control message"),
            Self::Io(message) => write!(formatter, "transport I/O error: {message}"),
        }
    }
}

impl std::error::Error for TransportError {}

/// Accumulates bytes and emits LF-terminated lines with a fixed size bound.
#[derive(Debug, Default)]
pub struct LineBuffer {
    pending: Vec<u8>,
}

impl LineBuffer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, chunk: &[u8]) -> Result<Vec<Vec<u8>>, TransportError> {
        self.pending.extend_from_slice(chunk);
        if self.pending.len() > MAX_LINE_BYTES + 1 {
            return Err(TransportError::LineTooLong {
                limit: MAX_LINE_BYTES,
            });
        }

        let mut lines = Vec::new();
        while let Some(index) = self.pending.iter().position(|byte| *byte == b'\n') {
            let mut line: Vec<u8> = self.pending.drain(..=index).collect();
            line.pop();
            if line.is_empty() {
                return Err(TransportError::EmptyLine);
            }
            if line.len() > MAX_LINE_BYTES {
                return Err(TransportError::LineTooLong {
                    limit: MAX_LINE_BYTES,
                });
            }
            lines.push(line);
        }
        Ok(lines)
    }

    pub fn pending_len(&self) -> usize {
        self.pending.len()
    }
}

#[cfg(unix)]
pub fn bind_unix_socket(path: &Path) -> Result<std::os::unix::net::UnixListener, TransportError> {
    use std::os::unix::fs::PermissionsExt;

    let listener = std::os::unix::net::UnixListener::bind(path)
        .map_err(|error| TransportError::Io(error.to_string()))?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
        .map_err(|error| TransportError::Io(error.to_string()))?;
    Ok(listener)
}

/// A bound Unix socket that removes its own path when dropped.
#[cfg(unix)]
#[derive(Debug)]
pub struct SocketListener {
    listener: std::os::unix::net::UnixListener,
    path: PathBuf,
    identity: Option<(u64, u64)>,
}

#[cfg(unix)]
impl SocketListener {
    pub fn bind(path: &Path) -> Result<Self, TransportError> {
        use std::os::unix::fs::MetadataExt;

        let listener = bind_unix_socket(path)?;
        let metadata =
            std::fs::metadata(path).map_err(|error| TransportError::Io(error.to_string()))?;
        Ok(Self {
            listener,
            path: path.to_path_buf(),
            identity: Some((metadata.dev(), metadata.ino())),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn accept(&self) -> Result<std::os::unix::net::UnixStream, TransportError> {
        let (stream, _) = self
            .listener
            .accept()
            .map_err(|error| TransportError::Io(error.to_string()))?;
        Ok(stream)
    }

    pub fn set_nonblocking(&self, value: bool) -> Result<(), TransportError> {
        self.listener
            .set_nonblocking(value)
            .map_err(|error| TransportError::Io(error.to_string()))
    }

    pub fn accept_nonblocking(
        &self,
    ) -> Result<Option<std::os::unix::net::UnixStream>, TransportError> {
        match self.listener.accept() {
            Ok((stream, _)) => Ok(Some(stream)),
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => Ok(None),
            Err(error) => Err(TransportError::Io(error.to_string())),
        }
    }
}

#[cfg(unix)]
impl Drop for SocketListener {
    fn drop(&mut self) {
        use std::os::unix::fs::MetadataExt;

        let Some((device, inode)) = self.identity else {
            return;
        };
        if let Ok(metadata) = std::fs::metadata(&self.path)
            && metadata.dev() == device
            && metadata.ino() == inode
        {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

/// Serves one connection until the peer disconnects or a line is invalid.
///
/// The handler receives one complete line and returns the bytes to write back;
/// the transport appends the LF terminator. It never parses the payload.
#[cfg(unix)]
pub fn serve_connection<F>(
    stream: &mut std::os::unix::net::UnixStream,
    handler: F,
) -> Result<(), TransportError>
where
    F: FnMut(&[u8]) -> Vec<u8>,
{
    serve_connection_until(stream, handler, || false)
}

/// Like `serve_connection`, but stops between reads when `should_stop` is true.
#[cfg(unix)]
pub fn serve_connection_until<F, S>(
    stream: &mut std::os::unix::net::UnixStream,
    mut handler: F,
    mut should_stop: S,
) -> Result<(), TransportError>
where
    F: FnMut(&[u8]) -> Vec<u8>,
    S: FnMut() -> bool,
{
    use std::io::{ErrorKind, Read, Write};

    stream
        .set_nonblocking(true)
        .map_err(|error| TransportError::Io(error.to_string()))?;
    let mut buffer = LineBuffer::new();
    let mut chunk = [0u8; 4096];
    loop {
        if should_stop() {
            return Ok(());
        }
        match stream.read(&mut chunk) {
            Ok(0) => return Ok(()),
            Ok(read) => {
                for line in buffer.push(&chunk[..read])? {
                    let response = handler(&line);
                    stream
                        .write_all(&response)
                        .and_then(|_| stream.write_all(b"\n"))
                        .and_then(|_| stream.flush())
                        .map_err(|error| TransportError::Io(error.to_string()))?;
                    if should_stop() {
                        return Ok(());
                    }
                }
            }
            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(error) => return Err(TransportError::Io(error.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_lines_are_held_until_terminated() {
        let mut buffer = LineBuffer::new();
        assert!(buffer.push(b"header").expect("push").is_empty());
        let lines = buffer.push(b"-part\nsecond\nrest").expect("push");
        assert_eq!(lines, [b"header-part".to_vec(), b"second".to_vec()]);
        assert_eq!(buffer.pending_len(), 4);
    }

    #[test]
    fn oversized_and_empty_lines_are_rejected() {
        let mut oversized = LineBuffer::new();
        let error = oversized.push(&vec![b'x'; MAX_LINE_BYTES + 2]);
        assert_eq!(
            error,
            Err(TransportError::LineTooLong {
                limit: MAX_LINE_BYTES
            })
        );

        let mut empty = LineBuffer::new();
        assert_eq!(empty.push(b"\n"), Err(TransportError::EmptyLine));
    }

    #[cfg(unix)]
    #[test]
    fn unix_socket_is_owner_only_and_accepts_a_connection() {
        use std::os::unix::fs::PermissionsExt;
        use std::os::unix::net::UnixStream;

        let path = std::env::temp_dir().join(format!(
            "scyllium-transport-test-{}-{}.sock",
            std::process::id(),
            std::thread::current().name().unwrap_or("test")
        ));
        let listener = bind_unix_socket(&path).expect("bind socket");
        let mode = std::fs::metadata(&path)
            .expect("metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
        let client = UnixStream::connect(&path).expect("connect");
        let (server, _) = listener.accept().expect("accept");
        drop((client, server));
        std::fs::remove_file(&path).expect("remove socket");
    }

    #[cfg(unix)]
    fn test_socket_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "scyllium-transport-{}-{name}.sock",
            std::process::id()
        ))
    }

    #[cfg(unix)]
    #[test]
    fn socket_serves_partial_lines_and_removes_its_path() {
        use std::io::{BufRead, BufReader, Write};
        use std::net::Shutdown;
        use std::os::unix::net::UnixStream;

        let path = test_socket_path("partial-lines");
        let listener = SocketListener::bind(&path).expect("bind");
        let mut client = UnixStream::connect(listener.path()).expect("connect");
        client.write_all(b"req").expect("write part");
        client
            .write_all(b"uest\nsecond\n")
            .expect("write remainder");
        client.shutdown(Shutdown::Write).expect("shutdown write");

        let mut server = listener.accept().expect("accept");
        serve_connection(&mut server, |line| line.to_vec()).expect("serve");

        let mut reader = BufReader::new(&client);
        let mut first = String::new();
        reader.read_line(&mut first).expect("read first");
        assert_eq!(first.trim_end(), "request");
        let mut second = String::new();
        reader.read_line(&mut second).expect("read second");
        assert_eq!(second.trim_end(), "second");

        drop(reader);
        drop(client);
        drop(server);
        drop(listener);
        assert!(!path.exists(), "socket path should be cleaned up");
    }

    #[cfg(unix)]
    #[test]
    fn invalid_line_is_reported_without_panicking() {
        use std::io::Write;
        use std::net::Shutdown;
        use std::os::unix::net::UnixStream;

        let path = test_socket_path("invalid-line");
        let listener = SocketListener::bind(&path).expect("bind");
        let mut client = UnixStream::connect(listener.path()).expect("connect");
        client.write_all(b"\n").expect("write empty line");
        client.shutdown(Shutdown::Write).expect("shutdown write");

        let mut server = listener.accept().expect("accept");
        assert_eq!(
            serve_connection(&mut server, |line| line.to_vec()),
            Err(TransportError::EmptyLine)
        );
    }

    #[cfg(unix)]
    #[test]
    fn serving_stops_on_signal_without_peer_close() {
        use std::io::Write;
        use std::os::unix::net::UnixStream;
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};

        let path = test_socket_path("stop-signal");
        let listener = SocketListener::bind(&path).expect("bind");
        let mut client = UnixStream::connect(listener.path()).expect("connect");
        client.write_all(b"request\n").expect("write request");

        let mut server = listener.accept().expect("accept");
        let stop = Arc::new(AtomicBool::new(false));
        let handler_stop = stop.clone();
        serve_connection_until(
            &mut server,
            |line| {
                handler_stop.store(true, Ordering::Relaxed);
                line.to_vec()
            },
            || stop.load(Ordering::Relaxed),
        )
        .expect("serve");
        assert!(stop.load(Ordering::Relaxed));
    }

    #[cfg(unix)]
    #[test]
    fn immediate_disconnect_is_handled_cleanly() {
        use std::os::unix::net::UnixStream;

        let path = test_socket_path("disconnect");
        let listener = SocketListener::bind(&path).expect("bind");
        let client = UnixStream::connect(listener.path()).expect("connect");
        drop(client);

        let mut server = listener.accept().expect("accept");
        assert!(serve_connection(&mut server, |line| line.to_vec()).is_ok());
    }
}
