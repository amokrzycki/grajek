//! The route pill and its menu: the playback destination lives where the sound plays.

use gpui_kit::assets::IconName as AudioIcon;
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable, button::ButtonRounded, button::ButtonVariants, popover::Popover,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    AnyElement, Context, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, TestSupportExt, Window, div, px,
};

use crate::discord::setup::Status;
use crate::player::{Phase, State};
use crate::style;

use super::super::PlayerApp;
use super::super::settings::destination_label;
use super::help::HelpExt;
use super::menu::{Activate, route_menu_enter};

/// Factual Discord connection wording.
pub(in crate::app) fn connection(state: &State) -> &'static str {
    if state.setup.bot.is_none()
        && matches!(state.setup.status, Status::NeedsToken)
        && !state.available
    {
        "Bot setup needed"
    } else if matches!(state.setup.status, Status::NeedsDestination) {
        "Choose a voice channel"
    } else if state.phase == Phase::Disconnecting {
        "Leaving Discord voice…"
    } else if state.available && state.voice_connected {
        "Voice connected"
    } else if state.available {
        "Voice idle"
    } else if state.phase == Phase::Initializing {
        "Connecting to Discord…"
    } else {
        "Discord unavailable"
    }
}

/// The route the controller snapshot confirms, as the pill presents it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum RouteState {
    /// Joined to the chosen channel.
    Connected,
    /// The bot sits in the channel with nothing playing.
    VoiceIdle,
    Joining,
    Leaving,
    /// Discord is being reached: startup or a credential check.
    Connecting,
    Unavailable,
    NoDestination,
    NoBot,
}

/// The channel name the pill can name, from the confirmed destination.
fn channel_name(state: &State) -> Option<String> {
    state
        .setup
        .destination
        .as_ref()
        .map(|destination| destination.channel_name.clone())
}

pub(in crate::app) fn route_state(state: &State) -> RouteState {
    if state.setup.bot.is_none()
        && matches!(state.setup.status, Status::NeedsToken)
        && !state.available
    {
        RouteState::NoBot
    } else if matches!(state.setup.status, Status::NeedsDestination) {
        RouteState::NoDestination
    } else if matches!(state.setup.status, Status::Checking) {
        RouteState::Connecting
    } else {
        match state.phase {
            Phase::Disconnecting => RouteState::Leaving,
            Phase::Connecting => RouteState::Joining,
            Phase::Initializing => RouteState::Connecting,
            _ if state.available && state.voice_connected => RouteState::Connected,
            _ if state.available => RouteState::VoiceIdle,
            _ => RouteState::Unavailable,
        }
    }
}

fn pill_text(state: &State, route: RouteState) -> String {
    match route {
        RouteState::Connected | RouteState::VoiceIdle => {
            channel_name(state).unwrap_or_else(|| connection(state).to_owned())
        }
        RouteState::Joining => channel_name(state).map_or_else(
            || "Joining voice…".into(),
            |name| format!("Joining {name}…"),
        ),
        RouteState::Leaving => "Leaving voice…".into(),
        RouteState::Connecting => "Connecting to Discord…".into(),
        RouteState::Unavailable => "Discord unavailable".into(),
        RouteState::NoDestination => "Choose a voice channel".into(),
        RouteState::NoBot => "Set up your bot".into(),
    }
}

/// The chip beside the pill; the listening count joins it in #38.
fn capsule_text(route: RouteState) -> Option<&'static str> {
    (route == RouteState::VoiceIdle).then_some("Voice idle")
}

fn route_color(route: RouteState, theme: &gpui_kit::component::Theme) -> Hsla {
    match route {
        RouteState::Connected => theme.green,
        RouteState::Unavailable => theme.danger,
        _ => theme.muted_foreground,
    }
}

fn pill_name(state: &State, route: RouteState) -> String {
    match (&state.setup.destination, route) {
        (Some(destination), _) => format!(
            "Playback destination: {} on {}. Change destination",
            destination.channel_name, destination.guild_name
        ),
        (None, RouteState::NoBot) => {
            "Playback destination: Set up your bot. Open Discord settings".into()
        }
        (None, _) => format!(
            "Playback destination: {}. Change destination",
            pill_text(state, route)
        ),
    }
}

impl PlayerApp {
    /// Opens the settings surface from the route row.
    fn open_route_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.retire_search(cx);
        self.help.dismiss(cx);
        self.setup_starting = false;
        self.settings_open = true;
        self.close_popups();
        self.focus_settings(window, cx);
        cx.notify();
    }

    pub(in crate::app) fn route_capsule(&self, cx: &Context<Self>) -> Option<impl IntoElement> {
        let text = capsule_text(route_state(&self.state))?;
        let theme = cx.theme();
        Some(
            div()
                .id("route-capsule")
                .flex()
                .flex_none()
                .items_center()
                .h(px(18.))
                .px(px(8.))
                .rounded_full()
                .bg(theme.secondary)
                .text_xs()
                .line_height(px(16.))
                .text_color(theme.muted_foreground)
                .child(text)
                .test_support(),
        )
    }

    /// The pill button, wrapped in its route menu when the menu can be offered.
    pub(in crate::app) fn route_pill(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let route = route_state(&self.state);
        let theme = cx.theme();
        let text = pill_text(&self.state, route);
        let name = pill_name(&self.state, route);
        let button = self
            .focus
            .button("route-pill")
            .secondary()
            .small()
            .rounded(ButtonRounded::Size(px(12.)))
            .accessibility_label(name.clone())
            .help(name, &self.help)
            .child(
                Icon::new(AudioIcon::Speaker)
                    .size(px(14.))
                    .flex_none()
                    .text_color(route_color(route, theme)),
            )
            .child(
                div()
                    .id("route-pill-text")
                    .max_w(px(160.))
                    .min_w_0()
                    .truncate()
                    .text_xs()
                    .line_height(px(16.))
                    .when(route == RouteState::Unavailable, |text| {
                        text.text_color(theme.danger)
                    })
                    .child(text)
                    .test_support(),
            );
        if route == RouteState::NoBot {
            return button
                .on_click(cx.listener(|this, _, window, cx| {
                    this.open_route_settings(window, cx);
                }))
                .into_any_element();
        }
        let chevron = if self.route_menu_open {
            AudioIcon::ChevronUp
        } else {
            AudioIcon::ChevronDown
        };
        let button = button.child(
            Icon::new(chevron)
                .size(px(14.))
                .flex_none()
                .text_color(theme.muted_foreground),
        );
        Popover::new("route-menu-popover")
            .open(self.route_menu_open)
            .on_open_change(cx.listener(|this, open: &bool, window, cx| {
                if *open {
                    this.close_popups();
                }
                this.route_menu_open = *open;
                this.help.dismiss(cx);
                if *open && window.last_input_was_keyboard() {
                    cx.on_next_frame(window, |this, window, cx| {
                        if this.route_menu_open {
                            window.focus_next(cx);
                        }
                    });
                }
                cx.notify();
            }))
            .anchor(gpui_kit::Anchor::TopLeft)
            .rounded(theme.radius_lg)
            .border_t_1()
            .border_color(style::edge())
            .trigger(button)
            .child(route_menu_enter(
                self.route_menu_content(window, cx),
                "route-menu-enter",
                cx,
            ))
            .into_any_element()
    }

    fn route_menu_content(
        &self,
        window: &Window,
        cx: &Context<Self>,
    ) -> gpui_kit::base::ObservedElement<gpui_kit::Stateful<gpui_kit::Div>> {
        let theme = cx.theme();
        let setup = &self.state.setup;
        let busy = self.state.setup_busy;
        let destination = setup.destination.as_ref();
        let channel = destination.map_or_else(
            || "Choose a voice channel".into(),
            |destination| destination.channel_name.clone(),
        );
        let status = connection(&self.state).to_owned();
        div()
            .id("route-menu")
            .role(gpui_kit::Role::Group)
            .aria_label("Playback destination")
            .flex()
            .flex_col()
            .gap(px(6.))
            .w(px(300.))
            .on_key_down(Self::menu_key)
            .child(
                div()
                    .id("route-playing-in")
                    .text_xs()
                    .line_height(px(16.))
                    .text_color(theme.muted_foreground)
                    .child("Playing in"),
            )
            .child(
                div()
                    .id("route-channel")
                    .text_size(px(15.))
                    .line_height(px(20.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .min_w_0()
                    .truncate()
                    .child(channel),
            )
            .children(destination.map(|destination| {
                div()
                    .id("route-server")
                    .text_xs()
                    .line_height(px(16.))
                    .text_color(theme.muted_foreground)
                    .min_w_0()
                    .truncate()
                    .child(destination.guild_name.clone())
            }))
            .child(
                div()
                    .id("route-status")
                    .role(gpui_kit::Role::Status)
                    .text_xs()
                    .line_height(px(16.))
                    .text_color(route_color(route_state(&self.state), theme))
                    .child(status),
            )
            .child(div().flex_none().h(px(1.)).bg(style::edge()))
            .child(destination_label(
                "Server",
                busy || setup.servers.is_empty(),
                cx,
            ))
            .child(self.server_select(window, cx))
            .child(destination_label(
                "Voice channel",
                busy || setup.browsing.is_none(),
                cx,
            ))
            .child(self.channel_select(window, cx))
            .child(div().flex_none().h(px(1.)).bg(style::edge()))
            .child(
                self.leave_button(cx)
                    .key_context("PlayerMenuControl")
                    .on_action(cx.listener(|this, _: &Activate, window, cx| {
                        this.close_popups();
                        this.leave_voice(window, cx);
                    })),
            )
            .child(
                self.focus
                    .button("route-settings")
                    .icon(AudioIcon::Settings)
                    .label("Discord settings")
                    .child(div().flex_1())
                    .ghost()
                    .small()
                    .w_full()
                    .accessibility_label("Discord settings")
                    .key_context("PlayerMenuControl")
                    .on_action(cx.listener(|this, _: &Activate, window, cx| {
                        this.open_route_settings(window, cx);
                    }))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_route_settings(window, cx);
                    })),
            )
            .test_support()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn routed(phase: Phase, voice: bool, available: bool) -> State {
        State {
            phase,
            available,
            voice_connected: voice,
            setup: crate::discord::setup::Setup {
                bot: Some(serenity::all::UserId::new(1)),
                status: Status::Ready,
                destination: Some(crate::discord::setup::Destination {
                    bot: serenity::all::UserId::new(1),
                    guild: serenity::all::GuildId::new(2),
                    channel: serenity::all::ChannelId::new(3),
                    guild_name: "Friends’ listening room".into(),
                    channel_name: "Music room".into(),
                }),
                ..crate::discord::setup::Setup::default()
            },
            ..State::default()
        }
    }

    fn without_destination() -> State {
        let mut state = routed(Phase::Ready, false, true);
        state.setup.destination = None;
        state.setup.status = Status::NeedsDestination;
        state
    }

    fn without_bot() -> State {
        State {
            available: false,
            setup: crate::discord::setup::Setup {
                status: Status::NeedsToken,
                ..crate::discord::setup::Setup::default()
            },
            ..State::default()
        }
    }

    fn each_route() -> Vec<State> {
        vec![
            routed(Phase::Playing, true, true),
            routed(Phase::Ready, false, true),
            State {
                phase: Phase::Connecting,
                voice_connected: false,
                ..routed(Phase::Playing, true, true)
            },
            State {
                phase: Phase::Disconnecting,
                voice_connected: true,
                ..routed(Phase::Playing, true, true)
            },
            State {
                phase: Phase::Initializing,
                available: false,
                voice_connected: false,
                ..routed(Phase::Playing, true, true)
            },
            State {
                available: false,
                voice_connected: false,
                ..routed(Phase::Playing, true, true)
            },
            without_destination(),
            without_bot(),
        ]
    }

    #[test]
    fn every_snapshot_maps_to_its_route_state() {
        for (state, expected) in each_route().into_iter().zip([
            RouteState::Connected,
            RouteState::VoiceIdle,
            RouteState::Joining,
            RouteState::Leaving,
            RouteState::Connecting,
            RouteState::Unavailable,
            RouteState::NoDestination,
            RouteState::NoBot,
        ]) {
            assert_eq!(route_state(&state), expected, "{expected:?}");
        }
    }

    #[test]
    fn every_route_state_names_its_pill_and_capsule() {
        let cases = [
            ("Music room", None),
            ("Music room", Some("Voice idle")),
            ("Joining Music room…", None),
            ("Leaving voice…", None),
            ("Connecting to Discord…", None),
            ("Discord unavailable", None),
            ("Choose a voice channel", None),
            ("Set up your bot", None),
        ];
        for (state, (text, capsule)) in each_route().into_iter().zip(cases) {
            let route = route_state(&state);
            assert_eq!(pill_text(&state, route), text, "{route:?}");
            assert_eq!(capsule_text(route), capsule, "{route:?}");
        }
    }

    #[test]
    fn the_pill_names_the_destination_or_the_honest_next_step() {
        let connected = routed(Phase::Playing, true, true);
        assert_eq!(
            pill_name(&connected, route_state(&connected)),
            "Playback destination: Music room on Friends’ listening room. Change destination"
        );
        let no_bot = without_bot();
        assert_eq!(
            pill_name(&no_bot, route_state(&no_bot)),
            "Playback destination: Set up your bot. Open Discord settings"
        );
    }
}
