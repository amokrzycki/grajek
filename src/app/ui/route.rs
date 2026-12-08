//! Factual Discord connection wording and its state color.

use crate::player::{Phase, State};

pub(super) fn connection(state: &State) -> &'static str {
    if state.setup.bot.is_none()
        && matches!(
            state.setup.status,
            crate::discord::setup::Status::NeedsToken
        )
        && !state.available
    {
        "Bot setup needed"
    } else if matches!(
        state.setup.status,
        crate::discord::setup::Status::NeedsDestination
    ) {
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

pub(super) fn connection_color(
    state: &State,
    theme: &gpui_kit::component::Theme,
) -> gpui_kit::Hsla {
    match (&state.setup.status, state.phase, state.available) {
        (_, _, true) => theme.green,
        (
            crate::discord::setup::Status::NeedsToken
            | crate::discord::setup::Status::NeedsDestination
            | crate::discord::setup::Status::Checking,
            _,
            _,
        )
        | (_, Phase::Initializing, _) => theme.muted_foreground,
        _ => theme.danger,
    }
}
