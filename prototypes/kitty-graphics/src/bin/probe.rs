//! Terminal graphics prototype driver.
//!
//! Detection is printed to stderr so stdout can carry graphics escapes when
//! `--emit` is used. Emission refuses to write to a non-terminal unless
//! `--force` is given, to avoid corrupting logs or captured output.

use kitty_graphics::{codec, detect, tmux};
use std::env;
use std::io::{self, IsTerminal, Write};
use std::time::Duration;

fn main() {
    let args: Vec<String> = env::args().collect();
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

    let width: u32 = value("--width", "160").parse().unwrap_or(160);
    let height: u32 = value("--height", "45").parse().unwrap_or(45);
    let frames: u32 = value("--frames", "1").parse().unwrap_or(1);
    let image_id: u32 = value("--id", "1").parse().unwrap_or(1);
    let chunk_bytes: usize = value("--chunk", "4096").parse().unwrap_or(4096);
    let delay_ms: u64 = value("--delay", "66").parse().unwrap_or(66);
    let forced = has("--force");

    let detection = detect::detect(|key| env::var(key).ok());
    eprintln!("detection: {detection:?}");
    eprintln!(
        "supported query: {}",
        codec::support_query(1).expect("valid id")
    );

    if !has("--emit") {
        eprintln!("dry run: pass --emit to write graphics escapes to stdout");
        return;
    }

    let stdout = io::stdout();
    if !stdout.is_terminal() && !forced {
        eprintln!("refusing to emit graphics escapes to a non-terminal; pass --force to override");
        std::process::exit(2);
    }

    let mut out = stdout.lock();
    for frame in 0..frames {
        let pixels = gradient(width, height, frame);
        let sequences = codec::transmit_rgba(width, height, &pixels, image_id, chunk_bytes)
            .expect("valid frame parameters");
        let mut payload = sequences.concat();
        payload.push_str(&codec::put_image(image_id, 80, 24, true));
        let written = if detection.inside_multiplexer {
            tmux::wrap_for_tmux(&payload)
        } else {
            payload
        };
        out.write_all(written.as_bytes())
            .expect("stdout write failed");
        out.flush().expect("stdout flush failed");
        if frame + 1 < frames {
            std::thread::sleep(Duration::from_millis(delay_ms));
        }
    }
    let cleanup = codec::delete_image(image_id);
    let cleanup = if detection.inside_multiplexer {
        tmux::wrap_for_tmux(&cleanup)
    } else {
        cleanup
    };
    out.write_all(cleanup.as_bytes())
        .expect("stdout write failed");
    out.flush().expect("stdout flush failed");
}

fn gradient(width: u32, height: u32, phase: u32) -> Vec<u8> {
    let mut pixels = Vec::with_capacity(width as usize * height as usize * 4);
    for y in 0..height {
        for x in 0..width {
            pixels.push(((x + phase) % 256) as u8);
            pixels.push(((y * 2) % 256) as u8);
            pixels.push(((x + y + phase) % 256) as u8);
            pixels.push(255);
        }
    }
    pixels
}
