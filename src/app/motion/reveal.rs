//! View-clocked height reveals for Settings disclosure panels. The clock lives
//! on the view, not in element state: GPUI drops element state when Settings is
//! swapped away, so a keyed kit transition would replay a finished reveal on
//! return. Frames are requested only while a reveal runs; reduced motion jumps
//! straight to the final height and requests nothing.
use std::time::Instant;

use super::Pulse;
use super::REVEAL;

use gpui_kit::base::MotionReveal;
use gpui_kit::base::animation::ease_out_cubic;
use gpui_kit::{AnyElement, App, IntoElement, Window};

#[derive(Default)]
struct Slot {
    seen: Option<bool>,
    value: f32,
    pulse: Option<(f32, f32, Pulse)>,
}

impl Slot {
    fn sample(&mut self, open: bool, now: Instant) -> f32 {
        if self.seen != Some(open) {
            let adopted = self.seen.is_none();
            self.seen = Some(open);
            if adopted {
                self.value = f32::from(open);
                self.pulse = None;
            } else {
                self.pulse = Some((self.value, f32::from(open), Pulse { started: now }));
            }
        }
        if let Some((from, target, pulse)) = self.pulse {
            if let Some(step) = pulse.progress(now, REVEAL) {
                self.value = from + (target - from) * ease_out_cubic(step);
            } else {
                self.pulse = None;
                self.value = target;
            }
        } else {
            self.value = f32::from(open);
        }
        self.value
    }
}

#[derive(Clone, Copy, Default)]
pub(in crate::app) struct RevealFrame {
    pub(in crate::app) credentials: f32,
    pub(in crate::app) preferences: f32,
    pub(in crate::app) guide: f32,
    animated: bool,
}

impl RevealFrame {
    /// Whether the panel skips the kit reveal: reduced motion, or an open panel
    /// at rest whose measured clip can under-report wrapped text and stay short.
    fn bare(self, open: bool, progress: f32) -> bool {
        !self.animated || (open && progress >= 1.0)
    }

    /// Reduced motion mounts the content bare: the kit reveal asks for a frame
    /// to measure it. A panel at rest mounts bare too, because the kit's
    /// measured clip can under-report wrapped text and stay short forever.
    pub(in crate::app) fn panel(
        self,
        id: &'static str,
        progress: f32,
        open: bool,
        content: impl FnOnce() -> AnyElement,
    ) -> Option<AnyElement> {
        if self.bare(open, progress) {
            return open.then(content);
        }
        (open || progress > 0.0)
            .then(|| MotionReveal::new(id, progress, content()).into_any_element())
    }
}

#[derive(Default)]
pub(in crate::app) struct HeightReveals {
    credentials: Slot,
    preferences: Slot,
    guide: Slot,
}

impl HeightReveals {
    pub(in crate::app) fn sample(
        &mut self,
        credentials: bool,
        preferences: bool,
        guide: bool,
        window: &Window,
        cx: &App,
    ) -> RevealFrame {
        if cx.reduce_motion() {
            *self = Self::default();
            return RevealFrame {
                credentials: f32::from(credentials),
                preferences: f32::from(preferences),
                guide: f32::from(guide),
                animated: false,
            };
        }
        let now = cx.background_executor().now();
        let frame = RevealFrame {
            credentials: self.credentials.sample(credentials, now),
            preferences: self.preferences.sample(preferences, now),
            guide: self.guide.sample(guide, now),
            animated: true,
        };
        if self.running() {
            window.request_animation_frame();
        }
        frame
    }

    fn running(&self) -> bool {
        self.credentials.pulse.is_some()
            || self.preferences.pulse.is_some()
            || self.guide.pulse.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reversal_mid_reveal_restarts_from_the_current_value() {
        let start = Instant::now();
        let mut slot = Slot::default();
        slot.sample(false, start);
        slot.sample(true, start);
        let half = slot.sample(true, start + REVEAL / 2);
        assert!((0.0..1.0).contains(&half), "mid-reveal value, got {half}");

        let reversed = slot.sample(false, start + REVEAL / 2);
        assert!(
            (reversed - half).abs() < f32::EPSILON,
            "the reversal begins where the reveal was, got {reversed} from {half}"
        );
        let later = slot.sample(false, start + REVEAL / 2 + REVEAL / 4);
        assert!(later < half, "the collapse heads back down, got {later}");
        assert!(slot.sample(false, start + REVEAL * 2).abs() < f32::EPSILON);
    }

    fn animated_frame(animated: bool) -> RevealFrame {
        RevealFrame {
            credentials: 0.,
            preferences: 0.,
            guide: 0.,
            animated,
        }
    }

    #[test]
    fn an_open_panel_at_rest_mounts_bare_but_mid_reveal_stays_animated() {
        use gpui_kit::div;

        let frame = animated_frame(true);
        assert!(
            frame.bare(true, 1.0),
            "an open panel at rest skips the clip"
        );
        assert!(
            !frame.bare(true, 0.5),
            "an open panel mid reveal still animates"
        );
        assert!(!frame.bare(false, 0.5), "a collapsing panel still animates");
        assert!(
            animated_frame(false).bare(true, 0.0),
            "reduced motion mounts bare"
        );
        assert!(
            animated_frame(true)
                .panel("resting", 0.0, false, || div().into_any_element())
                .is_none(),
            "a closed panel at rest mounts nothing"
        );
    }
}
