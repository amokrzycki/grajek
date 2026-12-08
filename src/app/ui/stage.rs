//! The listening stage: the track headline, its state line, and the idle setup panel.

use gpui_kit::assets::IconName as AudioIcon;
use gpui_kit::component::{ActiveTheme, Icon, button::ButtonVariants};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, TestSupportExt, Window, div, px,
};

use crate::player::Phase;
use crate::style::space;

use super::super::PlayerApp;
use super::super::fmt::{format_progress, heading_scale, label};
use super::super::transport::Pending;

fn state_symbol(phase: Phase) -> AudioIcon {
    match phase {
        Phase::Playing => AudioIcon::Play,
        Phase::Paused => AudioIcon::Pause,
        Phase::Ready | Phase::Error => AudioIcon::Square,
        Phase::Initializing
        | Phase::Connecting
        | Phase::Resolving
        | Phase::Stopping
        | Phase::Disconnecting => AudioIcon::Ellipsis,
    }
}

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

    pub(in crate::app) fn idle_player(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let error = self.error(cx);
        let panel = div()
            .id("idle-player")
            .track_focus(&self.controls_focus)
            .tab_stop(false)
            .flex()
            .flex_none()
            .flex_col();
        if self.state.available {
            panel
                .gap(space::GROUP)
                .when(!self.state.queue.is_empty(), |panel| {
                    panel.child(div().flex().child(self.play_queue_button(cx)))
                })
                .children(error)
                .test_support()
                .into_any_element()
        } else {
            let (title, guidance, action) = if self.state.setup.bot.is_none() {
                (
                    "Connect your Discord bot",
                    "Set up a bot to play YouTube in your Discord voice channel.",
                    "Connect a bot",
                )
            } else {
                (
                    "Choose where to play",
                    "Select a server and voice channel in Discord settings.",
                    "Choose destination",
                )
            };
            panel
                .gap(space::DETAIL)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(space::TIGHT)
                        .child({
                            let (title_size, title_line) = heading_scale(window);
                            div()
                                .text_size(title_size)
                                .line_height(title_line)
                                .font_weight(FontWeight::SEMIBOLD)
                                .when_some(crate::style::display_font_family(), Styled::font_family)
                                .child(label("title", title.into(), &self.help))
                        })
                        .child(
                            div()
                                .text_sm()
                                .line_height(px(20.))
                                .text_color(cx.theme().muted_foreground)
                                .child(guidance),
                        ),
                )
                .child(
                    div().flex().child(
                        self.focus
                            .button("setup-next-step")
                            .primary()
                            .label(action)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.retire_search(cx);
                                this.setup_starting = false;
                                this.settings_open = true;
                                this.help.dismiss(cx);
                                this.focus_settings(window, cx);
                                cx.notify();
                            })),
                    ),
                )
                .children(error)
                .test_support()
                .into_any_element()
        }
    }
}
