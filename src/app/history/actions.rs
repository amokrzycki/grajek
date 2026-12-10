//! The History actions menu: the clear confirmation lives inside its popover.

use gpui_kit::component::{
    ActiveTheme, Sizable, button::ButtonRounded, button::ButtonVariants, popover::Popover,
};
use gpui_kit::{
    Context, Focusable, InteractiveElement, IntoElement, ParentElement, Pixels, Role,
    StatefulInteractiveElement, Styled, TestSupportExt, Window, div, px,
};

use super::super::ui::help::HelpExt;
use super::super::ui::menu::{Activate, layer2, menu_enter, menu_item};
use super::super::{PlayerApp, Popup};

/// The History actions button's icon size inside the tab row.
const ACTIONS: Pixels = px(24.);

/// Where the History actions menu stands: the action list or the clear
/// confirmation that replaces it inside the same menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(in crate::app) enum ClearStep {
    #[default]
    Actions,
    Confirm,
}

impl PlayerApp {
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
                        .rounded(crate::style::radius::XS)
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
    pub(in crate::app) fn history_actions(&self, cx: &Context<Self>) -> impl IntoElement {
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
    fn confirm_clear_history(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.state.controller_ready || self.state.history.is_empty() {
            return;
        }
        self.close_popups();
        self.history_clear = ClearStep::Actions;
        self.send(crate::player::Command::ClearHistory);
        window.focus(&self.input.read(cx).focus_handle(cx), cx);
        cx.notify();
    }
}
