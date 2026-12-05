# Third-party license notes

**Status:** Initial investigation, not legal advice. No project license has
been chosen or approved. No third-party code has been vendored, bundled or
redistributed in this repository.

## Currently used

| Component | Source | License | Notes |
|---|---|---|---|
| Rust standard library | Rust 1.100.0 toolchain | Rust license | Not vendored |
| Node built-in modules | Node v26.8.2 | Node.js license | Not vendored |

The Rust prototypes and the read-only Hydra probe were written for this project
and use no external crates or npm packages. The Phase 1 crates use the approved
`serde` family listed below, with transitive crates recorded in `Cargo.lock`.
One approved throwaway harness uses local npm packages; it is not vendored or
bundled. The approved serde stack pulls in additional transitive crates
(`itoa`, `memchr`, `proc-macro2`, `quote`, `serde_core`, `syn`,
`unicode-ident`, `zmij`), recorded in `Cargo.lock`; their individual licences
have not been audited here and no redistribution is planned.

## Approved local experiments (2026-12-05)

`prototypes/hydra-harness/` is a private, throwaway Phase 0 harness. The operator
approved installing `hydra-synth` and `playwright-core` locally for headless
execution, then `@strudel/hydra` and `@strudel/core` for Strudel compatibility
validation. `node_modules/` is gitignored; no package source is committed. No
browser binary was downloaded — the harnesses use the existing
`/usr/bin/chromium`.

| Package | Installed version | Verified license text | Notes |
|---|---|---|---|
| `hydra-synth` | 1.4.0 | GNU AGPL v3.0 | Local experiment only; do not redistribute |
| `playwright-core` | 1.65.2 | Apache-2.0 | No browser download |
| `regl` | 1.7.0 | MIT | Transitive dependency of `hydra-synth` |
| `@strudel/hydra` | 1.2.6 | AGPL-3.0-or-later | Locally installed; validated `initHydra()` / `H()` |
| `@strudel/core` | 1.3.0 | AGPL-3.0-or-later | Locally installed; Strudel runtime |
| `@strudel/draw` | 1.2.6 | AGPL-3.0-or-later | Transitive; canvas helper |
| `@strudel/pattern` | 1.3.0 | AGPL-3.0-or-later | Transitive; pattern runtime |

Licenses were read from the installed packages' `LICENSE` files and
`package.json`, not only registry metadata. The remaining transitive packages
have not been individually audited; full review is still required before any
redistribution. AGPL obligations are not resolved by keeping the engine and
worker in separate processes.

## Candidates investigated (not installed)

| Package | Investigated use | License evidence | Action required |
|---|---|---|---|
| `hydra-synth` 1.4.0 | Hydra execution engine | npm metadata: `AGPL`; GitHub metadata: GNU AGPL v3.0 | Legal review; verify exact license text |
| `hydra` | Hydra browser implementation | GitHub metadata: GNU AGPL v3.0 | Legal review |
| `@strudel/hydra` 1.2.6 | Strudel Hydra bridge | npm metadata: `AGPL-3.0-or-later` | Legal review; depends on `hydra-synth` |
| `@strudel/core` | Strudel adapter host | npm metadata: `AGPL-3.0-or-later` | Legal review |
| `regl` | WebGL helper used by Hydra | npm metadata: `MIT` | Transitive dependency; review in context |
| `@onirenaud/node-webgl` | Headless WebGL candidate | npm metadata: `SEE LICENSE IN LICENSE` | Manual inspection of LICENSE required |
| `playwright` | Headless Chromium automation candidate | npm metadata: `Apache-2.0` | Review before approval |
| `puppeteer` | Alternative automation candidate | Not resolved locally (npm cache permission error) | Re-check before approval |
| `serde` 1.0.229 | JSON serialization for Phase 1 protocol | crates.io API: `MIT OR Apache-2.0` | Added to `scyllium-protocol` with `derive`, 2026-12-05 |
| `serde_derive` 1.0.229 | Derive macros pulled in by `serde/derive` | crates.io API: `MIT OR Apache-2.0` | Added transitively, 2026-12-05 |
| `serde_json` 1.0.154 | JSON test serialization for Phase 1 protocol | crates.io API: `MIT OR Apache-2.0` | Added as a dev-dependency; moves to runtime dependency in Phase 1b |

Evidence collected with `npm view <package> license --json` on 2026-12-04, the
linked repositories in `docs/architecture/phase-0-feasibility.md`, installed
package files, and the crates.io API for `serde`, `serde_derive` and
`serde_json` on 2026-12-05.

## Obligations before redistribution

1. Choose and approve the project license explicitly.
2. Verify authoritative license texts, not only registry metadata.
3. Review transitive dependency licenses.
4. Preserve copyright and attribution notices.
5. Determine whether AGPL components are used in a way that triggers source
   availability obligations in the intended distribution model.
6. Record trademark guidance separately from the software license.

A process boundary between the engine and a Hydra worker is an architectural
isolation measure, not a license exemption.
