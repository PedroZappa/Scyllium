# Phase 1 proposal — Core Runtime

- **Status:** Proposed; gate accepted; prerequisites complete. Not started.
  ADR-0006 and ADR-0007 are accepted, and the JSON dependencies are approved.
  No `crates/` workspace exists yet.
- **Source of truth:** `SPEC.md` §26 Phase 1 and its acceptance criteria.
- **Constraint:** No code or `crates/` workspace is created until the gate is
  accepted and the ADRs below are approved.

## Objective

Build an independently startable, headless-testable core with explicit
boundaries between protocol definitions, transport and runtime operations.
Phase 1 does not render frames, run a timeline, load modules or connect to
Strudel/Neovim.

## Proposed workspace layout

| Crate | Responsibility | Must not contain |
|---|---|---|
| `crates/scyllium-engine/` | Runtime lifecycle, configuration, logging, headless entrypoint, initial diagnostics, process supervision foundations | Protocol parsing, transport details, editor/client logic |
| `crates/scyllium-protocol/` | JSON-RPC 2.0 message types, validation, explicit error responses, protocol version and capability negotiation | Socket code, runtime operations, client-specific methods |
| `crates/scyllium-transport/` | Unix socket listener/connection, framing, disconnection handling, backpressure policy | Message schema, runtime orchestration |

This split follows the required separation in `AGENTS.md` §7 and §4.2. It is a
proposal: an ADR must record the final crate boundaries before implementation.

## Phased implementation

### 1a — Foundation

- Create the workspace and three crates with real, minimal responsibilities.
- Engine starts in headless mode, applies configuration and logging, and shuts
  down cleanly on signals or request.
- Exit criterion: the engine starts and stops independently; tests do not need
  a TTY.

### 1b — Protocol

- Define versioned JSON-RPC 2.0 request/response/error types.
- Validate incoming messages and return explicit errors for malformed input.
- Negotiate capabilities without exposing internal implementation details.
- Exit criterion: unit tests cover valid messages, malformed messages, unknown
  methods and version mismatch.

### 1c — Transport

- Implement a local Unix socket listener with constrained permissions.
- Connect, send a status query and receive a response.
- Handle disconnection and partial frames without panicking or leaking
  resources.
- Exit criterion: integration tests exercise connect, query, invalid message
  and disconnect paths.

### 1d — Runtime integration

- Wire protocol and transport into engine lifecycle.
- Support lifecycle requests and status queries; add initial diagnostics.
- Exit criterion: all Phase 1 acceptance criteria pass in headless mode.

## Phase 1 acceptance criteria (from `SPEC.md`)

- Engine starts independently.
- Client can connect.
- Client can query status.
- Client can issue lifecycle requests.
- Invalid messages produce explicit errors.
- Disconnection is handled safely.
- Tests run without an interactive terminal.

## Decisions required before implementation

1. ~~ADR-0006 — IPC transport and protocol versioning~~: accepted 2026-12-05.
2. ~~ADR-0007 — Crate boundaries and lifecycle ownership~~: accepted 2026-12-05.
3. ~~JSON dependency approval~~: approved 2026-12-05 for `serde` 1.0.229 with
   `derive`, transitive `serde_derive` 1.0.229, and `serde_json` 1.0.154. All
   three are `MIT OR Apache-2.0` per the crates.io API. Add them only when the
   crates are created; no other crate is authorised.
4. ~~Phase 0 gate review~~: accepted by the owner 2026-12-05.

## Explicitly out of scope

Timeline, musical time, event subscriptions, bounded event queues, Frame
Provider, composition, rendering, terminal presentation, module registry,
scenes, Neovim/Strudel adapters, Hydra worker, binary audio transport,
tmux support, license selection and third-party extension systems.

## Relationship to open Phase 0 gaps

Phase 1 enables IPC latency, event throughput and end-to-end measurement, but
does not close them. Native WebGL comparison, AGPL legal review and terminal
decoding/display latency remain open and are not prerequisites for the core
runtime.
