//! The Next row: the queue's first row, a continuation of the stage.

use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Pixels,
    StatefulInteractiveElement, Styled, TestSupportExt, Window, div, px,
};
use std::time::Duration;

use crate::player::{Phase, RepeatMode, State};
use crate::queue::QueueItem;

use super::super::PlayerApp;
use super::super::fmt::{compact, label_with_tooltip, stage_clock};
use super::super::sections::Section;

pub(in crate::app) const NEXT_ROW: Pixels = px(52.);
pub(in crate::app) const NEXT_ROW_COMPACT: Pixels = px(50.);

/// What the Next row's second line says about when the track plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NextWhen {
    /// While Playing with a known duration and Repeat Track off.
    Countdown(Duration),
    /// Paused, an unknown duration or a live stream.
    AfterCurrent,
    /// Repeat Track is on.
    AfterNext,
    /// Nothing is playing.
    Idle,
    Loading,
    Unavailable,
}

/// Reads the selection from the snapshot alone; never interpolates between
/// snapshots.
fn next_when(state: &State, item: &QueueItem) -> NextWhen {
    if item.title.is_none() {
        return if item.title_unavailable {
            NextWhen::Unavailable
        } else {
            NextWhen::Loading
        };
    }
    if state.track.is_none() {
        return NextWhen::Idle;
    }
    if state.preferences.repeat == RepeatMode::Track {
        return NextWhen::AfterNext;
    }
    state
        .track
        .as_ref()
        .and_then(|track| track.duration)
        .filter(|duration| !duration.is_zero())
        .filter(|_| state.phase == Phase::Playing)
        .map_or(NextWhen::AfterCurrent, |duration| {
            NextWhen::Countdown(duration.saturating_sub(state.position))
        })
}

impl NextWhen {
    fn line(self) -> String {
        match self {
            Self::Countdown(remaining) => format!("in {}", stage_clock(remaining)),
            Self::AfterCurrent => "after the current track".into(),
            Self::AfterNext => "after you press Next".into(),
            Self::Idle => "when you press Play".into(),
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
        let height = if compact(window) {
            NEXT_ROW_COMPACT
        } else {
            NEXT_ROW
        };
        let wash = self.row_wash(0, id, window, cx);
        self.track_row(
            Section::Queue,
            0,
            id,
            ("queue-row", id).into(),
            height,
            wash,
            move |this, event, _, cx| {
                this.queue_key(id, 0, event, cx.background_executor().now());
            },
            window,
            cx,
        )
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
                        .child(
                            label_with_tooltip(
                                ("queue-title", id),
                                item.label().to_owned(),
                                item.tooltip(),
                                &self.help,
                            )
                            .child(crate::app::motion::bounds_probe(
                                self.motion.painted.next_title.clone(),
                            )),
                        ),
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
    fn nothing_playing_answers_when_you_press_play() {
        let mut idle = playing(Some(Duration::from_secs(160)));
        idle.phase = Phase::Ready;
        idle.track = None;
        assert_eq!(next_when(&idle, &item()), NextWhen::Idle);
        assert_eq!(next_when(&idle, &item()).line(), "when you press Play");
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
