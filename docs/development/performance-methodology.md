# Performance measurement methodology

This document defines the reference environment, workloads and reporting rules
for Phase 0 performance evidence. It does not claim that the provisional
targets in `SPEC.md` §19.6 have been met.

## Reference environment

Primary reference (verified locally on 2026-12-05):

| Item | Value |
|---|---|
| OS | Linux zarchy 7.2.15-4-omarchy, x86_64 |
| CPU | 12th Gen Intel Core i9-12900KF, 16 cores / 24 threads, 1 socket |
| Memory | 31 GiB total, ~19 GiB available at measurement time |
| Rust | rustc 1.100.1 (Arch Linux `1:1.100.1-1`) |
| Node | v26.14.0 |
| Parallelism | 24 |
| Linker | `/usr/bin/ld.lld`, LLD 23.1.5 |

Historical macOS baseline (`target/phase0-baseline.json` entries recorded on
2026-12-04): Darwin `aarch64`, 12 available parallelism, rustc 1.100.0, Node
v26.8.2. The CPU model was not recorded for that run, so it is not a complete
reference environment.

Record these fields with every new baseline: OS and kernel, architecture, CPU
model and thread count, memory, rustc version, Node version when relevant,
build profile, workload dimensions, and the exact command used.

## Workloads

| Workload | Dimensions | Source |
|---|---|---|
| Frame generation | 320×180 RGBA8, 300 frames, clear + rect + line + circle | `frame-raster-bench` |
| Full pipeline to sink | 320×180 RGBA8, 300 frames, generation + APC encoding + write to `io::sink`; reused and freshly allocated buffers | `pipeline-bench` |
| Direct visual check | 160×45, 5 frames, 800 ms operator pace | `verify-terminal-graphics.sh` |
| Reuse visual check | one 160×45 transmission, 5 stable-placement resize updates | `verify-terminal-graphics.sh <terminal> reuse` |

## Procedure

```sh
make bench            # debug generation baseline
make bench-pipeline   # debug pipeline baseline
make phase0           # format, tests, lint, both baselines, probes
```

Release baselines are produced explicitly and stored separately:

```sh
cargo run --release --quiet -p frame-raster-probe --bin frame-raster-bench \
  > target/phase0-baseline-release.json
cargo run --release --quiet -p kitty-graphics-probe --bin pipeline-bench \
  > target/phase0-pipeline-baseline-release.json
```

Operator visual checks are run outside tmux in Kitty and Ghostty; the agent
cannot observe rendering and must not mark those items complete without the
returned reports.

## Reporting rules

- Report mean, p50, p95 and p99. Percentiles use nearest-rank on sorted
  samples; the same rule is used by both benchmark binaries.
- Keep raw JSON baselines under `target/` and reference exact filenames from
  documentation. Do not replace a measured value with an estimate.
- Separate debug and release results; never combine them.
- Compare against `SPEC.md` §19.6 as hypotheses (30 FPS default, 60 FPS max,
  control P95 under 5 ms, event P95 under 2 ms, near-zero idle CPU). A target
  is not achieved until it is measured.

## Current coverage and gaps

Measured: frame production, APC encoding, allocation volume and peak
outstanding bytes, and write cost into `io::sink` or a real terminal stdout.

Not measured: terminal decoding, compositing and display; IPC latency; event
throughput and processing overhead; end-to-end presentation latency; Hydra
frame capture; idle CPU. IPC and event metrics require the Phase 1 engine and
must not be reported as Phase 0 results.

Benchmarks currently have no explicit warm-up phase, and results are affected
by scheduler noise (visible in occasional p99 outliers). Treat small
differences — especially the 1–2% latency difference between reused and
freshly allocated buffers — as inconclusive without repeated runs.
