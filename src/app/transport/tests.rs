use super::{Pending, control_copy, toggle_glyph};
use crate::player::{Phase, State};
use crate::queue::QueueItem;
use gpui_kit::assets::IconName as AudioIcon;

const SKIP: &str = "Skip to the next queued track. Repeat is bypassed.";

fn snapshot(phase: Phase, queued: usize) -> State {
    State {
        phase,
        queue: (0..queued as u64)
            .map(|id| QueueItem {
                id,
                url: format!("https://youtu.be/{id}"),
                title: Some("Song".into()),
                title_unavailable: false,
            })
            .collect(),
        ..State::default()
    }
}

#[test]
fn an_idle_queue_names_the_next_button_its_honest_start() {
    let copy = control_copy(&snapshot(Phase::Ready, 2), None, [false, true, false]);
    assert_eq!(copy.next_name, "Play queue");
    assert_eq!(copy.next_tip, "Start the first pending track");
    assert_eq!(copy.toggle_tip, "Playback hasn't started.");
    assert_eq!(copy.stop_tip, "Nothing is playing.");
}

#[test]
fn an_idle_empty_queue_explains_why_next_is_disabled() {
    let copy = control_copy(&snapshot(Phase::Ready, 0), None, [false, false, false]);
    assert_eq!(copy.next_name, "Play queue");
    assert_eq!(copy.next_tip, "Nothing is queued.");
}

#[test]
fn a_disabled_next_with_a_queue_waits_for_the_player() {
    let copy = control_copy(&snapshot(Phase::Playing, 1), None, [true, false, true]);
    assert_eq!(copy.next_name, SKIP);
    assert_eq!(copy.next_tip, "Waiting for the player to answer.");
}

#[test]
fn playing_and_paused_name_the_toggle_by_its_confirmed_phase() {
    let playing = control_copy(&snapshot(Phase::Playing, 1), None, [true, true, true]);
    assert_eq!(playing.next_name, SKIP);
    assert_eq!(playing.next_tip, SKIP);
    assert_eq!(playing.toggle_tip, "Pause");
    assert_eq!(playing.stop_tip, "Stop playback and keep the queue");
    let paused = control_copy(&snapshot(Phase::Paused, 1), None, [true, true, true]);
    assert_eq!(paused.toggle_tip, "Resume");
}

#[test]
fn pending_and_joining_explain_the_waiting_buttons() {
    let pending = control_copy(
        &snapshot(Phase::Playing, 1),
        Some(Pending::Stop),
        [false, false, false],
    );
    assert_eq!(pending.stop_tip, "Stopping is already on its way.");
    assert_eq!(pending.toggle_tip, "Waiting for the player to answer.");
    let joining = control_copy(&snapshot(Phase::Connecting, 1), None, [false, false, false]);
    assert_eq!(joining.toggle_tip, "Playback hasn't started.");
}

#[test]
fn only_a_confirmed_playing_phase_shows_the_pause_glyph() {
    assert_eq!(toggle_glyph(Phase::Playing), AudioIcon::Pause);
    for phase in [
        Phase::Ready,
        Phase::Initializing,
        Phase::Connecting,
        Phase::Resolving,
        Phase::Paused,
        Phase::Stopping,
        Phase::Disconnecting,
        Phase::Error,
    ] {
        assert_eq!(toggle_glyph(phase), AudioIcon::Play, "{phase:?}");
    }
}
