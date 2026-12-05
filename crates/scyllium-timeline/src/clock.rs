//! Monotonic runtime time with an injectable source for deterministic tests.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

/// Supplies monotonic nanoseconds. Wall-clock time must not be used here.
pub trait Clock {
    fn now_ns(&self) -> u128;
}

/// Process-local monotonic clock anchored at construction.
#[derive(Debug, Clone, Copy)]
pub struct MonotonicClock {
    start: Instant,
}

impl Default for MonotonicClock {
    fn default() -> Self {
        Self::new()
    }
}

impl MonotonicClock {
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }
}

impl Clock for MonotonicClock {
    fn now_ns(&self) -> u128 {
        self.start.elapsed().as_nanos()
    }
}

/// Deterministic clock for tests and replay.
#[derive(Debug, Default)]
pub struct ManualClock {
    nanos: AtomicU64,
}

impl ManualClock {
    pub fn new(nanos: u64) -> Self {
        Self {
            nanos: AtomicU64::new(nanos),
        }
    }

    pub fn set_ns(&self, nanos: u64) {
        self.nanos.store(nanos, Ordering::SeqCst);
    }

    pub fn advance_ns(&self, delta: u64) {
        self.nanos.fetch_add(delta, Ordering::SeqCst);
    }
}

impl Clock for ManualClock {
    fn now_ns(&self) -> u128 {
        u128::from(self.nanos.load(Ordering::SeqCst))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manual_clock_is_deterministic() {
        let clock = ManualClock::new(100);
        assert_eq!(clock.now_ns(), 100);
        clock.advance_ns(50);
        assert_eq!(clock.now_ns(), 150);
        clock.set_ns(7);
        assert_eq!(clock.now_ns(), 7);
    }

    #[test]
    fn monotonic_clock_never_moves_backwards() {
        let clock = MonotonicClock::new();
        let first = clock.now_ns();
        let second = clock.now_ns();
        assert!(second >= first);
    }
}
