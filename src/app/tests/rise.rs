//! S2 spike (issue #31): the confirmed Up next row title rises into the title slot.
use super::*;
use crate::player::Phase;
use std::time::Duration;

fn rise_state(track_id: u64, title: &str, queued: u64) -> State {
    State {
        track_id,
        track: playing(Phase::Playing, Some(title), 0).track,
        queue: (11..11 + queued).map(queue_item).collect(),
        ..state(Phase::Playing)
    }
}

fn playing_with_queue() -> State {
    State {
        track_id: 1,
        track: playing(Phase::Playing, Some("Now playing"), 30).track,
        queue: (10..13).map(queue_item).collect(),
        ..state(Phase::Playing)
    }
}

fn settle(cx: &mut TestAppContext, window: AnyWindowHandle, next: State, states: &Snapshots) {
    states.send_replace(next);
    cx.run_until_parked();
    act(cx, window, |window, cx| {
        window.render_frame(cx);
    });
}

#[gpui_kit::test]
#[expect(
    clippy::expect_used,
    reason = "GPUI's test macro requires a unit-returning callback; window access must fail the test"
)]
fn the_confirmed_row_title_rises_monotonically_into_the_title_slot(cx: &mut TestAppContext) {
    let (window, _view, _received, states) = open(cx, playing_with_queue());
    let slot = bounds(cx, window, "title").origin.y;
    settle(cx, window, rise_state(10, "Queued 10", 2), &states);
    assert!(
        present(cx, window, "rise-overlay"),
        "the confirmed row title is flying"
    );
    let mut samples = Vec::new();
    for _ in 0..40 {
        let overlay = cx
            .update_window(window, |_, window, cx| {
                window.render_frame(cx);
                window.try_find("rise-overlay").map(|snapshot| {
                    let origin = snapshot.bounds().origin;
                    origin.y
                })
            })
            .expect("test window should render");
        match overlay {
            Some(y) => samples.push(y),
            None => break,
        }
        cx.executor().advance_clock(Duration::from_millis(40));
        requested(cx, window);
    }
    assert!(
        samples.len() >= 4,
        "the flight spans several frames, not a jump"
    );
    assert!(
        samples[0] > slot + px(120.),
        "the flight starts visibly below the slot"
    );
    assert!(
        samples.windows(2).all(|pair| pair[1] <= pair[0]),
        "the rise is monotonic: no overshoot or bounce"
    );
    assert!(
        (samples[samples.len() - 1] - slot).abs() <= px(4.),
        "the last visible frame sits in the slot"
    );
    assert!(
        !present(cx, window, "rise-overlay"),
        "a settled rise hands the slot back to the real title"
    );
    assert_eq!(
        text(cx, window, "title"),
        "Queued 10",
        "the slot shows the confirmed track"
    );
    requested(cx, window);
    drawn(cx, window);
    assert_eq!(
        requested(cx, window),
        0,
        "a settled rise requests no further frame"
    );
}

#[gpui_kit::test]
#[expect(
    clippy::expect_used,
    reason = "GPUI's test macro requires a unit-returning callback; window access must fail the test"
)]
fn a_second_confirmation_mid_flight_redirects_the_overlay(cx: &mut TestAppContext) {
    let (window, _view, _received, states) = open(cx, playing_with_queue());
    settle(cx, window, rise_state(10, "Queued 10", 2), &states);
    assert!(present(cx, window, "rise-overlay"));
    cx.executor().advance_clock(Duration::from_millis(80));
    requested(cx, window);
    settle(cx, window, rise_state(11, "Queued 11", 1), &states);
    assert!(
        present(cx, window, "rise-overlay"),
        "the successor title takes over the flight"
    );
    let slot = bounds(cx, window, "title").origin.y;
    let mut samples = Vec::new();
    for _ in 0..40 {
        let overlay = cx
            .update_window(window, |_, window, cx| {
                window.render_frame(cx);
                window.try_find("rise-overlay").map(|snapshot| {
                    let origin = snapshot.bounds().origin;
                    origin.y
                })
            })
            .expect("test window should render");
        match overlay {
            Some(y) => samples.push(y),
            None => break,
        }
        cx.executor().advance_clock(Duration::from_millis(40));
        requested(cx, window);
    }
    assert!(samples[0] > slot + px(120.), "a fresh flight from the row");
    assert!(
        samples.windows(2).all(|pair| pair[1] <= pair[0]),
        "the redirected flight stays monotonic"
    );
    assert!(!present(cx, window, "rise-overlay"));
    assert_eq!(text(cx, window, "title"), "Queued 11");
}

#[gpui_kit::test]
fn reduced_motion_shows_the_confirmed_title_without_a_flight(cx: &mut TestAppContext) {
    let (window, _view, _received, states) = open(cx, playing_with_queue());
    cx.update(|cx| cx.set_reduce_motion(true));
    settle(cx, window, rise_state(10, "Queued 10", 2), &states);
    assert!(
        !present(cx, window, "rise-overlay"),
        "nothing flies under reduced motion"
    );
    assert_eq!(text(cx, window, "title"), "Queued 10");
    requested(cx, window);
    drawn(cx, window);
    assert_eq!(requested(cx, window), 0);
}

#[gpui_kit::test]
fn a_lost_track_mid_flight_drops_the_overlay(cx: &mut TestAppContext) {
    let (window, _view, _received, states) = open(cx, playing_with_queue());
    settle(cx, window, rise_state(10, "Queued 10", 2), &states);
    assert!(present(cx, window, "rise-overlay"));
    let mut gone = state(Phase::Disconnecting);
    gone.queue = (11..13).map(queue_item).collect();
    settle(cx, window, gone, &states);
    assert!(
        !present(cx, window, "rise-overlay"),
        "a track that never confirmed leaves no ghost"
    );
}
