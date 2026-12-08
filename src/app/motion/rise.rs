//! S2 spike for issue #31: the first Up next row's title rises into the
//! now-playing title slot when the controller confirms it as the current track.
//! Throwaway prototype against today's UI; the stage card it targets does not
//! exist yet. Never merged.
use std::time::Duration;

use gpui_kit::base::{Spring, spring};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    AnyElement, Context, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    Styled, TestSupportExt, Window, div, px, relative,
};

use super::super::fmt::heading_size;
use super::PlayerApp;

/// The motion spec's spring: about 0.35 s to the slot, no overshoot.
const RESPONSE: Duration = Duration::from_millis(350);
/// Approximate distance from the title slot down to the first Up next row title.
/// Only the landing slot is exact; the flight's start is close enough for a spike.
const DISTANCE: f32 = 196.;

impl PlayerApp {
    /// Called on every now-playing render: arms the spring on the current queue
    /// head, or flies the confirmed title up into the slot. One keyed spring per
    /// track id: renders while the track is next pin it below the slot, and the
    /// confirming render retargets the same key to zero, so the flight starts
    /// wherever the row was.
    pub(in crate::app) fn rise(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let policy = Spring::new(RESPONSE).with_damping(1.0).with_epsilon(1.0);
        let rising = self.motion.rising();
        if let Some(next) = self.state.queue.first()
            && rising.as_ref().is_none_or(|(id, _)| *id != next.id)
        {
            let key: ElementId = ("rise", next.id).into();
            spring(key, px(DISTANCE), policy, window, cx);
        }
        let (id, title) = rising?;
        let key: ElementId = ("rise", id).into();
        let offset = spring(key, px(0.), policy, window, cx);
        if offset <= px(0.) {
            self.motion.end_rise();
            return None;
        }
        let theme = cx.theme();
        Some(
            div()
                .id("rise-overlay")
                .test_support()
                .absolute()
                .top(offset)
                .left_0()
                .right_0()
                .truncate()
                .text_size(heading_size(window))
                .line_height(relative(1.25))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.foreground)
                .child(title)
                .into_any_element(),
        )
    }
}
