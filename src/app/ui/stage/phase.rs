//! Phase presentation: the title, mark and state word each snapshot phase confirms.
use gpui_kit::component::Theme;
use gpui_kit::{Hsla, SharedString};

use crate::media::TrackInfo;
use crate::player::{Phase, State};
use crate::style;

use super::super::PlayerApp;
use super::{Listening, StagePhase, StateMark, listening};
use crate::app::motion::{DotSample, REST_SIZE};

impl StagePhase {
    /// The title shown while the snapshot confirms no track for this phase.
    pub(in crate::app) fn fallback_title(self) -> &'static str {
        match self {
            Self::Ready => "Ready to play",
            Self::Initializing => "Starting Grajek…",
            Self::Joining => "Joining voice…",
            Self::Preparing => "Preparing your track…",
            Self::Playing | Self::Paused => "Untitled track",
            Self::Stopping => "Stopping playback…",
            Self::Leaving => "Leaving voice…",
            Self::Error => "Playback stopped",
        }
    }

    /// The state word while the position rests.
    pub(super) fn resting_word(self) -> &'static str {
        match self {
            Self::Ready => "Ready to play",
            Self::Initializing => "Starting…",
            Self::Joining => "Joining voice…",
            Self::Preparing => "Preparing…",
            Self::Playing => "Playing",
            Self::Paused => "Paused",
            Self::Stopping => "Stopping…",
            Self::Leaving => "Leaving voice…",
            Self::Error => "Error",
        }
    }

    /// The mark beside the state word; the dot carries the phase's own color,
    /// or this frame's pulse sample while the position advances.
    pub(super) fn mark(self, dot: Hsla, pulse: Option<DotSample>) -> StateMark {
        match self {
            Self::Ready | Self::Playing | Self::Paused => StateMark::Dot {
                color: dot,
                opacity: pulse.map_or(1., |sample| sample.opacity),
                size: pulse.map_or(REST_SIZE, |sample| sample.size),
            },
            Self::Initializing
            | Self::Joining
            | Self::Preparing
            | Self::Stopping
            | Self::Leaving => StateMark::Ellipsis,
            Self::Error => StateMark::Alert,
        }
    }
}

/// The track a closing card can still name: the last one the snapshot confirmed
/// playing, forgotten when a fresh start resets the stage.
pub(in crate::app) fn remembered_track(
    previous: Option<&TrackInfo>,
    old: &State,
    next: &State,
) -> Option<TrackInfo> {
    if matches!(next.phase, Phase::Initializing | Phase::Ready) {
        return None;
    }
    old.visible_track().cloned().or_else(|| previous.cloned())
}

pub(super) struct StageWord {
    pub(super) mark: StateMark,
    pub(super) word: String,
    pub(super) color: Hsla,
}

/// The metadata the card names in a phase; the closing phases hold the last
/// confirmed track instead.
pub(in crate::app) fn track_for_phase<'a>(
    phase: StagePhase,
    state: &'a State,
    remembered: Option<&'a TrackInfo>,
) -> Option<&'a TrackInfo> {
    match phase {
        StagePhase::Playing | StagePhase::Paused | StagePhase::Joining | StagePhase::Preparing => {
            state.track.as_ref()
        }
        StagePhase::Stopping | StagePhase::Leaving | StagePhase::Error => remembered,
        StagePhase::Ready | StagePhase::Initializing => None,
    }
}

/// The title the slot shows in a phase: the track's own title when known,
/// else the phase's fallback text.
pub(in crate::app) fn title_for_phase(
    phase: StagePhase,
    state: &State,
    remembered: Option<&TrackInfo>,
) -> String {
    track_for_phase(phase, state, remembered)
        .and_then(|track| track.title.clone())
        .unwrap_or_else(|| phase.fallback_title().into())
}

/// The title the stage card's slot shows for a snapshot, deriving its phase.
pub(in crate::app) fn slot_title(state: &State, remembered: Option<&TrackInfo>) -> SharedString {
    let phase = match listening(state) {
        Listening::Stage(phase) => phase,
        Listening::Nothing => StagePhase::Ready,
        Listening::Setup => StagePhase::Initializing,
    };
    title_for_phase(phase, state, remembered).into()
}

impl PlayerApp {
    pub(super) fn stage_track(&self, phase: StagePhase) -> Option<&TrackInfo> {
        track_for_phase(phase, &self.state, self.last_track.as_ref())
    }

    pub(super) fn stage_title(&self, phase: StagePhase, theme: &Theme) -> (String, Hsla) {
        let muted = theme.muted_foreground;
        let title = title_for_phase(phase, &self.state, self.last_track.as_ref());
        let resting = match phase {
            StagePhase::Playing => self
                .frame
                .settle(self.state.track_id, muted, theme.foreground),
            _ => muted,
        };
        let color = self
            .frame
            .swap_color(self.state.track_id, theme.foreground, muted)
            .unwrap_or(resting);
        (title, color)
    }

    pub(super) fn stage_word(&self, phase: StagePhase, theme: &Theme) -> StageWord {
        let muted = theme.muted_foreground;
        let (dot, resting, color): (Hsla, String, Hsla) = match phase {
            StagePhase::Ready
            | StagePhase::Initializing
            | StagePhase::Preparing
            | StagePhase::Stopping
            | StagePhase::Leaving => (muted, phase.resting_word().into(), muted),
            StagePhase::Joining => (
                muted,
                self.state.setup.destination.as_ref().map_or_else(
                    || phase.resting_word().into(),
                    |destination| format!("Joining {}…", destination.channel_name),
                ),
                muted,
            ),
            StagePhase::Playing => {
                let accent = self.frame.settle(self.state.track_id, muted, theme.primary);
                (accent, phase.resting_word().into(), accent)
            }
            StagePhase::Paused => (
                style::tertiary(),
                phase.resting_word().into(),
                theme.foreground,
            ),
            StagePhase::Error => (theme.danger, phase.resting_word().into(), theme.danger),
        };
        let pulse = (phase == StagePhase::Playing)
            .then_some(self.frame.pulse)
            .flatten();
        let mark = phase.mark(dot, pulse);
        StageWord {
            mark,
            word: self.progress_status(&resting),
            color,
        }
    }
}
