//! Shared row chrome and the per-section row dispatch.

use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Context, ElementId, FocusHandle, InteractiveElement, IntoElement, ParentElement, Pixels,
    Styled, TestSupportExt, Window, div, px,
};
use std::time::Duration;

use super::super::PlayerApp;
use super::super::fmt::clock;
use super::Section;

/// The rows' horizontal padding, gap and inset from the group container.
pub(in crate::app) const ROW_PADDING: Pixels = px(10.);
pub(in crate::app) const ROW_GAP: Pixels = px(10.);
pub(in crate::app) const ROW_INSET: Pixels = px(2.);
/// The duration slot's width on History and Favorites rows.
pub(in crate::app) const DURATION_SLOT: Pixels = px(40.);
/// The leading slot's width.
pub(in crate::app) const LEADING_SLOT: Pixels = px(28.);

impl Section {
    pub(super) fn row_ids(self, app: &PlayerApp) -> Vec<ElementId> {
        match self {
            Self::Queue => app
                .state
                .queue
                .iter()
                .map(|item| ("queue-row", item.id).into())
                .collect(),
            Self::History => (0..app.state.history.len())
                .map(|index| ("history-row", index).into())
                .collect(),
            Self::Favorites => app
                .state
                .favorites
                .iter()
                .map(|entry| format!("favorite-row:{}", entry.url).into())
                .collect(),
        }
    }

    pub(super) fn row(
        self,
        app: &PlayerApp,
        index: usize,
        window: &Window,
        cx: &Context<PlayerApp>,
    ) -> gpui_kit::AnyElement {
        match self {
            Self::Queue => app
                .queue_row(index, &app.state.queue[index], window, cx)
                .into_any_element(),
            Self::History => app
                .history_row(index, &app.state.history[index], window, cx)
                .into_any_element(),
            Self::Favorites => app
                .favorite_row(index, &app.state.favorites[index], window, cx)
                .into_any_element(),
        }
    }

    pub(super) fn row_actions(self, app: &PlayerApp) -> [bool; 2] {
        match self {
            Self::Queue => [false, true],
            Self::History | Self::Favorites => [app.play_enabled(), true],
        }
    }

    /// The quiet rule between neighbouring rows, inset 50 px from the left.
    pub(in crate::app) fn separator() -> gpui_kit::Div {
        div()
            .absolute()
            .left(px(50.))
            .right_0()
            .bottom_0()
            .h(px(1.))
            .bg(crate::style::separator())
    }
}

impl PlayerApp {
    /// All three collections share row metrics, hover and native focus scope.
    /// Keyboard focus paints hover plus an inner 1 px accent line, so it is
    /// visibly stronger than hover; an open row menu paints the hover rest.
    pub(in crate::app) fn track_row(
        &self,
        id: ElementId,
        focus: &FocusHandle,
        height: Pixels,
        menu_open: bool,
        window: &Window,
        cx: &Context<Self>,
    ) -> gpui_kit::Stateful<gpui_kit::Div> {
        let theme = cx.theme();
        let keyboard_focus = self.focus.keyboard && focus.contains_focused(window, cx);
        div()
            .id(id)
            .w_full()
            .tab_group()
            .track_focus(focus)
            .tab_stop(false)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(ROW_GAP)
            .px(ROW_PADDING)
            .mx(ROW_INSET)
            .h(height)
            .rounded(crate::style::radius::XS)
            .text_sm()
            .when(keyboard_focus || menu_open, |row| row.bg(theme.list_hover))
            .when(keyboard_focus, |row| {
                row.child(
                    div()
                        .id("row-focus")
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .border_1()
                        .border_color(theme.primary)
                        .rounded(crate::style::radius::XS)
                        .test_support(),
                )
            })
            .hover(|row| row.bg(theme.list_hover))
    }

    pub(in crate::app) fn duration_cell(duration: Duration) -> impl IntoElement {
        div()
            .flex_none()
            .w(DURATION_SLOT)
            .text_right()
            .whitespace_nowrap()
            .font_features(crate::style::tnum())
            .text_xs()
            .line_height(px(16.))
            .text_color(crate::style::tertiary())
            .child(clock(duration))
    }
}
