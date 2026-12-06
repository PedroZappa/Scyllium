# Phase 4 proposal — Neovim integration

- **Status:** Plan accepted 2026-12-06; 4a–4d implemented. Operator visual
  verification for 4d is pending.
- **Source of truth:** `SPEC.md` §6.3, §16 and §26 Phase 4.
- **Gate:** `docs/architecture/phase-3-gate-review.md` (Phase 3 accepted).
- **Decisions:** ADR-0006 (JSON-RPC transport), ADR-0007 (crate boundaries),
  ADR-0010 (control-only client ownership).

## Objective

Provide a lightweight Neovim client that can start or reuse the engine, control
it over the existing protocol v1 Unix socket, and manage a terminal surface.
The client performs no rendering and emits no graphics escapes in this phase.

## Proposed layout

| Path | Responsibility | Must not contain |
|---|---|---|
| `integrations/neovim/plugin/scyllium.lua` | Plugin entry point, user command and keymap | Rendering, protocol parsing |
| `integrations/neovim/lua/scyllium/client.lua` | JSON-RPC v1 requests, responses and timeouts | Socket framing implementation, runtime state |
| `integrations/neovim/lua/scyllium/process.lua` | Engine start, discovery, ownership, reconnection | Rendering, frame handling |
| `integrations/neovim/lua/scyllium/commands.lua` | Command dispatch, session state and diagnostics | Rendering, terminal layout |
| `integrations/neovim/lua/scyllium/terminal.lua` | Split/floating terminal surface, resize, open/close | Kitty encoding, rendering |
| `integrations/neovim/tests/` | Headless NeoVim tests using `vim.uv` and the real engine | External test frameworks |

The split creates no empty placeholder modules: each file is added only when
its responsibility is implemented. No external Lua or Rust dependency is
approved for this phase. Neovim 0.12.7 is available in the development
environment; `vim.json` and `vim.uv` are the intended built-in building blocks.

## Phased implementation

### 4a — Protocol client (complete)

- Implemented `integrations/neovim/lua/scyllium/client.lua` with line framing,
  request IDs, per-request timeouts and explicit errors for connect failures,
  malformed responses, RPC errors, disconnects and timeouts.
- Added `integrations/neovim/tests/client_spec.lua` and
  `scripts/test-neovim.sh`, exposed as `make check-neovim`. Tests cover a real
  engine query/shutdown cycle, malformed responses, disconnection and
  out-of-order response correlation.
- Exit criterion verified: `./scripts/test-neovim.sh` passes all four headless
  Neovim tests. `luac -p` reports no syntax errors and
  `cargo clippy --workspace --all-targets -- -D warnings` is clean.

**Known issue:** `cargo test --workspace` currently fails two
`crates/scyllium-engine/tests/control.rs` tests on macOS with `NotConnected`
when they call `shutdown(Shutdown::Write)` after the engine has already closed
the connection. No Rust file was changed in 4a, so this is a pre-existing
environment-specific failure, not a 4a regression. It is not fixed here; it
needs separate investigation.

### 4b — Discovery, ownership and reconnection (complete)

- Added `integrations/neovim/lua/scyllium/process.lua`: probes a socket path,
  reuses a live engine without owning it, or starts an engine with an explicit
  `SCYLLIUM_SOCKET` path and records the PID only for spawned processes.
- A stale socket is detected by a failed probe. It is not deleted; the client
  selects a numbered alternative path instead. Only owned engines receive
  `scyllium.shutdown`.
- `Session:reconnect` retries connection with bounded exponential backoff and
  reports exhausted attempts. An exited owned process fails explicitly and is
  not restarted automatically.
- Added `integrations/neovim/tests/process_spec.lua` and shared helpers in
  `integrations/neovim/tests/support.lua`. `scripts/test-neovim.sh` now runs all
  headless specs.
- Exit criterion verified: `make check-neovim` passes 8 headless tests,
  including reuse without ownership, stale-socket handling without deletion,
  owned-process shutdown, reconnect success and bounded reconnect failure.
  `luac -p` and `cargo clippy --workspace --all-targets -- -D warnings` are
  clean. The pre-existing macOS `cargo test --workspace` failure noted in 4a
  remains unchanged.

### 4c — Commands and diagnostics (complete)

- Added `integrations/neovim/lua/scyllium/commands.lua` with an isolated
  controller that owns the current session, records the last error and exposes
  diagnostics. `start` acquires an engine, `connect` reconnects an active
  session (or acquires one), `stop` shuts down only an owned engine, and
  `status` reports state, protocol version, ownership and socket path.
- `open`, `close` and `toggle` are registered but report `not_implemented`
  until Phase 4d provides the terminal surface. Unknown actions such as
  `modules` report `unsupported_command` instead of implying support.
- Added `integrations/neovim/plugin/scyllium.lua`: `:Scyllium [action]` with
  completion, a `<leader>cs` status keymap, and `vim.notify` reporting for
  both success and error paths.
- Exit criterion verified by headless tests for status without a session,
  owned start/status/stop, reconnect and refused stop of a shared engine,
  explicit `not_implemented`/`unsupported_command` errors, command/keymap
  registration and `vim.notify` error reporting. `make check-neovim` passes 14
  tests; `luac -p` and `cargo clippy --workspace --all-targets -- -D warnings`
  are clean. An interactive operator check of the rendered notification was
  not performed; the headless test verifies the notification payload and
  level.

### 4d — Terminal surface (implemented)

- Added `integrations/neovim/lua/scyllium/terminal.lua`: split and floating
  terminal buffers with open, close, toggle, resize, plain-text writes, focus
  restoration and diagnostics. Text is sanitized so control characters cannot
  be injected into the terminal; no graphics escapes are emitted (ADR-0010).
- Commands `open`, `close`, `toggle` and `resize` now drive the surface. The
  plugin reads `g:scyllium_layout`, `g:scyllium_width` and `g:scyllium_height`
  at load time and maps `<leader>ct` to toggle.
- Headless tests cover buffer/window lifecycle, split and floating geometry,
  resize, focus restoration, sanitized text, invalid layouts and command
  integration. `make check-neovim` passes 19 tests; `luac -p` and
  `cargo clippy --workspace --all-targets -- -D warnings` are clean.
- Operator check is still required: the agent cannot observe rendered windows.
  The procedure is in `docs/development/neovim-terminal-check.md`.

## Phase 4 acceptance criteria (from `SPEC.md`)

- Neovim can start and connect to Scyllium.
- Existing instances can be reused.
- Disconnects do not crash Neovim.
- Presentation can be opened and closed.
- The runtime remains independently usable.

Verification: headless Neovim tests for 4a–4d and
`cargo clippy --workspace --all-targets -- -D warnings`. The 4d operator check
in `docs/development/neovim-terminal-check.md` is pending; Phase 4 is not
marked fully accepted until it is completed. `cargo test --workspace` does not
currently pass on macOS; see the known issue in the 4a section. No graphics
assertion is made because Phase 4 emits no frames.

## Explicitly out of scope

Engine integration of `scyllium-render`/`scyllium-presentation`, frame delivery,
Kitty escapes, PTY capability queries, module and scene systems, Strudel and
Hydra integrations, audio analysis, binary frame/audio transport, tmux,
Windows, project licensing and publishing.

## Decisions required before a later phase

1. An ADR for frame production, delivery and terminal output ownership before
   any native visuals are wired into the Neovim surface.
2. A protocol change with explicit versioning if visual presentation requires
   new methods.

## Risks and unresolved questions

- Socket discovery depends on an explicit path; the engine's default
  PID-derived path cannot be reused by an independent client.
- Shared ownership semantics need testing against a live engine, not only a
  mock.
- Terminal behaviour cannot be observed by the agent; 4d requires an operator.
