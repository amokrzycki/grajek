//! The Playing indicator's motion state (decision D9): the dot pulses only
//! while consecutive controller snapshots show the position advancing.
use std::time::{Duration, Instant};

use gpui_kit::{Pixels, px};

use crate::player::{Phase, State};

const CYCLE: Duration = Duration::from_secs(1);
const REST_OPACITY: f32 = 1.;
const DIPPED_OPACITY: f32 = 0.45;
pub(in crate::app) const REST_SIZE: Pixels = px(8.);
const DIPPED_SIZE: Pixels = px(6.);
/// Two seconds without a position increase stall the dot.
const STALL_AFTER: Duration = Duration::from_secs(2);

/// The pulsing dot this frame: its opacity and size away from the rest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::app) struct DotSample {
    pub(in crate::app) opacity: f32,
    pub(in crate::app) size: Pixels,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum PulseState {
    /// Consecutive snapshots show the playback position increasing.
    Advancing,
    /// Reads stopped progressing; the current cycle finishes and the dot rests.
    Stalled,
    /// Paused, transitional or reduced motion: the still dot.
    #[default]
    Static,
}

#[derive(Debug)]
pub(super) struct PlayingPulse {
    state: PulseState,
    /// The start of the one-second cycle currently being sampled.
    cycle: Instant,
    /// When a position reading last moved the position.
    last_moved: Instant,
}

impl Default for PlayingPulse {
    fn default() -> Self {
        Self {
            state: PulseState::Static,
            cycle: Instant::now(),
            last_moved: Instant::now(),
        }
    }
}

impl PlayingPulse {
    #[cfg(test)]
    pub(super) fn state(&self) -> PulseState {
        self.state
    }

    /// Only a position increase between two Playing snapshots advances the dot.
    pub(super) fn observe(&mut self, previous: &State, next: &State, now: Instant) {
        if previous.phase != Phase::Playing
            || next.phase != Phase::Playing
            || previous.track_id != next.track_id
        {
            self.state = PulseState::Static;
            return;
        }
        if next.position > previous.position {
            if self.state == PulseState::Static {
                self.cycle = now;
            }
            self.state = PulseState::Advancing;
            self.last_moved = now;
        } else {
            self.stall_if_silent(now);
        }
    }

    fn stall_if_silent(&mut self, now: Instant) {
        if self.state == PulseState::Advancing
            && now.saturating_duration_since(self.last_moved) >= STALL_AFTER
        {
            while now.saturating_duration_since(self.cycle) >= CYCLE {
                self.cycle += CYCLE;
            }
            self.state = PulseState::Stalled;
        }
    }

    /// The dot this frame: `None` rests at full size and opacity.
    pub(super) fn sample(&mut self, now: Instant) -> Option<DotSample> {
        if self.state == PulseState::Static {
            return None;
        }
        // The controller only publishes changes, so a frozen position sends nothing.
        self.stall_if_silent(now);
        let mut elapsed = now.saturating_duration_since(self.cycle);
        while elapsed >= CYCLE {
            if self.state == PulseState::Stalled {
                self.state = PulseState::Static;
                return None;
            }
            self.cycle += CYCLE;
            elapsed -= CYCLE;
        }
        // sin eases the dip in and out once per cycle.
        let dip = (std::f32::consts::PI * elapsed.as_secs_f32() / CYCLE.as_secs_f32()).sin();
        Some(DotSample {
            opacity: REST_OPACITY - (REST_OPACITY - DIPPED_OPACITY) * dip,
            size: REST_SIZE - (REST_SIZE - DIPPED_SIZE) * dip,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(phase: Phase, seconds: u64) -> State {
        State {
            phase,
            position: Duration::from_secs(seconds),
            ..State::default()
        }
    }

    fn pulse_over(reads: &[(Phase, u64)]) -> PlayingPulse {
        let mut pulse = PlayingPulse::default();
        let start = Instant::now();
        let mut previous = snapshot(reads[0].0, reads[0].1);
        for (index, read) in reads.iter().enumerate() {
            let next = snapshot(read.0, read.1);
            pulse.observe(
                &previous,
                &next,
                start + Duration::from_millis(index as u64 * 250),
            );
            previous = next;
        }
        pulse
    }

    fn at(start: Instant, millis: u64) -> Instant {
        start + Duration::from_millis(millis)
    }

    #[test]
    fn snapshots_without_new_readings_never_stall_the_advancing_dot() {
        let start = Instant::now();
        let mut pulse = PlayingPulse::default();
        pulse.observe(
            &snapshot(Phase::Playing, 10),
            &snapshot(Phase::Playing, 11),
            start,
        );
        assert_eq!(pulse.state(), PulseState::Advancing);
        pulse.observe(
            &snapshot(Phase::Playing, 11),
            &snapshot(Phase::Playing, 11),
            at(start, 250),
        );
        pulse.observe(
            &snapshot(Phase::Playing, 11),
            &snapshot(Phase::Playing, 11),
            at(start, 500),
        );
        assert_eq!(
            pulse.state(),
            PulseState::Advancing,
            "two queue edits while playing are not two reads"
        );
        assert!(pulse.sample(at(start, 1999)).is_some());
        assert_eq!(pulse.state(), PulseState::Advancing);
        pulse.sample(at(start, 2000));
        assert_eq!(
            pulse.state(),
            PulseState::Stalled,
            "two seconds without a position increase stall the dot with no snapshot at all"
        );
        assert!(pulse.sample(at(start, 3000)).is_none());
        assert_eq!(pulse.state(), PulseState::Static);
    }

    #[test]
    fn a_stalled_dot_finishes_its_cycle_and_then_rests() {
        let start = Instant::now();
        let mut pulse = PlayingPulse::default();
        pulse.observe(
            &snapshot(Phase::Playing, 10),
            &snapshot(Phase::Playing, 11),
            start,
        );
        pulse.sample(at(start, 1000));
        pulse.sample(at(start, 1999));
        pulse.observe(
            &snapshot(Phase::Playing, 11),
            &snapshot(Phase::Playing, 11),
            at(start, 2250),
        );
        assert_eq!(pulse.state(), PulseState::Stalled);
        assert!(
            pulse.sample(at(start, 2250)).is_some(),
            "a stalled dot finishes the cycle it is in"
        );
        assert!(
            pulse.sample(at(start, 3000)).is_none(),
            "the finished cycle rests the dot"
        );
        assert_eq!(pulse.state(), PulseState::Static);
    }

    #[test]
    fn recovery_keeps_the_cycle_phase_instead_of_restarting_it() {
        let start = Instant::now();
        let mut pulse = PlayingPulse::default();
        pulse.observe(
            &snapshot(Phase::Playing, 10),
            &snapshot(Phase::Playing, 11),
            start,
        );
        pulse.observe(
            &snapshot(Phase::Playing, 11),
            &snapshot(Phase::Playing, 11),
            at(start, 2250),
        );
        assert_eq!(pulse.state(), PulseState::Stalled);
        pulse.observe(
            &snapshot(Phase::Playing, 11),
            &snapshot(Phase::Playing, 12),
            at(start, 2500),
        );
        assert_eq!(pulse.state(), PulseState::Advancing);
        assert_eq!(
            pulse.sample(at(start, 2500)),
            Some(DotSample {
                opacity: DIPPED_OPACITY,
                size: DIPPED_SIZE
            }),
            "the resumed dot continues the cycle it was in"
        );
    }

    #[test]
    fn pausing_or_leaving_playing_rests_the_dot_immediately() {
        let mut pulse = pulse_over(&[(Phase::Playing, 10), (Phase::Playing, 11)]);
        let start = Instant::now();
        for phase in [Phase::Paused, Phase::Stopping] {
            pulse.observe(&snapshot(Phase::Playing, 11), &snapshot(phase, 11), start);
            assert_eq!(pulse.state(), PulseState::Static, "{phase:?}");
            assert!(pulse.sample(start).is_none());
        }
    }

    #[test]
    fn one_cycle_per_second_eases_between_the_rest_and_the_dip() {
        let start = Instant::now();
        let mut pulse = PlayingPulse::default();
        pulse.observe(
            &snapshot(Phase::Playing, 10),
            &snapshot(Phase::Playing, 11),
            start,
        );
        assert_eq!(
            pulse.sample(start),
            Some(DotSample {
                opacity: REST_OPACITY,
                size: REST_SIZE
            }),
            "the cycle starts at the rest"
        );
        assert_eq!(
            pulse.sample(start + Duration::from_millis(500)),
            Some(DotSample {
                opacity: DIPPED_OPACITY,
                size: DIPPED_SIZE
            }),
            "an advancing dot pulses"
        );
        assert_eq!(
            pulse.sample(start + Duration::from_secs(1)),
            Some(DotSample {
                opacity: REST_OPACITY,
                size: REST_SIZE
            }),
            "the cycle loops while advancing"
        );
    }
}
