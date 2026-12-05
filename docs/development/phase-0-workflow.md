# Phase 0 development workflow

All commands run from the repository root.

```sh
make help          # canonical target list
make check         # cargo test --workspace
make fmt           # rustfmt all Rust sources
make fmt-check     # verify formatting without changing files
make lint          # cargo clippy --workspace --all-targets -- -D warnings
make bench         # CPU frame baseline -> target/phase0-baseline.json
make bench-pipeline  # generation + encoding + sink write -> target/phase0-pipeline-baseline.json
make bench-presentation  # production renderer/backend -> target/phase3-presentation-baseline.json
make probe-hydra   # read-only Hydra environment probe
make probe-hydra-capture  # approved Chromium/Hydra capture harness
make probe-strudel  # validate initHydra() and H() in Chromium
make phase0        # full local validation via scripts/phase0.sh
```

Makefile targets are thin wrappers around the authoritative test runners and
the prototype binaries. `scripts/phase0.sh` performs the same checks in a
single reproducible sequence. Reference hardware, workloads and reporting
rules are in [`performance-methodology.md`](performance-methodology.md).

## Release benchmark

The release baseline is produced explicitly and recorded separately because
the default `make bench` uses an unoptimized build:

```sh
cargo run --release --quiet -p frame-raster-probe --bin frame-raster-bench \
  > target/phase0-baseline-release.json
cargo run --release --quiet -p kitty-graphics-probe --bin pipeline-bench \
  > target/phase0-pipeline-baseline-release.json
```

The pipeline benchmark writes to `io::sink`; it measures encoding and write
cost, not terminal decoding or display. Its allocation counters are local to
the benchmark binary and include transient allocations from encoding.

## Hydra capture harness

The Chromium capture harness is a throwaway experiment outside `crates/` and is
not part of `make phase0`. It requires the operator-approved local dependencies
in `prototypes/hydra-harness/` (installed with `npm install` in that directory)
and uses the existing system Chromium; no browser is downloaded. Run it with
`make probe-hydra-capture`; output goes to
`target/phase0-hydra-capture.json`. `make probe-strudel` additionally validates
Strudel `initHydra()` and `H()` using locally served ESM modules and writes
`target/phase0-strudel-validation.json`. Neither harness is part of `make
phase0`. Licenses and limitations are recorded in
`docs/licensing/third-party-notes.md`.

## Terminal visual check

The emission driver refuses non-terminal stdout unless `--force` is passed.
Run it inside Kitty or Ghostty:

```sh
cargo run -p kitty-graphics-probe --bin kitty-graphics-probe -- \
  --emit --width 160 --height 45 --frames 3 --id 7
```

Run this outside tmux. tmux presentation is deferred to a later version
([ADR-0005](../architecture/decisions/ADR-0005-tmux-deferred.md)); the driver
still contains a tmux passthrough wrapper for future work, but it is not a
supported path in this version.

A dry run is always safe in captured output:

```sh
cargo run -p kitty-graphics-probe --bin kitty-graphics-probe
```

## Operator visual verification

The agent cannot observe rendered terminal graphics. Visual checks are run by
an operator in a real terminal window using
[`scripts/verify-terminal-graphics.sh`](terminal-visual-check.md):

```sh
./scripts/verify-terminal-graphics.sh kitty
./scripts/verify-terminal-graphics.sh ghostty
```

For image and placement reuse, add the `reuse` mode:

```sh
./scripts/verify-terminal-graphics.sh kitty reuse
./scripts/verify-terminal-graphics.sh ghostty reuse
```

The script refuses to run without a TTY, verifies the terminal identity, emits
five update frames with a pause between them, asks for pass/fail answers, and
writes `target/visual-check-<terminal>-<timestamp>.json`. Reuse runs write
`target/visual-check-reuse-<terminal>-<timestamp>.json` and a timing log in
`target/reuse-timing-<terminal>-<timestamp>.log`. It still records tmux state
when present, but tmux runs are out of scope for this version. Return the
report to the agent; the corresponding plan item stays open until it is
reviewed.

For the Phase 3 production renderer and backend, use
`./scripts/verify-phase3-presentation.sh kitty|ghostty` outside tmux. Add
`resize` as a second argument to check resizing. Reports are written to
`target/phase3-visual-<terminal>-<timestamp>.json` and
`target/phase3-visual-resize-<terminal>-<timestamp>.json`; they are the evidence
required for the Phase 3 visual acceptance items.

## Adding tests

Every prototype change must include or update a unit test. Run `make phase0`
after each meaningful change and report failures honestly; do not weaken a
check to make the run pass.
