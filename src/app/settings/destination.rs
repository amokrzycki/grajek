use gpui_kit::assets::IconName as AudioIcon;
use gpui_kit::component::{
    ActiveTheme, Disableable, Sizable, button::ButtonVariants, select::Select,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Context, Focusable, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, TestSupportExt, Window, div, px,
};

use crate::discord::setup::Request;
use crate::player::Command;
use crate::style;

use super::PlayerApp;
use super::detail;
use super::group;
use super::heading;
use super::reveal::RevealExt;
use super::selectors::{Choices, DestinationSelect};
use crate::app::ui::help::HelpExt;

fn footnote(text: &'static str) -> gpui_kit::Div {
    div().text_xs().line_height(px(16.)).child(text)
}

/// The footnote label above a destination selector, dimmed while it is unusable.
pub(in crate::app) fn destination_label(
    text: &'static str,
    dim: bool,
    cx: &Context<PlayerApp>,
) -> gpui_kit::Div {
    footnote(text)
        .text_color(cx.theme().muted_foreground)
        .when(dim, |label| label.opacity(0.5))
}

impl PlayerApp {
    fn destination_refresh(
        &self,
        id: &'static str,
        label: &'static str,
        request: Option<Request>,
        cx: &Context<Self>,
    ) -> gpui_kit::component::button::Button {
        self.focus
            .button(id)
            .icon(AudioIcon::RefreshCw)
            .ghost()
            .with_size(px(32.))
            .rounded(px(16.))
            .accessibility_label(label)
            .help(label, &self.help)
            .disabled(request.is_none() || self.state.setup_busy)
            .on_click(cx.listener(move |this, _, _, _| {
                if let Some(request) = request.clone() {
                    this.send(Command::Setup(request));
                }
            }))
    }

    /// True while the server Select cannot be used.
    pub(in crate::app) fn server_unusable(&self) -> bool {
        self.state.setup_busy || self.state.setup.servers.is_empty()
    }

    /// True while the voice channel Select cannot be used.
    pub(in crate::app) fn channel_unusable(&self) -> bool {
        self.state.setup_busy
            || self.state.setup.browsing.is_none()
            || self.state.setup.channels.is_empty()
    }

    /// The shared chrome of a destination Select, dimmed and disabled while unusable.
    fn destination_select(
        &self,
        id: &'static str,
        select: &DestinationSelect,
        window: &Window,
        unusable: bool,
        cx: &Context<Self>,
    ) -> Select<Choices> {
        Select::new(select)
            .appearance(false)
            .bg(cx.theme().muted)
            .text_color(cx.theme().foreground)
            .rounded(cx.theme().radius)
            .border_1()
            .border_color(
                self.focus
                    .editing_border(select.read(cx).focus_handle(cx).is_focused(window), cx),
            )
            .id(id)
            .w_full()
            .min_w_0()
            .h(px(32.))
            .menu_max_h(px(224.))
            .when(unusable, |select| select.opacity(0.5))
            .disabled(unusable)
    }

    /// The server Select alone, shared by Settings and the route menu.
    pub(in crate::app) fn server_select(
        &self,
        window: &Window,
        cx: &Context<Self>,
    ) -> Select<Choices> {
        self.destination_select(
            "server-selector",
            &self.server_select,
            window,
            self.server_unusable(),
            cx,
        )
        .accessibility_label("Discord server")
        .placeholder("Choose a server")
    }

    /// The voice channel Select alone, shared by Settings and the route menu.
    pub(in crate::app) fn channel_select(
        &self,
        window: &Window,
        cx: &Context<Self>,
    ) -> Select<Choices> {
        self.destination_select(
            "channel-selector",
            &self.channel_select,
            window,
            self.channel_unusable(),
            cx,
        )
        .accessibility_label("Discord voice channel")
        .placeholder(if self.state.setup.browsing.is_none() {
            "Choose a server first"
        } else {
            "Choose a voice channel"
        })
    }

    pub(super) fn destination_settings(
        &self,
        window: &Window,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let setup = &self.state.setup;
        let busy = self.state.setup_busy;
        let theme = cx.theme();
        let mut destination = group(cx).id("destination-group").test_support().flex_col()
            .when(setup.destination.is_none(), |panel| panel.child(detail("Choose a server, then a voice channel. Selecting a channel won’t join voice or start music.", cx)))
            .child(destination_label("Server", self.server_unusable(), cx))
            .child(
                div().flex().items_center().gap(px(6.))
                    .child(div().flex_1().min_w_0()
                    .child(self.server_select(window, cx).reveal("server-control", &self.settings_scroll)))
                    .child(self.destination_refresh("refresh-servers", "Refresh servers", Some(Request::Refresh), cx).reveal("refresh-server-control", &self.settings_scroll)),
            )
            .when(setup.servers.is_empty() && !busy, |panel| panel.child(detail("No servers found. Invite this bot to your server, then refresh.", cx)))
            .child(destination_label("Voice channel", self.channel_unusable(), cx))
            .child(
                div().flex().items_center().gap(px(6.))
                    .child(div().flex_1().min_w_0()
                    .child(self.channel_select(window, cx).reveal("channel-control", &self.settings_scroll)))
                    .child(self.destination_refresh("refresh-channels", "Refresh channels", setup.browsing.map(Request::Channels), cx).reveal("refresh-channel-control", &self.settings_scroll)),
            )
            .when(setup.browsing.is_some() && setup.channels.is_empty() && !busy, |panel| panel.child(detail("No voice channels found. Check the bot’s access in this server, then refresh.", cx)))
            .child(
                footnote("Unavailable channels show the reason in the list.")
                    .text_color(style::tertiary()),
            );
        if let Some(destination_info) = &setup.destination {
            destination = destination.child(
                div()
                    .id("active-destination")
                    .role(gpui_kit::Role::Status)
                    .flex()
                    .flex_col()
                    .gap_1()
                    .text_xs()
                    .line_height(px(16.))
                    .text_color(theme.muted_foreground)
                    .child(format!(
                        "Selected: {} / {}",
                        destination_info.guild_name, destination_info.channel_name
                    ))
                    .test_support(),
            );
        }
        div()
            .flex()
            .flex_col()
            .flex_none()
            .child(heading("Playback destination"))
            .child(destination)
    }
}
