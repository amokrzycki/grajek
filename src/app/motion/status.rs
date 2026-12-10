use std::time::{Duration, Instant};

use gpui_kit::base::animation::ease_out_cubic;

use super::{Pulse, spring_progress, spring_settled};

/// The capsule entrance keeps settling for this long; the spring is well within
/// its epsilon by then.
pub(in crate::app) const STATUS: Duration = Duration::from_millis(400);
const STATUS_SLIDE: f32 = 4.0;
const STATUS_RESPONSE: f32 = 0.25;

/// The composer's status capsule entrance: opacity and vertical offset.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::app) struct StatusEnter {
    pub(in crate::app) opacity: f32,
    pub(in crate::app) offset: f32,
}

/// The capsule entrance: a critically damped spring with a 0.25 s response slides
/// 4 px up while fading in, sampled until it settles.
pub(super) fn sample_enter(slot: &mut Option<Pulse>, now: Instant) -> Option<StatusEnter> {
    let pulse = (*slot)?;
    let elapsed = now.saturating_duration_since(pulse.started);
    let eased = spring_progress(elapsed, STATUS_RESPONSE);
    if spring_settled(elapsed, STATUS, eased) {
        *slot = None;
        return None;
    }
    Some(StatusEnter {
        opacity: eased,
        offset: STATUS_SLIDE * (1.0 - eased),
    })
}

/// Reduced motion keeps the capsule's plain 150 ms fade; nothing slides.
pub(super) fn fade(progress: f32) -> StatusEnter {
    StatusEnter {
        opacity: ease_out_cubic(progress),
        offset: 0.,
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    fn at(start: Instant, millis: u64) -> Instant {
        start + Duration::from_millis(millis)
    }

    #[test]
    fn the_entrance_springs_up_without_overshoot_and_settles() {
        let start = Instant::now();
        let mut slot = Some(Pulse { started: start });
        assert_eq!(
            sample_enter(&mut slot, start).map(|sample| (sample.opacity, sample.offset)),
            Some((0.0, STATUS_SLIDE)),
            "the entrance starts at the slide's start"
        );
        let (mut opacity, mut offset) = (0.0, STATUS_SLIDE);
        let mut settled = None;
        for millis in [50, 100, 150, 200, 250, 300, 350, 400] {
            let Some(sample) = sample_enter(&mut slot, at(start, millis)) else {
                settled = Some(millis);
                break;
            };
            assert!(
                sample.opacity > opacity && sample.offset < offset,
                "fades in while sliding up, at {millis} ms"
            );
            assert!((0.0..=1.0).contains(&sample.opacity), "no overshoot");
            opacity = sample.opacity;
            offset = sample.offset;
        }
        assert_eq!(settled, Some(400), "the entrance settles at 400 ms");
        assert!(
            sample_enter(&mut slot, at(start, 10_000)).is_none(),
            "a settled entrance stays settled"
        );
    }

    #[test]
    fn the_reduced_motion_fade_never_slides() {
        assert_eq!(fade(0.0), StatusEnter::default());
        let mid = fade(0.5);
        assert!(mid.opacity > 0.0 && mid.opacity < 1.0 && mid.offset == 0.0);
        let done = fade(1.0);
        assert_eq!((done.opacity, done.offset), (1.0, 0.0));
        let samples = [0.0_f32, 0.25, 0.5, 0.75, 1.0];
        assert!(
            samples
                .windows(2)
                .all(|pair| fade(pair[0]).opacity < fade(pair[1]).opacity)
        );
    }
}
