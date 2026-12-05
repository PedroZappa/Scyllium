# Phase 0 gate review

- **Date:** 2026-12-05
- **Status:** Accepted by the owner on 2026-12-05; Phase 1 prerequisites
  authorised. Open gaps remain documented below.
- **Scope:** Evaluate `SPEC.md` §26 Phase 0 acceptance criteria against the
  executed evidence before creating the `crates/` workspace.

## Evidence by area

| Area | Demonstrated | Evidence |
|---|---|---|
| Terminal graphics | RGBA8 APC encoding, chunking, placement, deletion, support query; direct continuous updates and cleanup in Kitty and Ghostty on macOS and Linux; image/placement reuse with resize on Linux | Prototype unit tests; `target/visual-check-kitty-20261204T170836Z.json`, `target/visual-check-ghostty-20261204T170750Z.json`, `target/visual-check-kitty-20261205T102454Z.json`, `target/visual-check-ghostty-20261205T102350Z.json`, `target/visual-check-reuse-kitty-20261205T110802Z.json`, `target/visual-check-reuse-ghostty-20261205T110909Z.json` |
| CPU rasterization | RGBA8 frame buffer, primitives, blending; sustained-load allocation and buffer-reuse comparison; generation, encoding, sink and real-terminal write timings | `target/phase0-baseline*.json`, `target/phase0-pipeline-baseline*.json`, `target/reuse-timing-*.log` |
| Hydra execution | Unmodified `hydra-synth` 1.4.0 in Chromium 158 with SwiftShader WebGL; 30 distinct RGBA8 frames captured; frame capture and conversion overhead measured | `target/phase0-hydra-capture.json` |
| Strudel compatibility | `initHydra()` creates Hydra and exposes synthesis functions; `H(reify(0.42))()` returns 0.42; `clearHydra()` cleans up | `target/phase0-strudel-validation.json` |
| Performance method | Reference hardware, workloads, commands and percentile rules defined | `docs/development/performance-methodology.md` |
| Decisions | Feasibility, zero-dependency prototypes, Kitty prototype, Hydra deferral and tmux deferral recorded | ADR-0001 through ADR-0005 |

## Acceptance criteria assessment

- **0.1 terminal graphics:** met. Continuous updates work in both target
  terminals without stale images. tmux support is not met, but ADR-0005
  documents the alternative: defer multiplexed presentation to a later version.
- **0.2 CPU rasterization:** met for frame production, buffer reuse and
  encoding/write measurement. Terminal decoding and display are explicitly
  outside the measured pipeline.
- **0.3 Hydra compatibility:** met. At least one strategy executes unmodified
  Hydra code and captures frames; Strudel `initHydra()` / `H()` also work.
  ADR-0004 still defers the permanent execution-environment selection.
- **0.4 performance:** partially met. Frame production, pipeline and method are
  measured; IPC latency, event throughput and end-to-end presentation latency
  require the Phase 1 engine and cannot be Phase 0 results. Provisional targets
  in `SPEC.md` §19.6 are not claimed as achieved.

## Documented gaps and risks

1. tmux presentation is unsupported in the first version (ADR-0005).
2. Hydra evidence is Linux-only and uses software WebGL; macOS execution and
   hardware-GPU readback are unverified.
3. The native Node WebGL strategy is untested and its license text needs manual
   review; ADR-0004 remains open.
4. AGPL obligations for `hydra-synth` and Strudel packages need legal review
   before any redistribution. A process boundary is not a license exemption.
5. Terminal decoding/display and end-to-end latency remain unmeasured.
6. No project license has been chosen.

## Recommendation

Treat Phase 0 as **sufficiently demonstrated for core runtime work**: the
highest-risk rendering and Hydra assumptions now have executed evidence, and the
remaining gaps are documented rather than silently assumed. Authorise creating
the Phase 1 workspace under `crates/` once the owner accepts this review. Do not
begin Phase 3 rendering, choose a permanent Hydra strategy, or imply a project
license while the gaps above remain open.

The owner accepted this review on 2026-12-05. That authorises the Phase 1
prerequisites in `docs/architecture/phase-1-plan.md`, not implementation yet:
ADR-0006, ADR-0007 and JSON dependency approval are still required before the
`crates/` workspace is created.
