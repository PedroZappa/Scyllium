# Phased implementation plan

Status: Phase 0 in progress. Nothing in later phases is implemented.

This plan restates the roadmap in `SPEC.md` §26 as executable checkpoints.
Phase acceptance criteria must be verified before the next phase starts.
Deviations must be recorded in an ADR or in the feasibility report.

## Phase overview

| Phase | Objective | Exit criteria (summary) | Status |
|---|---|---|---|
| 0 | Validate terminal graphics, CPU frames, Hydra execution and performance | Critical assumptions demonstrated or alternatives documented | In progress |
| 1 | Rust core runtime, config, logging, JSON-RPC over Unix socket, lifecycle, headless mode | Independent start; status query; invalid messages produce errors; safe disconnect | Not started |
| 2 | Monotonic clock, musical time, normalized events, subscriptions, bounded queues | Event ordering and latest-value channels deterministic in tests | Not started |
| 3 | Frame Provider, CPU renderer, composition, Kitty backend | Native output in Ghostty/Kitty; resize and cleanup verified | Not started |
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
- [ ] Verify image reuse, placement reuse and update overhead in a real terminal.
- [ ] Verify tmux passthrough and non-supporting-terminal fallback.

Exit criterion: continuous updates work in both target terminals without
leaking stale images, or a documented alternative is selected.

Operator evidence required: `target/visual-check-kitty-<timestamp>.json` from
macOS and Linux (and the Ghostty equivalent). The agent cannot observe terminal
rendering and must not mark these items complete without the returned report.

### 0.2 CPU rasterization

- [x] RGBA8 frame buffer with width, height, sequence and timestamp metadata.
- [x] Fill, rect, line, circle and straight-alpha blending with tests.
- [x] Frame generation benchmark with recorded toolchain and hardware metadata.
- [ ] Measure memory usage and buffer reuse under sustained load.
- [ ] Measure encoding and terminal transfer as part of the full pipeline.

Exit criterion: frame production is comfortably below the frame budget and
bottlenecks are identified by measurement.

### 0.3 Hydra compatibility

- [x] Read-only environment probe without installs or downloads.
- [x] Document the relevant Hydra and Strudel option surfaces.
- [x] Record candidate dependency licenses.
- [ ] Obtain approval for a browser/WebGL test dependency.
- [ ] Execute Hydra core programs headlessly and capture frames.
- [ ] Measure capture overhead and frame conversion cost.
- [ ] Validate `initHydra()` and `H()` against the current Strudel runtime.

Exit criterion: at least one execution strategy works with unmodified Hydra
code, or the architecture is revised with evidence.

### 0.4 Performance

- [x] Record a CPU frame-generation baseline in debug and release builds.
- [ ] Measure IPC latency, event throughput and end-to-end presentation latency.
- [ ] Define reference hardware and a repeatable measurement methodology.

Exit criterion: provisional targets in `SPEC.md` §19.6 are compared against
measurements, not claimed as achieved.

## Decision gates

1. Review this report before creating the `crates/` workspace.
2. Do not select a permanent Hydra execution environment before 0.3 results.
3. Do not introduce third-party dependencies before explicit approval.
4. Do not choose or imply a project license.
