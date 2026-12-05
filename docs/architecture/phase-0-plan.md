# Phased implementation plan

Status: Phase 0 gate accepted with documented gaps. Phases 1 and 2 are
complete. Phase 3 implementation is complete; operator visual verification is
pending. Phases 4–9 are not implemented.

This plan restates the roadmap in `SPEC.md` §26 as executable checkpoints.
Phase acceptance criteria must be verified before the next phase starts.
Deviations must be recorded in an ADR or in the feasibility report.
Phase 1 evidence is in `docs/architecture/phase-1-plan.md`, Phase 2 in
`docs/architecture/phase-2-plan.md`, and Phase 3 in
`docs/architecture/phase-3-plan.md`.

## Phase overview

| Phase | Objective | Exit criteria (summary) | Status |
|---|---|---|---|
| 0 | Validate terminal graphics, CPU frames, Hydra execution and performance | Critical assumptions demonstrated or alternatives documented | Gate accepted with gaps |
| 1 | Rust core runtime, config, logging, JSON-RPC over Unix socket, lifecycle, headless mode | Independent start; status query; invalid messages produce errors; safe disconnect | Complete |
| 2 | Monotonic clock, musical time, normalized events, subscriptions, bounded queues | Event ordering and latest-value channels deterministic in tests | Complete |
| 3 | Frame Provider, CPU renderer, composition, Kitty backend | Native output in Ghostty/Kitty; resize and cleanup verified | Implementation complete; visual verification pending |
| 4 | Neovim Lua client | Start/connect/reconnect; lightweight presentation management | Not started |
| 5 | Module registry, scenes, scheduler, four initial native modules | Discover/configure/activate; resource release on deactivation | Not started |
| 6 | Strudel TypeScript adapter | Playback events reach engine; no Strudel internals in core | Not started |
| 7 | Isolated Hydra worker | Existing Hydra code executes; worker failure isolated | Not started |
| 8 | Audio, GPU, advanced modules | Each feature measured, documented and tested | Not started |
| 9 | Ecosystem expansion | Only with concrete requirements | Not started |

## Phase 0 tasks

### 0.1 Terminal graphics

Deliverables: encoder prototype, capability heuristics, tmux wrapper, visual
check procedure.

- [x] Encode APC graphics commands for RGBA8 transmission with correct
      chunking, placement, deletion and a support query.
- [x] Unit-test encoding, chunking and capability heuristics.
- [x] Provide a safe emission driver that refuses non-terminal stdout.
- [x] Verify visual output in Kitty on macOS. Kitty 0.51.1, Darwin arm64;
      operator-confirmed `all_passed: true` in
      `target/visual-check-kitty-20261204T170836Z.json`.
- [x] Verify visual output in Kitty on Linux. Kitty 0.51.1, Linux x86_64;
      operator-confirmed `all_passed: true` in
      `target/visual-check-kitty-20261205T102454Z.json`.
- [x] Verify visual output in Ghostty 1.4+ on macOS. Ghostty 1.4.0, Darwin
      arm64; operator-confirmed `all_passed: true` in
      `target/visual-check-ghostty-20261204T170750Z.json`.
- [x] Verify visual output in Ghostty 1.4+ on Linux. Ghostty 1.4.0+omarchy.2,
      Linux x86_64; operator-confirmed `all_passed: true` in
      `target/visual-check-ghostty-20261205T102350Z.json`.
- [x] Verify image reuse, placement reuse and update overhead in a real terminal.
      Operator-confirmed `all_passed: true` in
      `target/visual-check-reuse-kitty-20261205T110802Z.json` (Kitty 0.51.1) and
      `target/visual-check-reuse-ghostty-20261205T110909Z.json` (Ghostty
      1.4.0+omarchy.2), both on Linux x86_64, outside tmux. One transmission,
      five stable-placement resize updates. Write timings: Kitty mean 0.0098 ms,
      Ghostty mean 0.0070 ms; these measure the write call, not terminal
      decoding or display.
- [ ] **Deferred to a later version (ADR-0005):** tmux passthrough and
      non-supporting-terminal fallback. tmux attempts failed; a protocol change
      intended to fix them regressed the previously passing direct path and was
      reverted. Direct output remains operator-verified in Kitty and Ghostty on
      macOS and Linux.

Exit criterion: continuous updates work in both target terminals without
leaking stale images, or a documented alternative is selected. This is met by
the direct and reuse paths; tmux is explicitly out of scope per ADR-0005.

Operator evidence required: `target/visual-check-kitty-<timestamp>.json` from
macOS and Linux (and the Ghostty equivalent). The agent cannot observe terminal
rendering and must not mark these items complete without the returned report.

### 0.2 CPU rasterization

- [x] RGBA8 frame buffer with width, height, sequence and timestamp metadata.
- [x] Fill, rect, line, circle and straight-alpha blending with tests.
- [x] Frame generation benchmark with recorded toolchain and hardware metadata.
- [x] Measure memory usage and buffer reuse under sustained load. Allocations,
      peak outstanding bytes and timings for reused versus freshly allocated
      buffers are in `target/phase0-pipeline-baseline.json` and its release
      counterpart.
- [x] Measure encoding and terminal transfer as part of the full pipeline.
      APC encoding and `io::sink` writes are in `target/phase0-pipeline-baseline*.json`;
      writes into a real terminal are in `target/reuse-timing-*.log` (Kitty mean
      0.0098 ms, Ghostty 0.0070 ms per update). Terminal decoding, compositing
      and display are not included.

Exit criterion: frame production is comfortably below the frame budget and
bottlenecks are identified by measurement. Generation, encoding, buffer reuse
and terminal writes are measured; terminal decoding/display and end-to-end
latency remain separate gaps.

### 0.3 Hydra compatibility

- [x] Read-only environment probe without installs or downloads.
- [x] Document the relevant Hydra and Strudel option surfaces.
- [x] Record candidate dependency licenses.
- [ ] Obtain approval for a browser/WebGL test dependency.
- [x] Execute Hydra core programs headlessly and capture frames. Unmodified
      `hydra-synth` 1.4.0 runs in Chromium 158 with SwiftShader WebGL;
      `osc(4, 0.1, 1.2).out()` produced 30 distinct RGBA8 frames in
      `target/phase0-hydra-capture.json`.
- [x] Measure capture overhead and frame conversion cost. Same report: capture
      p50 1.10 ms / p95 1.40 ms, evaluate round-trip p50 7.26 ms / p95 12.69 ms,
      downsampled sample conversion mean 0.055 ms. Software WebGL and a 32×18
      transfer sample limit generalization.
- [x] Validate `initHydra()` and `H()` against the current Strudel runtime.
      `target/phase0-strudel-validation.json`: `@strudel/hydra` 1.2.6 with
      `@strudel/core` 1.3.0 initialised Hydra in Chromium, exposed synthesis
      functions, rendered a 320×180 frame, and `H(reify(0.42))()` returned 0.42.
      `clearHydra()` removed the canvas.

Exit criterion: at least one execution strategy works with unmodified Hydra
code, or the architecture is revised with evidence.

### 0.4 Performance

- [x] Record a CPU frame-generation baseline in debug and release builds.
- [ ] Measure IPC latency, event throughput and end-to-end presentation latency.
- [x] Define reference hardware and a repeatable measurement methodology.
      See `docs/development/performance-methodology.md` for the reference
      environment, workloads, commands, percentile rules and current gaps.

Exit criterion: provisional targets in `SPEC.md` §19.6 are compared against
measurements, not claimed as achieved.

## Decision gates

1. Review this report before creating the `crates/` workspace.
2. Do not select a permanent Hydra execution environment before 0.3 results.
3. Do not introduce third-party dependencies before explicit approval.
4. Do not choose or imply a project license.

Gate review: `docs/architecture/phase-0-gate-review.md`. Proposed Phase 1
scope: `docs/architecture/phase-1-plan.md`. Neither authorises implementation
without owner acceptance.
