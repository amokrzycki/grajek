//! Which key of the link field plays now and which adds to the queue (decision D7).
use std::fmt;

use crate::player::Phase;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FieldKey {
    Enter,
    CtrlEnter,
}

impl FieldKey {
    pub(super) fn pressed(secondary: bool) -> Self {
        if secondary {
            Self::CtrlEnter
        } else {
            Self::Enter
        }
    }

    /// While audio is live the common request is "add this", so plain Enter queues.
    pub(super) fn play_now(phase: Phase) -> Self {
        match phase {
            Phase::Playing | Phase::Paused => Self::CtrlEnter,
            Phase::Initializing
            | Phase::Ready
            | Phase::Connecting
            | Phase::Resolving
            | Phase::Stopping
            | Phase::Disconnecting
            | Phase::Error => Self::Enter,
        }
    }

    pub(super) fn add_to_queue(phase: Phase) -> Self {
        match Self::play_now(phase) {
            Self::Enter => Self::CtrlEnter,
            Self::CtrlEnter => Self::Enter,
        }
    }
}

impl fmt::Display for FieldKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Enter => "Enter",
            Self::CtrlEnter => "Ctrl+Enter",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::FieldKey;
    use crate::player::Phase;

    #[test]
    fn live_phases_swap_the_keys() {
        for phase in [Phase::Playing, Phase::Paused] {
            assert_eq!(FieldKey::play_now(phase), FieldKey::CtrlEnter);
            assert_eq!(FieldKey::add_to_queue(phase), FieldKey::Enter);
        }
        for phase in [Phase::Ready, Phase::Error, Phase::Connecting] {
            assert_eq!(FieldKey::play_now(phase), FieldKey::Enter);
            assert_eq!(FieldKey::add_to_queue(phase), FieldKey::CtrlEnter);
        }
        assert_eq!(FieldKey::CtrlEnter.to_string(), "Ctrl+Enter");
    }
}
