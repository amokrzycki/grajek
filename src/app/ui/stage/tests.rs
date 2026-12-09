//! The stage mapping and copy as pure functions over the controller snapshot.

use super::{Listening, StagePhase, listening};
use crate::app::transport::Pending;
use crate::player::{Phase, State};
use crate::queue::QueueItem;

fn snapshot(phase: Phase) -> State {
    State {
        phase,
        available: true,
        ..State::default()
    }
}

fn queued_item() -> QueueItem {
    QueueItem {
        id: 1,
        url: "https://www.youtube.com/watch?v=kJQP7kiw5Fk".into(),
        title: Some("Pending track".into()),
        title_unavailable: false,
    }
}

#[test]
fn every_phase_maps_to_its_card_and_a_pending_request_invents_nothing() {
    for (phase, expected) in [
        (
            Phase::Initializing,
            Listening::Stage(StagePhase::Initializing),
        ),
        (Phase::Connecting, Listening::Stage(StagePhase::Joining)),
        (Phase::Resolving, Listening::Stage(StagePhase::Preparing)),
        (Phase::Playing, Listening::Stage(StagePhase::Playing)),
        (Phase::Paused, Listening::Stage(StagePhase::Paused)),
        (Phase::Stopping, Listening::Stage(StagePhase::Stopping)),
        (
            Phase::Disconnecting,
            Listening::Stage(StagePhase::Leaving),
        ),
        (Phase::Error, Listening::Stage(StagePhase::Error)),
    ] {
        assert_eq!(listening(&snapshot(phase), None), expected);
        for pending in [Some(Pending::Play), Some(Pending::Next), Some(Pending::Stop)] {
            assert_eq!(listening(&snapshot(phase), pending), expected, "{phase:?}");
        }
    }
}

#[test]
fn idle_ready_shows_nothing_or_the_ready_card() {
    let empty = snapshot(Phase::Ready);
    assert_eq!(listening(&empty, None), Listening::Nothing);
    assert_eq!(listening(&empty, Some(Pending::Play)), Listening::Nothing);
    let queued = State {
        queue: vec![queued_item()],
        ..empty.clone()
    };
    assert_eq!(listening(&queued, None), Listening::Stage(StagePhase::Ready));
    assert_eq!(
        listening(&queued, Some(Pending::Next)),
        Listening::Stage(StagePhase::Ready)
    );
}

#[test]
fn an_unavailable_controller_with_nothing_confirmed_shows_setup() {
    for phase in [Phase::Ready, Phase::Error] {
        let state = State {
            available: false,
            ..snapshot(phase)
        };
        assert_eq!(listening(&state, None), Listening::Setup);
    }
}
