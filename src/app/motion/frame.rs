//! What this frame should look like. `Default` is the resting presentation.

use gpui_kit::Hsla;
use gpui_kit::base::animation::{Lerp, ease_out_cubic};

use super::swap::scale_from;

use super::Direction;
use super::listeners::Crossfade;
use super::pulse::DotSample;
use super::stage::RiseSample;
use super::status::StatusEnter;
use super::swap::SwapSample;

/// The incoming surface's entrance this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::app) enum ViewEnter {
    /// The slide between Settings and the player, shaped by the spring already.
    Slide { direction: Direction, progress: f32 },
    /// Reduced motion: the plain fade.
    Fade(f32),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::app) struct Frame {
    pub(in crate::app::motion) arrival: Option<(u64, f32)>,
    pub(in crate::app::motion) mark: Option<(u64, f32)>,
    pub(in crate::app::motion) saved: Option<(String, f32)>,
    pub(in crate::app::motion) error: Option<f32>,
    pub(in crate::app::motion) notice: Option<f32>,
    pub(in crate::app::motion) view: Option<ViewEnter>,
    /// Reduced motion: the menu content's plain fade.
    pub(in crate::app::motion) menu: Option<f32>,
    /// The dim of the stage and composer while the route menu's cover or
    /// reveal travels; the rest is the caller's static one.
    pub(in crate::app::motion) dim: Option<f32>,
    /// The Playing dot while it pulses: opacity and size.
    pub(in crate::app) pulse: Option<DotSample>,
    pub(in crate::app) swap: Option<SwapSample>,
    pub(in crate::app) listeners: Option<Crossfade>,
    pub(in crate::app) status: Option<StatusEnter>,
    pub(in crate::app) rise: Option<RiseSample>,
    /// The queue list's closing gap, as a downward offset in px.
    pub(in crate::app) gap: Option<f32>,
}

impl Frame {
    pub(in crate::app) fn settle(&self, track_id: u64, from: Hsla, rest: Hsla) -> Hsla {
        match self.arrival {
            Some((key, progress)) if key == track_id => from.lerp(&rest, progress),
            _ => rest,
        }
    }

    /// The wash for a queue entry: brass fading to nothing, `None` at rest.
    pub(in crate::app) fn wash(&self, entry: u64, brass: Hsla) -> Option<Hsla> {
        match self.mark {
            Some((key, progress)) if key == entry => Some(
                brass.opacity(crate::style::accent_wash().a * (1.0 - ease_out_cubic(progress))),
            ),
            _ => None,
        }
    }

    pub(in crate::app) fn saved(&self, url: &str, from: Hsla, rest: Hsla) -> Hsla {
        match &self.saved {
            Some((key, progress)) if key == url => from.lerp(&rest, *progress),
            _ => rest,
        }
    }

    pub(in crate::app) fn saved_scale(&self, url: &str) -> f32 {
        match &self.saved {
            Some((key, progress)) if key == url => scale_from(*progress),
            _ => 1.,
        }
    }

    pub(in crate::app) fn error_fade(&self) -> Option<f32> {
        self.error.map(ease_out_cubic)
    }

    /// The confirmed-status capsule's entrance, `None` at rest.
    pub(in crate::app) fn status_enter(&self) -> Option<StatusEnter> {
        self.status
    }

    pub(in crate::app) fn notice_fade(&self) -> Option<f32> {
        self.notice.map(ease_out_cubic)
    }

    pub(in crate::app) fn listeners(&self) -> Option<Crossfade> {
        self.listeners.map(Crossfade::eased)
    }

    #[cfg(test)]
    pub(in crate::app) fn view(&self) -> Option<ViewEnter> {
        self.view
    }

    /// Reduced motion: the menu content's fade, `None` once it settled.
    pub(in crate::app) fn menu_fade(&self) -> Option<f32> {
        self.menu
    }

    /// The dim of the stage and composer this frame: travelling while the
    /// route menu covers or reveals, otherwise the caller's static rest.
    pub(in crate::app) fn dim(&self) -> Option<f32> {
        self.dim
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settle_applies_only_to_the_arriving_track() {
        let from = gpui_kit::hsla(0.0, 0.0, 0.2, 1.0);
        let rest = gpui_kit::hsla(0.0, 0.0, 0.9, 1.0);
        let frame = Frame {
            arrival: Some((7, 0.0)),
            ..Frame::default()
        };
        assert_eq!(frame.settle(7, from, rest), from);
        assert_eq!(frame.settle(8, from, rest), rest, "another track rests");
        assert_eq!(Frame::default().settle(7, from, rest), rest);
    }

    #[test]
    fn wash_fades_to_nothing_for_one_entry_only() {
        let brass = gpui_kit::hsla(0.1, 0.5, 0.7, 1.0);
        let frame = Frame {
            mark: Some((3, 0.0)),
            ..Frame::default()
        };
        assert!(frame.wash(3, brass).is_some_and(|wash| wash.a > 0.1));
        assert!(frame.wash(4, brass).is_none());
        let late = Frame {
            mark: Some((3, 0.999)),
            ..Frame::default()
        };
        assert!(late.wash(3, brass).is_some_and(|wash| wash.a < 0.01));
    }

    #[test]
    fn saved_settles_only_for_the_confirmed_url() {
        let from = gpui_kit::hsla(0.0, 0.0, 0.2, 1.0);
        let rest = gpui_kit::hsla(0.0, 0.0, 0.9, 1.0);
        let frame = Frame {
            saved: Some(("https://youtu.be/a".into(), 0.0)),
            ..Frame::default()
        };
        assert_eq!(frame.saved("https://youtu.be/a", from, rest), from);
        assert_eq!(frame.saved("https://youtu.be/b", from, rest), rest);
    }

    #[test]
    fn the_saved_scale_springs_only_for_the_confirmed_url() {
        let frame = Frame {
            saved: Some(("https://youtu.be/a".into(), 0.0)),
            ..Frame::default()
        };
        assert_eq!(frame.saved_scale("https://youtu.be/a"), 0.8);
        assert_eq!(frame.saved_scale("https://youtu.be/b"), 1.);
        assert_eq!(Frame::default().saved_scale("https://youtu.be/a"), 1.);
    }
}
