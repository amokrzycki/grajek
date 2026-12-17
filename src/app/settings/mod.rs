mod confirmation;
mod connection;
mod credentials;
mod destination;
mod header;
mod preferences;
mod reveal;
mod selectors;
use reveal::RevealExt;

pub(super) use credentials::TokenStorage;
pub(in crate::app) use destination::destination_label;
pub(super) use selectors::{DestinationSelect, selectors};

use gpui_kit::component::{
    ActiveTheme, Disableable, button::ButtonVariants, scroll::ScrollableElement,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    AnyElement, Context, Focusable, FontWeight, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, TestSupportExt, Window, div, px,
};

use crate::media::components::{system_override, tools};
use crate::player::Command;
use crate::style::{self, space};

use super::PlayerApp;
use super::components::{ComponentsAction, RemoteCheck, update_check_visible};
use super::fmt::compact;
use super::ui::escape;

impl PlayerApp {
    /// The motion frame asks Settings which disclosure heights to sample; the
    /// reveal clock stays with the height state it owns.
    pub(super) fn sample_reveals(&mut self, window: &Window, cx: &Context<Self>) {
        if self.settings_open && !self.components.open {
            self.reveal = self.height_reveals.sample(
                self.credentials_visible(),
                self.preferences_open,
                self.setup_help,
                window,
                cx,
            );
        }
    }

    pub(super) fn leave_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.settings_open = false;
        self.input.read(cx).focus_handle(cx).focus(window, cx);
    }

    pub(super) fn focus_settings(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.confirm_setup {
            self.confirm_setup_focus.focus(window, cx);
        } else if self.state.setup.bot.is_some() && !self.credentials_open {
            self.server_select
                .read(cx)
                .focus_handle(cx)
                .focus(window, cx);
        } else if !self.state.setup.external {
            self.token.read(cx).focus_handle(cx).focus(window, cx);
        } else {
            self.settings_focus.focus(window, cx);
        }
    }

    pub(super) fn credentials_visible(&self) -> bool {
        !self.state.setup.external && (self.state.setup.bot.is_none() || self.credentials_open)
    }

    pub(super) fn settings_surface(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let theme = cx.theme();
        self.entering_surface(div())
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .font_family(theme.font_family.clone())
            .p(if compact(window) {
                space::DETAIL
            } else {
                space::INSET
            })
            .flex()
            .flex_col()
            .gap(space::WIDE)
            .on_key_down(
                cx.listener(|this, event: &gpui_kit::KeyDownEvent, window, cx| {
                    if escape(&event.keystroke.key) {
                        if this.state.confirm_setup {
                            this.send(Command::ConfirmSetup(false));
                        } else if this.credentials_open {
                            this.credentials_open = false;
                            this.focus_settings(window, cx);
                        } else {
                            this.leave_settings(window, cx);
                        }
                        this.help.dismiss(cx);
                        cx.notify();
                    }
                }),
            )
            .child(self.settings_header(cx))
            .child(self.settings(window, cx))
            .child(self.help.overlay.clone())
            .into_any_element()
    }

    pub(super) fn settings(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let setup = &self.state.setup;
        let configured = setup.bot.is_some();
        let mut panel = div()
            .id("discord-settings")
            .test_support()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .relative()
            .track_scroll(&self.settings_scroll)
            .pr_3()
            .vertical_scrollbar(&self.settings_scroll)
            .flex()
            .flex_col()
            .gap(space::WIDE)
            .text_sm()
            .line_height(px(20.))
            .track_focus(&self.settings_focus)
            .tab_stop(false);
        if self.state.confirm_setup {
            return panel.child(self.confirmation(cx));
        }
        panel = panel.child(self.connection_settings(window, cx));
        if let Some(notice) = &self.state.notice {
            panel = panel.child(detail(notice.clone(), cx));
        }
        if configured {
            panel = panel.child(self.destination_settings(window, cx));
        }
        panel = panel
            .child(self.preferences_settings(cx))
            .child(self.playback_components_settings(cx));
        panel
    }

    fn playback_components_settings(&self, cx: &Context<Self>) -> impl IntoElement {
        let tools = tools();
        let update_visible = update_check_visible(tools.mode, tools.need(), system_override());
        let action = self.components_action();
        let mut components = group(cx).flex_col().child(self.component_rows(cx)).child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .mt_2()
                .children(action.settings_label().map(|label| {
                    self.focus
                        .button("manage-components")
                        .when(action.takes_accent(), ButtonVariants::primary)
                        .when(
                            matches!(action, ComponentsAction::Busy),
                            ButtonVariants::secondary,
                        )
                        .label(label)
                        .on_click(cx.listener(|this, _, _, cx| this.open_components(cx)))
                        .reveal("reveal-manage-components", &self.settings_scroll)
                }))
                .child(
                    self.focus
                        .button("check-components")
                        .ghost()
                        .label("Check components")
                        .disabled(self.components_busy())
                        .on_click(cx.listener(|this, _, _, cx| this.check_components(cx)))
                        .reveal("reveal-check-components", &self.settings_scroll),
                )
                .when(update_visible, |row| {
                    row.child(
                        self.focus
                            .button("check-component-updates")
                            .ghost()
                            .label("Check for component updates")
                            .disabled(
                                self.components_busy()
                                    || matches!(
                                        self.components.remote,
                                        RemoteCheck::Checking { .. }
                                    ),
                            )
                            .on_click(
                                cx.listener(|this, _, _, cx| this.check_component_updates(cx)),
                            )
                            .reveal("reveal-check-component-updates", &self.settings_scroll),
                    )
                }),
        );
        if update_visible {
            if let Some(status) = self.components.remote.status() {
                components = components.child(
                    div()
                        .id("component-update-status")
                        .test_support()
                        .role(gpui_kit::Role::Status)
                        .aria_label(status.clone())
                        .text_xs()
                        .line_height(px(16.))
                        .text_color(
                            if matches!(self.components.remote, RemoteCheck::Failed(_)) {
                                cx.theme().danger
                            } else {
                                cx.theme().muted_foreground
                            },
                        )
                        .child(status),
                );
            }
        } else {
            components = components.child(detail("System tools are updated outside Grajek.", cx));
        }
        div()
            .id("playback-components")
            .test_support()
            .flex()
            .flex_col()
            .flex_none()
            .child(heading("Playback components"))
            .child(components)
    }
}

pub(super) fn heading(text: &'static str) -> gpui_kit::Div {
    div()
        .text_size(px(15.))
        .line_height(px(20.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text)
}

pub(super) fn group(cx: &Context<PlayerApp>) -> gpui_kit::Div {
    div()
        .flex()
        .flex_none()
        .mt_2()
        .bg(style::group())
        .rounded(cx.theme().radius_lg)
        .p(space::DETAIL)
        .gap(px(6.))
}

fn detail(text: impl Into<SharedString>, cx: &Context<PlayerApp>) -> impl IntoElement {
    div()
        .text_xs()
        .line_height(px(16.))
        .text_color(cx.theme().muted_foreground)
        .child(text.into())
}
