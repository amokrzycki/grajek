use std::time::{Duration, Instant};

use gpui_kit::base::animation::ease_out_cubic;

use super::{Pulse, sample_keyed};

const LISTENERS: Duration = Duration::from_millis(150);

/// The listener count fading in over the digits it replaced.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::app) struct Crossfade {
    pub(in crate::app) from: Option<u32>,
    pub(in crate::app) progress: f32,
}

impl Crossfade {
    pub(super) fn eased(self) -> Self {
        Self {
            progress: ease_out_cubic(self.progress),
            ..self
        }
    }
}

pub(super) fn observe(
    slot: &mut Option<(Option<u32>, Pulse)>,
    previous: Option<u32>,
    next: Option<u32>,
    now: Instant,
) {
    if previous != next {
        *slot = next.map(|_| (previous, Pulse { started: now }));
    }
}

pub(super) fn sample(slot: &mut Option<(Option<u32>, Pulse)>, now: Instant) -> Option<Crossfade> {
    sample_keyed(slot, now, LISTENERS).map(|(from, progress)| Crossfade { from, progress })
}

#[cfg(test)]
mod tests {
    use super::super::{Frame, Motion};
    use super::*;
    use crate::player::State;

    fn at(start: Instant, millis: u64) -> Instant {
        start + Duration::from_millis(millis)
    }

    #[test]
    fn only_a_new_confirmed_count_starts_a_crossfade() {
        let start = Instant::now();
        let mut motion = Motion::default();
        let quiet = State::default();
        let counted = State {
            listeners: Some(4),
            ..State::default()
        };
        motion.observe(&quiet, &counted, start, false, None);
        assert_eq!(motion.listeners, Some((None, Pulse { started: start })));
        motion.observe(&counted, &counted, at(start, 50), false, None);
        assert_eq!(
            motion.listeners,
            Some((None, Pulse { started: start })),
            "an unchanged count keeps its running crossfade"
        );
        let mut changed = counted.clone();
        changed.listeners = Some(3);
        motion.observe(&counted, &changed, at(start, 80), false, None);
        assert_eq!(
            motion.listeners,
            Some((
                Some(4),
                Pulse {
                    started: at(start, 80)
                }
            ))
        );
        motion.observe(&changed, &quiet, at(start, 90), false, None);
        assert_eq!(motion.listeners, None, "a hidden count has nothing to fade");
        let frame = Frame {
            listeners: Some(Crossfade {
                from: Some(4),
                progress: 0.5,
            }),
            ..Frame::default()
        };
        assert_eq!(
            frame.listeners(),
            Some(Crossfade {
                from: Some(4),
                progress: ease_out_cubic(0.5)
            })
        );
        assert_eq!(Frame::default().listeners(), None);
    }
}
