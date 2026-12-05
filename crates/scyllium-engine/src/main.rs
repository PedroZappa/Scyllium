//! Headless engine entrypoint for Phase 1a.

use scyllium_engine::{config::Config, lifecycle::Runtime, logging::Logger};
use scyllium_protocol::{CAPABILITIES_METHOD, PROTOCOL_VERSION, dispatch_json};
use scyllium_transport::MAX_LINE_BYTES;
use std::io::{self, BufRead, Write};
use std::process;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|argument| argument == "--help") {
        println!("Usage: scyllium-engine [--check]");
        println!("  --check  start, log diagnostics, shut down, and exit");
        return;
    }

    let check_only = args.iter().any(|argument| argument == "--check");
    let config = Config::from_env();
    let logger = Logger::new(config.log_level);
    let mut runtime = Runtime::new();

    if let Err(error) = runtime.start() {
        eprintln!("engine error: {error}");
        process::exit(1);
    }
    logger.info(
        "engine",
        &format!(
            "started socket={} protocol_version={} capabilities={} max_line_bytes={}",
            config.socket_path.display(),
            PROTOCOL_VERSION,
            CAPABILITIES_METHOD,
            MAX_LINE_BYTES
        ),
    );

    if check_only {
        shutdown(&mut runtime, &logger);
        return;
    }

    logger.info(
        "engine",
        "ready; write 'shutdown' to stdin, a JSON-RPC request, or close it to stop",
    );
    for line in io::stdin().lock().lines() {
        match line {
            Ok(line) if line.trim() == "shutdown" => break,
            Ok(line) if !line.trim().is_empty() => {
                let response = dispatch_json(line.as_bytes());
                if let Err(error) =
                    writeln!(io::stdout(), "{response}").and_then(|_| io::stdout().flush())
                {
                    logger.error("engine", &format!("stdout write failed: {error}"));
                    break;
                }
            }
            Ok(_) => {}
            Err(error) => {
                logger.error("engine", &format!("stdin read failed: {error}"));
                break;
            }
        }
    }

    shutdown(&mut runtime, &logger);
}

fn shutdown(runtime: &mut Runtime, logger: &Logger) {
    if let Err(error) = runtime.shutdown() {
        eprintln!("engine error: {error}");
        process::exit(1);
    }
    logger.info("engine", "stopped");
}
