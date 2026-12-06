# ADR-0010 — Neovim client ownership and control-only Phase 4

- **Status:** Accepted
- **Date:** 2026-12-06

## Context

Phase 3 produced an independent CPU renderer and Kitty presentation backend,
but deliberately did not integrate them into the engine
(`docs/architecture/phase-3-plan.md`). The engine currently exposes protocol
v1 methods for capabilities, status and shutdown over a Unix socket.
`SPEC.md` §16 and §26 Phase 4 define a lightweight Neovim client; §6.3 defines
shared-runtime ownership rules.

## Problem

Define what the Neovim client owns in Phase 4, and decide whether Phase 4
includes visual frame delivery before a frame pipeline exists.

## Considered alternatives

1. Let the Lua client drive `scyllium-render` and `scyllium-presentation`
   directly. Rejected: this puts presentation responsibility in an editor
   integration, requires a frame path through JSON-RPC or a new binary
   transport, and violates the lightweight-client requirement.
2. Integrate rendering and frame delivery into the engine during Phase 4.
   Deferred: it requires a frame provider/scheduler, frame lifecycle and a
   terminal output path. None is required by the Phase 4 acceptance criteria,
   and `SPEC.md` §7.6 forbids forcing high-frequency frames through JSON-RPC.
3. Control-only client: manage the terminal surface and protocol v1 control in
   Neovim; defer engine rendering and frame delivery to a later phase with its
   own ADR. Chosen.

## Decision

- Phase 4 implements `integrations/neovim/` as a Lua client. It discovers or
  starts the engine, connects over the configured Unix socket, queries
  capabilities and status, requests shutdown only for processes it owns,
  reconnects with bounded retries, and reports errors without blocking Neovim.
- The client manages split and floating terminal surfaces, resize and
  open/close lifecycle. In Phase 4 these surfaces carry text-only status and
  diagnostics; the client emits no Kitty graphics bytes and performs no
  rendering.
- The engine remains frame-agnostic in Phase 4. Engine integration of
  `scyllium-render` and `scyllium-presentation` is deferred and requires an ADR
  before implementation.
- The client uses only protocol v1 methods that actually exist. Commands for
  modules, scenes or other planned features must report their unimplemented
  state rather than implying support.
- Ownership follows `SPEC.md` §6.3: an existing instance is reused, stale
  sockets are detected without deleting sockets owned by other processes, and
  only an engine started by this client may be stopped by this client.

## Rationale

This keeps the editor integration thin, preserves the separation between
integration, transport, runtime, rendering and presentation, and avoids
inventing a frame transport before modules and scheduling exist. It also makes
the Phase 4 acceptance criteria testable against the current engine without
claiming visual output that the system cannot yet produce.

## Consequences

- Phase 4 delivers control and terminal-surface management, not visuals.
- A later phase must define frame production, frame delivery and terminal
  output ownership before native visuals can appear in the Neovim surface.
- Headless Neovim tests can cover connection, ownership and command behaviour;
  window layout still needs operator verification.

## Known limitations

- No module or scene commands are functional in Phase 4.
- No Kitty graphics, terminal capability queries, tmux support or palette of
  visualization layouts is available through the plugin.
- Socket discovery relies on an explicit path supplied by the client; the
  engine's default PID-derived path is not discoverable by arbitrary clients.
