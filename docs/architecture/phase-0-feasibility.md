# Phase 0 — Technical feasibility report

**Status:** Scaffold created; local experiments executed; direct terminal-visual
checks passed in both target terminals on macOS and Linux; tmux support deferred
to a later version (ADR-0005) after failed checks and a reverted fix;
Chromium/Hydra frame capture and Strudel `initHydra()`/`H()` demonstrated with
an approved throwaway harness; native WebGL, licensing and end-to-end metrics
still open. This document is a working report, not a Phase 0 acceptance
decision. A separate gate review is in
`docs/architecture/phase-0-gate-review.md`; the proposed Phase 1 scope is in
`docs/architecture/phase-1-plan.md`.

**Scope:** Validate the highest-risk assumptions in `SPEC.md` §26 before
creating the engine workspace under `crates/`.

## 1. Evidence and uncertainty

Labels used below:

- **Verified** — executed locally in this repository during this phase.
- **Documented** — established by official documentation, not executed here.
- **Assumption** — presumed but not yet validated.
- **Unverified** — requires a test or approval that has not happened.

Local environment (verified): macOS `aarch64`, 12 available parallelism,
`rustc 1.100.0`, `cargo 1.100.0`, Node `v26.8.2`, npm `11.19.1`,
Neovim `0.12.7`. Node probe found `chromium`, `kitty` and `ghostty`
executables and an active `tmux` session; no Hydra, Strudel, WebGL or
browser-automation packages are installed in this repository. Linux `x86_64`
checks used `rustc 1.100.1`, Kitty `0.51.1` and Ghostty `1.4.0+omarchy.2`.

## 2. Terminal graphics

### Documented findings

- The Kitty Graphics Protocol uses APC sequences of the form
  `ESC _ G <control data>; <payload> ESC \`, with a base64-encoded payload.
  RGBA8 is `f=32`, with width `s`, height `v`, and sRGB color space. ([Kitty
  graphics protocol](https://sw.kovidgoyal.net/kitty/graphics-protocol/))
- Direct transmissions must be split into base64 chunks of at most 4096 bytes;
  all non-final chunks must be multiples of four bytes, and only the first
  chunk carries image metadata. Continuation chunks carry `m` and optionally
  `q`. ([same source, "Remote client"](https://sw.kovidgoyal.net/kitty/graphics-protocol/#the-transmission-medium))
- Images can be transmitted and displayed with `a=T`, displayed later with
  `a=p`, deleted with `a=d`, and probed with `a=q`. Image IDs are non-zero
  32-bit integers. Responses can be suppressed with `q=1`, and cursor movement
  can be suppressed with `C=1`. ([same source, "Control data
  reference"](https://sw.kovidgoyal.net/kitty/graphics-protocol/#control-data-reference))
- Ghostty supports the Kitty graphics protocol; the 1.4.0 release notes
  (2026-10-27) describe a full conformance pass, animation and relative
  placements, and state that Ghostty is the first non-Kitty terminal to cover
  100% of the published specification. The same notes record a security
  advisory concerning malicious graphics commands and new payload size limits.
  ([Ghostty 1.4.0 release notes](https://ghostty.org/docs/install/release-notes/1-4-0))
- tmux is a separate compatibility concern. Direct APC passthrough requires
  tmux passthrough to be enabled; the protocol also documents Unicode
  placeholders (`U=1`, `U+10EEEE`) for applications such as tmux and Neovim
  that forward normal text but not arbitrary escape codes.
  ([Kitty, "Unicode placeholders"](https://sw.kovidgoyal.net/kitty/graphics-protocol/#unicode-placeholders))

### Verified locally

`prototypes/kitty-graphics` implements and unit-tests base64 encoding,
4-byte-aligned chunking, APC framing, transmit/put/delete commands, a 1×1 RGBA
support query, environment heuristics for Kitty/Ghostty/tmux, and tmux
passthrough wrapping. 13 tests pass. The driver refuses to write escape codes
to non-terminal stdout by default.

The local dry run detected Ghostty (via `GHOSTTY_RESOURCES_DIR`) and tmux, and
produced a well-formed support query. The driver now supports `--delay` for
operator-paced animation, and
`scripts/verify-terminal-graphics.sh` provides an operator-run visual check
that records pass/fail answers in `target/visual-check-<terminal>-<timestamp>.json`.
Its non-TTY guard was verified locally (exit 2, no escapes emitted).
**Operator visual checks passed on macOS in both target terminals.** Reports:
`target/visual-check-kitty-20261204T170836Z.json` and
`target/visual-check-ghostty-20261204T170750Z.json`. Both report
`gradient_visible`, `updates_clean`, `cleanup_clean` and `terminal_usable` as
`true`, with `all_passed: true`. The check used five frames with a reused image
ID (77), operator-paced at 800 ms, and the script echoed each answer back and
asked for confirmation before writing the report. Earlier reports from the same
date were discarded because the script did not echo answers and the operator
disputed the recorded values. The emitted APC bytes were captured locally and
decode to the expected RGBA8 gradient.

**Operator visual checks also passed on Linux in both target terminals.**
Reports: `target/visual-check-kitty-20261205T102454Z.json` (Kitty 0.51.1) and
`target/visual-check-ghostty-20261205T102350Z.json` (Ghostty 1.4.0+omarchy.2),
both on `x86_64`. Each reports `gradient_visible`, `updates_clean`,
`cleanup_clean` and `terminal_usable` as `true`, with `all_passed: true`, for
five frames with reused image ID 77 at operator-paced 800 ms intervals. Neither
Linux run was inside tmux.

This demonstrates direct APC transmission, continuous updates and cleanup on
**macOS and Linux**, without tmux. Placement reuse and resize remain open
checks.

A separate reuse mode transmits one image with `a=t`, then replaces placement
`p=1` with five differently sized `a=p` commands and deletes the image.
**Operator checks passed in both target terminals on Linux:**
`target/visual-check-reuse-kitty-20261205T110802Z.json` and
`target/visual-check-reuse-ghostty-20261205T110909Z.json` report all four checks
`true` with `all_passed: true`, outside tmux. Write timings in the matching logs
(`target/reuse-timing-*.log`) are mean 0.0098 ms for Kitty and 0.0070 ms for
Ghostty per update, with p95 0.0148 ms and 0.0115 ms. Those numbers cover the
write call only, not terminal decoding or display. Image reuse, placement reuse
and clean updates/resize are now demonstrated; tmux remains deferred.

**tmux support is deferred to a later version (ADR-0005).** The first tmux
reports were discarded as contradictory. Later Kitty tmux reports
(`target/visual-check-kitty-20261205T104004Z.json` and
`target/visual-check-kitty-20261205T104102Z.json`) showed the image rendering but
failed `updates_clean`, and sometimes `cleanup_clean`; no valid Ghostty tmux
report was returned.

A protocol-based correction — delete before retransmission, `a=t` for
transmission only, and stable placement ID `p=1` — was implemented and tested at
the byte level. It did not fix tmux and regressed the previously passing direct
path: `target/visual-check-ghostty-20261205T104635Z.json` and
`target/visual-check-kitty-20261205T104838Z.json` both report
`updates_clean: false`, with Ghostty also reporting `terminal_usable: false`.
The change was reverted. The prototype again uses the frame sequence verified
by the four passing direct reports. The reason for the regression is
unconfirmed; the restored sequence is known to work, not proven optimal.

### Unverified / open

- Terminal decoding and display cost during updates: the reuse reports measure
  only the write call into the terminal, not rendering latency. Image-ID reuse
  and stable-placement resize passed on Linux; direct frame updates also passed
  on macOS and Linux.
- tmux passthrough, Unicode placeholders and the non-supporting-terminal
  fallback: deferred to a later version (ADR-0005), not verified in Phase 0.
- Authoritative capability detection: the prototype only reads environment
  variables. The specification supports a real query and reply over a PTY,
  which the production backend must implement.
- Behaviour on unsupported terminals and cleanup after partial transmission.
- Terminal-specific payload limits and the practical cost of retransmission.

### Recommendation

Keep transmission encoding, placement and capability detection as separate
components behind the Presentation Backend boundary. Do not let terminal
detection become a core-runtime concern. Keep tmux deferred with a documented
limitation (ADR-0005). Read the Ghostty security advisory
before implementing parsing of any graphics replies.

## 3. CPU rasterization

### Verified locally

`prototypes/frame-raster` implements an owned RGBA8 frame buffer with width,
height, sequence and monotonic timestamp metadata, straight-alpha blending,
rectangles, Bresenham lines and midpoint circles. 9 tests pass, including
bounds handling, alpha correctness and clipping.

Benchmark: 320×180 RGBA8, 300 frames, clear + rect + line + circle per frame.

| Build | Mean | p50 | p95 | p99 | Equivalent rate |
|---|---:|---:|---:|---:|---:|
| Debug | 4.257 ms | 4.198 ms | 4.624 ms | 5.799 ms | 235 fps |
| Release | 0.228 ms | 0.210 ms | 0.333 ms | 0.359 ms | 4393 fps |

Raw data: `target/phase0-baseline.json` and
`target/phase0-baseline-release.json` (generated by `make bench`; the release
file is produced by the explicit release command in the workflow document).
Hardware: macOS `aarch64`, 12 available parallelism, rustc 1.100.0.

These numbers measure **frame production only**. They do not include base64
encoding, writing to the terminal, terminal decoding or display. They are not
evidence that the end-to-end pipeline reaches 30 or 60 FPS.

### Full pipeline and buffer reuse

`prototypes/kitty-graphics/src/bin/pipeline-bench.rs` measures generation, APC
encoding and a write into `io::sink` for the same 320×180, 300-frame workload.
A local counting allocator records allocation totals and peak outstanding
bytes, comparing one reused frame buffer with a fresh `Frame` per frame. Raw
data: `target/phase0-pipeline-baseline.json` and
`target/phase0-pipeline-baseline-release.json`. Hardware: Linux `x86_64`,
24 available parallelism, rustc 1.100.1.

| Build | Mode | Generate | Encode | Write to sink | Total mean | Total p95 | Allocated | Peak outstanding |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Debug | Reuse | 3.147 ms | 2.142 ms | ~0 ms | 5.289 ms | 5.379 ms | 441.9 MiB | 0.89 MiB |
| Debug | Allocate | 3.199 ms | 2.177 ms | ~0 ms | 5.377 ms | 5.435 ms | 507.9 MiB | 1.11 MiB |
| Release | Reuse | 0.315 ms | 0.278 ms | ~0 ms | 0.593 ms | 0.624 ms | 441.9 MiB | 0.89 MiB |
| Release | Allocate | 0.336 ms | 0.289 ms | ~0 ms | 0.625 ms | 0.641 ms | 507.9 MiB | 1.11 MiB |

Reuse removes about 66 MiB of allocation volume over 300 frames and lowers
peak outstanding bytes by about 0.2 MiB, but changes mean latency by roughly
1–2%. Generation dominates debug time; generation and encoding are comparable
in release. `io::sink` does not measure terminal transfer, decoding,
composition or display, so these figures are **not** end-to-end frame-rate
evidence.

### Documented / assumption

- RGBA8 with explicit width, height, color space and alpha semantics matches
  the Frame Provider sketch in `SPEC.md` §12.
- The production renderer will likely need bounded frame queues. The baseline
  prototype allocates a fresh buffer per frame; the benchmark also measures a
  reused-buffer mode, which reduces allocation volume but shows no clear
  latency benefit.

### Recommendation

Adopt RGBA8 as the initial common frame format. Buffer reuse reduces allocation
churn but has not shown a latency win, so do not add complexity for speed on
this evidence. Benchmark the complete pipeline (generation → composition →
encode → terminal transfer and display) before claiming frame-rate targets.

## 4. Hydra compatibility

### Documented findings

- Hydra is a browser-oriented JavaScript/WebGL live-coding system. The project
  README states it currently works in Chrome or Chromium with WebGL.
  ([hydra-synth/hydra](https://github.com/hydra-synth/hydra/))
- `hydra-synth` can be used as a library. Relevant worker options include an
  explicit `canvas`, `width`/`height`, `autoLoop: false` with `tick(dt)`,
  `makeGlobal: false`, `detectAudio: false`, source/output buffer counts and
  shader precision. These are the right control points for a deterministic,
  externally driven worker. ([hydra-synth
  README](https://github.com/hydra-synth/hydra-synth/))
- Strudel activates Hydra with `await initHydra()`, exposes `H(pattern)` to
  share Strudel pattern values with Hydra parameters, and offers
  `detectAudio` and `feedStrudel` options. `H()` values come from the live
  Strudel runtime, so a compatibility layer needs access to that runtime, not
  merely to parsed source. ([Strudel Hydra
  guide](https://strudel.cc/learn/hydra/),
  [`@strudel/hydra`](https://www.npmjs.com/package/@strudel/hydra))
- `hydra-synth` 1.4.0 is published as AGPL (GitHub metadata describes
  AGPL-3.0); `@strudel/hydra` and `@strudel/core` are AGPL-3.0-or-later;
  `regl` is MIT. `@onirenaud/node-webgl` declares "SEE LICENSE IN LICENSE"
  and needs manual review. ([npm registry via `npm view`, executed 2026-12-04])
- Candidate headless strategies:
  1. Headless Chromium with WebGL — closest to Hydra's supported environment,
     requires browser automation and frame capture.
  2. Native JavaScript runtime with a WebGL implementation — for example
     `@onirenaud/node-webgl`, which provides WebGL 1/2 via ANGLE on macOS and
     other platforms, plus DOM shims; needs verification with `hydra-synth`.
  3. Non-WebGL reimplementations — explicitly not pursued: they would be a
     different dialect, which `SPEC.md` §14 forbids.

### Verified locally

The read-only Node probe reports installed browser binaries and explicitly
marks all execution strategies as unverified. The operator then approved a
minimal Chromium experiment: `hydra-synth` 1.4.0 and `playwright-core` 1.65.2
are installed locally in `prototypes/hydra-harness/` (gitignored `node_modules`,
no browser download), with verified license texts recorded in
`docs/licensing/third-party-notes.md`. A throwaway harness constructs a
Hydra instance with `autoLoop: false`,
`makeGlobal: false` and `detectAudio: false`, drives `tick(dt)` manually, and
reads RGBA8 frames from the WebGL canvas. After fixing a package-resolution
error and a browser-cleanup hang, the harness executed unmodified
`hydra-synth` 1.4.0 in Chromium 158 with SwiftShader WebGL. `osc(4, 0.1,
1.2).out()` produced 30 distinct frames at 320×180, with 230,400 bytes per
frame. Raw data: `target/phase0-hydra-capture.json`.

Capture (`gl.readPixels` plus `tick`) was p50 1.10 ms and p95 1.40 ms; the
Playwright evaluate round-trip was p50 7.26 ms and p95 12.69 ms; conversion of
a 32×18 sample in Node was mean 0.055 ms. These are software-WebGL numbers on
one Linux machine with a three-frame warm-up, not GPU or production-worker
estimates. The first frame after warm-up still produced a 16.7 ms capture
outlier.

**Strudel compatibility was also validated.** The operator approved installing
`@strudel/hydra` 1.2.6 and `@strudel/core` 1.3.0 locally (AGPL-3.0-or-later,
with `@strudel/draw` and `@strudel/pattern` transitive). A second harness serves
the harness directory over a local HTTP server with an import map and loads the
modules as ESM in Chromium. After setting an explicit Strudel time source,
`initHydra()` created the Hydra canvas and exposed synthesis functions;
`H(reify(0.42))()` returned 0.42; one `osc().out()` frame was rendered; and
`clearHydra()` removed the canvas. No browser or remote script was fetched.
Raw data: `target/phase0-strudel-validation.json`.

### Unverified / open

- Whether headless Chromium or a native Node WebGL runtime gives reliable
  WebGL contexts on macOS; Linux works with SwiftShader software rendering.
- Hardware-GPU readback, full-frame transfer to the engine and conversion cost
  beyond the 32×18 sample.
- Broader Hydra examples beyond the `osc().out()` smoke test; `initHydra()` and
  `H()` themselves are validated on Linux.
- Resource limits, crash recovery and execution timeouts for the worker.
- Whether AGPL-licensed Hydra components can be used in the intended
  distribution model. This needs legal review; a process boundary is not a
  licence exemption.

### Recommendation

Keep the permanent Hydra execution decision deferred (ADR-0004). Chromium
capture and Strudel `initHydra()` / `H()` now have executed evidence; the native
WebGL strategy remains untested and needs its license clarified. Keep Hydra
behind a process and protocol boundary in either case.

## 5. Dependency and license investigation

Rust prototypes use the standard library only, and the Node probe uses built-in
modules only. The approved throwaway Hydra harness installs packages locally;
`node_modules/` is gitignored and nothing has been vendored or redistributed.

| Candidate | Purpose | License evidence | Status |
|---|---|---|---|
| `hydra-synth` | Hydra engine | AGPL v3.0 license text verified | Installed locally for throwaway harness; legal review required |
| `@strudel/hydra` | Strudel Hydra bridge | AGPL-3.0-or-later | Not installed |
| `@strudel/core` | Strudel adapter host | AGPL-3.0-or-later | Not installed |
| `regl` | WebGL helper used by Hydra | MIT license text verified | Transitive, installed locally via `hydra-synth` |
| `@onirenaud/node-webgl` | Headless WebGL candidate | `SEE LICENSE IN LICENSE` | Not installed; manual review required |
| `playwright-core` | Headless Chromium automation | Apache-2.0 license text verified | Installed locally; uses system Chromium |

The project's own license remains unchosen. Do not publish packages or claim
redistribution rights. See `docs/licensing/third-party-notes.md`.

## 6. Architectural recommendations

1. Keep the Phase 0 prototypes outside `crates/`; do not turn them into the
   production architecture before the gate is reviewed.
2. Preserve the separation between Frame Provider, compositor and Presentation
   Backend. The terminal encoder is a presentation concern only.
3. Define the Frame Provider contract around RGBA8, explicit metadata, bounded
   frame ownership and shutdown cleanup.
4. Use environment hints for early detection but plan a real PTY-based query
   for the production backend.
5. Treat Hydra as an isolated, independently restartable worker; do not
   reimplement its API in Rust or TypeScript.
6. Keep musical events, runtime time and frame scheduling independent.
7. Maintain zero external dependencies until they are justified and approved.

## 7. Phase 0 acceptance status

| Criterion | Status |
|---|---|
| Terminal graphics prototype | Encoding tested; **direct visual checks passed in Kitty and Ghostty on macOS and Linux**, reuse/placement checks passed on Linux; tmux deferred (ADR-0005) |
| Ghostty and Kitty compatibility | Documented and visually verified on macOS and Linux without tmux |
| CPU rendering prototype | Complete, tested, benchmarked; buffer reuse, pipeline-to-sink and real-terminal writes measured |
| Hydra execution prototype | Chromium/SwiftShader harness executes unmodified Hydra and captures frames; native WebGL strategy untested |
| Strudel Hydra compatibility | `initHydra()` and `H()` validated at runtime in Chromium; broader examples not tested |
| Performance baseline | CPU generation, pipeline and terminal-write baselines recorded; methodology defined in `docs/development/performance-methodology.md`; decode/display and end-to-end baseline pending |
| Dependency and license investigation | Approved local Hydra and Strudel packages installed; license texts recorded; legal review pending |
| Architecture decisions | ADRs 0001–0009 recorded |
| Critical assumptions demonstrated | **Partially** — terminal graphics, Hydra execution and Strudel `initHydra()`/`H()` demonstrated; native WebGL, licensing and end-to-end metrics remain open, so the gate stays open |

## 8. Next steps

1. tmux work is deferred to a later version (ADR-0005). All other 0.1 checks
   are complete.
2. Compare the native WebGL strategy, whose license needs clarification, before
   selecting a permanent execution environment. Do not revisit ADR-0004 until
   that comparison and the licensing review exist.
3. Measure terminal decoding/display cost and end-to-end presentation latency.
   Reference hardware and methodology are defined. The Phase 1 engine now
   enables IPC latency measurement; event metrics wait for Phase 2.
4. Accept or reject the gate review in
   `docs/architecture/phase-0-gate-review.md`; only then create the Phase 1
   `crates/` workspace described in `docs/architecture/phase-1-plan.md`.
