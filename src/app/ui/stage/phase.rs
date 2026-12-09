//! The controller phase as the listening headline presents it.
use gpui_kit::assets::IconName as AudioIcon;

use crate::player::Phase;

pub(super) fn state_symbol(phase: Phase) -> AudioIcon {
    match phase {
        Phase::Playing => AudioIcon::Play,
        Phase::Paused => AudioIcon::Pause,
        Phase::Ready | Phase::Error => AudioIcon::Square,
        Phase::Initializing
        | Phase::Connecting
        | Phase::Resolving
        | Phase::Stopping
        | Phase::Disconnecting => AudioIcon::Ellipsis,
    }
}
