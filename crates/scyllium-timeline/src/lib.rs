//! Timeline and event infrastructure for Scyllium.
//!
//! This crate is independent of the engine, rendering and integrations. It
//! provides monotonic time, adapter-supplied musical time, normalized events
//! and bounded delivery channels. See ADR-0008.

pub mod bus;
pub mod clock;
pub mod event;
pub mod time;

pub use bus::{BusStats, DeliveryPolicy, EventBus, PublishError, Subscription};
pub use clock::{Clock, ManualClock, MonotonicClock};
pub use event::Event;
pub use time::{MusicalTime, PresentationTimeline, TimeAnchor};
