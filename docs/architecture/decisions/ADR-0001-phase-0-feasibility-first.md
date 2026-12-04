# ADR-0001 — Begin with Phase 0 feasibility

- **Status:** Accepted
- **Date:** 2026-12-04

## Context

`SPEC.md` §26 and `AGENTS.md` §15/§20 require a feasibility gate before full
implementation. The repository contained only `AGENTS.md` and `SPEC.md`, with
no prior implementation to preserve. The user requested project scaffolding.

## Problem

Creating the full monorepo structure immediately would produce empty crates,
placeholder abstractions and interfaces that have not been validated. This
would violate the project's scope and evidence rules.

## Considered alternatives

1. Generate the complete proposed monorepo immediately.
2. Create a foundation workspace with real Phase 1 crates, skipping Phase 0.
3. Create a minimal workspace containing independent Phase 0 prototypes and
   the required report, then review before creating engine crates.

## Decision

Alternative 3. The scaffold contains only prototype crates under
`prototypes/`, documentation and a reusable validation script. The `crates/`,
`integrations/` and `tests/` directories are intentionally absent.

## Rationale

It satisfies the user's scaffolding request while respecting the specification's
explicit first deliverable and avoiding speculative architecture.

## Consequences

- No engine crate, protocol or client exists yet.
- Prototypes may be discarded or rewritten when the gate is reviewed.
- Later phases must not begin before the feasibility findings are evaluated.

## Known limitations

The feasibility gate is still open; several experiments remain to be executed.
