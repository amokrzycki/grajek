use std::time::{Duration, Instant};

use gpui_kit::Hsla;
use gpui_kit::base::animation::{Lerp, ease_out_cubic};

use super::{Frame, Pulse};

/// The title and slider colours travel this far on a confirmed Pause/Resume.
const SWAP: Duration = Duration::from_millis(200);
/// The spring's response, in seconds.
const SWAP_RESPONSE: f32 = 0.25;
/// Critically damped, so the icon never overshoots.
const SWAP_FROM_SCALE: f32 = 0.8;
const SPRING_EPSILON: f32 = 0.001;
const SWAP_OMEGA: f32 = std::f32::consts::TAU / SWAP_RESPONSE;

/// The critically damped scale from 0.8 to 1, the shared spring every icon fill uses.
pub(super) fn spring_scale(elapsed: Duration) -> f32 {
    let step = SWAP_OMEGA * elapsed.as_secs_f32();
    1. - (1. - SWAP_FROM_SCALE) * (1. + step) * (-step).exp()
}

/// The direction of a confirmed Pause/Resume of the same track.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum SwapWay {
    Pausing,
    Resuming,
}

/// The confirmed Pause/Resume of one track: the accent icon springs to its new
/// glyph while the title and slider colours travel between their rests.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::app) struct SwapSample {
    pub(in crate::app) track_id: u64,
    pub(in crate::app) way: SwapWay,
    /// The accent icon's scale.
    pub(in crate::app) scale: f32,
    /// The colour progress between the rests, eased 0 to 1.
    pub(in crate::app) color: f32,
}

/// The running confirmed Pause/Resume of one track.
#[derive(Clone, Copy)]
pub(super) struct SwapPulse {
    pub(super) track_id: u64,
    pub(super) way: SwapWay,
    pub(super) pulse: Pulse,
}

impl SwapSample {
    /// The colour between the Playing and Paused rests this far into the swap.
    pub(in crate::app) fn blend(self, playing: Hsla, paused: Hsla) -> Hsla {
        match self.way {
            SwapWay::Pausing => playing.lerp(&paused, self.color),
            SwapWay::Resuming => paused.lerp(&playing, self.color),
        }
    }
}

impl Frame {
    /// The confirmed Pause/Resume travelling for `track_id`, if any.
    pub(in crate::app) fn swap_for(&self, track_id: u64) -> Option<SwapSample> {
        self.swap.filter(|swap| swap.track_id == track_id)
    }

    /// The colour between the Playing and Paused rests while `track_id`'s
    /// confirmed Pause/Resume travels.
    pub(in crate::app) fn swap_color(
        &self,
        track_id: u64,
        playing: Hsla,
        paused: Hsla,
    ) -> Option<Hsla> {
        Some(self.swap_for(track_id)?.blend(playing, paused))
    }
}

pub(super) fn sample_swap(slot: &mut Option<SwapPulse>, now: Instant) -> Option<SwapSample> {
    let current = (*slot)?;
    let SwapPulse {
        track_id,
        way,
        pulse: Pulse { started },
    } = current;
    let elapsed = now.saturating_duration_since(started);
    // Critically damped spring: x(t) = 1 - (1 - x0)(1 + ωt)e^(-ωt).
    let step = SWAP_OMEGA * elapsed.as_secs_f32();
    let remaining = (1. - SWAP_FROM_SCALE) * (1. + step) * (-step).exp();
    if elapsed >= SWAP && remaining < SPRING_EPSILON {
        *slot = None;
        return None;
    }
    Some(SwapSample {
        track_id,
        way,
        scale: 1. - remaining,
        color: ease_out_cubic((elapsed.as_secs_f32() / SWAP.as_secs_f32()).min(1.)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(start: Instant, millis: u64) -> Instant {
        start + Duration::from_millis(millis)
    }

    #[test]
    fn the_swap_springs_the_icon_without_overshoot_and_settles() {
        let start = Instant::now();
        let mut slot = Some(SwapPulse {
            track_id: 7,
            way: SwapWay::Pausing,
            pulse: Pulse { started: start },
        });
        assert_eq!(
            sample_swap(&mut slot, start).map(|sample| (sample.scale, sample.color)),
            Some((SWAP_FROM_SCALE, 0.0)),
            "the swap starts at 0.8"
        );
        let mut previous = SWAP_FROM_SCALE;
        let mut settled = None;
        for millis in [50, 100, 150, 200, 250, 300, 350, 400] {
            let Some(sample) = sample_swap(&mut slot, at(start, millis)) else {
                settled = Some(millis);
                break;
            };
            assert!(
                sample.scale > previous && sample.scale <= 1.0,
                "monotonic toward 1, never overshooting, at {millis} ms"
            );
            assert!(
                (0.0..=1.0).contains(&sample.color),
                "the colour progress stays in range at {millis} ms"
            );
            previous = sample.scale;
        }
        assert!(settled.is_some(), "the swap settles and requests no frame");
        assert!(
            sample_swap(&mut slot, at(start, 10_000)).is_none(),
            "a settled swap stays settled"
        );
    }

    #[test]
    fn the_swap_colour_travels_only_for_its_own_track() {
        let playing = gpui_kit::hsla(0.0, 0.0, 0.9, 1.0);
        let paused = gpui_kit::hsla(0.0, 0.0, 0.2, 1.0);
        let frame = Frame {
            swap: Some(SwapSample {
                track_id: 7,
                way: SwapWay::Pausing,
                scale: 0.9,
                color: 0.5,
            }),
            ..Frame::default()
        };
        let mid = frame.swap_color(7, playing, paused).map(|colour| colour.l);
        assert!(
            mid.is_some_and(|lightness| (lightness - 0.55).abs() < 0.001),
            "half way between rests"
        );
        assert!(frame.swap_color(8, playing, paused).is_none());
        assert!(Frame::default().swap_color(7, playing, paused).is_none());
    }

    #[test]
    fn the_shared_spring_starts_at_08_and_never_overshoots() {
        assert_eq!(spring_scale(Duration::ZERO), SWAP_FROM_SCALE);
        let mut previous = SWAP_FROM_SCALE;
        for millis in [50, 100, 200, 300, 400] {
            let scale = spring_scale(Duration::from_millis(millis));
            assert!(
                scale > previous && scale <= 1.0,
                "monotonic toward 1, never overshooting, at {millis} ms"
            );
            previous = scale;
        }
        assert!((1.0 - spring_scale(Duration::from_millis(400))) < 0.001);
    }
}
