//! Independent benchmark for the production renderer and presentation backend.
//!
//! Writes to `io::sink`, so terminal decoding and display are not measured.

use scyllium_presentation::{Capability, KittyBackend, PresentationBackend, TerminalKind};
use scyllium_render::{CpuConfig, CpuRenderer, FrameProvider};
use std::env;
use std::io;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

fn main() {
    let width = value("width", 320);
    let height = value("height", 180);
    let frames = value("frames", 300).max(1);
    let columns = u32::try_from(value("columns", 80)).unwrap_or(80);
    let rows = u32::try_from(value("rows", 24)).unwrap_or(24);
    let width_u32 = u32::try_from(width).unwrap_or(320);
    let height_u32 = u32::try_from(height).unwrap_or(180);

    let capability = Capability {
        terminal: TerminalKind::Kitty,
        inside_multiplexer: false,
    };
    let mut renderer = CpuRenderer::new(CpuConfig {
        width: width_u32,
        height: height_u32,
    })
    .expect("renderer");
    let mut backend =
        KittyBackend::new(io::sink(), capability, 77, columns, rows).expect("backend");

    let mut generation = Vec::with_capacity(frames);
    let mut presentation = Vec::with_capacity(frames);
    for sequence in 0..frames {
        let now_ns = sequence as u128 * 1_000_000;
        let started = Instant::now();
        let frame = renderer.produce(now_ns).expect("frame");
        generation.push(started.elapsed().as_secs_f64() * 1000.0);

        let started = Instant::now();
        backend.present_at(&frame, now_ns).expect("presentation");
        presentation.push(started.elapsed().as_secs_f64() * 1000.0);
    }
    backend.shutdown().expect("cleanup");
    let stats = backend.stats();

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let generation = stats_json(&generation);
    let presentation = stats_json(&presentation);
    println!("{{");
    println!("  \"schema_version\": 1,");
    println!("  \"generated_at_unix_secs\": {now},");
    println!("  \"os\": \"{}\",", std::env::consts::OS);
    println!("  \"arch\": \"{}\",", std::env::consts::ARCH);
    println!("  \"workload\": {{");
    println!("    \"width\": {width},");
    println!("    \"height\": {height},");
    println!("    \"frames\": {frames},");
    println!("    \"columns\": {columns},");
    println!("    \"rows\": {rows}");
    println!("  }},");
    println!("  \"generation_ms\": {generation},");
    println!("  \"presentation_ms\": {presentation},");
    println!("  \"bytes_written\": {},", stats.bytes_written);
    println!("  \"presented\": {},", stats.presented);
    println!("  \"skipped\": {}", stats.skipped);
    println!("}}");
}

fn stats_json(samples: &[f64]) -> String {
    let mut sorted = samples.to_vec();
    sorted.sort_by(f64::total_cmp);
    let mean = samples.iter().sum::<f64>() / samples.len() as f64;
    let percentile = |percent: f64| {
        let index = ((sorted.len() - 1) as f64 * percent / 100.0).round() as usize;
        sorted[index.min(sorted.len() - 1)]
    };
    format!(
        "{{\"mean\": {mean:.4}, \"p50\": {:.4}, \"p95\": {:.4}, \"p99\": {:.4}}}",
        percentile(50.0),
        percentile(95.0),
        percentile(99.0)
    )
}

fn value(name: &str, default: usize) -> usize {
    let flag = format!("--{name}");
    let mut args = env::args().skip(1);
    while let Some(argument) = args.next() {
        if let Some(found) = argument.strip_prefix(&format!("{flag}=")) {
            return found.parse().unwrap_or(default);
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
