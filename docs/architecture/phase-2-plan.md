# Phase 2 — Timeline and event infrastructure

- **Status:** Complete, verified 2026-12-05.
- **Source of truth:** `SPEC.md` §9 and §26 Phase 2.
- **Decision record:** ADR-0008.

## Scope implemented

`crates/scyllium-timeline/` is dependency-free and independent of the engine,
rendering and integrations.

| Component | Responsibility |
|---|---|
| `Clock`, `MonotonicClock`, `ManualClock` | Monotonic runtime nanoseconds; injectable source for deterministic tests |
| `MusicalTime`, `TimeAnchor`, `PresentationTimeline` | Adapter-supplied musical position and explicit mapping onto runtime time |
| `Event<T>` | Normalized event with sequence, runtime timestamp and musical time; ordered by `(runtime_ns, sequence)` |
| `EventBus<T>`, `Subscription<T>` | Bounded reliable queues and latest-value channels, with self-removing subscriptions |
| `BusStats` | Published, delivered, rejected, obsolete and latest-update diagnostics |

## Delivery semantics

Reliable subscriptions use a bounded queue. A full queue returns
`PublishError::QueueFull` rather than silently discarding an event. Latest-value
subscriptions intentionally keep only the newest event, which is the documented
backpressure policy for obsolete updates. Subscription handles remove themselves
on drop.

## Acceptance criteria verified

- Event ordering is tested, including identical runtime timestamps.
- Latest-value channels return the newest event and do not accumulate history.
- Reliable queues remain bounded and reject overflow explicitly.
- Subscription cleanup is tested.
- `ManualClock` and `PresentationTimeline` mapping are deterministic.
- Events carry runtime and musical time independently of frame scheduling.

`cargo test --workspace` (69 tests), clippy with `-D warnings`, and
`./scripts/phase0.sh` pass.

## Out of scope

Scheduler, scenes, module dispatch, frame presentation, wall-clock or external
clock synchronization, binary frame transport and audio-derived timing.
