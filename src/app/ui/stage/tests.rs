//! The stage mapping and copy as pure functions over the controller snapshot.

use std::time::Duration;

use super::phase::remembered_track;
use super::{Listening, StagePhase, StateMark, listening};
use crate::app::fmt::{format_remaining, stage_clock};
use crate::app::transport::Pending;
use crate::media::TrackInfo;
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

fn track(title: &str) -> TrackInfo {
    TrackInfo {
        title: Some(title.into()),
        channel: Some("Channel".into()),
        duration: Some(Duration::from_secs(225)),
        seekable: true,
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
        (Phase::Disconnecting, Listening::Stage(StagePhase::Leaving)),
        (Phase::Error, Listening::Stage(StagePhase::Error)),
    ] {
        assert_eq!(listening(&snapshot(phase), None), expected);
        for pending in [
            Some(Pending::Play),
            Some(Pending::Next),
            Some(Pending::Stop),
        ] {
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
        ..empty
    };
    assert_eq!(
        listening(&queued, None),
        Listening::Stage(StagePhase::Ready)
    );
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

#[test]
fn every_phase_carries_its_title_word_and_mark() {
    let dot = crate::style::tertiary();
    for (phase, title, word, mark) in [
        (
            StagePhase::Ready,
            "Ready to play",
            "Ready to play",
            StateMark::Dot(dot),
        ),
        (
            StagePhase::Initializing,
            "Starting Grajek…",
            "Starting…",
            StateMark::Ellipsis,
        ),
        (
            StagePhase::Joining,
            "Joining voice…",
            "Joining voice…",
            StateMark::Ellipsis,
        ),
        (
            StagePhase::Preparing,
            "Preparing your track…",
            "Preparing…",
            StateMark::Ellipsis,
        ),
        (
            StagePhase::Playing,
            "Untitled track",
            "Playing",
            StateMark::Dot(dot),
        ),
        (
            StagePhase::Paused,
            "Untitled track",
            "Paused",
            StateMark::Dot(dot),
        ),
        (
            StagePhase::Stopping,
            "Stopping playback…",
            "Stopping…",
            StateMark::Ellipsis,
        ),
        (
            StagePhase::Leaving,
            "Leaving voice…",
            "Leaving voice…",
            StateMark::Ellipsis,
        ),
        (
            StagePhase::Error,
            "Playback stopped",
            "Error",
            StateMark::Alert,
        ),
    ] {
        assert_eq!(phase.fallback_title(), title, "{phase:?}");
        assert_eq!(phase.resting_word(), word, "{phase:?}");
        assert_eq!(phase.mark(dot), mark, "{phase:?}");
    }
}

#[test]
fn the_times_row_counts_minutes_without_a_leading_zero() {
    assert_eq!(stage_clock(Duration::ZERO), "0:00");
    assert_eq!(stage_clock(Duration::from_millis(59_999)), "0:59");
    assert_eq!(stage_clock(Duration::from_secs(84)), "1:24");
    assert_eq!(stage_clock(Duration::from_secs(75 * 60 + 3)), "75:03");
    assert_eq!(
        format_remaining(Duration::from_secs(84), Duration::from_secs(225)),
        "\u{2212}2:21"
    );
}

#[test]
fn closing_phases_keep_the_last_confirmed_track() {
    let confirmed = track("Confirmed title");
    let mut playing_state = snapshot(Phase::Playing);
    playing_state.track = Some(confirmed.clone());
    let stopping = snapshot(Phase::Stopping);

    assert_eq!(
        remembered_track(None, &playing_state, &stopping).as_ref(),
        Some(&confirmed),
        "the old snapshot's visible track becomes the remembered one"
    );
    assert_eq!(
        remembered_track(Some(&confirmed), &stopping, &snapshot(Phase::Error)).as_ref(),
        Some(&confirmed),
        "an unrelated snapshot keeps the remembered track"
    );
    assert_eq!(
        remembered_track(Some(&confirmed), &stopping, &snapshot(Phase::Initializing)),
        None,
        "a fresh start forgets it"
    );
    assert_eq!(
        remembered_track(Some(&confirmed), &stopping, &snapshot(Phase::Ready)),
        None,
        "going idle forgets it"
    );
}
