# ADR-0004 — Defer Hydra execution environment selection

- **Status:** Accepted (decision deferred; gate open)
- **Date:** 2026-12-04

## Context

`SPEC.md` §14.4 requires comparison of headless Chromium and a native
JavaScript runtime with WebGL before selecting the Hydra execution
environment. Hydra is browser/WebGL-oriented and is AGPL-licensed.

## Problem

The choice affects process supervision, frame capture, GPU availability,
cross-platform behavior and licensing. There is insufficient executed evidence
to select one now.

## Considered alternatives

1. Commit to headless Chromium.
2. Commit to a native Node WebGL runtime.
3. Defer the choice; build read-only probes, then run small harnesses for both
   after dependency approval.

## Decision

Alternative 3. No Hydra execution architecture is selected. The worker will be
isolated behind a process and protocol boundary regardless of which strategy
wins.

## Rationale

It follows the specification's explicit feasibility gate and avoids an
irreversible dependency decision based on documentation alone.

## Consequences

- Hydra compatibility cannot be claimed yet.
- Dependency approval and a frame-capture benchmark are prerequisites for
  Phase 7.
- AGPL obligations require legal review before any redistribution.

## Known limitations

The original probe only reported available binaries and packages. A later
throwaway harness executed unmodified Hydra in Chromium with SwiftShader and
captured frames (`target/phase0-hydra-capture.json`), but this is evidence for
one strategy on one Linux machine, not a permanent selection. A later harness also validated
Strudel `initHydra()` / `H()` against the current runtime. Native WebGL,
hardware GPU readback and licensing review remain open. The decision itself is
unchanged.
