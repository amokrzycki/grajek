//! The History actions menu: the clear confirmation lives inside its popover.

use gpui_kit::component::{
    ActiveTheme, Sizable, button::ButtonRounded, button::ButtonVariants, popover::Popover,
};
use gpui_kit::{
    Context, Focusable, InteractiveElement, IntoElement, ParentElement, Pixels, Role,
    StatefulInteractiveElement, Styled, TestSupportExt, Window, div, px,
};

use super::super::motion::MENU_SLIDE;
use super::super::ui::help::HelpExt;
use super::super::ui::menu::{layer2, menu_enter, menu_item};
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
        let confirming = matches!(self.popup, Some(Popup::HistoryActions(ClearStep::Confirm)));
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
            .track_focus(&self.history_menu_focus)
            .tab_stop(false)
            .on_key_down(Self::menu_key);
        if confirming {
            content = content
                .child(
                    div()
                        .id("history-clear-question")
                        .text_sm()
                        .line_height(px(20.))
                        .text_color(theme.foreground)
                        .aria_label(format!("Clear all {count} videos from History?"))
                        .child(format!("Clear all {count} videos from History?"))
                        .test_support(),
                )
                .child(
                    menu_item(
                        self.focus,
                        "history-clear",
                        "Clear history",
                        !self.state.controller_ready,
                        cx,
                        Self::confirm_clear_history,
                    )
                    .danger(),
                )
                .child(menu_item(
                    self.focus,
                    "history-clear-cancel",
                    "Cancel",
                    false,
                    cx,
                    Self::back_to_clear_actions,
                ));
        } else {
            content = content.child(menu_item(
                self.focus,
                "history-clear",
                "Clear history",
                clear_disabled,
                cx,
                |this, _, cx| {
                    this.popup = Some(Popup::HistoryActions(ClearStep::Confirm));
                    cx.notify();
                },
            ));
        }
        content.test_support()
    }

    /// The "…" button at the tab row's right end, shown only in History.
    pub(in crate::app) fn history_actions(&self, cx: &Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let open = matches!(self.popup, Some(Popup::HistoryActions(_)));
        layer2(
            Popover::new("history-actions-popover")
                .open(open)
                .anchor(gpui_kit::Anchor::TopRight)
                .on_open_change(cx.listener(|this, open: &bool, window, cx| {
                    this.set_popup(*open, Popup::HistoryActions(ClearStep::Actions), window, cx);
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
                    MENU_SLIDE,
                    cx,
                )),
            cx,
        )
    }

    /// Cancel returns to the action list and focuses its Clear history item.
    fn back_to_clear_actions(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.popup = Some(Popup::HistoryActions(ClearStep::Actions));
        window.focus(&self.history_menu_focus, cx);
        cx.on_next_frame(window, |_, window, cx| window.focus_next(cx));
        cx.notify();
    }

    /// An empty History closes the actions menu: there is nothing left to ask about.
    pub(in crate::app) fn forget_history_menu(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if matches!(self.popup, Some(Popup::HistoryActions(_))) && self.state.history.is_empty() {
            self.close_popups();
            window.focus(&self.input.read(cx).focus_handle(cx), cx);
        }
    }

    /// Sends Clear History from the menu's confirmation step.
    fn confirm_clear_history(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.state.controller_ready || self.state.history.is_empty() {
            return;
        }
        self.close_popups();
        self.send(crate::player::Command::ClearHistory);
        window.focus(&self.input.read(cx).focus_handle(cx), cx);
        cx.notify();
    }
}
