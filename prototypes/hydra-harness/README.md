# Hydra capture harness

Throwaway Phase 0 experiment outside `crates/`. It executes unmodified
`hydra-synth` in headless Chromium and measures RGBA8 frame capture.

The operator approved installing `hydra-synth` (AGPL v3.0), `playwright-core`
(Apache-2.0), `@strudel/hydra` and `@strudel/core` (AGPL-3.0-or-later) locally on
2026-12-05. No browser is downloaded; the harnesses use `/usr/bin/chromium` by
default. `node_modules/` is gitignored. See `docs/licensing/third-party-notes.md`
for license evidence and obligations.

```sh
npm install          # only needed once; uses package-lock.json
make probe-hydra-capture
```

`harness.cjs` writes `target/phase0-hydra-capture.json`; environment variables
`WIDTH`, `HEIGHT` and `FRAMES` override its defaults (320×180, 30 frames).

`strudel-harness.cjs` validates Strudel `initHydra()` and `H()` by serving
`strudel.html` and the local ESM packages over a temporary HTTP server. Run it
with `make probe-strudel`; output is `target/phase0-strudel-validation.json`.

These are not production workers. No execution strategy has been selected; see
ADR-0004.
