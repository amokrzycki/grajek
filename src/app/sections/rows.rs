//! Shared row chrome and the per-section row dispatch.

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    ActiveTheme, Disableable, Sizable, button::ButtonRounded, button::ButtonVariants,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Context, ElementId, Hsla, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Pixels,
    Styled, TestSupportExt, Window, div, px,
};
use std::time::Duration;

use super::super::PlayerApp;
use super::super::Popup;
use super::super::fmt::stage_clock;
use super::super::ui::help::HelpExt;
use super::Section;
use super::lists::{Tab, TabPrev};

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

    /// The quiet rule between neighbouring rows, inset from the row's left edge.
    pub(in crate::app) fn separator() -> gpui_kit::Div {
        div()
            .absolute()
            .left(ROW_INSET + ROW_PADDING + LEADING_SLOT + ROW_GAP)
            .right_0()
            .bottom_0()
            .h(px(1.))
            .bg(crate::style::separator())
    }
}

impl PlayerApp {
    /// All three collections share row metrics, hover, native focus scope, the
    /// open-menu rest state, the separator and the row keys. Keyboard focus
    /// paints hover plus an inner 1 px accent line, so it is visibly stronger
    /// than hover. `shortcut` carries the section's own keys, if it has any.
    #[expect(
        clippy::too_many_arguments,
        reason = "The shared row builder takes the section's identity, geometry and key handling"
    )]
    pub(in crate::app) fn track_row(
        &self,
        section: Section,
        row: usize,
        key: u64,
        id: ElementId,
        height: Pixels,
        wash: Option<Hsla>,
        shortcut: impl Fn(&mut Self, &KeyDownEvent, &mut Window, &mut Context<Self>) + Clone + 'static,
        window: &Window,
        cx: &Context<Self>,
    ) -> gpui_kit::Stateful<gpui_kit::Div> {
        let theme = cx.theme();
        let focus = section.row_focus(self, row);
        let keyboard_focus = self.focus.keyboard && focus.contains_focused(window, cx);
        let menu_open = matches!(
            &self.popup,
            Some(Popup::Row(open)) if *open == section.menu_target(self, row, key)
        );
        div()
            .id(id)
            .w_full()
            .tab_group()
            .track_focus(&focus)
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
            .when(row + 1 < section.len(self), |row| {
                row.child(Section::separator())
            })
            .when_some(wash, Styled::bg)
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                if matches!(this.popup, Some(Popup::Row(_))) {
                    return;
                }
                this.list_key(section, row, event, window, cx);
                shortcut(this, event, window, cx);
            }))
    }

    /// The 24 px leading action History and Favorites rows share; it replaces
    /// what is playing.
    #[expect(
        clippy::too_many_arguments,
        reason = "The shared leading button carries its identity, copy, URL and row position"
    )]
    pub(in crate::app) fn leading_action(
        &self,
        id: ElementId,
        icon: IconName,
        label: String,
        help: &'static str,
        url: &str,
        section: Section,
        row: usize,
        cx: &Context<Self>,
    ) -> gpui_kit::component::button::Button {
        self.focus
            .button(id)
            .key_context("PlayerList")
            .on_action(cx.listener(move |this, _: &Tab, window, cx| {
                this.list_tab(section, row, 0, false, window, cx);
            }))
            .on_action(cx.listener(move |this, _: &TabPrev, window, cx| {
                this.list_tab(section, row, 0, true, window, cx);
            }))
            .icon(icon)
            .ghost()
            .with_size(px(24.))
            .rounded(ButtonRounded::Size(px(12.)))
            .accessibility_label(label)
            .help(help, &self.help)
            .disabled(!self.play_enabled())
            .on_click({
                let url = url.to_owned();
                cx.listener(move |this, _, window, cx| {
                    this.play_url(url.clone(), window, cx);
                })
            })
    }

    /// The right-aligned duration slot, kept reserved when the duration is unknown.
    pub(in crate::app) fn duration_cell(duration: Option<Duration>) -> impl IntoElement {
        div()
            .flex_none()
            .w(DURATION_SLOT)
            .text_right()
            .whitespace_nowrap()
            .font_features(crate::style::tnum())
            .text_xs()
            .line_height(px(16.))
            .text_color(crate::style::tertiary())
            .when_some(duration, |cell, duration| cell.child(stage_clock(duration)))
    }
}
