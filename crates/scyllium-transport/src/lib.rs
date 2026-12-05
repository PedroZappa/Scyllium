//! Unix socket transport and bounded line framing.
//!
//! This crate moves UTF-8 lines between a socket and the engine. It does not
//! parse JSON-RPC or dispatch methods.

use std::fmt;
use std::path::Path;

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
}
