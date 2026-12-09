mod connection;
mod credentials;
mod destination;
mod preferences;
mod reveal;
mod selectors;
use reveal::RevealExt;

pub(super) use selectors::{DestinationSelect, selectors};

use gpui_kit::assets::IconName as AudioIcon;
use gpui_kit::component::{
    ActiveTheme, Disableable, Sizable, button::ButtonVariants, scroll::ScrollableElement,
};
use gpui_kit::{
    AnyElement, Context, Focusable, FontWeight, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, TestSupportExt, Window, div, px,
};

use crate::player::Command;
use crate::style::{self, space};

use super::PlayerApp;
use super::fmt::COMPACT_HEIGHT;
use super::ui::escape;
use super::ui::help::HelpExt;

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

    fn settings_header(&self, cx: &Context<Self>) -> impl IntoElement {
        div()
            .id("settings-header")
            .test_support()
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .child(
                self.focus
                    .button("settings")
                    .icon(AudioIcon::ArrowLeft)
                    .ghost()
                    .with_size(px(28.))
                    .rounded(px(6.))
                    .accessibility_label("Back to player")
                    .help("Back to player", &self.help)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.leave_settings(window, cx);
                        this.help.dismiss(cx);
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .text_size(px(17.))
                    .line_height(px(22.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Discord settings"),
            )
    }

    fn switch_consequence(&self, cx: &Context<Self>) -> String {
        let setup = &self.state.setup;
        let current = setup
            .destination
            .as_ref()
            .map(|destination| destination.channel_name.as_str());
        let chosen = self
            .channel_select
            .read(cx)
            .selected_value()
            .and_then(|id| {
                setup
                    .channels
                    .iter()
                    .find(|channel| channel.id.get() == *id)
            })
            .map(|channel| channel.name.as_str());
        match (current, chosen) {
            (Some(current), Some(chosen)) => format!(
                "Music stops in {current}. The queue stays and you can start it in {chosen}."
            ),
            (Some(current), None) => format!("Music stops in {current}. The queue stays."),
            _ => "The current track stops. The queue stays.".into(),
        }
    }

    fn confirmation(&self, cx: &Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .id("setup-confirmation")
            .test_support()
            .role(gpui_kit::Role::Alert)
            .flex()
            .flex_col()
            .gap_2()
            .bg(style::danger_surface())
            .rounded(theme.radius_lg)
            .p(space::DETAIL)
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Stop playback and switch?"),
            )
            .child(self.switch_consequence(cx))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        gpui_kit::base::Button::new("confirm-setup")
                            .track_focus(&self.confirm_setup_focus)
                            .accessibility_label("Stop and switch")
                            .h(px(32.))
                            .px_3()
                            .rounded(theme.radius)
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(theme.button_danger)
                            .text_color(theme.button_danger_foreground)
                            .border_1()
                            .border_color(theme.button_danger)
                            .hover(|button| button.bg(theme.button_danger_hover))
                            .active(|button| button.bg(theme.button_danger_active))
                            .focus_visible(|button| button.border_2().border_color(theme.primary))
                            .child("Stop and switch")
                            .on_click(cx.listener(|this, _, _, _| {
                                this.send(Command::ConfirmSetup(true));
                            })),
                    )
                    .child(
                        self.focus
                            .button("cancel-setup")
                            .secondary()
                            .label("Keep playing")
                            .on_click(cx.listener(|this, _, _, _| {
                                this.send(Command::ConfirmSetup(false));
                            })),
                    ),
            )
    }

    pub(super) fn settings_surface(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let compact = window.viewport_size().height <= COMPACT_HEIGHT;
        self.entering_surface(div())
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .font_family(theme.font_family.clone())
            .p(if compact { space::DETAIL } else { space::INSET })
            .flex()
            .flex_col()
            .gap(space::DETAIL)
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
        panel = panel.child(self.preferences_settings(cx)).child(
            div()
                .id("playback-components")
                .test_support()
                .flex()
                .flex_col()
                .flex_none()
                .child(heading("Playback components"))
                .child(
                    group(cx).child(self.component_rows(cx)).child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .mt_2()
                            .child(
                                self.focus
                                    .button("manage-components")
                                    .primary()
                                    .label(self.components_settings_action())
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.open_components(cx)),
                                    )
                                    .reveal("reveal-manage-components", &self.settings_scroll),
                            )
                            .child(
                                self.focus
                                    .button("check-components")
                                    .ghost()
                                    .label("Check components")
                                    .disabled(self.components_busy())
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.check_components(cx)),
                                    )
                                    .reveal("reveal-check-components", &self.settings_scroll),
                            ),
                    ),
                ),
        );
        panel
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
        .gap_1_5()
}

fn detail(text: impl Into<SharedString>, cx: &Context<PlayerApp>) -> impl IntoElement {
    div()
        .text_xs()
        .line_height(px(16.))
        .text_color(cx.theme().muted_foreground)
        .child(text.into())
}
