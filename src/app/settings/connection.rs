use gpui_kit::component::{ActiveTheme, Disableable, Sizable, button::ButtonVariants};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Context, Focusable, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::discord::setup::{Request, Status};
use crate::player::Command;

use super::PlayerApp;
use super::detail;
use super::group;
use super::heading;
use super::reveal::RevealExt;

impl PlayerApp {
    fn setup_status(&self) -> &'static str {
        if self.state.setup_busy {
            "Connecting or updating Discord…"
        } else {
            match self.state.setup.status {
                Status::NeedsToken => "Connect a bot to get started",
                Status::Checking => "Checking bot credentials…",
                Status::NeedsDestination | Status::Ready => "Bot connected",
                Status::Failed(_) if self.state.setup.bot.is_some() => "Discord needs attention",
                Status::Failed(_) => "Couldn’t connect the bot",
            }
        }
    }

    fn bot_dot(&self, theme: &gpui_kit::component::Theme, busy: bool) -> gpui_kit::Hsla {
        if matches!(self.state.setup.status, Status::Failed(_)) {
            theme.danger
        } else if self.state.setup.bot.is_some()
            && !busy
            && !matches!(self.state.setup.status, Status::Checking)
        {
            theme.green
        } else {
            theme.muted_foreground
        }
    }

    fn bot_row(&self, cx: &Context<Self>) -> impl IntoElement {
        let setup = &self.state.setup;
        let busy = self.state.setup_busy;
        let configured = setup.bot.is_some();
        let status = self.setup_status();
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .size(px(8.))
                    .flex_none()
                    .rounded_full()
                    .bg(self.bot_dot(cx.theme(), busy)),
            )
            .child(
                div()
                    .id("connection-status")
                    .role(gpui_kit::Role::Status)
                    .flex_1()
                    .min_w_0()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(
                        if configured || busy || matches!(setup.status, Status::Checking) {
                            status
                        } else {
                            "Connect your Discord bot"
                        },
                    ),
            )
            .when(configured && !setup.external, |row| {
                row.child(
                    self.focus
                        .button("change-credentials")
                        .secondary()
                        .with_size(px(28.))
                        .label(if self.credentials_open {
                            "Cancel changes"
                        } else {
                            "Change credentials"
                        })
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.credentials_open = !this.credentials_open;
                            if this.credentials_open {
                                this.token.read(cx).focus_handle(cx).focus(window, cx);
                            } else {
                                this.token.update(cx, |input, cx| {
                                    input.set_value("", window, cx);
                                });
                                this.token_error = false;
                                this.server_select
                                    .read(cx)
                                    .focus_handle(cx)
                                    .focus(window, cx);
                            }
                            cx.notify();
                        }))
                        .reveal("change-control", &self.settings_scroll),
                )
            })
    }

    pub(super) fn connection_settings(
        &self,
        window: &Window,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let setup = &self.state.setup;
        let busy = self.state.setup_busy;
        let theme = cx.theme();
        let mut connection = group(cx).flex_col().child(self.bot_row(cx));
        if let Status::Failed(message) = &setup.status {
            connection = connection
                .child(
                    div()
                        .id("connection-error")
                        .role(gpui_kit::Role::Alert)
                        .text_color(theme.danger)
                        .child(message.clone()),
                )
                .child(
                    div().flex().child(
                        self.focus
                            .button("retry-authentication")
                            .label("Retry connection")
                            .disabled(busy)
                            .on_click(cx.listener(|this, _, _, _| {
                                this.send(Command::Setup(Request::Retry));
                            }))
                            .reveal("retry-control", &self.settings_scroll),
                    ),
                );
        }
        if let Some(notice) = &setup.storage_notice {
            connection = connection.child(
                div()
                    .id("storage-notice")
                    .role(gpui_kit::Role::Alert)
                    .text_xs()
                    .text_color(theme.danger)
                    .child(notice.clone()),
            );
        }
        if setup.external {
            connection = connection.child(detail("Bot credentials come from your environment or .env file. Change or remove them there.", cx));
        } else {
            connection = connection.children(self.reveal.panel(
                "credentials-reveal",
                self.reveal.credentials,
                self.credentials_visible(),
                || self.credential_settings(window, cx).into_any_element(),
            ));
        }
        div()
            .flex()
            .flex_col()
            .flex_none()
            .child(heading("Bot"))
            .child(connection)
    }
}
