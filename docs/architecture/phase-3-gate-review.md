# Phase 3 gate review — Rendering and terminal presentation

- **Date:** 2026-12-06
- **Status:** Accepted by the owner on 2026-12-06; Phase 4 planning authorised.
- **Scope:** Evaluate `SPEC.md` §26 Phase 3 acceptance criteria against executed
  evidence before starting Phase 4. This is a gate review, not Phase 4
  implementation authorisation; the Phase 4 plan must be accepted separately.

## Evidence by area

| Criterion from `SPEC.md` | Evidence | Assessment |
|---|---|---|
| Native visual output without a GPU | `cargo test --workspace` covers RGBA8 frames, CPU primitives, straight-alpha blending and composition in `scyllium-render`; `make bench-presentation` records CPU generation timings | Met |
| Frames presented in Ghostty and Kitty | Operator reports `target/phase3-visual-resize-kitty-20261205T122510Z.json` (Kitty 0.51.1) and `target/phase3-visual-resize-ghostty-20261205T122550Z.json` (Ghostty 1.4.0+omarchy.2), both on Linux x86_64, report `all_passed: true` | Met |
| Resize and cleanup work | The same reports record five resize updates with reused image ID 77, `updates_clean`, `cleanup_clean` and `terminal_usable` | Met |
| Unsupported terminals fail gracefully | Unit tests in `scyllium-presentation` cover detection failures and confirm that unsupported terminals and multiplexers emit no escape codes | Met |
| Performance can be measured independently | `make bench-presentation` writes `target/phase3-presentation-baseline.json`; 320×180 over 300 frames: generation mean 2.13 ms, presentation-to-sink mean 1.89 ms, p95 2.25 ms / 1.99 ms | Met |

`cargo clippy --workspace --all-targets -- -D warnings` and `./scripts/phase0.sh`
are recorded as passing in `docs/architecture/phase-3-plan.md`. These results
are reported from that record; they were not re-executed for this review.

## Explicitly not claimed

- Engine integration of the renderer and presentation backend is out of scope
  for Phase 3 and remains unimplemented.
- The benchmark sink does not measure terminal decoding or display latency.
  Provisional targets in `SPEC.md` §19.6 are not claimed as achieved.
- PTY-based capability queries, tmux presentation, Unicode placeholders and GPU
  rendering are not implemented.

## Decision

Phase 3 is accepted as complete. Phase 4 planning is authorised with a
**control-only Neovim client** as recorded in ADR-0010: the Lua client manages
the terminal surface and control protocol, while engine rendering, frame
delivery and Kitty emission stay deferred until a dedicated frame pipeline
decision is made.

No new dependency, protocol version change, project license or public release
is authorised by this gate.

## Gaps carried forward

1. Engine integration of `scyllium-render` and `scyllium-presentation` still
   requires an ADR before implementation.
2. Terminal decoding/display and end-to-end presentation latency remain
   unmeasured.
3. Hydra environment selection and legal review remain open from Phase 0.
4. No project license has been chosen.
