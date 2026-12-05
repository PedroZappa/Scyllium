//! Full-pipeline and sustained-load memory benchmark.
//!
//! Measures frame generation, APC encoding and a bounded write into `io::sink`.
//! The sink measures write cost only: terminal decoding, compositing and display
//! are not included. A local counting allocator makes buffer reuse measurable
//! without OS-specific APIs. No external crates are used.

use frame_raster::Frame;
use kitty_graphics::codec;
use std::alloc::{GlobalAlloc, Layout, System};
use std::env;
use std::io::{self, Sink, Write};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

struct CountingAllocator;

static CURRENT_BYTES: AtomicUsize = AtomicUsize::new(0);
static TOTAL_BYTES: AtomicUsize = AtomicUsize::new(0);
static PEAK_BYTES: AtomicUsize = AtomicUsize::new(0);
static ALLOC_COUNT: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            let size = layout.size();
            let current = CURRENT_BYTES.fetch_add(size, Ordering::Relaxed) + size;
            TOTAL_BYTES.fetch_add(size, Ordering::Relaxed);
            PEAK_BYTES.fetch_max(current, Ordering::Relaxed);
            ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        pointer
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        CURRENT_BYTES.fetch_sub(layout.size(), Ordering::Relaxed);
        unsafe { System.dealloc(pointer, layout) };
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

struct Timings {
    generation: Vec<f64>,
    encoding: Vec<f64>,
    write: Vec<f64>,
    total: Vec<f64>,
}

impl Timings {
    fn new(capacity: usize) -> Self {
        Self {
            generation: Vec::with_capacity(capacity),
            encoding: Vec::with_capacity(capacity),
            write: Vec::with_capacity(capacity),
            total: Vec::with_capacity(capacity),
        }
    }
}

#[derive(Clone, Copy)]
struct Stats {
    mean: f64,
    p50: f64,
    p95: f64,
    p99: f64,
}

struct Allocations {
    count: usize,
    total_bytes: usize,
    peak_outstanding_bytes: usize,
}

struct Measurement {
    timings: Timings,
    bytes_written: usize,
    allocations: Allocations,
}

fn main() {
    let width = option("width", 320);
    let height = option("height", 180);
    let frames = option("frames", 300).max(1);
    let chunk_bytes = option("chunk", 4096);

    // Reuse is measured first so the allocation counters for each mode start
    // from a comparable baseline.
    let reuse = measure(true, width, height, frames, chunk_bytes);
    let allocate = measure(false, width, height, frames, chunk_bytes);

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
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };

    println!("{{");
    println!("  \"schema_version\": 1,");
    println!("  \"generated_at_unix_secs\": {now},");
    println!("  \"rustc\": \"{rustc}\",");
    println!("  \"os\": \"{}\",", std::env::consts::OS);
    println!("  \"arch\": \"{}\",", std::env::consts::ARCH);
    println!("  \"build_profile\": \"{profile}\",");
    println!(
        "  \"available_parallelism\": {},",
        std::thread::available_parallelism().map_or(0, |value| value.get())
    );
    println!("  \"workload\": {{");
    println!("    \"width\": {width},");
    println!("    \"height\": {height},");
    println!("    \"frames\": {frames},");
    println!("    \"chunk_bytes\": {chunk_bytes},");
    println!("    \"bytes_per_frame\": {}", width * height * 4);
    println!("  }},");
    println!("  \"reuse\": {{");
    print_measurement(&reuse);
    println!("  }},");
    println!("  \"allocate\": {{");
    print_measurement(&allocate);
    println!("  }}");
    println!("}}");
}

fn measure(
    reuse: bool,
    width: usize,
    height: usize,
    frames: usize,
    chunk_bytes: usize,
) -> Measurement {
    let mut timings = Timings::new(frames);
    let mut sink = io::sink();
    let mut bytes_written = 0;

    // Created before the counter window: a reused buffer is a setup cost, not
    // part of the sustained per-frame allocation behaviour.
    let mut reused_frame = reuse.then(|| Frame::new(width, height));
    let baseline = CURRENT_BYTES.load(Ordering::Relaxed);
    TOTAL_BYTES.store(0, Ordering::Relaxed);
    ALLOC_COUNT.store(0, Ordering::Relaxed);
    PEAK_BYTES.store(baseline, Ordering::Relaxed);

    if let Some(frame) = reused_frame.as_mut() {
        for sequence in 0..frames {
            let started = Instant::now();
            draw(frame, sequence);
            let generation_ms = started.elapsed().as_secs_f64() * 1000.0;
            process_frame(
                frame,
                chunk_bytes,
                &mut sink,
                &mut timings,
                generation_ms,
                &mut bytes_written,
            );
        }
    } else {
        for sequence in 0..frames {
            let started = Instant::now();
            let mut frame = Frame::new(width, height);
            draw(&mut frame, sequence);
            let generation_ms = started.elapsed().as_secs_f64() * 1000.0;
            process_frame(
                &frame,
                chunk_bytes,
                &mut sink,
                &mut timings,
                generation_ms,
                &mut bytes_written,
            );
        }
    }

    Measurement {
        timings,
        bytes_written,
        allocations: Allocations {
            count: ALLOC_COUNT.load(Ordering::Relaxed),
            total_bytes: TOTAL_BYTES.load(Ordering::Relaxed),
            peak_outstanding_bytes: PEAK_BYTES.load(Ordering::Relaxed).saturating_sub(baseline),
        },
    }
}

fn draw(frame: &mut Frame, sequence: usize) {
    let width = frame.width();
    let height = frame.height();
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
}

fn process_frame(
    frame: &Frame,
    chunk_bytes: usize,
    sink: &mut Sink,
    timings: &mut Timings,
    generation_ms: f64,
    bytes_written: &mut usize,
) {
    let started = Instant::now();
    let sequences = codec::transmit_rgba(
        frame.width() as u32,
        frame.height() as u32,
        frame.as_bytes(),
        77,
        chunk_bytes,
    )
    .expect("valid frame parameters");
    let payload = sequences.concat();
    let encoding_ms = started.elapsed().as_secs_f64() * 1000.0;

    let started = Instant::now();
    sink.write_all(payload.as_bytes())
        .expect("write to sink failed");
    let write_ms = started.elapsed().as_secs_f64() * 1000.0;

    *bytes_written += payload.len();
    timings.generation.push(generation_ms);
    timings.encoding.push(encoding_ms);
    timings.write.push(write_ms);
    timings.total.push(generation_ms + encoding_ms + write_ms);
}

fn print_measurement(measurement: &Measurement) {
    let generation = stats(&measurement.timings.generation);
    let encoding = stats(&measurement.timings.encoding);
    let write = stats(&measurement.timings.write);
    let total = stats(&measurement.timings.total);
    let allocations = &measurement.allocations;
    println!("    \"timings_ms\": {{");
    println!("      \"generation\": {},", json_stats(generation));
    println!("      \"encoding\": {},", json_stats(encoding));
    println!("      \"write_to_sink\": {},", json_stats(write));
    println!("      \"total\": {}", json_stats(total));
    println!("    }},");
    println!("    \"bytes_written\": {},", measurement.bytes_written);
    println!("    \"allocations\": {},", allocations.count);
    println!(
        "    \"total_bytes_allocated\": {},",
        allocations.total_bytes
    );
    println!(
        "    \"peak_outstanding_bytes\": {}",
        allocations.peak_outstanding_bytes
    );
}

fn json_stats(stats: Stats) -> String {
    format!(
        "{{\"mean\": {:.4}, \"p50\": {:.4}, \"p95\": {:.4}, \"p99\": {:.4}}}",
        stats.mean, stats.p50, stats.p95, stats.p99
    )
}

fn stats(samples: &[f64]) -> Stats {
    let mut sorted = samples.to_vec();
    sorted.sort_by(f64::total_cmp);
    let mean = samples.iter().sum::<f64>() / samples.len() as f64;
    Stats {
        mean,
        p50: percentile(&sorted, 50.0),
        p95: percentile(&sorted, 95.0),
        p99: percentile(&sorted, 99.0),
    }
}

fn percentile(sorted: &[f64], percent: f64) -> f64 {
    let index = ((sorted.len() - 1) as f64 * percent / 100.0).round() as usize;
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
