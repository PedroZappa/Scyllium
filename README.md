# Scyllium

Open-source, editor-independent, real-time visualization runtime for creative systems.

Scyllium turns structured events, temporal information and external visual
computations into continuously evolving visual output. Strudel is the first
integration target, not the architectural foundation. The engine must run
without an editor, without Strudel and without a terminal presentation backend.

**Current status: Phases 0–3 complete; Phase 4a–4c complete, 4d planned.** The
engine, protocol, transport, timeline, CPU renderer and Kitty presentation
backend exist; the Neovim protocol, process and command client is implemented
and headless-tested. Terminal layouts and the frame pipeline do not exist yet.
See
[`SPEC.md`](SPEC.md) for the full product
specification, [`AGENTS.md`](AGENTS.md) for engineering rules,
[`docs/architecture/phase-3-gate-review.md`](docs/architecture/phase-3-gate-review.md)
for the accepted gate and
[`docs/architecture/phase-4-plan.md`](docs/architecture/phase-4-plan.md) for the
next phase.

## Quick start

```sh
make help          # list available targets
make check         # run all prototype unit tests
make check-neovim  # run headless Neovim client tests
make phase0        # format check, tests, lint, benchmarks, local probes
make bench         # write CPU frame baseline to target/phase0-baseline.json
make bench-pipeline  # write generation/encoding/write baseline to target/phase0-pipeline-baseline.json
```

Visual check in a supported terminal (Kitty or Ghostty 1.4+, outside tmux; see
ADR-0005):

```sh
cargo run -p kitty-graphics-probe --bin kitty-graphics-probe -- \
  --emit --width 160 --height 45 --frames 3
# Transmit once and update a stable placement instead:
cargo run -p kitty-graphics-probe --bin kitty-graphics-probe -- \
  --emit --width 160 --height 45 --frames 3 --reuse
```

The prototype refuses to write graphics escapes to a non-terminal unless
`--force` is passed.

Hydra environment probe (no installs, no downloads):

```sh
node prototypes/hydra/probe.mjs
```

Inside Neovim, with `integrations/neovim` on `runtimepath`:

```vim
:Scyllium start   " reuse or start an engine
:Scyllium status  " report state, ownership and socket path
:Scyllium stop    " stop only an engine started by this client
```

`open`, `close` and `toggle` are registered but report `not_implemented` until
Phase 4d.

## Repository map

| Path | Purpose | Status |
|---|---|---|
| `prototypes/frame-raster` | RGBA8 frame generation and CPU rasterization experiment | Implemented, tested, benchmarked |
| `prototypes/kitty-graphics` | Kitty graphics encoder, capability heuristics, tmux wrapping, pipeline benchmark | Implemented, tested; direct visual checks passed; tmux deferred |
| `prototypes/hydra` | Read-only Hydra execution environment probe | Implemented; execution evidence recorded in `hydra-harness` |
| `prototypes/hydra-harness` | Throwaway Chromium/Hydra and Strudel validation harnesses | Implemented; execution evidence recorded |
| `crates/` | Engine, protocol, transport, timeline, render and presentation crates | Phases 1–3 complete |
| `integrations/neovim/` | Lua protocol/process/command client and headless tests | Phase 4a–4c complete |
| `docs/architecture` | Phase plan, feasibility report, decision records | Created |
| `docs/licensing` | Third-party license findings | Created, not legal advice |
| `scripts/phase0.sh` | Reusable Phase 0 validation script | Implemented |

`integrations/neovim/` contains the Phase 4a protocol client; the remaining
`tests/` and `examples/` directories from the proposed layout in `SPEC.md` §25
remain intentionally absent. `crates/` contains the Phase 1–3 engine, protocol,
transport, timeline, render and presentation implementations; ADR-0010 keeps
frame integration out of Phase 4.

## Implemented vs. planned

Implemented: prototype RGBA8 frames, CPU primitives and alpha blending;
Kitty APC encoding with chunking, placement, deletion and a support query;
environment-based terminal detection and tmux passthrough wrapping (tmux
presentation deferred per ADR-0005); a dependency-free Hydra environment probe;
headless Hydra and Strudel validation harnesses; automated tests and baselines;
the Phase 1 engine foundation with configuration, logging, lifecycle,
JSON-RPC request validation, capability/status/shutdown dispatch, a bounded
Unix socket control endpoint, a deterministic timeline/event bus, and a CPU
Frame Provider with a Kitty presentation backend used directly rather than
wired into the engine; the Phase 4a–4c Lua protocol, process and command client
with the `:Scyllium` user command and headless Neovim tests.

Planned, not implemented: Phase 4d terminal layouts; engine integration of the
renderer/backend and frame delivery; module and scene systems; the Strudel
adapter, Hydra worker and audio analysis; full diagnostics and telemetry.

## License

No project license has been chosen or approved. Third-party license findings
are recorded in [`docs/licensing/third-party-notes.md`](docs/licensing/third-party-notes.md).
Do not assume redistribution rights.
