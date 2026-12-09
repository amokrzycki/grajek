//! Phase presentation: the title, mark and state word each snapshot phase confirms.
use gpui_kit::Hsla;
use gpui_kit::component::Theme;

use crate::media::TrackInfo;
use crate::style;

use super::super::PlayerApp;
use super::{StagePhase, StateMark};

impl PlayerApp {
    /// The metadata the snapshot can confirm for this phase; transitional phases only
    /// hold a track after extraction succeeded.
    pub(super) fn stage_track(&self, phase: StagePhase) -> Option<&TrackInfo> {
        match phase {
            StagePhase::Playing
            | StagePhase::Paused
            | StagePhase::Joining
            | StagePhase::Preparing => self.state.track.as_ref(),
            _ => None,
        }
    }

    pub(super) fn stage_title(&self, phase: StagePhase, theme: &Theme) -> (String, Hsla) {
        let muted = theme.muted_foreground;
        match phase {
            StagePhase::Ready => ("Ready to play".into(), muted),
            StagePhase::Initializing => ("Starting Grajek…".into(), muted),
            StagePhase::Joining | StagePhase::Preparing => {
                let fallback = if phase == StagePhase::Joining {
                    "Joining voice…"
                } else {
                    "Preparing your track…"
                };
                match self
                    .stage_track(phase)
                    .and_then(|track| track.title.clone())
                {
                    Some(title) => (title, muted),
                    None => (fallback.into(), muted),
                }
            }
            StagePhase::Playing => {
                let title = self
                    .state
                    .visible_track()
                    .and_then(|track| track.title.clone())
                    .unwrap_or_else(|| "Untitled track".into());
                let color = self
                    .frame
                    .settle(self.state.track_id, muted, theme.foreground);
                (title, color)
            }
            StagePhase::Paused => (
                self.state
                    .visible_track()
                    .and_then(|track| track.title.clone())
                    .unwrap_or_else(|| "Untitled track".into()),
                muted,
            ),
            StagePhase::Stopping => ("Stopping playback…".into(), muted),
            StagePhase::Leaving => ("Leaving voice…".into(), muted),
            StagePhase::Error => {
                match self
                    .last_track
                    .as_ref()
                    .and_then(|track| track.title.clone())
                {
                    Some(title) => (title, muted),
                    None => ("Playback stopped".into(), muted),
                }
            }
        }
    }

    pub(super) fn stage_word(&self, phase: StagePhase, theme: &Theme) -> (StateMark, String, Hsla) {
        let muted = theme.muted_foreground;
        let (mark, resting, color) = match phase {
            StagePhase::Ready => (StateMark::Dot(muted), "Ready to play".into(), muted),
            StagePhase::Initializing => (StateMark::Ellipsis, "Starting…".into(), muted),
            StagePhase::Joining => {
                let word = match self.state.setup.destination.as_ref() {
                    Some(destination) => format!("Joining {}…", destination.channel_name),
                    None => "Joining voice…".to_owned(),
                };
                (StateMark::Ellipsis, word, muted)
            }
            StagePhase::Preparing => (StateMark::Ellipsis, "Preparing…".into(), muted),
            StagePhase::Playing => {
                let color = self.frame.settle(self.state.track_id, muted, theme.primary);
                (StateMark::Dot(color), "Playing".into(), color)
            }
            StagePhase::Paused => (
                StateMark::Dot(style::tertiary()),
                "Paused".into(),
                theme.foreground,
            ),
            StagePhase::Stopping => (StateMark::Ellipsis, "Stopping…".into(), muted),
            StagePhase::Leaving => (StateMark::Ellipsis, "Leaving voice…".into(), muted),
            StagePhase::Error => (StateMark::Alert, "Error".into(), theme.danger),
        };
        let word = self.progress_status(&resting);
        (mark, word, color)
    }
}
