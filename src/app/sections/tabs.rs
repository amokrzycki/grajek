//! The segmented collection tabs.

use std::time::Duration;

use gpui_kit::base::motion::{Spring, spring};
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Pixels,
    Role, StatefulInteractiveElement, Styled, TestSupportExt, Window, div, px,
};

use crate::style;

use super::super::PlayerApp;
use super::Section;

/// One segment's height and the row's height.
const SEGMENT: Pixels = px(28.);
/// The box the kit renders the 24 px History actions button in, including its chrome.
const ACTIONS_BOX: Pixels = px(28.);
const ROW_GAP: Pixels = px(8.);
/// The active background's critically damped 0.3 s spring.
const PILL_SPRING: Spring = Spring::new(Duration::from_millis(300));

impl Section {
    /// The number of rows the section currently holds.
    pub(super) fn len(self, app: &PlayerApp) -> usize {
        match self {
            Self::Queue => app.state.queue.len(),
            Self::History => app.state.history.len(),
            Self::Favorites => app.state.favorites.len(),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Queue => "Up next",
            Self::History => "History",
            Self::Favorites => "Favorites",
        }
    }

    /// The count beside the name: hidden at zero, "Full" at capacity.
    fn count(self, state: &crate::player::State) -> Option<String> {
        let len = match self {
            Self::Queue => state.queue.len(),
            Self::History => state.history.len(),
            Self::Favorites => state.favorites.len(),
        };
        if len == 0 {
            return None;
        }
        let full = match self {
            Self::Queue => crate::queue::is_full(len),
            Self::Favorites => crate::favorites::is_full(len),
            Self::History => false,
        };
        Some(if full { "Full".into() } else { len.to_string() })
    }
}

impl PlayerApp {
    /// One row of three segments at every window width, with the active
    /// background sliding between them on a spring.
    pub(super) fn collection_tabs(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let history = self.section == Section::History;
        let width = window.viewport_size().width - style::space::INSET * 2.;
        let gaps = ROW_GAP * if history { 3. } else { 2. };
        let actions = if history { ACTIONS_BOX } else { px(0.) };
        let segment_width = (width - gaps - actions) / 3.;
        let pill = self.active_segment_pill(segment_width, window, cx);
        let mut tabs = div()
            .id("sections")
            .role(Role::TabList)
            .aria_label("Collections")
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(ROW_GAP)
            .h(SEGMENT)
            .child(pill);
        for section in Section::ALL {
            tabs = tabs.child(self.segment(section, segment_width, window, cx));
        }
        if history {
            tabs = tabs.child(self.history_actions(cx));
        }
        tabs.test_support()
    }

    #[expect(clippy::cast_precision_loss, reason = "The segment index is 0, 1 or 2")]
    fn active_segment_pill(
        &self,
        segment_width: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui_kit::AnyElement {
        // The pill rides above the flex row; its width and offset mirror the row's gaps and actions box, so it covers exactly the active segment.
        let factor = self.section.index() as f32;
        let target = (segment_width + ROW_GAP) * factor;
        let left = spring("sections-pill", target, PILL_SPRING, window, cx);
        div()
            .id("sections-pill")
            .absolute()
            .top_0()
            .bottom_0()
            .left(left)
            .w(segment_width)
            .rounded(style::radius::XS)
            .bg(cx.theme().muted)
            .test_support()
            .into_any_element()
    }

    fn segment(
        &self,
        section: Section,
        segment_width: Pixels,
        window: &Window,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let theme = cx.theme();
        let index = section.index();
        let active = self.section == section;
        let focus = self.section_focus[index].clone();
        let keyboard_focus = self.focus.keyboard && focus.is_focused(window);
        let name = match section.count(&self.state) {
            Some(count) => format!("{}, {count}", section.name()),
            None => section.name().to_owned(),
        };
        div()
            .id(("section-tab", index))
            .role(Role::Tab)
            .aria_selected(active)
            .aria_label(name)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .w(segment_width)
            .h(SEGMENT)
            .rounded(style::radius::XS)
            .px(px(10.))
            .text_sm()
            .when(active, |segment| {
                segment
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.foreground)
            })
            .when(!active, |segment| {
                segment
                    .font_weight(FontWeight::NORMAL)
                    .text_color(theme.muted_foreground)
                    .hover(|hover| hover.bg(theme.list_hover).text_color(theme.foreground))
            })
            .capture_any_mouse_down({
                let focus = focus.clone();
                move |_, window, cx| window.focus(&focus, cx)
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.activate_section(section, window, cx);
                window.focus(&this.section_focus[index], cx);
            }))
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.modifiers.alt
                    || event.keystroke.modifiers.control
                    || event.keystroke.modifiers.shift
                {
                    return;
                }
                let target = match event.keystroke.key.as_str() {
                    "left" => index.saturating_sub(1),
                    "right" => (index + 1).min(Section::ALL.len() - 1),
                    "home" => 0,
                    "end" => Section::ALL.len() - 1,
                    _ => return,
                };
                this.activate_section(Section::from_index(target), window, cx);
                window.focus(&this.section_focus[target], cx);
                cx.stop_propagation();
            }))
            .when(keyboard_focus, |segment| {
                segment.child(
                    div()
                        .id(("section-tab-focus", index))
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .border_1()
                        .border_color(theme.primary)
                        .rounded(style::radius::XS)
                        .test_support(),
                )
            })
            .child(section.name())
            .children(section.count(&self.state).map(|count| {
                div()
                    .id(("section-count", index))
                    .text_xs()
                    .line_height(px(16.))
                    .font_weight(FontWeight::NORMAL)
                    .font_features(crate::style::tnum())
                    .text_color(style::tertiary())
                    .child(count)
                    .test_support()
            }))
            .test_support()
            .track_focus(&focus.tab_stop(active))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::State;
    use crate::queue::QueueItem;

    fn queue(len: u64) -> Vec<QueueItem> {
        (10..10 + len)
            .map(|id| QueueItem {
                id,
                url: format!("https://youtu.be/{id}"),
                title: Some(format!("Track {id}")),
                title_unavailable: false,
            })
            .collect()
    }

    fn history(len: usize) -> Vec<crate::history::HistoryEntry> {
        (0..len)
            .map(|index| crate::history::HistoryEntry {
                url: format!("https://www.youtube.com/watch?v={index:0>11}"),
                title: Some(format!("Played {index}")),
                duration_secs: Some(225),
            })
            .collect()
    }

    #[test]
    fn counts_hide_at_zero_and_read_full_at_capacity() {
        let mut state = State::default();
        assert_eq!(Section::Queue.count(&state), None);
        assert_eq!(Section::History.count(&state), None);
        assert_eq!(Section::Favorites.count(&state), None);
        state.queue = queue(100);
        assert_eq!(Section::Queue.count(&state), Some("Full".into()));
        state.queue = queue(99);
        assert_eq!(Section::Queue.count(&state), Some("99".into()));
        state.favorites = (1000..1500)
            .map(|id| crate::favorites::FavoriteEntry {
                url: format!("https://www.youtube.com/watch?v={id:011}"),
                title: Some(format!("Saved {id}")),
                channel: None,
                duration_secs: Some(225),
                live: false,
            })
            .collect();
        assert_eq!(Section::Favorites.count(&state), Some("Full".into()));
        state.history = history(12);
        assert_eq!(Section::History.count(&state), Some("12".into()));
    }
}
