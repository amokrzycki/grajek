//! The listening headline: the track title, its state line and its progress.
use gpui_kit::component::{ActiveTheme, Icon};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, TestSupportExt, Window, div, px,
};

use crate::player::Phase;

use crate::app::PlayerApp;
use crate::app::fmt::{format_progress, heading_scale, label};
use super::phase::state_symbol;

impl PlayerApp {
    /// A long title can never widen the window or push the controls away.
    pub(in crate::app) fn now_playing(
        &self,
        window: &Window,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        let track_id = self.state.track_id;
        let resting = if self.state.error.is_some() {
            theme.danger
        } else if self.state.phase == Phase::Playing {
            theme.primary
        } else {
            theme.muted_foreground
        };
        let phase_color = self.frame.settle(track_id, theme.muted_foreground, resting);
        let track = self.state.visible_track();
        let (title, title_color) = match track {
            Some(info) => (
                info.title
                    .clone()
                    .unwrap_or_else(|| "Untitled track".into()),
                self.frame
                    .settle(track_id, theme.muted_foreground, theme.foreground),
            ),
            None => (
                match self.state.phase {
                    Phase::Ready | Phase::Error if !self.state.available => "Connect to Discord",
                    Phase::Ready => "Ready for a link",
                    Phase::Initializing => "Starting Grajek…",
                    Phase::Connecting => "Joining voice…",
                    Phase::Resolving => "Preparing your track…",
                    Phase::Stopping => "Stopping playback…",
                    Phase::Disconnecting => "Leaving voice…",
                    Phase::Error => "Playback stopped",
                    Phase::Playing | Phase::Paused => "Untitled track",
                }
                .into(),
                theme.muted_foreground,
            ),
        };
        let progress = track.map(|info| format_progress(self.state.position, info.duration));
        let symbol = state_symbol(self.state.phase);
        let (title_size, title_line) = heading_scale(window);
        div().flex().flex_none().items_center().child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_size(title_size)
                        .line_height(title_line)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(title_color)
                        .when_some(crate::style::display_font_family(), Styled::font_family)
                        .child(label("title", title, &self.help))
                        .children(self.now_playing_favorite(cx)),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_xs()
                        .line_height(px(16.))
                        .child(Icon::new(symbol).size(px(12.)).text_color(phase_color))
                        .child(
                            div()
                                .id("seek-status")
                                .flex_none()
                                .when(
                                    track.is_some_and(|track| {
                                        track.duration.is_some_and(|duration| !duration.is_zero())
                                    }),
                                    |status| status.w(px(104.)).truncate(),
                                )
                                .role(gpui_kit::Role::Status)
                                .text_color(phase_color)
                                .font_features(crate::style::tnum())
                                .child(self.progress_status())
                                .test_support(),
                        )
                        .children(progress.map(|progress| {
                            div()
                                .id("progress")
                                .min_w_0()
                                .truncate()
                                .font_features(crate::style::tnum())
                                .text_color(theme.muted_foreground)
                                .child(progress)
                                .test_support()
                        }))
                        .children(self.progress_row(window, cx)),
                ),
        )
    }
}
