//! The music-entry composer: one pill-shaped field with a trailing action, and the
//! fixed 32 px row underneath that carries either labelled capsules or one status.
mod capsules;
mod import;
mod keys;
mod link;
mod status;

use gpui_kit::assets::IconName as AudioIcon;
use gpui_kit::component::{ActiveTheme, Disableable, Icon, input::Input};
use gpui_kit::{
    Context, Focusable, InteractiveElement, IntoElement, ParentElement, Styled, TestSupportExt,
    Window, div, px,
};

use super::PlayerApp;
use super::fmt::WINDOW_MIN_WIDTH;
use super::ui::help::HelpExt;
use crate::player::Phase;
use crate::style::tertiary;
use keys::FieldKey;
pub(super) use link::LinkKind;
pub(super) use status::StatusKey;

use crate::player::{Command, Placement, RepeatMode};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Landing {
    End,
    Next,
    Moved,
}

impl From<Placement> for Landing {
    fn from(placement: Placement) -> Self {
        match placement {
            Placement::End => Self::End,
            Placement::Next => Self::Next,
        }
    }
}

pub(super) const REPEAT_TRACK_NOTE: &str = "Repeat Track is on. Press Next to play it.";

/// An insert or move the controller has not answered yet. `text` is the composer text it was
/// submitted from; `None` marks a list action, which typing must not cancel.
pub(super) struct PendingEnqueue {
    pub(super) text: Option<String>,
    id: u64,
    landing: Landing,
}

pub(super) enum Resolution {
    Placed(u64, Landing),
    Failed,
}

impl PlayerApp {
    pub(super) fn enter(&mut self, secondary: bool, window: &mut Window, cx: &mut Context<Self>) {
        let play_key = if LinkKind::of(&self.input_text(cx)) == LinkKind::Query {
            FieldKey::Enter
        } else {
            FieldKey::play_now(self.state.phase)
        };
        if FieldKey::pressed(secondary) == play_key {
            self.play(window, cx);
        } else {
            self.enqueue(Placement::End, cx);
        }
    }

    /// Feedback follows the controller's snapshots only.
    pub(super) fn enqueue(&mut self, placement: Placement, cx: &mut Context<Self>) {
        let text = self.input_text(cx);
        if LinkKind::of(&text) == LinkKind::Query {
            self.local_hint = Some("Search, then select a result to add or queue next.".into());
            cx.notify();
            return;
        }
        if text.trim().is_empty() {
            self.local_hint = Some("Paste a link first.".into());
            self.added = None;
            cx.notify();
            return;
        }
        if !self.can_place(placement)
            || self
                .enqueue_pending
                .as_ref()
                .is_some_and(|pending| pending.text.as_ref() == Some(&text))
        {
            return;
        }
        if self.begin_request(Some(text.clone()), placement.into(), |id| {
            Command::EnqueueRequest {
                id,
                value: text,
                placement,
            }
        }) {
            self.local_hint = None;
            cx.notify();
        }
    }

    /// Sends one insert or move request and holds the window's only pending slot for it.
    fn begin_request(
        &mut self,
        text: Option<String>,
        landing: Landing,
        command: impl FnOnce(u64) -> Command,
    ) -> bool {
        let id = self.enqueue_seq + 1;
        if !self.send(command(id)) {
            return false;
        }
        self.enqueue_seq = id;
        self.added = None;
        self.enqueue_pending = Some(PendingEnqueue { text, id, landing });
        true
    }

    pub(super) fn can_place(&self, placement: Placement) -> bool {
        match placement {
            Placement::End => self.state.can_enqueue(),
            Placement::Next => self.state.can_queue_next(),
        }
    }

    pub(super) fn enqueue_url(&mut self, url: String, placement: Placement) {
        if self.enqueue_pending.is_none() && self.can_place(placement) {
            self.begin_request(None, placement.into(), |id| Command::EnqueueRequest {
                id,
                value: url,
                placement,
            });
        }
    }

    pub(super) fn move_to_next(&mut self, entry: u64) {
        if self.enqueue_pending.is_none() && self.state.controller_ready {
            self.begin_request(None, Landing::Moved, |request_id| Command::MoveToNext {
                request_id,
                id: entry,
            });
        }
    }

    /// A matching controller result survives coalesced snapshots and identical refusals.
    pub(super) fn resolve_enqueue(&self, next: &crate::player::State) -> Option<Resolution> {
        let pending = self.enqueue_pending.as_ref()?;
        let result = next
            .enqueue_result
            .filter(|result| result.request_id == pending.id)?;
        Some(result.item_id.map_or(Resolution::Failed, |id| {
            Resolution::Placed(id, pending.landing)
        }))
    }

    pub(super) fn finish_enqueue(
        &mut self,
        resolution: &Resolution,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(pending) = self.enqueue_pending.take() else {
            return;
        };
        if let Resolution::Placed(id, landing) = resolution {
            self.added = Some((*id, *landing));
            self.motion.added(*id, cx.background_executor().now());
            // Only the text that was submitted is cleared; anything typed since stays.
            if let Some(text) = pending.text
                && self.input_text(cx) == text
            {
                self.input
                    .update(cx, |input, cx| input.set_value("", window, cx));
            }
        }
    }

    /// The composer's field: a borderless editor inside our pill, with the leading
    /// recognition icon and the phase-dependent trailing button.
    fn link_frame(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let focused = self.input.read(cx).focus_handle(cx).is_focused(window);
        let query = LinkKind::of(&self.input_text(cx)) == LinkKind::Query;
        let boundary = self.focus.editing_border(focused, cx);
        div()
            .id("url")
            .flex()
            .items_center()
            .w_full()
            .h(px(36.))
            .pl(px(12.))
            .pr(px(5.))
            .gap(px(8.))
            .rounded_full()
            .bg(theme.muted)
            // The field has no permanent border on purpose; the boundary only
            // reacts to hover and focus.
            .border_1()
            .border_color(if focused { boundary } else { theme.transparent })
            .hover(move |frame| frame.border_color(if focused { boundary } else { theme.input }))
            .child(
                Icon::new(if query {
                    AudioIcon::Search
                } else {
                    AudioIcon::Link
                })
                .size(px(16.))
                .flex_none()
                .text_color(tertiary()),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .h_full()
                    .child(
                        Input::new(&self.input)
                            .id("url-editor")
                            .aria_label("YouTube link or search query")
                            .bordered(false)
                            .w_full()
                            .bg(theme.muted),
                    ),
            )
            .child(self.trailing_button(cx))
            .test_support()
    }
}

/// The trailing button's one decision: what the field's content and the phase make it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Trailing {
    Search,
    Enqueue,
    Play,
}

impl Trailing {
    /// One pure choice: a query always searches, live audio queues, the rest plays.
    fn pick(kind: LinkKind, phase: Phase) -> Self {
        if kind == LinkKind::Query {
            Self::Search
        } else if matches!(phase, Phase::Playing | Phase::Paused) {
            Self::Enqueue
        } else {
            Self::Play
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Search => "Search YouTube",
            Self::Enqueue => "Add to queue",
            Self::Play => "Play now",
        }
    }

    fn icon(self) -> AudioIcon {
        match self {
            Self::Search => AudioIcon::Search,
            Self::Enqueue => AudioIcon::Plus,
            Self::Play => AudioIcon::Play,
        }
    }

    fn accent(self) -> bool {
        self == Self::Play
    }
}

impl PlayerApp {
    /// The one trailing button: Play now while nothing plays, Add to queue while
    /// audio is live, `Search YouTube` for a query. The 32 px hit area carries the
    /// 26 px visual, so the small circle stays easy to hit.
    fn trailing_button(&self, cx: &Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let trailing = Trailing::pick(LinkKind::of(&self.input_text(cx)), self.state.phase);
        let disabled = match trailing {
            Trailing::Search => !self.state.controller_ready,
            Trailing::Enqueue => !self.state.can_enqueue(),
            Trailing::Play => !self.play_enabled(),
        };
        let tip = match trailing {
            Trailing::Search => {
                "Search YouTube. Shortcut: Enter. Select a result, then Play now or Add to queue."
                    .to_string()
            }
            Trailing::Enqueue => format!(
                "Add this video to the end of the queue. Shortcut: {}.",
                FieldKey::add_to_queue(self.state.phase)
            ),
            Trailing::Play => format!(
                "Play this video now. Shortcut: {}. Replaces what is playing; the queue is kept.",
                FieldKey::play_now(self.state.phase)
            ),
        };
        let visual = if trailing.accent() {
            theme.primary
        } else {
            theme.secondary
        };
        self.focus
            .button("play")
            .accessibility_label(trailing.label())
            .help(tip, &self.help)
            .disabled(disabled)
            .size(px(32.))
            .rounded(gpui_kit::component::button::ButtonRounded::Size(px(16.)))
            .child(
                div()
                    .id("play-visual")
                    .flex()
                    .flex_none()
                    .size(px(26.))
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(visual)
                    .child(Icon::new(trailing.icon()).size(px(14.)).text_color(
                        if trailing.accent() {
                            theme.primary_foreground
                        } else {
                            theme.foreground
                        },
                    )),
            )
            .on_click(cx.listener(move |this, _, window, cx| match trailing {
                Trailing::Search => this.submit_search(window, cx),
                Trailing::Enqueue => this.enqueue(Placement::End, cx),
                Trailing::Play => this.play(window, cx),
            }))
    }

    pub(super) fn enqueue_help(&self) -> String {
        if crate::queue::is_full(self.state.queue.len()) {
            "Queue is full. Remove a track to add another.".into()
        } else {
            format!(
                "Add this video to the end of the queue. Shortcut: {}.",
                FieldKey::add_to_queue(self.state.phase)
            )
        }
    }

    pub(super) fn queue_next_help(&self) -> String {
        if crate::queue::is_full(self.state.queue.len()) {
            return "Queue is full. Remove a track to add another.".into();
        }
        let mut help = String::from("Queue next plays after the current track. Replaces nothing.");
        if self.state.preferences.repeat == RepeatMode::Track {
            help.push(' ');
            help.push_str(REPEAT_TRACK_NOTE);
        }
        help
    }

    /// The composer region: the field, then the fixed row. Both heights are pinned,
    /// so nothing below ever moves.
    pub(super) fn composer(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        div()
            .id("link-entry")
            .test_support()
            .flex()
            .flex_none()
            .flex_col()
            .child(self.link_frame(window, cx))
            .child(self.composer_row_view(cx))
    }
}

impl PlayerApp {
    /// The placeholder follows the supported window sizes; the kit keeps the
    /// placeholder painted in its theme's muted foreground.
    pub(super) fn link_placeholder(window: &Window) -> &'static str {
        if window.viewport_size().width <= WINDOW_MIN_WIDTH {
            "Add a link or search"
        } else {
            "Add a link or search YouTube"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{LinkKind, Phase, Trailing};

    #[test]
    fn the_trailing_button_follows_the_phase_table() {
        let phases = [
            Phase::Initializing,
            Phase::Ready,
            Phase::Connecting,
            Phase::Resolving,
            Phase::Stopping,
            Phase::Disconnecting,
            Phase::Error,
            Phase::Playing,
            Phase::Paused,
        ];
        for phase in phases {
            assert_eq!(
                Trailing::pick(LinkKind::Query, phase),
                Trailing::Search,
                "{phase:?}: a query always searches"
            );
            let quiet = match phase {
                Phase::Playing | Phase::Paused => Trailing::Enqueue,
                _ => Trailing::Play,
            };
            for kind in [
                LinkKind::Empty,
                LinkKind::Video,
                LinkKind::VideoInPlaylist,
                LinkKind::Playlist,
                LinkKind::Other,
            ] {
                assert_eq!(Trailing::pick(kind, phase), quiet, "{phase:?}: {kind:?}");
            }
        }
    }

    #[test]
    fn each_trailing_variant_carries_its_own_labels() {
        assert_eq!(Trailing::Search.label(), "Search YouTube");
        assert_eq!(Trailing::Enqueue.label(), "Add to queue");
        assert_eq!(Trailing::Play.label(), "Play now");
        assert!(Trailing::Play.accent());
        assert!(!Trailing::Search.accent() && !Trailing::Enqueue.accent());
    }
}
