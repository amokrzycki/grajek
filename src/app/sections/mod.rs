//! The three collections and the control that switches between them.

pub(super) mod lists;
mod menu;
pub(super) mod rows;
mod tabs;

use gpui_kit::{
    AnyElement, Context, Focusable, InteractiveElement, IntoElement, ParentElement, Styled,
    TestSupportExt, Window, div, px,
};

use super::PlayerApp;
pub(super) use menu::TrackTarget;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Section {
    Queue,
    History,
    Favorites,
}

struct SectionIds {
    list: &'static str,
    scroll: &'static str,
    menu: &'static str,
    popover: &'static str,
}

impl Section {
    pub(super) const ALL: [Self; 3] = [Self::Queue, Self::History, Self::Favorites];

    fn ids(self) -> SectionIds {
        match self {
            Self::Queue => SectionIds {
                list: "queue-list",
                scroll: "queue-scroll",
                menu: "queue-more",
                popover: "queue-more",
            },
            Self::History => SectionIds {
                list: "history-list",
                scroll: "history-scroll",
                menu: "history-more",
                popover: "history-more",
            },
            Self::Favorites => SectionIds {
                list: "favorites-list",
                scroll: "favorites-scroll",
                menu: "favorite-more",
                popover: "favorite-popover",
            },
        }
    }

    pub(super) fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|section| *section == self)
            .unwrap_or_default()
    }

    pub(super) fn from_index(index: usize) -> Self {
        Self::ALL.get(index).copied().unwrap_or(Self::Queue)
    }

    /// The gap the queue list still holds open behind a risen Next row, in px:
    /// closing behind the confirmed rise, or reserved while a start has not
    /// confirmed yet. No other collection reserves one.
    pub(super) fn risen_gap(self, app: &PlayerApp) -> Option<f32> {
        match self {
            Self::Queue => app.frame.gap.or_else(|| app.motion.queue_gap()),
            _ => None,
        }
    }
}

impl PlayerApp {
    pub(super) fn activate_section(
        &mut self,
        section: Section,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_search(window, cx);
        let list_had_focus = self.popup.is_some()
            || self
                .queue_scroll
                .rows
                .iter()
                .chain(&self.history_scroll.rows)
                .chain(&self.favorites_scroll.rows)
                .any(|(_, focus)| focus.contains_focused(window, cx));
        self.select_section(section, cx);
        if list_had_focus {
            window.focus(&self.input.read(cx).focus_handle(cx), cx);
        }
    }

    pub(super) fn select_section(&mut self, section: Section, cx: &mut Context<Self>) {
        self.section = section;
        self.close_popups();
        cx.notify();
    }

    pub(super) fn sections(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if self.searching() {
            return self.search_collection(cx);
        }
        div()
            .id("queue-region")
            .test_support()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(self.collection_tabs(window, cx))
            .child(
                div()
                    .mt(px(8.))
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(self.section.list(self, cx)),
            )
            .into_any_element()
    }
}
