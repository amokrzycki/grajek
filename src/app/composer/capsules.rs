//! The row's capsules: the link actions for the field's text, and the search
//! actions for the selected result, with the controller's status beside them.

use gpui_kit::component::{
    ActiveTheme, Disableable, button::Button, button::ButtonRounded, button::ButtonVariants,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, TestSupportExt, div,
};

use super::super::PlayerApp;
use super::super::fmt::label;
use super::super::search::session::Choice;
use super::super::ui::focus::order;
use super::super::ui::help::HelpExt;
use super::LinkKind;
use crate::player::Placement;

impl PlayerApp {
    /// The label is a child so it stays 13 px regardless of the kit's button scale.
    pub(super) fn capsule(
        &self,
        id: &'static str,
        name: impl Into<gpui_kit::SharedString> + Clone,
    ) -> Button {
        let name = name.into();
        self.labelled_capsule(id, name.clone(), name)
    }

    /// At the minimum width the visible text shortens; the accessible name stays whole.
    pub(super) fn fitted_capsule(
        &self,
        id: &'static str,
        name: &'static str,
        short: &'static str,
        narrow: bool,
    ) -> Button {
        self.labelled_capsule(id, name.into(), if narrow { short } else { name }.into())
    }

    fn labelled_capsule(
        &self,
        id: &'static str,
        name: gpui_kit::SharedString,
        text: gpui_kit::SharedString,
    ) -> Button {
        self.focus
            .button(id)
            .tab_index(order::ROW_ACTIONS)
            .secondary()
            .h(crate::style::size::CAPSULE)
            .px(crate::style::space::DETAIL)
            .rounded(ButtonRounded::Size(crate::style::size::CAPSULE / 2.))
            .min_w_0()
            .flex_shrink(1.)
            .accessibility_label(name)
            .child(
                div()
                    .text_size(crate::style::size::CAPSULE_TEXT)
                    .truncate()
                    .child(text),
            )
    }

    pub(super) fn link_capsules(
        &self,
        kind: LinkKind,
        narrow: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let actions = div()
            .id("link-actions")
            .test_support()
            .flex()
            .items_center()
            .gap(crate::style::size::CAPSULE_GAP)
            .min_w_0();
        if kind == LinkKind::Query {
            return actions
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
        actions
            .child(
                self.fitted_capsule("play-now", "Play now", "Play", narrow)
                    .disabled(!self.play_enabled())
                    .help(play_tip, &self.help)
                    .on_click(cx.listener(|this, _, window, cx| this.play(window, cx))),
            )
            .child(
                self.fitted_capsule("enqueue", "Add to queue", "Add", narrow)
                    .disabled(!self.state.can_enqueue())
                    .help(add_tip, &self.help)
                    .on_click(cx.listener(|this, _, _, cx| this.enqueue(Placement::End, cx))),
            )
            .child(
                self.fitted_capsule("enqueue-next", "Queue next", "Next", narrow)
                    .disabled(!self.state.can_queue_next())
                    .help(self.queue_next_help(), &self.help)
                    .on_click(cx.listener(|this, _, _, cx| this.enqueue(Placement::Next, cx))),
            )
            .child(self.import_capsule(narrow, cx))
            .into_any_element()
    }

    pub(super) fn search_capsules(&self, narrow: bool, cx: &Context<Self>) -> AnyElement {
        let Some(item) = self.selected_search_item() else {
            return div().into_any_element();
        };
        let title = item
            .title
            .clone()
            .unwrap_or_else(|| "Title unavailable".into());
        let play_now = format!("Play now: {title}. Replaces current playback; keeps the queue.");
        let blocked = self.search_action_pending();
        div()
            .id("search-actions")
            .test_support()
            .flex()
            .items_center()
            .gap(crate::style::size::CAPSULE_GAP)
            .min_w_0()
            .child(
                self.fitted_capsule("search-play", "Play now", "Play", narrow)
                    .accessibility_label(play_now.clone())
                    .help(play_now, &self.help)
                    .disabled(blocked || !self.play_enabled())
                    .on_click(
                        cx.listener(|this, _, _, cx| this.apply_search_action(Choice::Play, cx)),
                    ),
            )
            .child(
                self.fitted_capsule("search-enqueue", "Add to queue", "Add", narrow)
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
                self.fitted_capsule("search-enqueue-next", "Queue next", "Next", narrow)
                    .accessibility_label(format!("Queue next: {title}"))
                    .help(self.search_queue_next_help(&title), &self.help)
                    .disabled(blocked || !self.state.can_queue_next())
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.apply_search_action(Choice::Enqueue(Placement::Next), cx);
                    })),
            )
            .child(self.search_favorite_capsule(item, &title, cx))
            .into_any_element()
    }

    fn search_favorite_capsule(
        &self,
        item: &crate::search::ResultItem,
        title: &str,
        cx: &Context<Self>,
    ) -> AnyElement {
        let saved = self.is_favorite_url(&item.url);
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
            .text_size(crate::style::size::CAPSULE_TEXT)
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
