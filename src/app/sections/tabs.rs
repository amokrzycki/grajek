//! The segmented collection tabs and the History actions menu.

use std::time::Duration;

use gpui_kit::base::motion::{Spring, spring};
use gpui_kit::component::{
    ActiveTheme, Sizable, button::ButtonRounded, button::ButtonVariants, popover::Popover,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Context, Focusable, FontWeight, InteractiveElement, IntoElement, KeyDownEvent, ParentElement,
    Pixels, Role, StatefulInteractiveElement, Styled, TestSupportExt, Window, div, px,
};

use crate::style;

use super::super::ui::help::HelpExt;
use super::super::ui::menu::{Activate, layer2, menu_enter, menu_item};
use super::super::{Command, PlayerApp, Popup};
use super::Section;

/// One segment's height and the row's height.
const SEGMENT: Pixels = px(28.);
/// The History actions button's icon size inside the tab row.
const ACTIONS: Pixels = px(24.);
/// The box the kit renders that 24 px icon button in, including its chrome.
const ACTIONS_BOX: Pixels = px(28.);
const ROW_GAP: Pixels = px(8.);
/// The active background's critically damped 0.3 s spring.
const PILL_SPRING: Spring = Spring::new(Duration::from_millis(300));

/// Where the History actions menu stands: the action list or the clear
/// confirmation that replaces it inside the same menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(in crate::app) enum ClearStep {
    #[default]
    Actions,
    Confirm,
}

impl Section {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Queue => "Up next",
            Self::History => "History",
            Self::Favorites => "Favorites",
        }
    }

    /// The count beside the name: hidden at zero, "Full" at capacity.
    fn count(self, app: &PlayerApp) -> Option<String> {
        let len = match self {
            Self::Queue => app.state.queue.len(),
            Self::History => app.state.history.len(),
            Self::Favorites => app.state.favorites.len(),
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

    fn active_segment_pill(
        &self,
        segment_width: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui_kit::AnyElement {
        let factor = match self.section.index() {
            0 => 0.,
            1 => 1.,
            _ => 2.,
        };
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
        div()
            .id(("section-tab", index))
            .role(Role::Tab)
            .aria_label(section.name())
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
            .children(section.count(self).map(|count| {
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
            .track_focus(&focus)
    }

    /// The History actions menu content: the action list or the clear confirmation.
    fn history_actions_content(
        &self,
        cx: &Context<Self>,
    ) -> gpui_kit::base::ObservedElement<gpui_kit::Stateful<gpui_kit::Div>> {
        let theme = cx.theme();
        let open = matches!(self.popup, Some(Popup::HistoryActions));
        let confirming = open && self.history_clear == ClearStep::Confirm;
        let count = self.state.history.len();
        let clear_disabled = !self.state.controller_ready || count == 0;
        let mut content = div()
            .id("history-actions-menu")
            .role(Role::Group)
            .aria_label("History actions")
            .flex()
            .flex_col()
            .gap(px(8.))
            .w(px(220.))
            .on_key_down(Self::menu_key);
        if confirming {
            content = content
                .child(
                    div()
                        .id("history-clear-question")
                        .text_sm()
                        .line_height(px(20.))
                        .text_color(theme.foreground)
                        .child(format!("Clear all {count} videos from History?"))
                        .test_support(),
                )
                .child(
                    self.focus
                        .button("history-clear")
                        .key_context("PlayerMenuControl")
                        .on_action(cx.listener(|this, _: &Activate, window, cx| {
                            this.confirm_clear_history(window, cx);
                        }))
                        .label("Clear history")
                        .danger()
                        .w_full()
                        .h(px(28.))
                        .rounded(style::radius::XS)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.confirm_clear_history(window, cx);
                        })),
                )
                .child(
                    menu_item(self.focus, "history-clear-cancel", "Cancel", false)
                        .key_context("PlayerMenuControl")
                        .on_action(cx.listener(|this, _: &Activate, window, cx| {
                            this.back_to_clear_actions(window, cx);
                        }))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.back_to_clear_actions(window, cx);
                        })),
                );
        } else {
            content = content.child(
                menu_item(self.focus, "history-clear", "Clear history", clear_disabled)
                    .key_context("PlayerMenuControl")
                    .on_action(cx.listener(move |this, _: &Activate, _, cx| {
                        if !clear_disabled {
                            this.history_clear = ClearStep::Confirm;
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !clear_disabled {
                            this.history_clear = ClearStep::Confirm;
                            cx.notify();
                        }
                    })),
            );
        }
        content.test_support()
    }

    /// The "…" button at the tab row's right end, shown only in History.
    fn history_actions(&self, cx: &Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let open = matches!(self.popup, Some(Popup::HistoryActions));
        layer2(
            Popover::new("history-actions-popover")
                .open(open)
                .anchor(gpui_kit::Anchor::TopRight)
                .on_open_change(cx.listener(|this, open: &bool, window, cx| {
                    this.popup = open.then_some(Popup::HistoryActions);
                    if !*open {
                        this.history_clear = ClearStep::Actions;
                    }
                    this.help.dismiss(cx);
                    if *open && window.last_input_was_keyboard() {
                        cx.on_next_frame(window, |this, window, cx| {
                            if matches!(this.popup, Some(Popup::HistoryActions)) {
                                window.focus_next(cx);
                            }
                        });
                    }
                    cx.notify();
                }))
                .trigger(
                    self.focus
                        .button("history-actions")
                        .icon(gpui_kit::assets::IconName::Ellipsis)
                        .ghost()
                        .with_size(ACTIONS)
                        .rounded(ButtonRounded::Size(theme.radius))
                        .accessibility_label("History actions")
                        .help(
                            "Clear all previously played tracks from History",
                            &self.help,
                        ),
                )
                .child(menu_enter(
                    self.history_actions_content(cx),
                    "history-actions-menu-enter",
                    cx,
                )),
            cx,
        )
    }

    /// Cancel returns to the action list: focus steps back onto Clear history,
    /// whose keyed focus handle survives the content swap.
    fn back_to_clear_actions(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.history_clear = ClearStep::Actions;
        window.focus_prev(cx);
        cx.notify();
    }

    /// Sends Clear History from the menu's confirmation step.
    pub(super) fn confirm_clear_history(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.state.controller_ready || self.state.history.is_empty() {
            return;
        }
        self.close_popups();
        self.history_clear = ClearStep::Actions;
        self.send(Command::ClearHistory);
        window.focus(&self.input.read(cx).focus_handle(cx), cx);
        cx.notify();
    }
}
