//! The listening stage: the track headline, its state line, and the idle setup panel.

mod card;
mod phase;
mod setup;

use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, Styled, TestSupportExt, Window, div,
};

use crate::player::Phase;
use crate::style::space;

use super::super::PlayerApp;
use super::super::transport::Pending;

impl PlayerApp {
    pub(in crate::app) fn idle(&self) -> bool {
        self.state.visible_track().is_none()
            && matches!(self.state.phase, Phase::Ready | Phase::Error)
            && !matches!(self.pending, Some(Pending::Play | Pending::Next))
    }

    pub(in crate::app) fn active_player(
        &self,
        window: &Window,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        div()
            .id("active-player")
            .flex_none()
            .flex()
            .flex_col()
            .gap(space::TIGHT)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(space::TIGHT)
                    .child(self.now_playing(window, cx)),
            )
            .child(self.controls(cx))
            .children(self.error(cx))
            .test_support()
    }
}
