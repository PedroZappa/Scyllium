# ADR-0008 — Timeline and event subsystem boundary

- **Status:** Accepted
- **Date:** 2026-12-05

## Context

`SPEC.md` §9 requires one authoritative monotonic runtime clock, adapter-supplied
musical time and an explicit mapping between them. Phase 2 requires event
normalization, subscriptions, bounded queues and deterministic latest-value
channels. Phase 1 delivered the engine, protocol and transport crates.

## Problem

Place timeline and event infrastructure without coupling it to runtime
orchestration, rendering or a particular integration, and keep tests
deterministic without external clock or threading dependencies.

## Considered alternatives

1. Add timeline and event modules inside `scyllium-engine`.
2. Create a separate dependency-free `scyllium-timeline` crate.
3. Introduce an async event framework and external crates.

## Decision

Alternative 2. A new `crates/scyllium-timeline/` crate owns:

- a `Clock` trait with an `Instant`-based monotonic implementation and an
  injectable manual clock for tests;
- adapter-supplied `MusicalTime` and an explicit presentation-time mapping;
- normalized `Event<T>` ordered by `(runtime_ns, sequence)`;
- an `EventBus<T>` with bounded reliable queues and latest-value channels;
- delivery diagnostics for published, delivered, rejected and obsolete events.

No external dependency is added. The engine does not own timeline state.

## Rationale

The separate crate preserves the `AGENTS.md` §4.2 boundary between runtime
orchestration and timeline/event infrastructure. An injectable clock makes
ordering, pauses, seeks and tempo changes testable without sleeping. Bounded
queues with explicit rejection satisfy the backpressure rule: reliable events
are never silently discarded, while latest-value channels intentionally keep
only the newest value.

## Consequences

- Event ordering and delivery semantics are tested at the crate boundary.
- The engine gains a timeline dependency only when Phase 3/5 needs scheduling.
- Frame production and event processing remain independent; no event maps to a
  frame by assumption.
- Subscription handles remove themselves on drop.

## Known limitations

- No scheduler, scene activation or module dispatch is implemented here.
- No wall-clock or external clock synchronization is provided.
- Latest-value subscribers observe snapshots; they do not receive every
  intermediate event.
- Binary frame transport and audio-derived timing are out of scope.
