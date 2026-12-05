//! Phase 1a exit criterion: the engine starts and stops without a TTY.

use std::io::Write;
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
