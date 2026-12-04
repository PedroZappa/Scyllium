# ADR-0003 — Prototype Kitty Graphics Protocol transmission first

- **Status:** Accepted
- **Date:** 2026-12-04

## Context

`SPEC.md` §13 names Kitty Graphics Protocol as the initial terminal
presentation target for Ghostty and Kitty. Authoritative capability detection
requires a PTY and reply parsing, which is more complex than encoding.

## Problem

The project needs evidence that direct RGBA8 transmission, chunking, image
identifiers, placements and cleanup can be represented cleanly before the
Presentation Backend interface is designed.

## Considered alternatives

1. Implement Unicode-placeholder presentation first.
2. Implement direct APC transmission first, with Unicode placeholders and tmux
   as documented compatibility follow-ups.
3. Implement a terminal capability query harness first.

## Decision

Alternative 2. The prototype implements APC framing, chunking, transmit/put/
delete commands, a support query, environment hints and tmux passthrough
wrapping. Visual verification and reply parsing remain open.

## Rationale

Direct transmission matches the specified RGBA8 frame format and exercises the
full control surface that the backend will need. Unicode placeholders depend on
host-application text redraw behaviour and can be evaluated once the basic
pipeline is visible.

## Consequences

- The backend must still support both transmission strategies.
- Environment detection is explicitly heuristic and must be replaced or
  augmented with a PTY query in production.
- Unsupported terminals must fail gracefully rather than emit graphics codes.

## Known limitations

No visual confirmation in Kitty or Ghostty has been recorded yet.
