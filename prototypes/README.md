# Phase 0 prototypes

These directories contain small, independent experiments. They are not the
production engine and must not be treated as stable public interfaces.

| Prototype | Question it answers | Status |
|---|---|---|
| `frame-raster` | Can simple CPU rasterization produce RGBA8 frames with metadata within the frame budget? | Tested and benchmarked |
| `kitty-graphics` | Can RGBA8 frames be encoded as conforming Kitty graphics commands, detected and cleaned up? | Tested; visual check pending |
| `hydra` | What Hydra execution capabilities already exist locally, and what is unverified? | Probe implemented; execution tests pending |

They will be removed, promoted or rewritten after the Phase 0 gate is reviewed.
Do not add production features here and do not create empty placeholder crates
to match the diagram in `SPEC.md` §25.

See `docs/architecture/phase-0-feasibility.md` for findings and open questions.
