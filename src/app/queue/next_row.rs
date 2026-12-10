//! The Next row: the queue's first row, a continuation of the stage.

use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Pixels,
    StatefulInteractiveElement, Styled, TestSupportExt, Window, div, px,
};
use std::time::Duration;

use crate::player::{Phase, RepeatMode, State};
use crate::queue::QueueItem;

use super::super::PlayerApp;
use super::super::Popup;
use super::super::fmt::{compact, label_with_tooltip, stage_clock};
use super::super::sections::Section;

/// The Next row's height: 52 px, 50 in the compact scale.
pub(in crate::app) const NEXT_ROW: Pixels = px(52.);
pub(in crate::app) const NEXT_ROW_COMPACT: Pixels = px(50.);

/// What the Next row's second line says about when the track plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum NextWhen {
    /// While Playing with a known duration and Repeat Track off.
    Countdown(Duration),
    /// Paused, an unknown duration or a live stream.
    AfterCurrent,
    /// Repeat Track is on.
    AfterNext,
    /// The controller has not resolved the title yet.
    Loading,
    /// The title lookup failed.
    Unavailable,
}

/// Reads the selection from the snapshot alone; never interpolates between
/// snapshots.
pub(in crate::app) fn next_when(state: &State, item: &QueueItem) -> NextWhen {
    if item.title.is_none() {
        return if item.title_unavailable {
            NextWhen::Unavailable
        } else {
            NextWhen::Loading
        };
    }
    if state.preferences.repeat == RepeatMode::Track {
        return NextWhen::AfterNext;
    }
    let known = state.phase == Phase::Playing
        && state
            .track
            .as_ref()
            .and_then(|track| track.duration)
            .is_some_and(|duration| !duration.is_zero());
    if known {
        let duration = state
            .track
            .as_ref()
            .and_then(|track| track.duration)
            .unwrap_or_default();
        NextWhen::Countdown(duration.saturating_sub(state.position))
    } else {
        NextWhen::AfterCurrent
    }
}

impl NextWhen {
    fn line(self) -> String {
        match self {
            Self::Countdown(remaining) => format!("in {}", stage_clock(remaining)),
            Self::AfterCurrent => "after the current track".into(),
            Self::AfterNext => "after you press Next".into(),
            Self::Loading => "Loading title…".into(),
            Self::Unavailable => "Title unavailable".into(),
        }
    }
}

impl PlayerApp {
    pub(in crate::app) fn next_row(
        &self,
        item: &QueueItem,
        window: &Window,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let id = item.id;
        let when = next_when(&self.state, item);
        let line = when.line();
        let menu_open = matches!(&self.popup, Some(Popup::Row(super::super::sections::TrackTarget::Queue(key))) if *key == id);
        let height = if compact(window) {
            NEXT_ROW_COMPACT
        } else {
            NEXT_ROW
        };
        let wash = self.row_wash(0, id, window, cx);
        self.track_row(
            ("queue-row", id).into(),
            &self.queue_scroll.rows[0].1,
            height,
            menu_open,
            window,
            cx,
        )
        .when_some(wash, Styled::bg)
        .when(self.state.queue.len() > 1, |row| {
            row.child(Section::separator())
        })
        .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
            if !matches!(this.popup, Some(Popup::Row(_))) {
                this.list_key(Section::Queue, 0, event, window, cx);
                this.queue_key(id, 0, event, cx.background_executor().now());
            }
        }))
        .child(
            div()
                .w(super::super::sections::rows::LEADING_SLOT)
                .flex_none()
                .text_xs()
                .line_height(px(16.))
                .text_color(cx.theme().primary)
                .child("Next"),
        )
        .child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .flex_col()
                .justify_center()
                .gap(px(2.))
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_w_0()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(cx.theme().foreground)
                        .child(label_with_tooltip(
                            ("queue-title", id),
                            item.label().to_owned(),
                            item.tooltip(),
                            &self.help,
                        )),
                )
                .child(
                    div()
                        .id(("queue-next-when", id))
                        .text_xs()
                        .line_height(px(16.))
                        .font_features(crate::style::tnum())
                        .text_color(crate::style::tertiary())
                        .aria_label(line.clone())
                        .child(line)
                        .test_support(),
                ),
        )
        .child(self.row_menu(Section::Queue, 0, id, cx))
        .test_support()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item() -> QueueItem {
        QueueItem {
            id: 1,
            url: "https://youtu.be/aqz-KE-bpKQ".into(),
            title: Some("Says".into()),
            title_unavailable: false,
        }
    }

    fn playing(duration: Option<Duration>) -> State {
        State {
            phase: Phase::Playing,
            position: Duration::from_secs(39),
            track: Some(crate::media::TrackInfo {
                title: Some("Says".into()),
                channel: None,
                duration,
                seekable: true,
            }),
            ..State::default()
        }
    }

    #[test]
    fn a_known_duration_while_playing_counts_down() {
        let when = next_when(&playing(Some(Duration::from_secs(160))), &item());
        assert_eq!(when, NextWhen::Countdown(Duration::from_secs(121)));
        assert_eq!(when.line(), "in 2:01");
    }

    #[test]
    fn repeat_track_answers_after_next() {
        let mut state = playing(Some(Duration::from_secs(160)));
        state.preferences.repeat = RepeatMode::Track;
        assert_eq!(next_when(&state, &item()), NextWhen::AfterNext);
        assert_eq!(next_when(&state, &item()).line(), "after you press Next");
    }

    #[test]
    fn paused_unknown_and_live_answer_after_current() {
        let mut paused = playing(Some(Duration::from_secs(160)));
        paused.phase = Phase::Paused;
        assert_eq!(next_when(&paused, &item()), NextWhen::AfterCurrent);
        assert_eq!(
            next_when(&playing(None), &item()),
            NextWhen::AfterCurrent,
            "a live stream has no duration"
        );
        assert_eq!(
            next_when(&playing(Some(Duration::ZERO)), &item()),
            NextWhen::AfterCurrent
        );
        assert_eq!(
            next_when(&paused, &item()).line(),
            "after the current track"
        );
    }

    #[test]
    fn unresolved_titles_explain_themselves() {
        let mut loading = item();
        loading.title = None;
        loading.title_unavailable = false;
        assert_eq!(next_when(&playing(None), &loading), NextWhen::Loading);
        assert_eq!(next_when(&playing(None), &loading).line(), "Loading title…");
        let mut unavailable = loading;
        unavailable.title_unavailable = true;
        assert_eq!(
            next_when(&playing(None), &unavailable),
            NextWhen::Unavailable
        );
        assert_eq!(
            next_when(&playing(None), &unavailable).line(),
            "Title unavailable"
        );
    }
}
