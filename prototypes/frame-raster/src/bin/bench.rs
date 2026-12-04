//! Emits a JSON performance baseline for CPU frame generation.
//!
//! Run via `make bench`. This measures frame production only; presentation
//! throughput is measured separately by the terminal prototype.

use frame_raster::Frame;
use std::env;
use std::process::Command;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

fn main() {
    let width = option("width", 320);
    let height = option("height", 180);
    let frames = option("frames", 300).max(1);

    let mut samples_ms = Vec::with_capacity(frames);
    for sequence in 0..frames {
        let started = Instant::now();
        let mut frame = Frame::new(width, height);
        frame.clear([12, 20, 40, 255]);
        frame.fill_rect(
            4,
            4,
            width.saturating_sub(8),
            height.saturating_sub(8),
            [40, 90, 160, 120],
        );
        frame.draw_line(0, 0, width as i64 - 1, height as i64 - 1, [255; 4]);
        frame.draw_circle(
            (width / 2) as i64,
            (height / 2) as i64,
            (height / 4).max(1) as i64,
            [255, 180, 80, 255],
        );
        frame.set_sequence(sequence as u64);
        frame.set_timestamp_ns(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos(),
        );
        assert_eq!(frame.as_bytes().len(), width * height * 4);
        samples_ms.push(started.elapsed().as_secs_f64() * 1000.0);
    }

    let sorted = {
        let mut copy = samples_ms.clone();
        copy.sort_by(f64::total_cmp);
        copy
    };
    let sum: f64 = samples_ms.iter().sum();
    let mean_ms = sum / frames as f64;
    let bytes_per_frame = width * height * 4;
    let mib_per_second = (bytes_per_frame as f64 * 1000.0 / mean_ms) / (1024.0 * 1024.0);

    let rustc = Command::new("rustc")
        .arg("--version")
        .output()
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .unwrap_or_else(|| "unknown".to_owned())
        .trim()
        .to_owned();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    println!("{{");
    println!("  \"schema_version\": 1,");
    println!("  \"generated_at_unix_secs\": {now},");
    println!("  \"rustc\": \"{rustc}\",");
    println!("  \"os\": \"{}\",", std::env::consts::OS);
    println!("  \"arch\": \"{}\",", std::env::consts::ARCH);
    println!(
        "  \"available_parallelism\": {},",
        std::thread::available_parallelism().map_or(0, |value| value.get())
    );
    println!("  \"workload\": {{");
    println!("    \"width\": {width},");
    println!("    \"height\": {height},");
    println!("    \"frames\": {frames},");
    println!("    \"bytes_per_frame\": {bytes_per_frame}");
    println!("  }},");
    println!("  \"results_ms\": {{");
    println!("    \"mean\": {mean_ms:.4},");
    println!("    \"min\": {:.4},", sorted[0]);
    println!("    \"p50\": {:.4},", percentile(&sorted, 50.0));
    println!("    \"p95\": {:.4},", percentile(&sorted, 95.0));
    println!("    \"p99\": {:.4},", percentile(&sorted, 99.0));
    println!("    \"max\": {:.4}", sorted[sorted.len() - 1]);
    println!("  }},");
    println!("  \"equivalent_fps\": {:.2},", 1000.0 / mean_ms);
    println!("  \"frame_throughput_mib_per_s\": {mib_per_second:.2}");
    println!("}}");
}

fn percentile(sorted: &[f64], percent: f64) -> f64 {
    let index = (((sorted.len() - 1) as f64) * percent / 100.0).round() as usize;
    sorted[index.min(sorted.len() - 1)]
}

fn option(name: &str, default: usize) -> usize {
    let flag = format!("--{name}");
    let mut args = env::args().skip(1);
    while let Some(argument) = args.next() {
        if let Some(value) = argument.strip_prefix(&format!("{flag}=")) {
            return value.parse().unwrap_or(default);
        }
        if argument == flag {
            return args
                .next()
                .and_then(|value| value.parse().ok())
                .unwrap_or(default);
        }
    }
    default
}
