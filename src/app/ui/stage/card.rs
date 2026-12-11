//! The card surfaces: the active stage, the ready card and their reserved slots.
use gpui_kit::assets::IconName as AudioIcon;
use gpui_kit::component::{ActiveTheme, Icon};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, TestSupportExt, Window, div, px,
};
use std::time::Duration;

use crate::app::PlayerApp;
use crate::app::fmt::{compact, format_remaining, heading_scale, stage_clock};
use crate::app::motion::RiseLook;
use crate::app::ui::help::HelpExt;
use crate::style::{self, display_font_family, tnum};

use super::phase::StageWord;
use super::{
    CHANNEL_ROW, ROUTE_ROW, ROW_GAP, SEEK_ROW, SLOT_GAP, StagePhase, StateMark, TIMES_ROW,
    TITLE_GAP, WORD_GAP,
};

impl PlayerApp {
    fn card_shell(window: &Window, cx: &Context<Self>) -> gpui_kit::Stateful<gpui_kit::Div> {
        div()
            .id("stage-card")
            .flex()
            .flex_none()
            .flex_col()
            .rounded(crate::style::radius::LG)
            .bg(cx.theme().muted)
            .p(if compact(window) { px(12.) } else { px(16.) })
    }

    fn card_body(&self) -> gpui_kit::Div {
        div()
            .flex()
            .flex_col()
            .when(self.route_menu_open(), |body| body.opacity(style::DIM))
    }

    fn route_row(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        div()
            .id("stage-route")
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .h(ROUTE_ROW)
            .child(self.route_pill(window, cx))
            .children(self.route_capsule(cx))
            .child(div().flex_1())
            .children(self.now_playing_favorite(cx))
            .test_support()
    }

    pub(super) fn ready_card(
        &self,
        window: &Window,
        cx: &Context<Self>,
    ) -> gpui_kit::Stateful<gpui_kit::Div> {
        let theme = cx.theme();
        let (title_size, title_line) = heading_scale(window);
        let count = self.state.queue.len();
        let count_line = if count == 1 {
            "1 track in Up next".to_owned()
        } else {
            format!("{count} tracks in Up next")
        };
        let starts = match self
            .state
            .queue
            .first()
            .and_then(|item| item.title.as_deref())
        {
            Some(title) => format!("Starts with {title}"),
            None => "Starts with the first queued track".to_owned(),
        };
        Self::card_shell(window, cx)
            .child(self.route_row(window, cx))
            .child(
                self.card_body()
                    .child(
                        div()
                            .mt(TITLE_GAP)
                            .flex_none()
                            .min_h(title_line * 2.)
                            .child(
                                div()
                                    .flex_none()
                                    .text_xs()
                                    .line_height(px(16.))
                                    .text_color(style::tertiary())
                                    .child("Ready to play"),
                            )
                            .child(
                                div()
                                    .id("stage-ready")
                                    .mt(ROW_GAP)
                                    .flex_none()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(title_size)
                                    .line_height(title_line)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .when_some(display_font_family(), Styled::font_family)
                                    .text_color(theme.foreground)
                                    .child(count_line.clone())
                                    .aria_label(count_line)
                                    .test_support(),
                            ),
                    )
                    .child(
                        div()
                            .id("stage-starts")
                            .mt(ROW_GAP)
                            .flex_none()
                            .h(CHANNEL_ROW)
                            .min_w_0()
                            .truncate()
                            .text_size(px(13.))
                            .line_height(CHANNEL_ROW)
                            .text_color(theme.muted_foreground)
                            .child(starts.clone())
                            .help(starts, &self.help)
                            .test_support(),
                    )
                    .child(div().mt(SLOT_GAP).flex_none().h(SEEK_ROW))
                    .child(div().flex_none().h(TIMES_ROW))
                    .child(
                        div()
                            .mt(SLOT_GAP)
                            .flex()
                            .flex_none()
                            .justify_center()
                            // The stage transport's height, so a phase change never moves the composer.
                            .h(Self::transport_height(window))
                            .child(self.play_queue_button(cx)),
                    ),
            )
    }

    pub(super) fn stage_card(
        &self,
        phase: StagePhase,
        window: &Window,
        cx: &Context<Self>,
    ) -> gpui_kit::Stateful<gpui_kit::Div> {
        let theme = cx.theme();
        let word = self.stage_word(phase, theme);
        let track = self.stage_track(phase);
        let channel = track.and_then(|track| track.channel.clone());
        let duration = track
            .and_then(|track| track.duration)
            .filter(|duration| !duration.is_zero());
        let channel_row: gpui_kit::AnyElement = match channel {
            Some(channel) => div()
                .id("stage-channel")
                .mt(ROW_GAP)
                .flex_none()
                .h(CHANNEL_ROW)
                .min_w_0()
                .truncate()
                .text_size(px(13.))
                .line_height(CHANNEL_ROW)
                .text_color(theme.muted_foreground)
                .child(channel.clone())
                .help(channel, &self.help)
                .test_support()
                .into_any_element(),
            None => div()
                .mt(ROW_GAP)
                .flex_none()
                .h(CHANNEL_ROW)
                .into_any_element(),
        };
        Self::card_shell(window, cx)
            .child(self.route_row(window, cx))
            .child(
                self.card_body()
                    .child(self.stage_title_row(phase, window, cx))
                    .child(channel_row)
                    .child(
                        div()
                            .mt(SLOT_GAP)
                            .flex()
                            .flex_none()
                            .h(SEEK_ROW)
                            .items_center()
                            .children(self.progress_row(window, cx, &word.word)),
                    )
                    .child(self.times_row(phase, word, duration, cx))
                    .child(
                        div()
                            .mt(SLOT_GAP)
                            .flex()
                            .flex_none()
                            .justify_center()
                            .child(self.controls(window, cx)),
                    ),
            )
    }

    /// The title slot. While the rise flies, the slot fades the old title out;
    /// reduced motion crossfades old and new inside the slot. The accessible
    /// name is always the confirmed title.
    fn stage_title_row(
        &self,
        phase: StagePhase,
        window: &Window,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        let (title, title_color) = self.stage_title(phase, theme);
        let (title_size, title_line) = heading_scale(window);
        let slot = div()
            .id("title")
            .flex_1()
            .min_w_0()
            .line_clamp(2)
            .min_h(title_line * 2.)
            .text_size(title_size)
            .line_height(title_line)
            .font_weight(FontWeight::SEMIBOLD)
            .when_some(display_font_family(), Styled::font_family)
            .text_color(title_color)
            .aria_label(title.clone())
            .help(title.clone(), &self.help)
            .child(crate::app::motion::bounds_probe(
                self.motion.painted.slot.clone(),
            ))
            .test_support();
        let slot = match self
            .frame
            .rise
            .as_ref()
            .map(|rise| (&rise.look, rise.old.as_deref()))
        {
            None | Some((RiseLook::Fade { .. }, _)) => slot.child(title),
            Some((RiseLook::Flight { old_opacity, .. }, old)) => slot
                .opacity(*old_opacity)
                .children(old.map(|old| div().child(old.to_string()))),
            Some((RiseLook::Crossfade { progress }, old)) => slot
                .relative()
                .child(div().opacity(*progress).child(title))
                .children(old.map(|old| {
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .opacity(1.0 - *progress)
                        .child(old.to_string())
                })),
        };
        div()
            .mt(TITLE_GAP)
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .child(slot)
    }

    /// The rise's flying title, painted over every surface between the slot and
    /// the risen row. Mounted last in the window, so nothing paints over it.
    pub(in crate::app) fn rise_overlay(
        &self,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<gpui_kit::AnyElement> {
        let rise = self.frame.rise.clone()?;
        let bounds = rise.overlay_bounds()?;
        let (title_size, title_line) = heading_scale(window);
        let theme = cx.theme();
        // The flight settles on the same colour the slot will show at rest.
        let color = self.frame.settle(
            self.state.track_id,
            theme.muted_foreground,
            theme.foreground,
        );
        Some(
            div()
                .id("rise-overlay")
                .absolute()
                .top(bounds.top())
                .left(bounds.left())
                .w(bounds.size.width)
                .line_clamp(2)
                .text_size(title_size)
                .line_height(title_line)
                .font_weight(FontWeight::SEMIBOLD)
                .when_some(display_font_family(), Styled::font_family)
                .text_color(color)
                .child(rise.title)
                .test_support()
                .into_any_element(),
        )
    }

    fn times_row(
        &self,
        phase: StagePhase,
        word: StageWord,
        duration: Option<Duration>,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        let measured = matches!(phase, StagePhase::Playing | StagePhase::Paused);
        // While dragging, the elapsed label previews the seek's target time.
        let elapsed =
            measured.then(|| stage_clock(self.progress_preview.unwrap_or(self.state.position)));
        let remaining = duration
            .filter(|_| measured)
            .map(|duration| format_remaining(self.state.position, duration));
        let mark_element = match word.mark {
            StateMark::Dot {
                color,
                opacity,
                size,
            } => {
                // No id keeps the decorative dot out of the accessibility tree;
                // the word carries the state.
                div()
                    .flex_none()
                    .size(size)
                    .rounded_full()
                    .bg(color)
                    .opacity(opacity)
                    .into_any_element()
            }
            StateMark::Ellipsis => Icon::new(AudioIcon::Ellipsis)
                .size(px(14.))
                .flex_none()
                .text_color(word.color)
                .into_any_element(),
            StateMark::Alert => Icon::new(AudioIcon::CircleAlert)
                .size(px(14.))
                .flex_none()
                .text_color(theme.danger)
                .into_any_element(),
        };
        div()
            .id("stage-times")
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .text_size(px(13.))
            .line_height(TIMES_ROW)
            .font_features(tnum())
            .child(
                div()
                    .id("stage-elapsed")
                    .min_w(px(32.))
                    .flex_none()
                    .text_color(if phase == StagePhase::Paused {
                        theme.muted_foreground
                    } else {
                        theme.foreground
                    })
                    .when_some(
                        elapsed.clone(),
                        gpui_kit::StatefulInteractiveElement::aria_label,
                    )
                    .children(elapsed)
                    .test_support(),
            )
            .child(
                div()
                    .id("seek-status")
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(WORD_GAP)
                    .role(gpui_kit::Role::Status)
                    .text_color(word.color)
                    .child(mark_element)
                    .child(word.word.clone())
                    .aria_label(word.word)
                    .test_support(),
            )
            .child(
                div()
                    .id("stage-remaining")
                    .min_w(px(36.))
                    .flex_none()
                    .text_color(theme.muted_foreground)
                    .when_some(
                        remaining.clone(),
                        gpui_kit::StatefulInteractiveElement::aria_label,
                    )
                    .children(remaining)
                    .test_support(),
            )
            .test_support()
    }
}
