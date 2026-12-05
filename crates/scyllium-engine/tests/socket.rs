//! Phase 1c: protocol and transport boundaries work over a real Unix socket.

use scyllium_protocol::dispatch_json;
use scyllium_transport::{SocketListener, serve_connection};
use std::io::{BufRead, BufReader, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

fn socket_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "scyllium-socket-{}-{name}.sock",
        std::process::id()
    ))
}

fn query(listener: &SocketListener, line: &str) -> String {
    let mut client = UnixStream::connect(listener.path()).expect("connect");
    client
        .write_all(line.as_bytes())
        .and_then(|_| client.write_all(b"\n"))
        .expect("write request");
    client.shutdown(Shutdown::Write).expect("shutdown write");

    let mut server = listener.accept().expect("accept");
    serve_connection(&mut server, |request| {
        dispatch_json(request, "running").into_bytes()
    })
    .expect("serve");

    let mut response = String::new();
    BufReader::new(&client)
        .read_line(&mut response)
        .expect("read response");
    response
}

#[test]
fn capabilities_query_over_socket_returns_a_response() {
    let path = socket_path("capabilities");
    let listener = SocketListener::bind(&path).expect("bind listener");
    let response = query(
        &listener,
        r#"{"jsonrpc":"2.0","id":1,"method":"scyllium.capabilities"}"#,
    );
    assert!(response.contains("\"protocol_version\":1"), "{response}");
    assert!(response.contains("\"id\":1"), "{response}");
}

#[test]
fn invalid_message_over_socket_returns_explicit_error() {
    let path = socket_path("invalid");
    let listener = SocketListener::bind(&path).expect("bind listener");
    let response = query(&listener, "{not json}");
    assert!(response.contains("\"code\":-32700"), "{response}");
}
