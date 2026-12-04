# ADR-0002 — No external dependencies in Phase 0 prototypes

- **Status:** Accepted
- **Date:** 2026-12-04

## Context

Phase 0 needs executable evidence for CPU rasterization, terminal encoding and
Hydra environment discovery. Adding dependencies requires explicit approval and
introduces license, supply-chain and reproducibility questions that are
themselves part of the investigation.

## Problem

Using third-party crates or npm packages before they are justified would
pre-empt the dependency policy and the license audit in `SPEC.md` §5.5 and §24.

## Considered alternatives

1. Use convenient image/base64/browser-automation libraries immediately.
2. Use only standard-library functionality and record missing capabilities as
   unverified until approval is obtained.

## Decision

Alternative 2. Rust prototypes use `std` only; the Node probe uses Node
built-in modules only. Candidate packages are documented but not installed.

## Rationale

The experiments can answer their structural questions without external code:
RGBA8 buffers, base64, APC framing and environment detection are small enough
to implement and test directly.

## Consequences

- More prototype code than a library-based approach would require.
- Hydra execution and real PTY querying remain unverified.
- No dependency-approval decision is implied by this phase.

## Known limitations

The hand-written base64 encoder and terminal heuristics are prototype-grade and
must not be copied blindly into production code.
