//! The bot token flow: masked entry, storage choice, guide and validation.
use gpui_kit::component::{
    ActiveTheme, Disableable, Sizable,
    button::ButtonVariants,
    input::{Input, InputState},
    radio::{Radio, RadioGroup},
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    AppContext, Context, Focusable, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, TestSupportExt, Window, div, px,
};

use crate::discord::setup::{Request, Status};
use crate::player::Command;
use crate::style::space;

use super::PlayerApp;
use super::detail;
use super::reveal::RevealExt;

/// Where the pasted bot token is kept.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::app) enum TokenStorage {
    #[default]
    Keychain,
    Session,
}

impl TokenStorage {
    fn index(self) -> usize {
        match self {
            Self::Keychain => 0,
            Self::Session => 1,
        }
    }

    fn from_index(index: usize) -> Option<Self> {
        match index {
            0 => Some(Self::Keychain),
            1 => Some(Self::Session),
            _ => None,
        }
    }

    fn remember(self) -> bool {
        self == Self::Keychain
    }
}

impl PlayerApp {
    pub(super) fn credential_settings(
        &self,
        window: &Window,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let busy = self.state.setup_busy;
        div().flex().flex_col().gap_2()
            .when(self.state.setup.bot.is_none(), |panel| panel.child(detail("Play YouTube in a Discord voice channel through your own bot.", cx)))
            .child(div().flex().flex_col().gap_1()
                .child("Bot token")
                .child(Input::new(&self.token).focus_bordered(self.focus.keyboard || self.token_error).border_color(self.focus.editing_border(self.token.read(cx).focus_handle(cx).is_focused(window), cx)).id("bot-token").aria_label("Bot token").disabled(busy).reveal("token-control", &self.settings_scroll)))
            .when(self.token_error, |panel| panel.child(div().id("token-error").role(gpui_kit::Role::Alert).text_xs().text_color(cx.theme().danger).child("Paste a bot token before connecting.").test_support()))
            .child(div().id("token-storage").role(gpui_kit::Role::Group).aria_label("Where to keep the token").mt_1().test_support()
                .child(RadioGroup::vertical("storage-options")
                    .gap(px(6.))
                    .disabled(busy)
                    .selected_index(Some(self.token_storage.index()))
                    .child(Radio::new("keychain").label("Save in the system keychain"))
                    .child(Radio::new("session").label("Use for this session only"))
                    .on_change(cx.listener(|this, ix: &usize, _, cx| {
                        if let Some(storage) = TokenStorage::from_index(*ix) {
                            this.token_storage = storage;
                            cx.notify();
                        }
                    })))
                .reveal("storage-control", &self.settings_scroll))
            .child(div().flex().flex_wrap().mt_2().gap(space::DETAIL)
                .child(self.focus.button("connect-token")
                    .when(!self.components_action().takes_accent(), ButtonVariants::primary)
                    .label("Connect a bot").disabled(busy)
                    .on_click(cx.listener(|this, _, window, cx| this.authenticate(this.token_storage.remember(), window, cx))).reveal("connect-control", &self.settings_scroll))
                .child(self.focus.button("setup-help").ghost().small().label(if self.setup_help { "Hide bot setup guide" } else { "How to create a bot" })
                    .on_click(cx.listener(|this, _, _, cx| { this.setup_help = !this.setup_help; cx.notify(); })).reveal("guide-control", &self.settings_scroll)))
            .child(detail("The keychain keeps the token in your OS credential vault. Session-only lasts until Quit; an older saved token may return next launch. Never use a personal Discord token or password.", cx))
            .children(self.reveal.panel("guide-reveal", self.reveal.guide, self.setup_help, || {
                div().flex().flex_col().gap_2()
                    .child(detail("In the Discord Developer Portal, create an application. Open Bot and copy its bot token here. Keep it private: anyone with it can control your bot.", cx))
                    .child(detail("Under OAuth2 → URL Generator, choose bot with View Channels, Connect and Speak. Open the generated link to invite the bot to your server. No privileged intents are needed.", cx))
                    .child(self.focus.button("developer-portal").label("Open Developer Portal").on_click(|_, _, cx| cx.open_url("https://discord.com/developers/applications")).reveal("portal-control", &self.settings_scroll))
                    .into_any_element()
            }))
            .when(
                self.state.setup.bot.is_some()
                    || matches!(self.state.setup.status, Status::Failed(_))
                    || self.state.setup.storage_notice.is_some(),
                |panel| {
                    panel
                        .child(
                            div().flex().child(
                                self.focus
                                    .button("remove-token")
                                    .ghost()
                                    .label("Remove credentials and disconnect")
                                    .disabled(busy)
                                    .on_click(cx.listener(|this, _, _, _| {
                                        this.send(Command::Setup(Request::Remove));
                                    }))
                                    .reveal("remove-control", &self.settings_scroll),
                            ),
                        )
                        .child(detail(
                            "Also removes the saved token from this computer. It does not revoke the token on Discord.",
                            cx,
                        ))
                },
            )
    }

    pub(super) fn authenticate(
        &mut self,
        remember: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let token = self.token.read(cx).value().to_string();
        if token.trim().is_empty() {
            self.token_error = true;
            self.token.read(cx).focus_handle(cx).focus(window, cx);
            cx.notify();
            return;
        }
        self.token_error = false;
        if self.send(Command::Setup(Request::Authenticate { token, remember })) {
            self.token = cx.new(|cx| {
                InputState::new(window, cx)
                    .masked(true)
                    .placeholder("Paste bot token")
            });
            self.token.read(cx).focus_handle(cx).focus(window, cx);
        }
    }
}
