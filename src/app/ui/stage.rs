//! The stage card: the current track as the hero, its confirmed phase, and the idle panels.

mod card;
mod phase;
mod setup;
#[cfg(test)]
mod tests;

pub(in crate::app) use phase::remembered_track;

use crate::player::{Phase, State};
use gpui_kit::{
    AnyElement, Context, Hsla, InteractiveElement, IntoElement, ParentElement, Pixels, Styled,
    TestSupportExt, Window, div, px,
};

use super::super::PlayerApp;

const ROUTE_ROW: Pixels = px(24.);
const CHANNEL_ROW: Pixels = px(18.);
/// The kit slider's 24 px hit area plus its reserved 1 px focus boundary.
const SEEK_ROW: Pixels = px(26.);
const TIMES_ROW: Pixels = px(18.);
const TITLE_GAP: Pixels = px(10.);
const ROW_GAP: Pixels = px(2.);
const SLOT_GAP: Pixels = px(6.);
const WORD_GAP: Pixels = px(6.);

/// The controller phase as the stage card presents it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum StagePhase {
    /// Idle with a pending queue: the ready card.
    Ready,
    Initializing,
    Joining,
    Preparing,
    Playing,
    Paused,
    Stopping,
    Leaving,
    Error,
}

/// The listening surface under the header; `Nothing` leaves the composer to lead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum Listening {
    Nothing,
    Setup,
    Stage(StagePhase),
}

/// The mark beside the state word in the times row. The dot is decorative: the
/// word carries the state, so the mark is hidden from accessibility.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum StateMark {
    Dot {
        color: Hsla,
        opacity: f32,
        size: Pixels,
    },
    Ellipsis,
    Alert,
}

/// The card follows the confirmed snapshot alone; an accepted request never invents a phase.
pub(in crate::app) fn listening(state: &State) -> Listening {
    if !state.available
        && state.visible_track().is_none()
        && matches!(state.phase, Phase::Ready | Phase::Error)
    {
        return Listening::Setup;
    }
    let phase = match state.phase {
        Phase::Ready => {
            return if state.queue.is_empty() {
                Listening::Nothing
            } else {
                Listening::Stage(StagePhase::Ready)
            };
        }
        Phase::Initializing => StagePhase::Initializing,
        Phase::Connecting => StagePhase::Joining,
        Phase::Resolving => StagePhase::Preparing,
        Phase::Playing => StagePhase::Playing,
        Phase::Paused => StagePhase::Paused,
        Phase::Stopping => StagePhase::Stopping,
        Phase::Disconnecting => StagePhase::Leaving,
        Phase::Error => StagePhase::Error,
    };
    Listening::Stage(phase)
}

impl PlayerApp {
    pub(in crate::app) fn listening(&self) -> Listening {
        listening(&self.state)
    }

    pub(in crate::app) fn listening_surface(
        &self,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        match self.listening() {
            Listening::Nothing => self.error_only(cx),
            Listening::Setup => Some(self.setup_panel(window, cx)),
            Listening::Stage(phase) => Some(self.stage_region(phase, window, cx)),
        }
    }

    fn error_only(&self, cx: &Context<Self>) -> Option<AnyElement> {
        self.error(cx).map(|callout| {
            div()
                .id("idle-player")
                .flex()
                .flex_none()
                .flex_col()
                .child(callout)
                .test_support()
                .into_any_element()
        })
    }

    fn stage_region(&self, phase: StagePhase, window: &Window, cx: &Context<Self>) -> AnyElement {
        let card = match phase {
            StagePhase::Ready => self
                .ready_card(window, cx)
                .test_support()
                .into_any_element(),
            StagePhase::Initializing
            | StagePhase::Joining
            | StagePhase::Preparing
            | StagePhase::Playing
            | StagePhase::Paused
            | StagePhase::Stopping
            | StagePhase::Leaving
            | StagePhase::Error => self
                .stage_card(phase, window, cx)
                .test_support()
                .into_any_element(),
        };
        div()
            .id(if phase == StagePhase::Ready {
                "idle-player"
            } else {
                "active-player"
            })
            .track_focus(&self.controls_focus)
            .tab_stop(false)
            .flex()
            .flex_none()
            .flex_col()
            .child(card)
            .children(self.error(cx))
            .test_support()
            .into_any_element()
    }
}
