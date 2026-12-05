//! Phase 1a exit criterion: the engine starts and stops without a TTY.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

#[test]
fn check_mode_starts_and_stops_independently() {
    let output = Command::new(env!("CARGO_BIN_EXE_scyllium-engine"))
        .arg("--check")
        .output()
        .expect("run engine in check mode");

    assert!(output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("started socket="), "{stderr}");
    assert!(stderr.contains("protocol_version=1"), "{stderr}");
    assert!(stderr.contains("stopped"), "{stderr}");
}

#[test]
fn shutdown_request_stops_the_engine() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_scyllium-engine"))
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn engine");

    {
        let stdin = child.stdin.as_mut().expect("stdin pipe");
        writeln!(stdin, "shutdown").expect("write shutdown request");
    }
    let output = child.wait_with_output().expect("wait for engine");

    assert!(output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("ready; write 'shutdown'"), "{stderr}");
    assert!(stderr.contains("stopped"), "{stderr}");
}

#[test]
fn capabilities_request_returns_a_json_response() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_scyllium-engine"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn engine");

    {
        let stdin = child.stdin.as_mut().expect("stdin pipe");
        let request = r#"{"jsonrpc":"2.0","id":1,"method":"scyllium.capabilities"}"#;
        stdin
            .write_all(request.as_bytes())
            .and_then(|_| stdin.write_all(b"\n"))
            .expect("write capabilities request");
        stdin.flush().expect("flush request");
    }

    let mut stdout = BufReader::new(child.stdout.take().expect("stdout pipe"));
    let mut response = String::new();
    stdout.read_line(&mut response).expect("read response");
    assert!(response.contains("\"jsonrpc\":\"2.0\""), "{response}");
    assert!(response.contains("\"id\":1"), "{response}");
    assert!(response.contains("\"protocol_version\":1"), "{response}");

    writeln!(child.stdin.as_mut().expect("stdin pipe"), "shutdown")
        .expect("write shutdown request");
    let output = child.wait_with_output().expect("wait for engine");
    assert!(output.status.success());
}
