//! Operator-run probe for the production renderer and Kitty presentation backend.

use scyllium_presentation::{Capability, KittyBackend, PresentationBackend};
use scyllium_render::{CpuConfig, CpuRenderer, FrameProvider};
use std::env;
use std::io::{self, IsTerminal};
use std::thread;
use std::time::{Duration, Instant};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let has = |flag: &str| args.iter().any(|argument| argument == flag);
    let value = |flag: &str, default: &str| -> String {
        let prefixed = format!("{flag}=");
        for (index, argument) in args.iter().enumerate() {
            if let Some(found) = argument.strip_prefix(&prefixed) {
                return found.to_owned();
            }
            if argument == flag {
                return args
                    .get(index + 1)
                    .cloned()
                    .unwrap_or_else(|| default.to_owned());
            }
        }
        default.to_owned()
    };

    let width = value("--width", "160").parse().unwrap_or(160);
    let height = value("--height", "45").parse().unwrap_or(45);
    let frames = value("--frames", "5").parse().unwrap_or(5);
    let columns = value("--columns", "80").parse().unwrap_or(80);
    let rows = value("--rows", "24").parse().unwrap_or(24);
    let image_id = value("--id", "77").parse().unwrap_or(77);
    let delay_ms = value("--delay", "800").parse().unwrap_or(800);
    let resize = has("--resize");

    let capability = Capability::detect(&|key| env::var(key).ok());
    eprintln!("capability: {capability:?}");
    if !capability.graphics_supported() {
        eprintln!("unsupported terminal or multiplexer; no graphics emitted");
        std::process::exit(2);
    }

    let stdout = io::stdout();
    if !stdout.is_terminal() && !has("--force") {
        eprintln!("refusing to emit graphics escapes to a non-terminal; pass --force to override");
        std::process::exit(2);
    }

    let mut renderer = match CpuRenderer::new(CpuConfig { width, height }) {
        Ok(renderer) => renderer,
        Err(error) => {
            eprintln!("renderer error: {error}");
            std::process::exit(1);
        }
    };
    let mut backend = match KittyBackend::new(stdout.lock(), capability, image_id, columns, rows) {
        Ok(backend) => backend,
        Err(error) => {
            eprintln!("backend error: {error}");
            std::process::exit(1);
        }
    };

    let started = Instant::now();
    for index in 0..frames {
        let now_ns = started.elapsed().as_nanos();
        let frame = match renderer.produce(now_ns) {
            Ok(frame) => frame,
            Err(error) => {
                eprintln!("frame error: {error}");
                std::process::exit(1);
            }
        };
        if resize {
            let resize_columns = 60 + (index % 5) * 4;
            let resize_rows = 18 + (index % 5);
            if let Err(error) = backend.resize(resize_columns, resize_rows) {
                eprintln!("resize error: {error}");
                std::process::exit(1);
            }
        }
        if let Err(error) = backend.present_at(&frame, now_ns) {
            eprintln!("presentation error: {error}");
            std::process::exit(1);
        }
        if index + 1 < frames {
            thread::sleep(Duration::from_millis(delay_ms));
        }
    }
    if let Err(error) = backend.shutdown() {
        eprintln!("cleanup error: {error}");
        std::process::exit(1);
    }
    eprintln!("presentation stats: {:?}", backend.stats());
}
