# ADR-0007 — Phase 1 crate boundaries and lifecycle ownership

- **Status:** Accepted
- **Date:** 2026-12-05

## Context

The Phase 0 gate was accepted with documented gaps. `docs/architecture/phase-1-plan.md`
proposes a minimal core runtime: independent start, configuration, logging,
JSON-RPC control, Unix socket transport, headless operation and initial
diagnostics. ADR-0001 still requires an explicit decision before creating
`crates/`.

## Problem

Decide how many crates exist and which component owns lifecycle state, without
creating speculative abstractions or coupling protocol parsing to I/O.

## Considered alternatives

1. One engine crate containing runtime, protocol and transport.
2. Two crates: engine, and a combined protocol/transport crate.
3. Three crates: engine, protocol and transport, matching the required
   separation of concerns.

## Decision

Alternative 3.

- `crates/scyllium-engine/` owns configuration, logging, the runtime lifecycle
  state machine, signal handling, diagnostics, headless entrypoint and process
  supervision foundations. It hosts the engine binary.
- `crates/scyllium-protocol/` owns JSON-RPC 2.0 message types, validation,
  error codes, protocol version and capability reporting. It performs no I/O.
- `crates/scyllium-transport/` owns the Unix socket listener, connection
  lifecycle, bounded line framing and write buffering. It passes UTF-8 lines
  to the engine and does not interpret JSON-RPC methods.

Dependencies flow from engine to protocol and transport. Protocol and transport
do not depend on each other, and no crate depends on the engine. Transport
returns raw lines; the protocol crate decodes them; the engine dispatches
methods and builds responses. The lifecycle states are `Starting`, `Running`,
`ShuttingDown` and `Stopped`, with explicit transitions and errors for invalid
requests. No external worker is spawned in Phase 1.

## Rationale

Three crates make the boundaries in `AGENTS.md` §4.2 and §7 explicit and
testable in isolation. Protocol tests need no socket; transport tests need no
method dispatch; engine tests can use in-memory adapters. Keeping process
supervision in the engine prevents a second owner of lifecycle state.

## Consequences

- Three manifests and an engine binary are added under `crates/` when Phase 1a
  starts.
- Integration tests must exercise all three boundaries together.
- Adding Phase 2 events or Phase 3 rendering will extend crate interfaces, so
  the first interfaces must stay narrow.
- A JSON dependency is still required and must be approved separately.

## Known limitations

- No timeline, events, rendering, composition or presentation backend.
- No Neovim, Strudel or Hydra client is implemented.
- Configuration and logging formats are minimal and may change.
- Worker restart policy, crash recovery and cross-platform process management
  are deferred.
