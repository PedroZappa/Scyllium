//! Phase 1d: the engine serves status, errors and lifecycle requests on a socket.

use std::io::{BufRead, BufReader, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

fn socket_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "scyllium-control-{}-{name}.sock",
        std::process::id()
    ))
}

fn spawn_engine(path: &PathBuf) -> std::process::Child {
    Command::new(env!("CARGO_BIN_EXE_scyllium-engine"))
        .env("SCYLLIUM_SOCKET", path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn engine")
}

fn connect(path: &PathBuf) -> UnixStream {
    for _ in 0..100 {
        if let Ok(stream) = UnixStream::connect(path) {
            return stream;
        }
        thread::sleep(Duration::from_millis(20));
    }
    panic!("engine socket was not ready at {}", path.display());
}

fn request(stream: &mut UnixStream, reader: &mut BufReader<UnixStream>, line: &str) -> String {
    stream
        .write_all(line.as_bytes())
        .and_then(|_| stream.write_all(b"\n"))
        .and_then(|_| stream.flush())
        .expect("write request");
    let mut response = String::new();
    reader.read_line(&mut response).expect("read response");
    response
}

#[test]
fn engine_serves_status_errors_and_shutdown_over_socket() {
    let path = socket_path("lifecycle");
    let child = spawn_engine(&path);
    let mut stream = connect(&path);
    let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));

    let status = request(
        &mut stream,
        &mut reader,
        r#"{"jsonrpc":"2.0","id":1,"method":"scyllium.status"}"#,
    );
    assert!(status.contains("\"state\":\"running\""), "{status}");

    let invalid = request(&mut stream, &mut reader, "{not json}");
    assert!(invalid.contains("\"code\":-32700"), "{invalid}");

    let shutdown = request(
        &mut stream,
        &mut reader,
        r#"{"jsonrpc":"2.0","id":2,"method":"scyllium.shutdown"}"#,
    );
    assert!(shutdown.contains("\"state\":\"stopping\""), "{shutdown}");

    stream.shutdown(Shutdown::Write).expect("shutdown write");
    let output = child.wait_with_output().expect("wait for engine");
    assert!(output.status.success());
    assert!(!path.exists(), "engine should remove its socket on exit");
}

#[test]
fn client_disconnect_does_not_stop_the_engine() {
    let path = socket_path("disconnect");
    let child = spawn_engine(&path);
    drop(connect(&path));

    let mut stream = connect(&path);
    let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
    let status = request(
        &mut stream,
        &mut reader,
        r#"{"jsonrpc":"2.0","id":3,"method":"scyllium.status"}"#,
    );
    assert!(status.contains("\"state\":\"running\""), "{status}");

    let shutdown = request(
        &mut stream,
        &mut reader,
        r#"{"jsonrpc":"2.0","id":4,"method":"scyllium.shutdown"}"#,
    );
    assert!(shutdown.contains("\"state\":\"stopping\""), "{shutdown}");
    stream.shutdown(Shutdown::Write).expect("shutdown write");

    let output = child.wait_with_output().expect("wait for engine");
    assert!(output.status.success());
}
