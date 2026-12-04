# Third-party license notes

**Status:** Initial investigation, not legal advice. No project license has
been chosen or approved. No third-party code has been vendored, bundled or
redistributed in this repository.

## Currently used

| Component | Source | License | Notes |
|---|---|---|---|
| Rust standard library | Rust 1.100.0 toolchain | Rust license | Not vendored |
| Node built-in modules | Node v26.8.2 | Node.js license | Not vendored |

The Phase 0 prototypes were written for this project and use no external
crates or npm packages.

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

Evidence collected with `npm view <package> license --json` on 2026-12-04 and
the linked repositories in `docs/architecture/phase-0-feasibility.md`.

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
