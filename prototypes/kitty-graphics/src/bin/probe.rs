//! Terminal graphics prototype driver.
//!
//! Detection is printed to stderr so stdout can carry graphics escapes when
//! `--emit` is used. Emission refuses to write to a non-terminal unless
//! `--force` is given, to avoid corrupting logs or captured output.

use kitty_graphics::{codec, detect, tmux};
use std::env;
use std::io::{self, IsTerminal, Write};
use std::time::{Duration, Instant};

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
    let reuse = has("--reuse");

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
    if reuse {
        emit_reuse(
            &mut out,
            &ReuseOptions {
                width,
                height,
                frames,
                image_id,
                chunk_bytes,
                delay_ms,
                inside_multiplexer: detection.inside_multiplexer,
            },
        );
        return;
    }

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

struct ReuseOptions {
    width: u32,
    height: u32,
    frames: u32,
    image_id: u32,
    chunk_bytes: usize,
    delay_ms: u64,
    inside_multiplexer: bool,
}

struct ReuseSequences {
    transmit: Vec<String>,
    updates: Vec<String>,
    cleanup: String,
}

/// Transmits one image, then changes only a stable placement for each frame.
fn reuse_sequences(
    width: u32,
    height: u32,
    frames: u32,
    image_id: u32,
    chunk_bytes: usize,
) -> ReuseSequences {
    let pixels = gradient(width, height, 0);
    let transmit = codec::transmit_rgba_data(width, height, &pixels, image_id, chunk_bytes)
        .expect("valid frame parameters");
    let updates = (0..frames)
        .map(|frame| {
            let columns = 60 + (frame % 5) * 4;
            let rows = 18 + (frame % 5);
            codec::put_image_with_placement(image_id, 1, columns, rows, true)
        })
        .collect();
    ReuseSequences {
        transmit,
        updates,
        cleanup: codec::delete_image(image_id),
    }
}

fn emit_reuse(out: &mut impl Write, options: &ReuseOptions) {
    let sequences = reuse_sequences(
        options.width,
        options.height,
        options.frames,
        options.image_id,
        options.chunk_bytes,
    );
    let mut bytes = 0;
    let mut update_ms = Vec::with_capacity(sequences.updates.len());

    for sequence in sequences.transmit {
        write_sequence(out, sequence, options.inside_multiplexer, &mut bytes);
    }
    for (index, sequence) in sequences.updates.into_iter().enumerate() {
        let started = Instant::now();
        write_sequence(out, sequence, options.inside_multiplexer, &mut bytes);
        update_ms.push(started.elapsed().as_secs_f64() * 1000.0);
        if index + 1 < options.frames as usize {
            std::thread::sleep(Duration::from_millis(options.delay_ms));
        }
    }
    write_sequence(
        out,
        sequences.cleanup,
        options.inside_multiplexer,
        &mut bytes,
    );

    let mut sorted = update_ms.clone();
    sorted.sort_by(f64::total_cmp);
    let mean = update_ms.iter().sum::<f64>() / update_ms.len() as f64;
    let p95 = sorted[((sorted.len() - 1) as f64 * 0.95).round() as usize];
    eprintln!(
        "reuse mode: transmitted once, updated {} placements, bytes={bytes}",
        update_ms.len()
    );
    eprintln!(
        "reuse mode update write ms: mean={mean:.4} p95={p95:.4} max={:.4}",
        sorted[sorted.len() - 1]
    );
}

fn write_sequence(
    out: &mut impl Write,
    sequence: String,
    inside_multiplexer: bool,
    bytes: &mut usize,
) {
    let written = if inside_multiplexer {
        tmux::wrap_for_tmux(&sequence)
    } else {
        sequence
    };
    out.write_all(written.as_bytes())
        .expect("stdout write failed");
    out.flush().expect("stdout flush failed");
    *bytes += written.len();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reuse_mode_transmits_once_and_updates_one_placement() {
        let sequences = reuse_sequences(1, 1, 3, 77, 4096);
        assert_eq!(sequences.transmit.len(), 1);
        assert!(sequences.transmit[0].starts_with("\x1b_Ga=t,f=32,s=1,v=1,i=77,q=1,m=0;"));
        assert_eq!(sequences.updates.len(), 3);
        for update in &sequences.updates {
            assert!(update.contains(",p=1,"));
            assert!(update.ends_with("\x1b\\"));
        }
        assert_eq!(sequences.cleanup, "\x1b_Ga=d,d=i,i=77,q=1\x1b\\");
    }

    #[test]
    fn reuse_updates_resize_the_same_placement() {
        let sequences = reuse_sequences(1, 1, 5, 77, 4096);
        let rows: Vec<&str> = sequences
            .updates
            .iter()
            .map(|update| {
                update
                    .split(",r=")
                    .nth(1)
                    .unwrap()
                    .split(',')
                    .next()
                    .unwrap()
            })
            .collect();
        assert_eq!(rows, ["18", "19", "20", "21", "22"]);
    }
}
