//! The row's capsules: the link actions for the field's text, and the search
//! actions for the selected result, with the controller's status beside them.

use gpui_kit::component::{
    ActiveTheme, Disableable, button::Button, button::ButtonRounded, button::ButtonVariants,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, TestSupportExt, div, px,
};

use super::super::PlayerApp;
use super::super::fmt::label;
use super::super::search::session::Choice;
use super::super::ui::help::HelpExt;
use super::LinkKind;
use super::status::{CAPSULE, CAPSULE_TEXT, GAP};
use crate::player::Placement;

impl PlayerApp {
    /// One capsule: 28 px, full radius, raised surface. The label is a child so
    /// its size stays 13 px regardless of the kit's button scale, and the capsule
    /// yields to ellipsis before it ever leaves the row.
    pub(super) fn capsule(
        &self,
        id: &'static str,
        name: impl Into<gpui_kit::SharedString> + Clone,
    ) -> Button {
        let name = name.into();
        self.focus
            .button(id)
            .secondary()
            .h(CAPSULE)
            .px(px(12.))
            .rounded(ButtonRounded::Size(CAPSULE / 2.))
            .min_w_0()
            .flex_shrink(1.)
            .accessibility_label(name.clone())
            .child(div().text_size(CAPSULE_TEXT).truncate().child(name))
    }

    /// Play now, Add to queue, Queue next and Import playlist for the field's link;
    /// a query keeps the single `Search YouTube` capsule.
    pub(super) fn link_capsules(&self, kind: LinkKind, cx: &Context<Self>) -> AnyElement {
        if kind == LinkKind::Query {
            return div()
                .id("link-actions")
                .test_support()
                .flex()
                .items_center()
                .gap(GAP)
                .min_w_0()
                .child(
                    self.capsule("composer-search", "Search YouTube")
                        .disabled(!self.state.controller_ready)
                        .help(
                            "Search YouTube. Shortcut: Enter. Select a result, then Play now or Add to queue.",
                            &self.help,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.submit_search(window, cx);
                        })),
                )
                .into_any_element();
        }
        let play_tip = match kind.video_note() {
            Some(note) => format!("Play this video now. {note}"),
            None => "Play this video now. Replaces what is playing; the queue is kept.".into(),
        };
        let add_tip = match kind.video_note() {
            Some(note) => format!("{}. {note}", self.enqueue_help()),
            None => self.enqueue_help(),
        };
        div()
            .id("link-actions")
            .test_support()
            .flex()
            .items_center()
            .gap(GAP)
            .min_w_0()
            .child(
                self.capsule("play-now", "Play now")
                    .disabled(!self.play_enabled())
                    .help(play_tip, &self.help)
                    .on_click(cx.listener(|this, _, window, cx| this.play(window, cx))),
            )
            .child(
                self.capsule("enqueue", "Add to queue")
                    .disabled(!self.state.can_enqueue())
                    .help(add_tip, &self.help)
                    .on_click(cx.listener(|this, _, _, cx| this.enqueue(Placement::End, cx))),
            )
            .child(
                self.capsule("enqueue-next", "Queue next")
                    .disabled(!self.state.can_queue_next())
                    .help(self.queue_next_help(), &self.help)
                    .on_click(cx.listener(|this, _, _, cx| this.enqueue(Placement::Next, cx))),
            )
            .child(self.import_capsule(cx))
            .into_any_element()
    }

    /// Play now, Add to queue, Queue next and Save or Remove for the selected
    /// result; the controller's search status follows the capsules.
    pub(super) fn search_capsules(&self, cx: &Context<Self>) -> AnyElement {
        let Some(item) = self.selected_search_item() else {
            return div().into_any_element();
        };
        let title = item
            .title
            .clone()
            .unwrap_or_else(|| "Title unavailable".into());
        let blocked = self.search_action_pending();
        div()
            .id("search-actions")
            .test_support()
            .flex()
            .items_center()
            .gap(GAP)
            .min_w_0()
            .child(
                self.capsule("search-play", "Play now")
                    .accessibility_label(format!(
                        "Play now: {title}. Replaces current playback; keeps the queue."
                    ))
                    .help(
                        format!("Play now: {title}. Replaces current playback; keeps the queue."),
                        &self.help,
                    )
                    .disabled(blocked || !self.play_enabled())
                    .on_click(
                        cx.listener(|this, _, _, cx| this.apply_search_action(Choice::Play, cx)),
                    ),
            )
            .child(
                self.capsule("search-enqueue", "Add to queue")
                    .accessibility_label(format!("Add to queue: {title}"))
                    .help(
                        format!("Add to queue: {title}. Appends without interrupting playback."),
                        &self.help,
                    )
                    .disabled(blocked || !self.state.can_enqueue())
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.apply_search_action(Choice::Enqueue(Placement::End), cx);
                    })),
            )
            .child(
                self.capsule("search-enqueue-next", "Queue next")
                    .accessibility_label(format!("Queue next: {title}"))
                    .help(self.search_queue_next_help(&title), &self.help)
                    .disabled(blocked || !self.state.can_queue_next())
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.apply_search_action(Choice::Enqueue(Placement::Next), cx);
                    })),
            )
            .child(self.search_favorite_capsule(cx))
            .into_any_element()
    }

    fn search_favorite_capsule(&self, cx: &Context<Self>) -> AnyElement {
        let Some(item) = self.selected_search_item() else {
            return div().into_any_element();
        };
        let saved = self.is_favorite_url(&item.url);
        let title = item
            .title
            .clone()
            .unwrap_or_else(|| "Title unavailable".into());
        let name = if saved {
            format!("Remove from Favorites: {title}")
        } else {
            format!("Save to Favorites: {title}")
        };
        let session_id = self.search_session_id();
        let video_id = item.id().to_owned();
        self.capsule("search-favorite", if saved { "Remove" } else { "Save" })
            .accessibility_label(name.clone())
            .help(name, &self.help)
            .disabled(!self.state.controller_ready || self.favorite_pending.is_some())
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(id) = session_id {
                    this.send_search_favorite(id, video_id.clone(), !saved, cx);
                }
            }))
            .into_any_element()
    }

    /// Beside the selected result's capsules: the controller's refusal in danger,
    /// or the local guidance as a quiet line. Only the controller's own answer
    /// carries the Alert role and the danger colour.
    pub(super) fn search_action_status(&self, cx: &Context<Self>) -> AnyElement {
        let (text, alert) = match self.state.search.status.clone() {
            Some(status) => (status, true),
            None => match self.local_hint.clone() {
                Some(hint) => (hint, false),
                None => return div().into_any_element(),
            },
        };
        div()
            .id("search-action-status")
            .test_support()
            .flex_1()
            .min_w_0()
            .text_size(CAPSULE_TEXT)
            .text_color(if alert {
                cx.theme().danger
            } else {
                cx.theme().muted_foreground
            })
            .when(alert, |line| line.role(gpui_kit::Role::Alert))
            .child(label("search-action-status-text", text, &self.help))
            .into_any_element()
    }
}
