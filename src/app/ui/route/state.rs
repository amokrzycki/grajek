//! The route the snapshot confirms, and the wording the pill and menu give it.

use gpui_kit::Hsla;

use crate::discord::setup::Status;
use crate::player::{Phase, State};

/// The one-line Discord status in the route menu and the pill fallback.
pub(super) fn connection(route: RouteState) -> &'static str {
    match route {
        RouteState::Connected => "Voice connected",
        RouteState::VoiceIdle => "Voice idle",
        RouteState::Joining => "Joining voice…",
        RouteState::Leaving => "Leaving Discord voice…",
        RouteState::Connecting => "Connecting to Discord…",
        RouteState::Unavailable => "Discord unavailable",
        RouteState::NoDestination => "Choose a voice channel",
        RouteState::NoBot => "Bot setup needed",
    }
}

/// The route the controller snapshot confirms, as the pill presents it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RouteState {
    /// Joined to the chosen channel.
    Connected,
    /// Discord is reachable but the bot is not in voice.
    VoiceIdle,
    Joining,
    Leaving,
    /// Discord is being reached: startup or a credential check.
    Connecting,
    Unavailable,
    NoDestination,
    NoBot,
}

pub(super) fn channel_name(state: &State) -> Option<String> {
    state
        .setup
        .destination
        .as_ref()
        .map(|destination| destination.channel_name.clone())
}

pub(super) fn route_state(state: &State) -> RouteState {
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
            Phase::Ready
            | Phase::Resolving
            | Phase::Playing
            | Phase::Paused
            | Phase::Stopping
            | Phase::Error => {
                if state.available && state.voice_connected {
                    RouteState::Connected
                } else if state.available {
                    RouteState::VoiceIdle
                } else {
                    RouteState::Unavailable
                }
            }
        }
    }
}

pub(super) fn pill_text(state: &State, route: RouteState) -> String {
    match route {
        RouteState::Connected | RouteState::VoiceIdle => {
            channel_name(state).unwrap_or_else(|| connection(route).to_owned())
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

/// The capsule beside the pill: a fixed label or the confirmed listener count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Capsule {
    Label(&'static str),
    Listeners(u32),
}

/// The capsule only when the snapshot confirms something worth showing.
pub(super) fn capsule(state: &State, route: RouteState) -> Option<Capsule> {
    match route {
        RouteState::Connected => state.listeners.map(Capsule::Listeners),
        RouteState::VoiceIdle => Some(Capsule::Label("Voice idle")),
        RouteState::Joining
        | RouteState::Leaving
        | RouteState::Connecting
        | RouteState::Unavailable
        | RouteState::NoDestination
        | RouteState::NoBot => None,
    }
}

/// The route menu's Status line: the connection wording, with the count when known.
pub(super) fn status_line(state: &State, route: RouteState) -> String {
    match (route, state.listeners) {
        (RouteState::Connected, Some(listeners)) => {
            format!("Voice connected, {listeners} listening")
        }
        _ => connection(route).to_owned(),
    }
}

pub(super) fn route_color(route: RouteState, theme: &gpui_kit::component::Theme) -> Hsla {
    match route {
        RouteState::Connected => theme.green,
        RouteState::Unavailable => theme.danger,
        RouteState::VoiceIdle
        | RouteState::Joining
        | RouteState::Leaving
        | RouteState::Connecting
        | RouteState::NoDestination
        | RouteState::NoBot => theme.muted_foreground,
    }
}

pub(super) fn pill_name(state: &State, route: RouteState) -> String {
    let listeners = (route == RouteState::Connected)
        .then_some(state.listeners)
        .flatten();
    match &state.setup.destination {
        Some(destination) => match listeners {
            Some(listeners) => format!(
                "Playback destination: {} on {}, {listeners} listening. Change destination",
                destination.channel_name, destination.guild_name
            ),
            None => format!(
                "Playback destination: {} on {}. Change destination",
                destination.channel_name, destination.guild_name
            ),
        },
        None if route == RouteState::NoBot => {
            "Playback destination: Set up your bot. Open Discord settings".into()
        }
        None => format!(
            "Playback destination: {}. Change destination",
            pill_text(state, route)
        ),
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
    fn every_route_state_names_its_status() {
        let cases = [
            "Voice connected",
            "Voice idle",
            "Joining voice…",
            "Leaving Discord voice…",
            "Connecting to Discord…",
            "Discord unavailable",
            "Choose a voice channel",
            "Bot setup needed",
        ];
        for (state, status) in each_route().into_iter().zip(cases) {
            assert_eq!(connection(route_state(&state)), status);
        }
    }

    #[test]
    fn every_route_state_names_its_pill_and_capsule() {
        let cases = [
            ("Music room", None),
            ("Music room", Some(Capsule::Label("Voice idle"))),
            ("Joining Music room…", None),
            ("Leaving voice…", None),
            ("Connecting to Discord…", None),
            ("Discord unavailable", None),
            ("Choose a voice channel", None),
            ("Set up your bot", None),
        ];
        for (state, (text, expected)) in each_route().into_iter().zip(cases) {
            let route = route_state(&state);
            assert_eq!(pill_text(&state, route), text, "{route:?}");
            assert_eq!(capsule(&state, route), expected, "{route:?}");
        }
    }

    #[test]
    fn the_confirmed_count_owns_the_connected_capsule() {
        let mut connected = routed(Phase::Playing, true, true);
        assert_eq!(
            capsule(&connected, RouteState::Connected),
            None,
            "an unknown count hides the capsule"
        );
        connected.listeners = Some(4);
        assert_eq!(
            capsule(&connected, RouteState::Connected),
            Some(Capsule::Listeners(4))
        );
    }

    #[test]
    fn the_status_line_and_pill_name_carry_the_confirmed_count() {
        let mut connected = routed(Phase::Playing, true, true);
        connected.listeners = Some(4);
        assert_eq!(
            status_line(&connected, RouteState::Connected),
            "Voice connected, 4 listening"
        );
        assert_eq!(
            pill_name(&connected, route_state(&connected)),
            "Playback destination: Music room on Friends’ listening room, 4 listening. Change destination"
        );
        connected.listeners = None;
        assert_eq!(
            status_line(&connected, RouteState::Connected),
            "Voice connected"
        );
        assert_eq!(
            pill_name(&connected, route_state(&connected)),
            "Playback destination: Music room on Friends’ listening room. Change destination"
        );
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
