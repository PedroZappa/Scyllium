# ADR-0009 — Renderer and presentation backend boundaries

- **Status:** Accepted
- **Date:** 2026-12-05

## Context

`SPEC.md` §12 requires rendering to be independent of presentation, and §13
requires a Kitty Graphics Protocol presentation backend. Phase 0 validated the
protocol with a prototype; Phase 2 delivered timeline and event infrastructure.
Phase 3 must turn those experiments into production boundaries.

## Problem

Define where frame production, composition, terminal capability detection and
frame presentation live, without coupling the engine to a terminal or GPU.

## Considered alternatives

1. Put renderer and backend inside `scyllium-engine`.
2. Add one crate containing both renderer and backend.
3. Add two crates: `scyllium-render` and `scyllium-presentation`.

## Decision

Alternative 3.

- `crates/scyllium-render/` owns the `FrameProvider` contract, RGBA8 `Frame`,
  the native CPU renderer, primitive drawing and basic composition. It has no
  transport, terminal or engine dependency.
- `crates/scyllium-presentation/` owns terminal capability detection, Kitty APC
  encoding, image identifier management, placement, resize, cleanup, frame-rate
  limiting and presentation diagnostics. It depends on `scyllium-render` only
  for the `Frame` type.
- The engine depends on neither crate in Phase 3; integration comes later.
- The well-known direct update sequence from Phase 0 is retained: transmit with
  `a=T` and place with `a=p` without a placement ID. The failed frame-sequence
  experiment is not reused.

## Rationale

Two crates make the separation in `AGENTS.md` §4.3 explicit and testable. The
renderer can be exercised headlessly, the backend can be tested against an
in-memory writer, and neither requires a terminal. Dependency direction is one
way: presentation consumes a frame, rendering never emits terminal bytes.

## Consequences

- Frame production, encoding and presentation are measurable independently.
- Terminal-visual acceptance still needs an operator in Kitty and Ghostty; the
  agent cannot observe rendering.
- Unsupported terminals produce an explicit error and emit no escape codes.
- GPU rendering, Unicode placeholders and tmux remain out of scope.

## Known limitations

- Capability detection uses environment hints, not a PTY reply query.
- Basic composition covers source-over RGBA8 rectangles and frames only.
- Frame-rate limiting is caller-driven via monotonic timestamps, not a scheduler.
