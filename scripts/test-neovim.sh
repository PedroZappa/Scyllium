#!/usr/bin/env bash
# Build the engine, then run the headless Neovim client tests.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

cargo build --quiet -p scyllium-engine
nvim --headless --clean \
  --cmd "set runtimepath^=$repo_root/integrations/neovim" \
  -l "$repo_root/integrations/neovim/tests/client_spec.lua"
