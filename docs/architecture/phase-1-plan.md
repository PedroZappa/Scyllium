# Phase 1 proposal — Core Runtime

- **Status:** Phase 1 complete. Phases 1a–1d are implemented and verified.
- **Source of truth:** `SPEC.md` §26 Phase 1 and its acceptance criteria.
- **Decisions:** ADR-0006 and ADR-0007 accepted; JSON dependencies approved and
  added. No further dependency has been added.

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

This split follows the required separation in `AGENTS.md` §7 and §4.2 and is
recorded in ADR-0007.

## Phased implementation

### 1a — Foundation (complete)

- Created `crates/scyllium-engine`, `crates/scyllium-protocol` and
  `crates/scyllium-transport` with narrow, tested responsibilities.
- Engine starts headlessly, applies environment configuration and log level,
  reports diagnostics on stderr, and shuts down cleanly on a `shutdown` stdin
  request, EOF, or `--check` mode. OS signal hooks are still deferred.
- Protocol crate owns version/capability types and error codes; `serde_json` is
  currently a dev-dependency used by serialization tests and becomes a runtime
  dependency in Phase 1b when message parsing is implemented.
- Transport crate owns bounded LF framing and owner-only Unix socket binding;
  the engine does not bind a socket until Phase 1c.
- Exit criterion verified: `crates/scyllium-engine/tests/headless.rs` starts and
  stops the binary without a TTY in both check mode and request mode.
  `cargo test --workspace`, clippy with `-D warnings` and `./scripts/phase0.sh`
  pass.

### 1b — Protocol (complete)

- `scyllium-protocol` now parses and validates JSON-RPC 2.0 requests, dispatches
  `scyllium.capabilities`, and serialises responses with exactly one of
  `result` or `error`.
- Explicit errors: -32700 malformed JSON, -32600 invalid request or wrong
  `jsonrpc` version, -32601 unknown method. `serde_json` moved to a runtime
  dependency.
- Engine writes each non-shutdown stdin line through the protocol dispatcher
  and emits the JSON response on stdout; `shutdown` remains an out-of-band
  lifecycle request until Phase 1d.
- Exit criterion verified by 8 protocol unit tests and
  `crates/scyllium-engine/tests/headless.rs::capabilities_request_returns_a_json_response`.
  `cargo test --workspace`, clippy with `-D warnings` and `./scripts/phase0.sh`
  pass.

### 1c — Transport (complete)

- `SocketListener` binds a Unix socket with `0600` permissions and removes its
  own path on drop, only if the path still points to the same socket inode.
- `serve_connection` reads through `LineBuffer`, invokes a handler per complete
  line, writes LF-terminated responses, and returns cleanly on peer
  disconnection. Invalid lines return `TransportError` without panicking.
- Integration tests in `scyllium-transport` cover partial lines, invalid lines,
  immediate disconnect and socket cleanup. Tests in `scyllium-engine` combine
  the transport with JSON-RPC dispatch to exercise a real connect/query and an
  invalid-message response over a Unix socket.
- Exit criterion verified: connect, query, invalid message and disconnect paths
  are all covered. The engine binary itself does not bind a socket until 1d.
  `cargo test --workspace`, clippy with `-D warnings` and `./scripts/phase0.sh`
  pass.

### 1d — Runtime integration (complete)

- The engine binds the configured Unix socket at startup and serves JSON-RPC
  requests on it while also accepting control lines on stdin.
- `scyllium.status` reports the engine-supplied lifecycle state;
  `scyllium.shutdown` returns a response and requests clean shutdown. The
  transport honours a stop signal mid-connection, so a client need not close
  its write side to shut the engine down.
- Invalid messages produce explicit JSON-RPC errors; a disconnected client does
  not stop the engine; the socket path is removed on exit.
- Exit criterion verified by `crates/scyllium-engine/tests/control.rs` and the
  headless stdin tests. Manual check: status returned `state: running`, shutdown
  returned `state: stopping`, exit code 0 and socket path removed.
- `cargo test --workspace`, clippy with `-D warnings` and `./scripts/phase0.sh`
  pass.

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
