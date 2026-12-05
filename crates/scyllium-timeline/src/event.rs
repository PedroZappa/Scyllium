//! Normalized event representation with deterministic ordering.

use crate::time::MusicalTime;
use std::cmp::Ordering;

/// One normalized event. Payload type is supplied by the integration.
#[derive(Debug, Clone)]
pub struct Event<T> {
    pub sequence: u64,
    pub runtime_ns: u128,
    pub musical: MusicalTime,
    pub payload: T,
}

/// Events are compared by runtime timestamp, then publication sequence.
impl<T> PartialEq for Event<T> {
    fn eq(&self, other: &Self) -> bool {
        self.runtime_ns == other.runtime_ns
            && self.sequence == other.sequence
            && self.musical == other.musical
    }
}

impl<T> Eq for Event<T> {}

impl<T> PartialOrd for Event<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for Event<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.runtime_ns, self.sequence).cmp(&(other.runtime_ns, other.sequence))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(sequence: u64, runtime_ns: u128, payload: &str) -> Event<&str> {
        Event {
            sequence,
            runtime_ns,
            musical: MusicalTime::default(),
            payload,
        }
    }

    #[test]
    fn same_timestamp_orders_by_sequence() {
        let mut events = [event(2, 10, "b"), event(1, 10, "a")];
        events.sort();
        assert_eq!(events[0].sequence, 1);
        assert_eq!(events[1].sequence, 2);
    }

    #[test]
    fn runtime_time_takes_precedence_over_sequence() {
        let mut events = [event(1, 20, "late"), event(2, 10, "early")];
        events.sort();
        assert_eq!(events[0].payload, "early");
    }

    #[test]
    fn payload_does_not_affect_identity() {
        assert_eq!(event(1, 10, "a"), event(1, 10, "b"));
    }
}
