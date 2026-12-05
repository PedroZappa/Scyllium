# Phase 3 — Rendering and terminal presentation

- **Status:** Implementation complete; operator visual verification pending.
- **Source of truth:** `SPEC.md` §12, §13 and §26 Phase 3.
- **Decision record:** ADR-0009.

## Implemented

| Component | Responsibility |
|---|---|
| `crates/scyllium-render` | `FrameProvider` contract, owned RGBA8 `Frame`, CPU primitives with straight-alpha blending, basic source-over composition |
| `crates/scyllium-presentation` | Terminal capability detection, Kitty APC encoding, image ID management, placement, resize, cleanup, frame-rate limiting and presentation stats |

The renderer has no transport, terminal or engine dependency. The presentation
backend depends on the renderer only for the `Frame` type and can write to any
`std::io::Write`, so it is testable without a terminal.

The production backend uses the direct update sequence validated in Phase 0:
`a=T` transmission followed by `a=p` placement without a placement ID. The
failed frame-sequence experiment is deliberately not used (ADR-0005).

Unsupported terminals and multiplexers fail explicitly and emit no escape
codes. `shutdown()` writes a delete command and is idempotent. `resize()`
changes the placement dimensions used by the next frame. Frame-rate limiting
is caller-driven through monotonic timestamps and records skipped updates.

## Verification performed

- `cargo test --workspace`: 87 tests pass, including render and presentation
  unit tests for metadata, blending, clipping, composition, detection,
  encoding, resize, frame-rate skipping, cleanup and unsupported terminals.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `./scripts/phase0.sh`: passed.
- `make bench-presentation`: `target/phase3-presentation-baseline.json`,
  320×180 over 300 frames: generation mean 2.13 ms, presentation-to-sink mean
  1.89 ms, p95 2.25 ms / 1.99 ms. The sink does not measure terminal decoding
  or display.

## Operator verification still required

`./scripts/verify-phase3-presentation.sh kitty` and `... ghostty` must be run
outside tmux in a real terminal. Add the `resize` mode for the resize acceptance
item:

```sh
./scripts/verify-phase3-presentation.sh kitty resize
./scripts/verify-phase3-presentation.sh ghostty resize
```

The agent cannot observe rendering, so the acceptance items "frames are
presented in Ghostty and Kitty" and "resize and cleanup work" stay open until
`target/phase3-visual-*.json` and `target/phase3-visual-resize-*.json` reports
are reviewed.

## Out of scope

GPU rendering, tmux, Unicode placeholders, PTY capability queries, module
scheduling and engine integration of these crates.
