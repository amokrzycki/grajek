use gpui_kit::component::{ActiveTheme, Disableable, Sizable, button::ButtonVariants};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Context, Focusable, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, TestSupportExt, Window, div, px,
};

use crate::discord::setup::{Request, Status};
use crate::player::Command;

use super::PlayerApp;
use super::detail;
use super::group;
use super::heading;
use super::reveal::RevealExt;

/// The bot connection's visible state, derived once from the snapshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BotState {
    Busy,
    Checking,
    /// A bot is configured and the status is healthy.
    Connected,
    /// No bot is configured yet, including a failure before one connected.
    Unconnected,
    /// `connected` records whether a bot is still configured, choosing between
    /// the "Discord needs attention" and "Connect your Discord bot" labels.
    Failed {
        connected: bool,
    },
}

impl BotState {
    fn derive(busy: bool, status: &Status, configured: bool) -> Self {
        if busy {
            return Self::Busy;
        }
        match status {
            Status::Failed(_) => Self::Failed {
                connected: configured,
            },
            Status::Checking => Self::Checking,
            Status::NeedsToken | Status::NeedsDestination | Status::Ready => {
                if configured {
                    Self::Connected
                } else {
                    Self::Unconnected
                }
            }
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Busy => "Connecting or updating Discord…",
            Self::Checking => "Checking bot credentials…",
            Self::Connected => "Bot connected",
            Self::Unconnected | Self::Failed { connected: false } => "Connect your Discord bot",
            Self::Failed { connected: true } => "Discord needs attention",
        }
    }

    fn dot_color(self, theme: &gpui_kit::component::Theme) -> gpui_kit::Hsla {
        match self {
            Self::Connected => theme.green,
            Self::Failed { .. } => theme.danger,
            Self::Busy | Self::Checking | Self::Unconnected => theme.muted_foreground,
        }
    }
}

impl PlayerApp {
    fn bot_state(&self) -> BotState {
        BotState::derive(
            self.state.setup_busy,
            &self.state.setup.status,
            self.state.setup.bot.is_some(),
        )
    }

    fn bot_row(&self, cx: &Context<Self>) -> impl IntoElement {
        let setup = &self.state.setup;
        let state = self.bot_state();
        let configured = setup.bot.is_some();
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .size(px(8.))
                    .flex_none()
                    .rounded_full()
                    .bg(state.dot_color(cx.theme())),
            )
            .child(
                div()
                    .id("connection-status")
                    .role(gpui_kit::Role::Status)
                    .flex_1()
                    .min_w_0()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(state.label()),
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
        let mut connection = group(cx)
            .id("bot-group")
            .test_support()
            .flex_col()
            .child(self.bot_row(cx));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bot_state_covers_every_snapshot_combination() {
        use BotState::{Busy, Connected, Failed, Unconnected};
        use Status::{Failed as FailedStatus, NeedsDestination, NeedsToken, Ready};

        assert_eq!(BotState::derive(true, &Ready, true), Busy);
        assert_eq!(
            BotState::derive(true, &FailedStatus("offline".into()), false),
            Busy
        );
        assert_eq!(
            BotState::derive(false, &Status::Checking, false),
            BotState::Checking
        );
        assert_eq!(BotState::derive(false, &Ready, true), Connected);
        assert_eq!(BotState::derive(false, &NeedsDestination, true), Connected);
        assert_eq!(BotState::derive(false, &NeedsToken, false), Unconnected);
        assert_eq!(
            BotState::derive(false, &FailedStatus("offline".into()), true),
            Failed { connected: true }
        );
        assert_eq!(
            BotState::derive(false, &FailedStatus("offline".into()), false),
            Failed { connected: false }
        );
    }

    #[test]
    fn every_state_maps_to_its_visible_label() {
        use BotState::{Busy, Checking, Connected, Failed, Unconnected};
        assert_eq!(Busy.label(), "Connecting or updating Discord…");
        assert_eq!(Checking.label(), "Checking bot credentials…");
        assert_eq!(Connected.label(), "Bot connected");
        assert_eq!(Unconnected.label(), "Connect your Discord bot");
        assert_eq!(
            Failed { connected: true }.label(),
            "Discord needs attention"
        );
        assert_eq!(
            Failed { connected: false }.label(),
            "Connect your Discord bot"
        );
    }
}
