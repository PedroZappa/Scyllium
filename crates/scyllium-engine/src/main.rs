//! Headless engine entrypoint with JSON-RPC control over standard input and a
//! Unix socket.

use scyllium_engine::{
    config::Config,
    lifecycle::{Runtime, State},
    logging::Logger,
};
use scyllium_protocol::{
    Action, CAPABILITIES_METHOD, PROTOCOL_VERSION, dispatch_bytes, serialize_response,
};
use scyllium_transport::{MAX_LINE_BYTES, SocketListener, serve_connection_until};
use std::io::{self, BufRead, Write};
use std::process;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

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
        shutdown(&mut runtime, &logger, &Arc::new(Mutex::new(State::Running)));
        return;
    }

    let state = Arc::new(Mutex::new(runtime.state()));
    let stop = Arc::new(AtomicBool::new(false));
    let (shutdown_tx, shutdown_rx) = mpsc::channel::<()>();

    let listener = match SocketListener::bind(&config.socket_path) {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("engine error: {error}");
            process::exit(1);
        }
    };
    if let Err(error) = listener.set_nonblocking(true) {
        eprintln!("engine error: {error}");
        process::exit(1);
    }
    logger.info(
        "engine",
        &format!("listening on {}", listener.path().display()),
    );

    let socket_stop = stop.clone();
    let socket_state = state.clone();
    let socket_tx = shutdown_tx.clone();
    let socket_thread = thread::spawn(move || {
        while !socket_stop.load(Ordering::Relaxed) {
            match listener.accept_nonblocking() {
                Ok(Some(mut stream)) => {
                    let current_state = socket_state.clone();
                    let request_shutdown = socket_tx.clone();
                    let should_stop = socket_stop.clone();
                    if let Err(error) = serve_connection_until(
                        &mut stream,
                        |line| {
                            let state = current_state
                                .lock()
                                .unwrap_or_else(|poisoned| poisoned.into_inner())
                                .as_str();
                            let dispatched = dispatch_bytes(line, state);
                            if dispatched.action == Action::Shutdown {
                                should_stop.store(true, Ordering::Relaxed);
                                let _ = request_shutdown.send(());
                            }
                            serialize_response(&dispatched.response).into_bytes()
                        },
                        || socket_stop.load(Ordering::Relaxed),
                    ) {
                        logger.warn("socket", &format!("connection error: {error}"));
                    }
                }
                Ok(None) => thread::sleep(Duration::from_millis(20)),
                Err(error) => {
                    logger.error("socket", &format!("accept failed: {error}"));
                    break;
                }
            }
        }
    });

    logger.info(
        "engine",
        "ready; write 'shutdown' to stdin, a JSON-RPC request, or close it to stop",
    );
    let stdin_state = state.clone();
    let stdin_tx = shutdown_tx.clone();
    thread::spawn(move || {
        for line in io::stdin().lock().lines() {
            match line {
                Ok(line) if line.trim() == "shutdown" => {
                    let _ = stdin_tx.send(());
                    break;
                }
                Ok(line) if !line.trim().is_empty() => {
                    let state = stdin_state
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner())
                        .as_str();
                    let dispatched = dispatch_bytes(line.as_bytes(), state);
                    let response = serialize_response(&dispatched.response);
                    if let Err(error) =
                        writeln!(io::stdout(), "{response}").and_then(|_| io::stdout().flush())
                    {
                        logger.error("engine", &format!("stdout write failed: {error}"));
                        break;
                    }
                    if dispatched.action == Action::Shutdown {
                        let _ = stdin_tx.send(());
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
    });

    let _ = shutdown_rx.recv();
    stop.store(true, Ordering::Relaxed);
    *state
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = State::ShuttingDown;
    let _ = socket_thread.join();
    shutdown(&mut runtime, &logger, &state);
}

fn shutdown(runtime: &mut Runtime, logger: &Logger, state: &Arc<Mutex<State>>) {
    if let Err(error) = runtime.shutdown() {
        eprintln!("engine error: {error}");
        process::exit(1);
    }
    *state
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = State::Stopped;
    logger.info("engine", "stopped");
}
