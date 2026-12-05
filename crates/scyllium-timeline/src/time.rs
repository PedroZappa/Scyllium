//! Musical time supplied by an adapter and its mapping onto runtime time.

/// Adapter-supplied musical position. It is never derived from wall-clock time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MusicalTime {
    pub cycle: u32,
    pub beat: u32,
    pub subdivision: u32,
    pub position: f64,
    pub duration: f64,
    pub playing: bool,
}

impl Default for MusicalTime {
    fn default() -> Self {
        Self {
            cycle: 0,
            beat: 0,
            subdivision: 0,
            position: 0.0,
            duration: 0.0,
            playing: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeAnchor {
    pub musical_position: f64,
    pub runtime_ns: u128,
}

/// Maps musical positions onto the monotonic runtime clock.
#[derive(Debug, Clone, PartialEq)]
pub struct PresentationTimeline {
    anchor: TimeAnchor,
    nanos_per_cycle: u64,
}

impl PresentationTimeline {
    pub fn new(anchor: TimeAnchor, nanos_per_cycle: u64) -> Self {
        Self {
            anchor,
            nanos_per_cycle: nanos_per_cycle.max(1),
        }
    }

    pub fn anchor(&self) -> TimeAnchor {
        self.anchor
    }

    /// Re-anchors after a seek, pause or tempo change.
    pub fn retarget(&mut self, anchor: TimeAnchor, nanos_per_cycle: u64) {
        self.anchor = anchor;
        self.nanos_per_cycle = nanos_per_cycle.max(1);
    }

    pub fn map(&self, musical_position: f64) -> u128 {
        let delta = (musical_position - self.anchor.musical_position) * self.nanos_per_cycle as f64;
        if !delta.is_finite() || delta <= 0.0 {
            return self.anchor.runtime_ns;
        }
        self.anchor.runtime_ns.saturating_add(delta as u128)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anchor_maps_to_its_runtime_time() {
        let timeline = PresentationTimeline::new(
            TimeAnchor {
                musical_position: 2.0,
                runtime_ns: 500,
            },
            100,
        );
        assert_eq!(timeline.anchor().runtime_ns, 500);
        assert_eq!(timeline.map(2.0), 500);
    }

    #[test]
    fn forward_positions_map_deterministically() {
        let timeline = PresentationTimeline::new(
            TimeAnchor {
                musical_position: 1.0,
                runtime_ns: 1_000,
            },
            100,
        );
        assert_eq!(timeline.map(1.5), 1_050);
        assert_eq!(timeline.map(2.0), 1_100);
    }

    #[test]
    fn previous_positions_do_not_move_time_backwards() {
        let timeline = PresentationTimeline::new(
            TimeAnchor {
                musical_position: 3.0,
                runtime_ns: 900,
            },
            100,
        );
        assert_eq!(timeline.map(2.0), 900);
    }

    #[test]
    fn retarget_handles_seeks_and_tempo_changes() {
        let mut timeline = PresentationTimeline::new(
            TimeAnchor {
                musical_position: 0.0,
                runtime_ns: 0,
            },
            100,
        );
        timeline.retarget(
            TimeAnchor {
                musical_position: 8.0,
                runtime_ns: 4_000,
            },
            200,
        );
        assert_eq!(timeline.map(9.0), 4_200);
    }

    #[test]
    fn zero_nanos_per_cycle_is_clamped() {
        let timeline = PresentationTimeline::new(
            TimeAnchor {
                musical_position: 0.0,
                runtime_ns: 10,
            },
            0,
        );
        assert_eq!(timeline.map(4.0), 14);
    }
}
