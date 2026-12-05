#!/usr/bin/env bash
# Thin wrapper around the authoritative test runners and probes.
set -euo pipefail

cd "$(dirname "$0")/.."

echo "== format =="
cargo fmt --all -- --check

echo "== tests =="
cargo test --workspace

echo "== lint =="
cargo clippy --workspace --all-targets -- -D warnings

echo "== frame baseline =="
mkdir -p target
cargo run --quiet -p frame-raster-probe --bin frame-raster-bench > target/phase0-baseline.json

echo "== pipeline baseline =="
cargo run --quiet -p kitty-graphics-probe --bin pipeline-bench > target/phase0-pipeline-baseline.json

echo "== hydra environment probe =="
node prototypes/hydra/probe.mjs

echo "== kitty encoder dry run =="
cargo run --quiet -p kitty-graphics-probe --bin kitty-graphics-probe

echo "Phase 0 local checks complete. See docs/architecture/phase-0-feasibility.md."
