use super::support::{frame, tab_until, wheel_at};
use super::*;
use crate::app::motion::{CALLOUT, MARK, MENU_FADE, RISE, RiseLook, SAVED_SETTLE, STATUS};
use crate::app::motion::{Frame, REST_SIZE, SHIFT_WAIT, SwapWay};
use crate::favorites::{FavoriteEntry, FavoriteResult};
use crate::player::Placement;
use gpui_kit::component::ActiveTheme as _;

const CANONICAL: &str = "https://www.youtube.com/watch?v=aqz-KE-bpKQ";

fn brass(cx: &TestAppContext) -> gpui_kit::Hsla {
    cx.update(|cx| cx.theme().primary)
}

fn arriving(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    view: &Entity<PlayerApp>,
    id: u64,
) -> bool {
    let (muted, rest) = colours(cx);
    frame(cx, window, view).settle(id, muted, rest) == muted
}

fn has_mark(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    view: &Entity<PlayerApp>,
    id: u64,
) -> bool {
    frame(cx, window, view).wash(id, brass(cx)).is_some()
}

fn resting(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PlayerApp>) -> bool {
    frame(cx, window, view) == Frame::default()
}

fn assert_slot_shows(cx: &mut TestAppContext, window: AnyWindowHandle, title: &str) {
    assert_eq!(
        text(cx, window, "title"),
        title,
        "the slot paints its title at full opacity"
    );
    assert!(
        !present(cx, window, "rise-overlay"),
        "no flight overlay covers the slot"
    );
}

fn settle_state(cx: &mut TestAppContext, window: AnyWindowHandle, next: State, states: &Snapshots) {
    states.send_replace(next);
    cx.run_until_parked();
    act(cx, window, |window, cx| {
        window.render_frame(cx);
    });
}

fn track(phase: Phase, id: u64, seconds: u64) -> State {
    State {
        track_id: id,
        ..playing(phase, Some("Song"), seconds)
    }
}

fn colours(cx: &TestAppContext) -> (gpui_kit::Hsla, gpui_kit::Hsla) {
    cx.update(|cx| {
        let theme = cx.theme();
        (theme.muted_foreground, theme.foreground)
    })
}

fn wheel(cx: &mut TestAppContext, window: AnyWindowHandle, delta: f32) {
    let center = bounds(cx, window, "queue-list").center();
    wheel_at(cx, window, center, delta);
}

#[gpui_kit::test]
fn arrival_follows_the_confirmed_track_and_ends(cx: &mut TestAppContext) {
    let (window, view, _received, states) = open(cx, state(Phase::Ready));
    assert!(resting(cx, window, &view), "a quiet player has no pulse");
    settle_state(
        cx,
        window,
        State {
            phase: Phase::Resolving,
            track_id: 1,
            ..state(Phase::Resolving)
        },
        &states,
    );
    assert!(resting(cx, window, &view), "preparing is not arrival");
    settle_state(cx, window, track(Phase::Playing, 1, 0), &states);
    assert!(arriving(cx, window, &view, 1));
    let (muted, rest) = colours(cx);
    let first = frame(cx, window, &view);
    assert_eq!(
        first.settle(1, muted, rest),
        muted,
        "starts at the transition colour"
    );
    assert_eq!(
        first.settle(2, muted, rest),
        rest,
        "another track is never tinted"
    );
    cx.executor().advance_clock(Duration::from_millis(100));
    let middle = frame(cx, window, &view).settle(1, muted, rest);
    assert!(middle != muted && middle != rest, "mid-pulse is a blend");
    cx.executor().advance_clock(RISE);
    assert_eq!(
        frame(cx, window, &view),
        Frame::default(),
        "finished means resting"
    );
    assert!(resting(cx, window, &view), "finished pulses are dropped");
    settle_state(
        cx,
        window,
        State {
            queue: with_lists(Phase::Ready, 2, 0).queue,
            ..track(Phase::Playing, 1, 5)
        },
        &states,
    );
    settle_state(cx, window, track(Phase::Paused, 1, 5), &states);
    settle_state(
        cx,
        window,
        State {
            queue: with_lists(Phase::Ready, 2, 0).queue,
            ..track(Phase::Playing, 1, 5)
        },
        &states,
    );
    assert!(
        !arriving(cx, window, &view, 1),
        "a tick or Pause/Resume of the same track never replays the arrival"
    );
}

#[gpui_kit::test]
#[expect(
    clippy::expect_used,
    reason = "a missing swap must fail the unit-returning GPUI test"
)]
fn a_confirmed_pause_resume_swaps_the_accent_icon_and_the_stage_colours(cx: &mut TestAppContext) {
    let (window, view, _received, states) = open(cx, track(Phase::Playing, 1, 5));
    assert!(frame(cx, window, &view).swap.is_none(), "no swap rests");
    settle_state(cx, window, track(Phase::Paused, 1, 5), &states);
    let swap = frame(cx, window, &view)
        .swap
        .expect("the confirmed Pause swaps");
    assert_eq!(swap.track_id, 1);
    assert_eq!(swap.way, SwapWay::Pausing);
    assert_eq!(swap.scale, 0.8, "the icon springs from 0.8");
    assert_eq!(swap.color, 0.0, "the colours start at the rest");
    let (muted, rest) = colours(cx);
    assert!(
        frame(cx, window, &view)
            .swap_color(1, rest, muted)
            .is_some(),
        "this track's title blends"
    );
    assert!(
        frame(cx, window, &view)
            .swap_color(2, rest, muted)
            .is_none(),
        "another track's title rests"
    );
    cx.executor().advance_clock(Duration::from_millis(500));
    assert!(
        frame(cx, window, &view).swap.is_none(),
        "the swap settles and requests no frame"
    );
    settle_state(
        cx,
        window,
        State {
            queue: with_lists(Phase::Ready, 2, 0).queue,
            ..track(Phase::Playing, 1, 5)
        },
        &states,
    );
    let resumed = frame(cx, window, &view)
        .swap
        .expect("the confirmed Resume swaps back");
    assert_eq!(resumed.way, SwapWay::Resuming);
}

#[gpui_kit::test]
#[expect(
    clippy::expect_used,
    reason = "a missing pulse must fail the unit-returning GPUI test"
)]
fn the_playing_dot_advances_only_while_the_position_moves(cx: &mut TestAppContext) {
    let (window, view, _received, states) = open(cx, track(Phase::Playing, 1, 0));
    assert!(
        frame(cx, window, &view).pulse.is_none(),
        "no position read has advanced yet"
    );
    settle_state(cx, window, track(Phase::Playing, 1, 1), &states);
    let sample = frame(cx, window, &view)
        .pulse
        .expect("an advancing position pulses");
    assert_eq!(sample.opacity, 1.);
    assert_eq!(sample.size, REST_SIZE);
    settle_state(cx, window, track(Phase::Paused, 1, 1), &states);
    assert!(
        frame(cx, window, &view).pulse.is_none(),
        "pausing rests the dot"
    );
}

#[gpui_kit::test]
fn a_new_identity_replaces_and_stop_discards_the_pulse(cx: &mut TestAppContext) {
    let (window, view, _received, states) = open(cx, track(Phase::Playing, 1, 0));
    assert!(
        resting(cx, window, &view),
        "an already playing window does not pulse"
    );
    settle_state(
        cx,
        window,
        State {
            volume: 55,
            ..track(Phase::Playing, 1, 5)
        },
        &states,
    );
    assert!(!arriving(cx, window, &view, 1), "volume has no pulse");
    settle_state(cx, window, track(Phase::Playing, 2, 0), &states);
    assert!(arriving(cx, window, &view, 2));
    settle_state(cx, window, track(Phase::Playing, 3, 0), &states);
    assert!(
        arriving(cx, window, &view, 3) && !arriving(cx, window, &view, 2),
        "one slot: the newest replaces the running pulse"
    );
    settle_state(cx, window, state(Phase::Ready), &states);
    cx.executor().advance_clock(MENU_FADE);
    settle_state(
        cx,
        window,
        State {
            volume: 30,
            ..state(Phase::Ready)
        },
        &states,
    );
    assert!(resting(cx, window, &view), "Stop or cancel discards it");
    assert_eq!(frame(cx, window, &view), Frame::default());
}

#[gpui_kit::test]
fn settings_round_trip_never_replays_a_finished_pulse(cx: &mut TestAppContext) {
    let (window, view, _received, states) = open(cx, state(Phase::Ready));
    settle_state(cx, window, track(Phase::Playing, 1, 0), &states);
    assert!(arriving(cx, window, &view, 1));
    cx.executor().advance_clock(RISE);
    assert_eq!(frame(cx, window, &view), Frame::default());
    for open in [true, false] {
        cx.update(|cx| {
            view.update(cx, |app, cx| {
                app.settings_open = open;
                cx.notify();
            });
        });
        act(cx, window, |window, cx| {
            window.render_frame(cx);
        });
    }
    cx.executor().advance_clock(RISE);
    assert!(resting(cx, window, &view));
}

#[gpui_kit::test]
fn reduced_motion_skips_every_movement_pulse(cx: &mut TestAppContext) {
    let (window, view, _received, states) = open(cx, with_lists(Phase::Ready, 2, 0));
    cx.update(|cx| cx.set_reduce_motion(true));
    let mut rotating = track(Phase::Playing, 1, 0);
    rotating.queue = with_lists(Phase::Ready, 2, 0).queue;
    settle_state(cx, window, rotating, &states);
    let rising = frame(cx, window, &view);
    assert!(
        rising
            .rise
            .is_some_and(|rise| matches!(rise.look, RiseLook::Crossfade { .. })),
        "the title crossfades in the slot"
    );
    assert!(
        rising.gap.is_none(),
        "the list closes the gap without a pulse"
    );
    assert!(rising.pulse.is_none(), "the dot rests");
    assert!(rising.swap.is_none(), "the swap rests");
    cx.executor().advance_clock(MENU_FADE);
    settle_state(cx, window, track(Phase::Paused, 1, 5), &states);
    assert!(
        frame(cx, window, &view).swap.is_none(),
        "a confirmed pause swaps nothing under reduced motion"
    );
    settle_state(cx, window, track(Phase::Playing, 1, 5), &states);
    assert!(
        frame(cx, window, &view).swap.is_none(),
        "a confirmed resume swaps nothing under reduced motion"
    );
    let mut counted = track(Phase::Playing, 1, 5);
    counted.queue = with_lists(Phase::Ready, 2, 0).queue;
    counted.listeners = Some(3);
    settle_state(cx, window, counted.clone(), &states);
    assert!(
        frame(cx, window, &view).listeners().is_none(),
        "a confirmed count swaps digits without a crossfade"
    );
    show(cx, &view, Section::History);
    let pill = bounds(cx, window, "sections-pill");
    let tab = bounds(cx, window, ("section-tab", 1_u64));
    assert_eq!(
        pill.left(),
        tab.left(),
        "the active tab background lands at once under reduced motion"
    );
    settle_state(
        cx,
        window,
        State {
            volume: 30,
            ..counted
        },
        &states,
    );
    assert!(
        resting(cx, window, &view),
        "an unrelated snapshot under reduced motion leaves nothing running"
    );
    settle_state(
        cx,
        window,
        State {
            error: Some("Connection lost.".into()),
            ..state(Phase::Error)
        },
        &states,
    );
    assert_eq!(
        frame(cx, window, &view).error_fade(),
        None,
        "the error callout appears without a fade"
    );
}

#[gpui_kit::test]
fn reduced_motion_renders_confirmations_without_movement(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let initial = with_lists(Phase::Ready, 3, 0);
    let (window, view, mut received, states) = open(cx, initial.clone());
    act(cx, window, |window, cx| {
        window.click("url", cx);
        window.input(CANONICAL, cx);
        window.press("ctrl-enter", cx);
    });
    assert!(received.try_recv().is_ok());
    let mut acknowledged = initial;
    acknowledged.queue.push(entry(99, CANONICAL, "Aqua"));
    settle_state(
        cx,
        window,
        answered(acknowledged.clone(), 1, Some(99)),
        &states,
    );
    let confirmed = frame(cx, window, &view);
    assert!(
        confirmed
            .status_enter()
            .is_some_and(|enter| enter.offset == 0.),
        "the status capsule fades in without sliding"
    );
    assert!(
        !has_mark(cx, window, &view, 99),
        "the added row shows no wash under reduced motion"
    );
    tab_until(cx, window, ("queue-more", 10_u64));
    act(cx, window, |window, cx| window.press("alt-down", cx));
    assert!(received.try_recv().is_ok());
    let mut moved = with_lists(Phase::Ready, 3, 0);
    moved.queue.swap(0, 1);
    settle_state(cx, window, moved, &states);
    assert!(
        !has_mark(cx, window, &view, 10),
        "the moved row shows no wash under reduced motion"
    );
    let mut playing = playing(Phase::Playing, Some("Aqua"), 5);
    playing.current_url = Some(CANONICAL.into());
    playing.queue = acknowledged.queue;
    settle_state(cx, window, playing.clone(), &states);
    cx.executor().advance_clock(MENU_FADE);
    click(cx, window, "now-playing-favorite");
    assert!(matches!(
        received.try_recv(),
        Ok(Command::SetFavorite { url, saved: true, .. }) if url == CANONICAL
    ));
    let mut saved = playing;
    saved.favorites = vec![FavoriteEntry {
        url: CANONICAL.into(),
        title: Some("Aqua".into()),
        channel: None,
        duration_secs: Some(225),
        live: false,
    }];
    saved.favorite_result = Some(FavoriteResult {
        request_id: 2,
        url: CANONICAL.into(),
        saved: true,
        result: Ok(()),
    });
    settle_state(cx, window, saved, &states);
    let (muted, brass) = cx.update(|cx| {
        let theme = cx.theme();
        (theme.muted_foreground, theme.primary)
    });
    assert_eq!(
        frame(cx, window, &view).saved(CANONICAL, muted, brass),
        brass,
        "the saved heart settles to its colour at once, with no scale pulse"
    );
    assert_eq!(
        frame(cx, window, &view).saved_scale(CANONICAL),
        1.,
        "the heart icon never scales under reduced motion"
    );
}

#[gpui_kit::test]
fn the_tab_pill_starts_only_on_a_tab_change_and_never_replays(cx: &mut TestAppContext) {
    let (window, view, _received, _states) = open(cx, with_lists(Phase::Ready, 2, 0));
    let queue_tab = bounds(cx, window, ("section-tab", 0_u64));
    assert_eq!(
        bounds(cx, window, "sections-pill").left(),
        queue_tab.left(),
        "the pill rests under the active segment"
    );
    show(cx, &view, Section::History);
    let history_tab = bounds(cx, window, ("section-tab", 1_u64));
    let travelling = bounds(cx, window, "sections-pill");
    assert!(
        travelling.left() != history_tab.left(),
        "only the tab change starts the pill's travel"
    );
    cx.executor().advance_clock(Duration::from_secs(1));
    assert_eq!(
        bounds(cx, window, "sections-pill").left(),
        history_tab.left(),
        "the pill settles under the newly active segment"
    );
    cx.update(|cx| {
        view.update(cx, |_, cx| cx.notify());
    });
    act(cx, window, |window, cx| {
        window.render_frame(cx);
    });
    assert_eq!(
        bounds(cx, window, "sections-pill").left(),
        history_tab.left(),
        "a re-render without a tab change never replays the pill"
    );
}

#[gpui_kit::test]
fn a_queue_move_is_marked_only_when_the_controller_confirms_it(cx: &mut TestAppContext) {
    let (window, view, mut received, states) = open(cx, with_lists(Phase::Ready, 3, 0));
    tab_until(cx, window, ("queue-more", 10_u64));
    act(cx, window, |window, cx| window.press("alt-down", cx));
    assert!(matches!(
        received.try_recv(),
        Ok(Command::Shift { id: 10, up: false })
    ));
    assert!(
        !has_mark(cx, window, &view, 10),
        "asking is not a confirmation"
    );
    settle_state(
        cx,
        window,
        State {
            position: Duration::from_secs(1),
            ..with_lists(Phase::Ready, 3, 0)
        },
        &states,
    );
    assert!(
        !has_mark(cx, window, &view, 10),
        "an unrelated tick neither marks nor forgets the request"
    );
    let mut moved = with_lists(Phase::Ready, 3, 0);
    moved.queue.swap(0, 1);
    settle_state(cx, window, moved, &states);
    assert!(has_mark(cx, window, &view, 10));
    let brass = cx.update(|cx| cx.theme().primary);
    assert!(frame(cx, window, &view).wash(10, brass).is_some());
    cx.executor().advance_clock(MARK);
    assert_eq!(frame(cx, window, &view), Frame::default());
}

#[gpui_kit::test]
fn an_unanswered_move_request_expires_instead_of_marking_a_later_rotation(cx: &mut TestAppContext) {
    let (window, view, mut received, states) = open(cx, with_lists(Phase::Ready, 3, 0));
    tab_until(cx, window, ("queue-more", 10_u64));
    act(cx, window, |window, cx| window.press("alt-down", cx));
    assert!(received.try_recv().is_ok());
    cx.executor().advance_clock(SHIFT_WAIT);
    settle_state(cx, window, with_lists(Phase::Ready, 3, 0), &states);
    let mut rotated = with_lists(Phase::Ready, 3, 0);
    rotated.queue.rotate_left(1);
    settle_state(cx, window, rotated, &states);
    assert!(
        !has_mark(cx, window, &view, 10),
        "a later rotation is not the user's move"
    );
}

#[gpui_kit::test]
fn an_expired_move_request_is_dropped_before_any_later_reordering(cx: &mut TestAppContext) {
    let (window, view, mut received, states) = open(cx, with_lists(Phase::Ready, 3, 0));
    tab_until(cx, window, ("queue-more", 10_u64));
    act(cx, window, |window, cx| window.press("alt-down", cx));
    assert!(received.try_recv().is_ok());
    cx.executor().advance_clock(SHIFT_WAIT);
    let mut rotated = with_lists(Phase::Ready, 3, 0);
    rotated.queue.rotate_left(1);
    settle_state(cx, window, rotated, &states);
    assert!(
        !has_mark(cx, window, &view, 10),
        "the first snapshot after expiry is dropped, not marked"
    );
    act(cx, window, |window, cx| window.press("alt-up", cx));
    assert!(matches!(
        received.try_recv(),
        Ok(Command::Shift { id: 10, up: true })
    ));
    let mut moved = with_lists(Phase::Ready, 3, 0);
    moved.queue.swap(1, 2);
    settle_state(cx, window, moved, &states);
    assert!(
        has_mark(cx, window, &view, 10),
        "a request answered within the window still marks"
    );
}

#[gpui_kit::test]
fn a_confirmed_add_is_marked_and_removal_discards_the_mark(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 2, 0);
    let (window, view, mut received, states) = open(cx, initial.clone());
    act(cx, window, |window, cx| {
        window.click("url", cx);
        window.input(CANONICAL, cx);
        window.press("ctrl-enter", cx);
    });
    assert!(matches!(
        received.try_recv(),
        Ok(Command::EnqueueRequest { id: 1, .. })
    ));
    assert!(
        !has_mark(cx, window, &view, 99),
        "nothing before the controller answers"
    );
    let mut acknowledged = initial;
    acknowledged.queue.push(entry(99, CANONICAL, "Aqua"));
    settle_state(
        cx,
        window,
        answered(acknowledged.clone(), 1, Some(99)),
        &states,
    );
    assert!(has_mark(cx, window, &view, 99));
    acknowledged.queue.pop();
    settle_state(cx, window, acknowledged, &states);
    assert!(
        !has_mark(cx, window, &view, 99),
        "a removed entry cannot stay marked"
    );
}

#[gpui_kit::test]
fn queue_next_move_to_next_and_a_favorite_insert_are_marked_on_acknowledgement(
    cx: &mut TestAppContext,
) {
    let initial = with_lists(Phase::Ready, 2, 0);
    let (window, view, mut received, states) = open(cx, initial.clone());
    act(cx, window, |window, cx| {
        window.click("url", cx);
        window.input("https://youtu.be/aqz-KE-bpKQ", cx);
    });
    click(cx, window, "enqueue-next");
    assert!(matches!(
        received.try_recv(),
        Ok(Command::EnqueueRequest {
            id: 1,
            placement: Placement::Next,
            ..
        })
    ));
    let mut acknowledged = initial;
    acknowledged.queue.insert(0, entry(99, CANONICAL, "Aqua"));
    settle_state(cx, window, answered(acknowledged, 1, Some(99)), &states);
    assert!(has_mark(cx, window, &view, 99));

    click(cx, window, ("queue-next", 11_u64));
    assert!(matches!(
        received.try_recv(),
        Ok(Command::MoveToNext {
            request_id: 2,
            id: 11
        })
    ));
    let mut moved = with_lists(Phase::Ready, 2, 0);
    let shifted = moved.queue.remove(1);
    moved.queue.insert(0, shifted);
    settle_state(cx, window, answered(moved, 2, Some(11)), &states);
    assert!(has_mark(cx, window, &view, 11));

    let mut with_favorite = state(Phase::Ready);
    with_favorite.favorites = vec![FavoriteEntry {
        url: CANONICAL.into(),
        title: Some("Aqua".into()),
        channel: None,
        duration_secs: None,
        live: false,
    }];
    settle_state(cx, window, with_favorite.clone(), &states);
    show(cx, &view, Section::Favorites);
    click(cx, window, format!("favorite-next:{CANONICAL}"));
    assert!(matches!(
        received.try_recv(),
        Ok(Command::EnqueueRequest { id: 3, value, placement: Placement::Next }) if value == CANONICAL
    ));
    let mut inserted = with_favorite;
    inserted.queue.insert(0, entry(77, CANONICAL, "Aqua"));
    settle_state(cx, window, answered(inserted, 3, Some(77)), &states);
    assert!(has_mark(cx, window, &view, 77));
}

#[gpui_kit::test]
fn the_mark_does_not_refire_on_unrelated_snapshots(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 2, 0);
    let (window, view, mut received, states) = open(cx, initial.clone());
    act(cx, window, |window, cx| {
        window.click("url", cx);
        window.input(CANONICAL, cx);
        window.press("ctrl-enter", cx);
    });
    assert!(received.try_recv().is_ok());
    let mut acknowledged = initial;
    acknowledged.queue.push(entry(99, CANONICAL, "Aqua"));
    settle_state(
        cx,
        window,
        answered(acknowledged.clone(), 1, Some(99)),
        &states,
    );
    assert!(has_mark(cx, window, &view, 99));
    cx.executor().advance_clock(STATUS.max(MARK));
    assert_eq!(frame(cx, window, &view), Frame::default());
    settle_state(
        cx,
        window,
        answered(
            State {
                volume: 30,
                ..acknowledged
            },
            1,
            Some(99),
        ),
        &states,
    );
    assert!(
        !has_mark(cx, window, &view, 99),
        "a retained result is not a new confirmation"
    );
    assert_eq!(frame(cx, window, &view), Frame::default());
}

#[gpui_kit::test]
fn the_entrance_does_not_replay_when_the_status_text_moves(cx: &mut TestAppContext) {
    let (window, view, mut received, states) = open(cx, with_lists(Phase::Ready, 6, 0));
    act(cx, window, |window, cx| {
        window.click("url", cx);
        window.input(CANONICAL, cx);
        window.press("ctrl-enter", cx);
    });
    assert!(received.try_recv().is_ok());
    let mut acknowledged = with_lists(Phase::Ready, 6, 0);
    acknowledged.queue.push(entry(99, CANONICAL, "Aqua"));
    settle_state(
        cx,
        window,
        answered(acknowledged.clone(), 1, Some(99)),
        &states,
    );
    assert_eq!(status(cx, window), "Added as #7, Aqua");
    assert!(
        frame(cx, window, &view).status_enter().is_some(),
        "the confirmation starts the entrance"
    );
    cx.executor().advance_clock(STATUS.max(MARK));
    assert_eq!(frame(cx, window, &view), Frame::default());

    // The queue advances before it: "Added as #8" replaces "Added as #7" for the
    // same confirmed entry, and the entrance must not replay.
    let mut advanced = acknowledged;
    advanced.queue.insert(0, entry(98, CANONICAL, "Brass"));
    settle_state(cx, window, answered(advanced, 1, Some(99)), &states);
    assert_eq!(status(cx, window), "Added as #8, Aqua");
    assert_eq!(
        frame(cx, window, &view),
        Frame::default(),
        "a text change inside one confirmation is not a new one"
    );
}

#[gpui_kit::test]
fn a_marked_row_scrolled_back_does_not_replay(cx: &mut TestAppContext) {
    let (window, view, mut received, states) = open(cx, with_lists(Phase::Ready, 40, 0));
    tab_until(cx, window, ("queue-more", 10_u64));
    act(cx, window, |window, cx| window.press("alt-down", cx));
    assert!(matches!(
        received.try_recv(),
        Ok(Command::Shift { id: 10, .. })
    ));
    let mut moved = with_lists(Phase::Ready, 40, 0);
    moved.queue.swap(0, 1);
    settle_state(cx, window, moved, &states);
    assert!(has_mark(cx, window, &view, 10));
    for _ in 0..6 {
        wheel(cx, window, 200.);
    }
    for _ in 0..6 {
        wheel(cx, window, -200.);
    }
    let brass = cx.update(|cx| cx.theme().primary);
    assert!(
        has_mark(cx, window, &view, 10),
        "the pulse survives the row leaving and re-entering the viewport"
    );
    assert!(frame(cx, window, &view).wash(10, brass).is_some());
    cx.executor().advance_clock(MARK);
    assert_eq!(frame(cx, window, &view), Frame::default());
    wheel(cx, window, 200.);
    wheel(cx, window, -200.);
    assert!(
        frame(cx, window, &view).wash(10, brass).is_none(),
        "a finished pulse does not replay"
    );
}

#[gpui_kit::test]
#[expect(
    clippy::expect_used,
    reason = "window access failures must fail the wash and focus assertions"
)]
fn the_wash_yields_to_the_keyboard_focus_row_background(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 2, 0);
    let (window, view, mut received, states) = open(cx, initial.clone());
    act(cx, window, |window, cx| {
        window.click("url", cx);
        window.input(CANONICAL, cx);
        window.press("ctrl-enter", cx);
    });
    assert!(received.try_recv().is_ok());
    let mut acknowledged = initial;
    acknowledged.queue.push(entry(99, CANONICAL, "Aqua"));
    settle_state(cx, window, answered(acknowledged, 1, Some(99)), &states);
    let brass = cx.update(|cx| cx.theme().primary);
    assert!(
        frame(cx, window, &view).wash(99, brass).is_some(),
        "the pulse is running while the row is examined"
    );
    let unfocused_row_wash = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, window, cx| {
            view.read(cx).row_wash(2, 99, window, cx)
        })
        .expect("test window should expose the wash")
    };
    assert!(
        unfocused_row_wash(cx).is_some(),
        "a row without keyboard focus shows the wash"
    );
    tab_until(cx, window, ("queue-more", 99_u64));
    let focused = cx
        .update_window(window, |_, window, _| {
            window.find(("queue-more", 99_u64)).focused()
        })
        .expect("test window should expose the row action");
    assert_eq!(focused, Some(true));
    let wash = cx
        .update_window(window, |_, window, cx| {
            view.read(cx).row_wash(2, 99, window, cx)
        })
        .expect("test window should expose the wash");
    assert_eq!(
        wash, None,
        "the keyboard-focus row keeps its own background"
    );
    let keyboard = cx.update(|cx| view.read(cx).focus.keyboard);
    assert!(keyboard, "the filter saw a real keyboard focus");
}

#[gpui_kit::test]
fn frames_are_requested_only_while_a_pulse_runs(cx: &mut TestAppContext) {
    let (window, view, _received, states) = open(cx, state(Phase::Ready));
    requested(cx, window);
    drawn(cx, window);
    assert_eq!(
        requested(cx, window),
        0,
        "a resting window requests no frame"
    );
    settle_state(cx, window, track(Phase::Playing, 1, 0), &states);
    assert!(
        requested(cx, window) >= 1,
        "a running pulse keeps the frame loop alive"
    );
    cx.executor().advance_clock(RISE);
    requested(cx, window);
    drawn(cx, window);
    assert_eq!(
        requested(cx, window),
        0,
        "a finished pulse requests no further frame"
    );
    // Reduced motion keeps only the fades: the rise crossfade runs and asks
    // for frames while it fades, then rests.
    cx.update(|cx| cx.set_reduce_motion(true));
    let mut next = track(Phase::Playing, 2, 0);
    if let Some(track) = next.track.as_mut() {
        track.title = Some("Next".into());
    }
    settle_state(cx, window, next, &states);
    let rising = frame(cx, window, &view);
    assert!(rising.rise.is_some(), "the crossfade runs");
    assert!(
        rising.gap.is_none(),
        "no movement pulse under reduced motion"
    );
    assert!(rising.pulse.is_none() && rising.swap.is_none());
    cx.executor().advance_clock(MENU_FADE);
    drawn(cx, window);
    assert_eq!(frame(cx, window, &view), Frame::default());
    requested(cx, window);
    drawn(cx, window);
    assert_eq!(
        requested(cx, window),
        0,
        "a finished crossfade requests no further frame"
    );
}

#[gpui_kit::test]
fn error_and_notice_fades_start_only_on_a_new_message(cx: &mut TestAppContext) {
    let (window, view, _received, states) = open(cx, state(Phase::Ready));
    let failure = State {
        error: Some("Connection lost.".into()),
        ..state(Phase::Error)
    };
    settle_state(cx, window, failure.clone(), &states);
    assert_eq!(frame(cx, window, &view).error_fade(), Some(0.0));
    cx.executor().advance_clock(CALLOUT / 2);
    settle_state(
        cx,
        window,
        State {
            volume: 30,
            ..failure.clone()
        },
        &states,
    );
    assert!(
        frame(cx, window, &view)
            .error_fade()
            .is_some_and(|fade| fade > 0.5),
        "an unrelated snapshot does not restart the fade"
    );
    cx.executor().advance_clock(CALLOUT);
    assert_eq!(frame(cx, window, &view).error_fade(), None);
    settle_state(
        cx,
        window,
        State {
            volume: 40,
            ..failure
        },
        &states,
    );
    assert_eq!(
        frame(cx, window, &view).error_fade(),
        None,
        "the same message never refires"
    );
    let next = State {
        error: Some("Playback failed.".into()),
        ..state(Phase::Error)
    };
    settle_state(cx, window, next, &states);
    assert_eq!(frame(cx, window, &view).error_fade(), Some(0.0));

    let notice = State {
        notice: Some("Recovered history file.".into()),
        ..state(Phase::Ready)
    };
    settle_state(cx, window, notice.clone(), &states);
    assert_eq!(frame(cx, window, &view).notice_fade(), Some(0.0));
    cx.executor().advance_clock(CALLOUT);
    assert_eq!(frame(cx, window, &view).notice_fade(), None);
    settle_state(
        cx,
        window,
        State {
            volume: 50,
            ..notice
        },
        &states,
    );
    assert_eq!(
        frame(cx, window, &view).notice_fade(),
        None,
        "a retained notice never refires"
    );
}

#[gpui_kit::test]
fn an_error_present_at_startup_does_not_fade_in(cx: &mut TestAppContext) {
    let startup = State {
        error: Some("Connection lost.".into()),
        notice: Some("Recovered history file.".into()),
        ..state(Phase::Error)
    };
    let (window, view, _received, states) = open(cx, startup);
    assert_eq!(frame(cx, window, &view).error_fade(), None);
    assert_eq!(
        frame(cx, window, &view).notice_fade(),
        None,
        "a notice present at startup does not fade in"
    );
    settle_state(
        cx,
        window,
        State {
            volume: 40,
            notice: Some("Recovered history file.".into()),
            ..state(Phase::Error)
        },
        &states,
    );
    assert_eq!(
        frame(cx, window, &view).notice_fade(),
        None,
        "the startup notice never refires on the first snapshot"
    );
    settle_state(
        cx,
        window,
        State {
            notice: Some("History imported.".into()),
            ..state(Phase::Error)
        },
        &states,
    );
    assert!(
        frame(cx, window, &view).notice_fade().is_some(),
        "a later different notice starts a fade"
    );
}

#[gpui_kit::test]
fn the_saved_label_settles_only_after_a_confirmed_result(cx: &mut TestAppContext) {
    let mut initial = playing(Phase::Playing, Some("Aqua"), 5);
    initial.current_url = Some(CANONICAL.into());
    let (window, view, mut received, states) = open(cx, initial.clone());
    click(cx, window, "now-playing-favorite");
    assert!(matches!(
        received.try_recv(),
        Ok(Command::SetFavorite { id: 1, url, saved: true }) if url == CANONICAL
    ));
    let mut acknowledged = initial;
    acknowledged.favorites = vec![FavoriteEntry {
        url: CANONICAL.into(),
        title: Some("Aqua".into()),
        channel: None,
        duration_secs: Some(225),
        live: false,
    }];
    acknowledged.favorite_result = Some(FavoriteResult {
        request_id: 1,
        url: CANONICAL.into(),
        saved: true,
        result: Ok(()),
    });
    settle_state(cx, window, acknowledged.clone(), &states);
    let (muted, brass) = cx.update(|cx| {
        let theme = cx.theme();
        (theme.muted_foreground, theme.primary)
    });
    assert_eq!(
        frame(cx, window, &view).saved(CANONICAL, muted, brass),
        muted,
        "the confirmation starts the settle"
    );
    cx.executor().advance_clock(SAVED_SETTLE / 2);
    let middle = frame(cx, window, &view).saved(CANONICAL, muted, brass);
    assert!(middle != muted && middle != brass, "mid-settle is a blend");
    cx.executor().advance_clock(SAVED_SETTLE);
    assert_eq!(
        frame(cx, window, &view).saved(CANONICAL, muted, brass),
        brass
    );
    settle_state(
        cx,
        window,
        State {
            volume: 30,
            ..acknowledged
        },
        &states,
    );
    assert_eq!(
        frame(cx, window, &view).saved(CANONICAL, muted, brass),
        brass,
        "a retained result is not a new confirmation"
    );
}

/// One confirming snapshot that rotates the queue and starts the next track.
fn risen(previous: &State, track_id: u64, title: &str) -> State {
    let mut next = State {
        track_id,
        current_url: previous.queue.first().map(|item| item.url.clone()),
        track: Some(TrackInfo {
            title: Some(title.into()),
            channel: None,
            duration: Some(Duration::from_secs(225)),
            seekable: true,
        }),
        position: Duration::from_secs(5),
        ..playing(Phase::Playing, Some(title), 5)
    };
    next.queue = previous.queue.iter().skip(1).cloned().collect();
    next
}

/// The preflight snapshot that removes the rotated row: still no track, and the
/// controller's exact request is the row that left.
fn connecting(previous: &State) -> State {
    let mut next = previous.clone();
    let front = next.queue.remove(0);
    next.phase = Phase::Connecting;
    next.track = None;
    next.track_id = 0;
    next.current_url = Some(front.url);
    next
}

/// The resolve snapshot: the new track's metadata arrived, playback has not confirmed.
fn resolving(previous: &State, title: &str) -> State {
    let mut next = previous.clone();
    next.phase = Phase::Resolving;
    next.track = Some(TrackInfo {
        title: Some(title.into()),
        channel: None,
        duration: Some(Duration::from_secs(225)),
        seekable: true,
    });
    next.position = Duration::ZERO;
    next
}

/// The confirming snapshot: the new track is playing.
fn confirmed(previous: &State, track_id: u64) -> State {
    let mut next = previous.clone();
    next.phase = Phase::Playing;
    next.track_id = track_id;
    next.position = Duration::from_secs(5);
    next
}

/// The queue list's held gap, the space a removed front row keeps until the
/// snapshot confirms the track it became.
fn held_gap(cx: &TestAppContext, view: &Entity<PlayerApp>) -> Option<f32> {
    cx.update(|cx| view.read(cx).motion.queue_gap())
}

#[gpui_kit::test]
fn the_real_rotation_holds_the_gap_then_lands_the_resolved_title(cx: &mut TestAppContext) {
    for reduced in [false, true] {
        let initial = with_lists(Phase::Ready, 2, 0);
        let (window, view, _received, states) = open(cx, initial.clone());
        cx.update(|cx| cx.set_reduce_motion(reduced));
        let mut playing = track(Phase::Playing, 1, 5);
        playing.queue = initial.queue;
        settle_state(cx, window, playing.clone(), &states);
        cx.executor().advance_clock(RISE);
        drawn(cx, window);
        let row_bounds = bounds(cx, window, ("queue-title", 10_u64));
        settle_state(cx, window, connecting(&playing), &states);
        let rotating = frame(cx, window, &view);
        assert!(rotating.rise.is_none(), "the rotation alone starts nothing");
        assert_eq!(rotating.gap, None, "the held space is not closing yet");
        let row = f32::from(crate::app::queue::next_row::NEXT_ROW);
        assert_eq!(
            held_gap(cx, &view),
            if reduced { None } else { Some(row) },
            "the queue keeps the removed row's space reserved only without reduced motion"
        );
        settle_state(
            cx,
            window,
            resolving(&connecting(&playing), "Queued 10"),
            &states,
        );
        let resolved_frame = frame(cx, window, &view);
        let rise = resolved_frame
            .rise
            .clone()
            .unwrap_or_else(|| unreachable!("the resolved snapshot starts the flight"));
        assert_eq!(rise.title, "Queued 10");
        assert_eq!(
            rise.old.as_deref(),
            Some("Joining voice…"),
            "the resolved flight fades what the slot showed while connecting"
        );
        match (reduced, rise.look) {
            (false, RiseLook::Flight { bounds: flight, .. }) => {
                assert!(
                    (flight.top() - row_bounds.top()).abs() < px(2.),
                    "the flight starts at the removed row's bounds"
                );
                assert!((flight.left() - row_bounds.left()).abs() < px(2.));
            }
            (true, RiseLook::Crossfade { .. }) => {}
            other => unreachable!("unexpected rise look: {other:?}"),
        }
        assert_eq!(
            resolved_frame.gap,
            if reduced { None } else { Some(row) },
            "the gap starts closing together with the resolved flight"
        );
        assert!(held_gap(cx, &view).is_none(), "the held space is closing");
        if reduced {
            cx.executor().advance_clock(MENU_FADE);
            drawn(cx, window);
            assert_eq!(frame(cx, window, &view), Frame::default());
            requested(cx, window);
            drawn(cx, window);
            assert_eq!(
                requested(cx, window),
                0,
                "a finished reduced-motion fade requests no frame"
            );
        } else {
            cx.executor().advance_clock(Duration::from_millis(100));
            let middle = frame(cx, window, &view);
            assert!(middle.rise.is_some(), "the resolved flight still runs");
            cx.executor().advance_clock(RISE);
            assert_eq!(frame(cx, window, &view), Frame::default());
        }
        assert_slot_shows(cx, window, "Queued 10");
        settle_state(
            cx,
            window,
            confirmed(&resolving(&connecting(&playing), "Queued 10"), 2),
            &states,
        );
        let playing_frame = frame(cx, window, &view);
        assert!(
            playing_frame.rise.is_none(),
            "Playing starts no new flight once the title resolved"
        );
        assert_slot_shows(cx, window, "Queued 10");
        if reduced {
            assert_eq!(playing_frame, Frame::default());
        } else {
            let (muted, rest) = colours(cx);
            assert_eq!(
                playing_frame.settle(2, muted, rest),
                muted,
                "Playing starts the arrival colour settle"
            );
            cx.executor().advance_clock(RISE);
            assert_eq!(frame(cx, window, &view), Frame::default());
        }
        cx.update(|cx| cx.set_reduce_motion(false));
    }
}

#[gpui_kit::test]
fn the_resolved_flight_fades_the_previous_slot_text_without_snapping(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 2, 0);
    let (window, view, _received, states) = open(cx, initial.clone());
    let mut playing = track(Phase::Playing, 1, 5);
    playing.queue = initial.queue;
    settle_state(cx, window, playing.clone(), &states);
    cx.executor().advance_clock(RISE);
    drawn(cx, window);
    let start = connecting(&playing);
    settle_state(cx, window, start.clone(), &states);
    settle_state(cx, window, resolving(&start, "Queued 10"), &states);
    let rise = frame(cx, window, &view)
        .rise
        .unwrap_or_else(|| unreachable!("the resolved snapshot starts the flight"));
    assert_eq!(rise.title, "Queued 10");
    assert_eq!(
        rise.old.as_deref(),
        Some("Joining voice…"),
        "the fade shows what the slot showed on the previous snapshot"
    );
    let RiseLook::Flight { old_opacity, .. } = rise.look else {
        unreachable!("the resolved snapshot flies");
    };
    assert_eq!(
        old_opacity, 1.0,
        "the old title starts at full opacity and fades down"
    );
    cx.executor().advance_clock(Duration::from_millis(100));
    drawn(cx, window);
    let middle = frame(cx, window, &view)
        .rise
        .unwrap_or_else(|| unreachable!("the flight is still running"));
    let RiseLook::Flight { old_opacity, .. } = middle.look else {
        unreachable!("the flight is still flying");
    };
    assert!(
        (0.0..1.0).contains(&old_opacity),
        "the old title only dims further, never returns to full opacity"
    );
}

#[gpui_kit::test]
#[expect(
    clippy::too_many_lines,
    reason = "one test proves the resolved flight, its arrival settle and non-replay"
)]
fn the_risen_row_title_flies_into_the_stage_slot_and_settles(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 2, 0);
    let (window, view, _received, states) = open(cx, initial.clone());
    let mut playing = track(Phase::Playing, 1, 5);
    playing.queue = initial.queue;
    settle_state(cx, window, playing.clone(), &states);
    cx.executor().advance_clock(RISE);
    drawn(cx, window);
    let row_bounds = bounds(cx, window, ("queue-title", 10_u64));
    let start = connecting(&playing);
    settle_state(cx, window, start.clone(), &states);
    settle_state(cx, window, resolving(&start, "Queued 10"), &states);
    let first = frame(cx, window, &view);
    let rise = first
        .rise
        .as_ref()
        .unwrap_or_else(|| unreachable!("the resolved snapshot starts the flight"));
    let RiseLook::Flight { bounds: flight, .. } = rise.look else {
        unreachable!("the resolved snapshot flies");
    };
    assert_eq!(rise.title, "Queued 10");
    assert_eq!(rise.old.as_deref(), Some("Joining voice…"));
    assert!(
        (flight.top() - row_bounds.top()).abs() < px(2.),
        "the flight starts at the removed row's title"
    );
    let row = f32::from(crate::app::queue::next_row::NEXT_ROW);
    assert_eq!(
        first.gap,
        Some(row),
        "the gap starts at the removed row's height"
    );
    let slot = bounds(cx, window, "title");
    let mut previous = flight.top();
    for _ in [100, 200, 300, 400] {
        cx.executor().advance_clock(Duration::from_millis(100));
        drawn(cx, window);
        let sample = frame(cx, window, &view);
        let rise = sample
            .rise
            .as_ref()
            .unwrap_or_else(|| unreachable!("the flight still runs before the settle window"));
        let RiseLook::Flight { bounds, .. } = rise.look else {
            unreachable!("the flight is still flying before it settles");
        };
        let top = bounds.top();
        assert!(
            top >= slot.top(),
            "the flight approaches the slot without overshooting it"
        );
        assert!(top <= previous, "the flight only approaches the slot");
        previous = top;
        assert!(
            sample.gap.is_none_or(|gap| gap <= row),
            "the gap only closes"
        );
    }
    cx.executor().advance_clock(RISE);
    assert_eq!(
        frame(cx, window, &view),
        Frame::default(),
        "the flight and the gap settle and request no frame"
    );
    assert_slot_shows(cx, window, "Queued 10");
    settle_state(
        cx,
        window,
        confirmed(&resolving(&start, "Queued 10"), 2),
        &states,
    );
    let arrival = frame(cx, window, &view);
    assert!(arrival.rise.is_none(), "Playing starts no new flight");
    let (muted, rest) = colours(cx);
    assert_eq!(
        arrival.settle(2, muted, rest),
        muted,
        "Playing starts the arrival colour settle"
    );
    assert_slot_shows(cx, window, "Queued 10");
    cx.executor().advance_clock(RISE);
    assert!(
        resting(cx, window, &view),
        "the arrival colour settle finishes"
    );
    settle_state(
        cx,
        window,
        State {
            volume: 30,
            ..risen(&playing, 2, "Queued 10")
        },
        &states,
    );
    assert!(
        resting(cx, window, &view),
        "an unrelated snapshot never replays the flight"
    );
    cx.update(|cx| view.update(cx, |_, cx| cx.notify()));
    drawn(cx, window);
    assert!(
        resting(cx, window, &view),
        "re-rendering never replays the flight"
    );
    assert!(!present(cx, window, "rise-overlay"));
}

#[gpui_kit::test]
fn the_rise_starts_at_the_resolving_snapshot_not_connecting(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 2, 0);
    let (window, view, _received, states) = open(cx, initial.clone());
    let mut playing = track(Phase::Playing, 1, 5);
    playing.queue = initial.queue;
    settle_state(cx, window, playing.clone(), &states);
    cx.executor().advance_clock(RISE);
    drawn(cx, window);
    let start = connecting(&playing);
    settle_state(cx, window, start.clone(), &states);
    let rotated_frame = frame(cx, window, &view);
    assert!(
        rotated_frame.rise.is_none(),
        "connecting alone does not start the flight"
    );
    assert_eq!(
        rotated_frame.gap, None,
        "the gap holds its space without closing"
    );
    settle_state(cx, window, resolving(&start, "Queued 10"), &states);
    let resolved_frame = frame(cx, window, &view);
    assert!(
        resolved_frame
            .rise
            .is_some_and(|rise| rise.title == "Queued 10"),
        "the resolving snapshot starts the flight"
    );
    assert!(
        resolved_frame.gap.is_some(),
        "the gap starts closing with the resolved flight"
    );
    cx.executor().advance_clock(RISE);
    assert!(frame(cx, window, &view).rise.is_none());
    settle_state(
        cx,
        window,
        confirmed(&resolving(&start, "Queued 10"), 2),
        &states,
    );
    let playing_frame = frame(cx, window, &view);
    assert!(playing_frame.rise.is_none(), "Playing starts no new flight");
    let (muted, rest) = colours(cx);
    assert_eq!(
        playing_frame.settle(2, muted, rest),
        muted,
        "Playing only settles the arrival colour"
    );
}

#[gpui_kit::test]
fn an_arrival_without_a_risen_row_slides_up_from_the_slot(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 2, 0);
    let (window, view, _received, states) = open(cx, initial.clone());
    // Play now from the field: the queue is untouched, no row rises.
    let mut played = track(Phase::Playing, 1, 0);
    played.queue = initial.queue;
    settle_state(cx, window, played, &states);
    let rise = frame(cx, window, &view)
        .rise
        .unwrap_or_else(|| unreachable!("Play now from the field still enters"));
    let RiseLook::Flight { bounds: flight, .. } = rise.look else {
        unreachable!("Play now from the field slides");
    };
    let slot = bounds(cx, window, "title");
    assert_eq!(flight.left(), slot.left());
    assert!(
        flight.top() > slot.top(),
        "the new title slides up from just below the slot"
    );
    assert_eq!(rise.title, "Song");
    assert!(
        frame(cx, window, &view).gap.is_none(),
        "no row left the queue"
    );
}

#[gpui_kit::test]
fn a_lost_track_fades_the_flight_out_without_a_ghost(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 2, 0);
    let (window, view, _received, states) = open(cx, initial.clone());
    let mut playing = track(Phase::Playing, 1, 5);
    playing.queue = initial.queue;
    settle_state(cx, window, playing.clone(), &states);
    cx.executor().advance_clock(RISE);
    drawn(cx, window);
    let start = connecting(&playing);
    settle_state(cx, window, start.clone(), &states);
    settle_state(cx, window, resolving(&start, "Queued 10"), &states);
    assert!(frame(cx, window, &view).rise.is_some());
    settle_state(cx, window, state(Phase::Ready), &states);
    let fading = frame(cx, window, &view)
        .rise
        .unwrap_or_else(|| unreachable!("a lost track fades the flight out"));
    assert!(
        matches!(fading.look, RiseLook::Fade { .. }),
        "the overlay fades in place"
    );
    cx.executor().advance_clock(MENU_FADE);
    drawn(cx, window);
    assert!(
        frame(cx, window, &view).rise.is_none(),
        "the faded flight leaves nothing behind"
    );
    assert!(
        !present(cx, window, "rise-overlay"),
        "the flying title unmounts with the flight"
    );
}

#[gpui_kit::test]
fn the_flight_lands_on_the_title_slot_at_both_window_sizes(cx: &mut TestAppContext) {
    for (label, opened) in [
        ("default", open(cx, with_lists(Phase::Ready, 2, 0))),
        ("min", open_min(cx, with_lists(Phase::Ready, 2, 0)).0),
    ] {
        let (window, view, _received, states) = opened;
        let mut playing = track(Phase::Playing, 1, 5);
        playing.queue = with_lists(Phase::Ready, 2, 0).queue;
        settle_state(cx, window, playing.clone(), &states);
        cx.executor().advance_clock(RISE);
        drawn(cx, window);
        let row = bounds(cx, window, ("queue-title", 10_u64));
        let start = connecting(&playing);
        settle_state(cx, window, start.clone(), &states);
        settle_state(cx, window, resolving(&start, "Queued 10"), &states);
        let rise = frame(cx, window, &view)
            .rise
            .unwrap_or_else(|| unreachable!("the flight runs at the {label} size"));
        let RiseLook::Flight { bounds: flight, .. } = rise.look else {
            unreachable!("the flight flies at the {label} size");
        };
        assert!(
            (flight.top() - row.top()).abs() < px(2.),
            "the flight starts at the risen row's title at the {label} size, flight {flight:?} row {row:?}"
        );
        assert!(
            (flight.left() - row.left()).abs() < px(2.),
            "the flight starts at the row title's left edge at the {label} size"
        );
        cx.executor()
            .advance_clock(RISE.saturating_sub(Duration::from_millis(1)));
        drawn(cx, window);
        let landing = frame(cx, window, &view)
            .rise
            .unwrap_or_else(|| unreachable!("the flight is still landing"));
        let RiseLook::Flight { bounds: flight, .. } = landing.look else {
            unreachable!("the flight is still flying at the {label} size");
        };
        let slot = bounds(cx, window, "title");
        assert!(
            (flight.top() - slot.top()).abs() < px(1.),
            "the flight lands on the slot's top at the {label} size"
        );
        assert!(
            (flight.left() - slot.left()).abs() < px(1.),
            "the flight lands on the slot's left edge at the {label} size"
        );
        cx.executor().advance_clock(Duration::from_millis(1));
        drawn(cx, window);
        assert!(
            !present(cx, window, "rise-overlay"),
            "the overlay hands off to the resting title at the {label} size"
        );
    }
}

#[gpui_kit::test]
fn a_second_confirmation_mid_flight_starts_a_fresh_rise_and_accumulates_the_gap(
    cx: &mut TestAppContext,
) {
    let initial = with_lists(Phase::Ready, 3, 0);
    let (window, view, _received, states) = open(cx, initial.clone());
    let mut playing = track(Phase::Playing, 1, 5);
    playing.queue = initial.queue;
    settle_state(cx, window, playing.clone(), &states);
    cx.executor().advance_clock(RISE);
    drawn(cx, window);
    let first_start = connecting(&playing);
    settle_state(cx, window, first_start.clone(), &states);
    settle_state(cx, window, resolving(&first_start, "Queued 10"), &states);
    let after_first = confirmed(&resolving(&first_start, "Queued 10"), 2);
    settle_state(cx, window, after_first.clone(), &states);
    assert!(frame(cx, window, &view).rise.is_some());
    let risen_row = bounds(cx, window, ("queue-title", 11_u64));
    let second_start = connecting(&after_first);
    settle_state(cx, window, second_start.clone(), &states);
    settle_state(cx, window, resolving(&second_start, "Queued 11"), &states);
    let after_second = confirmed(&resolving(&second_start, "Queued 11"), 3);
    settle_state(cx, window, after_second, &states);
    let frame = frame(cx, window, &view);
    let rise = frame
        .rise
        .unwrap_or_else(|| unreachable!("the successor starts a fresh flight"));
    assert_eq!(rise.title, "Queued 11");
    assert_eq!(
        rise.old.as_deref(),
        Some("Joining voice…"),
        "the interrupted flight fades what the slot showed while connecting"
    );
    let RiseLook::Flight { bounds: flight, .. } = rise.look else {
        unreachable!("the successor flies");
    };
    assert!(
        (flight.top() - risen_row.top()).abs() < px(2.),
        "the successor restarts from its own row"
    );
    let one = f32::from(crate::app::queue::next_row::NEXT_ROW);
    assert!(
        frame.gap.is_some_and(|gap| gap > one),
        "the second rotation's gap keeps the space the first close had not yet given up"
    );
}

#[gpui_kit::test]
fn a_removed_row_then_another_start_never_flies(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 2, 0);
    let (window, view, _received, states) = open(cx, initial.clone());
    let mut playing = track(Phase::Playing, 1, 5);
    playing.queue = initial.queue;
    settle_state(cx, window, playing.clone(), &states);
    cx.executor().advance_clock(RISE);
    // A plain removal: the row menu's Remove answers with the same playing track.
    let mut removed = playing;
    removed.queue.remove(0);
    settle_state(cx, window, removed.clone(), &states);
    let plain = frame(cx, window, &view);
    assert!(plain.rise.is_none(), "a plain removal rises nothing");
    assert_eq!(plain.gap, None, "a plain removal closes the list at once");
    assert_eq!(
        held_gap(cx, &view),
        None,
        "no space is reserved for a row nothing is starting"
    );
    // Play now from History: the start's URL is not the removed row's.
    let mut started = removed.clone();
    started.current_url = Some("https://youtu.be/aqz-KE-bpKQ".into());
    started.phase = Phase::Connecting;
    settle_state(cx, window, started.clone(), &states);
    settle_state(cx, window, resolving(&started, "Played 0"), &states);
    let rising = frame(cx, window, &view);
    let rise = rising
        .rise
        .unwrap_or_else(|| unreachable!("the new track still enters the slot"));
    assert_eq!(
        rise.title, "Played 0",
        "the removed row's title never flies"
    );
    let RiseLook::Flight { bounds: flight, .. } = rise.look else {
        unreachable!("an arrival without a risen row slides");
    };
    let slot = bounds(cx, window, "title");
    assert_eq!(flight.left(), slot.left());
    assert!(
        flight.top() > slot.top(),
        "the entry slides up from the slot like any start without a row"
    );
    assert!(rising.gap.is_none(), "no gap ever ran for the removed row");
    cx.executor().advance_clock(RISE);
    assert!(frame(cx, window, &view).rise.is_none());
    settle_state(
        cx,
        window,
        confirmed(&resolving(&started, "Played 0"), 9),
        &states,
    );
    let playing_frame = frame(cx, window, &view);
    assert!(playing_frame.rise.is_none(), "Playing starts no new flight");
    assert!(
        playing_frame.gap.is_none(),
        "no gap ever ran for the removed row"
    );
}

#[gpui_kit::test]
fn a_failed_start_after_rotation_closes_the_gap_without_a_rise(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 2, 0);
    let (window, view, _received, states) = open(cx, initial.clone());
    let mut playing = track(Phase::Playing, 1, 5);
    playing.queue = initial.queue;
    settle_state(cx, window, playing.clone(), &states);
    cx.executor().advance_clock(RISE);
    drawn(cx, window);
    settle_state(cx, window, connecting(&playing), &states);
    let row = f32::from(crate::app::queue::next_row::NEXT_ROW);
    assert_eq!(
        held_gap(cx, &view),
        Some(row),
        "the rotation holds the removed row's space"
    );
    let mut failed = connecting(&playing);
    failed.phase = Phase::Error;
    settle_state(cx, window, failed, &states);
    let closing = frame(cx, window, &view);
    assert!(closing.rise.is_none(), "a failed start flies nothing");
    assert!(
        held_gap(cx, &view).is_none(),
        "the failed start releases the held space"
    );
    assert!(
        closing.gap.is_some_and(|gap| gap <= row),
        "the gap starts closing instead of staying held"
    );
    cx.executor().advance_clock(RISE);
    drawn(cx, window);
    assert_eq!(
        frame(cx, window, &view),
        Frame::default(),
        "the closing gap settles and requests no frame"
    );
}

#[gpui_kit::test]
fn a_failed_start_after_resolving_fades_the_flight_and_releases_the_gap(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 2, 0);
    let (window, view, _received, states) = open(cx, initial.clone());
    let mut playing = track(Phase::Playing, 1, 5);
    playing.queue = initial.queue;
    settle_state(cx, window, playing.clone(), &states);
    cx.executor().advance_clock(RISE);
    drawn(cx, window);
    let start = connecting(&playing);
    settle_state(cx, window, start.clone(), &states);
    settle_state(cx, window, resolving(&start, "Queued 10"), &states);
    assert!(
        frame(cx, window, &view).rise.is_some(),
        "the resolved snapshot starts the flight"
    );
    let row = f32::from(crate::app::queue::next_row::NEXT_ROW);
    assert!(held_gap(cx, &view).is_none(), "the gap is already closing");
    let failed = State {
        phase: Phase::Error,
        error: Some("Could not start audio playback.".into()),
        ..state(Phase::Error)
    };
    settle_state(cx, window, failed.clone(), &states);
    let fading = frame(cx, window, &view);
    let rise = fading
        .rise
        .unwrap_or_else(|| unreachable!("the failed flight fades out"));
    assert!(
        matches!(rise.look, RiseLook::Fade { .. }),
        "the flight fades in place instead of dropping"
    );
    assert_eq!(
        held_gap(cx, &view),
        None,
        "no gap stays held after the failed start"
    );
    assert!(
        fading.gap.is_some_and(|gap| gap <= row),
        "the gap closes on its own"
    );
    cx.executor().advance_clock(MENU_FADE);
    drawn(cx, window);
    assert!(
        frame(cx, window, &view).rise.is_none(),
        "the faded flight leaves nothing behind"
    );
    cx.executor().advance_clock(CALLOUT);
    drawn(cx, window);
    settle_state(
        cx,
        window,
        State {
            volume: 30,
            ..failed
        },
        &states,
    );
    cx.executor().advance_clock(RISE);
    drawn(cx, window);
    let quiet = frame(cx, window, &view);
    assert!(quiet.rise.is_none(), "the failed flight never replays");
    assert!(quiet.gap.is_none(), "the gap settles and requests no frame");
    assert_eq!(
        held_gap(cx, &view),
        None,
        "nothing holds the removed row's space again"
    );
}

#[gpui_kit::test]
fn a_rotation_away_from_the_queue_tab_slides_from_the_slot(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 2, 0);
    let (window, view, _received, states) = open(cx, initial.clone());
    let mut playing = track(Phase::Playing, 1, 5);
    playing.queue = initial.queue;
    settle_state(cx, window, playing.clone(), &states);
    cx.executor().advance_clock(RISE);
    drawn(cx, window);
    show(cx, &view, Section::History);
    drawn(cx, window);
    let start = connecting(&playing);
    settle_state(cx, window, start.clone(), &states);
    settle_state(cx, window, resolving(&start, "Queued 10"), &states);
    let rise = frame(cx, window, &view)
        .rise
        .unwrap_or_else(|| unreachable!("the resolved track still enters the slot"));
    let RiseLook::Flight { bounds: flight, .. } = rise.look else {
        unreachable!("the resolved track flies from the slot");
    };
    let slot = bounds(cx, window, "title");
    assert_eq!(flight.left(), slot.left());
    assert!(
        flight.top() > slot.top(),
        "a rotation while the queue list was not painted slides from the slot"
    );
}

#[gpui_kit::test]
fn clearing_the_queue_never_holds_a_gap(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 2, 0);
    let (window, view, _received, states) = open(cx, initial.clone());
    let mut playing = track(Phase::Playing, 1, 5);
    playing.queue = initial.queue;
    playing.current_url = Some("https://www.youtube.com/watch?v=playing".into());
    settle_state(cx, window, playing.clone(), &states);
    cx.executor().advance_clock(RISE);
    drawn(cx, window);
    let mut cleared = playing;
    cleared.queue.clear();
    settle_state(cx, window, cleared, &states);
    let cleared = frame(cx, window, &view);
    assert!(cleared.rise.is_none(), "clearing the queue rises nothing");
    assert_eq!(cleared.gap, None, "clearing the queue closes at once");
    assert_eq!(
        held_gap(cx, &view),
        None,
        "clearing the queue holds no space"
    );
}

#[gpui_kit::test]
fn removing_a_queued_duplicate_of_the_playing_track_never_holds_a_gap(cx: &mut TestAppContext) {
    let url = "https://www.youtube.com/watch?v=aqz-KE-bpKQ";
    let mut playing = track(Phase::Playing, 1, 5);
    playing.current_url = Some(url.into());
    playing.queue = vec![
        entry(20, url, "Song"),
        entry(21, "https://youtu.be/other-track", "Other"),
    ];
    let (window, view, _received, states) = open(cx, playing.clone());
    let mut removed = playing;
    removed.queue.remove(0);
    settle_state(cx, window, removed, &states);
    let removed = frame(cx, window, &view);
    assert!(
        removed.rise.is_none(),
        "removing a duplicate of the playing track rises nothing"
    );
    assert_eq!(removed.gap, None, "the duplicate removal closes at once");
    assert_eq!(
        held_gap(cx, &view),
        None,
        "the duplicate removal reserves no space"
    );
}

#[gpui_kit::test]
fn a_same_title_confirmation_keeps_the_slot_title(cx: &mut TestAppContext) {
    for reduced in [false, true] {
        let initial = with_lists(Phase::Ready, 2, 0);
        let (window, view, _received, states) = open(cx, initial.clone());
        cx.update(|cx| cx.set_reduce_motion(reduced));
        let mut playing = track(Phase::Playing, 1, 5);
        playing.queue = initial.queue;
        settle_state(cx, window, playing.clone(), &states);
        cx.executor().advance_clock(RISE);
        drawn(cx, window);
        let start = connecting(&playing);
        settle_state(cx, window, start.clone(), &states);
        settle_state(cx, window, resolving(&start, "Song"), &states);
        assert!(
            frame(cx, window, &view).rise.is_some(),
            "the resolved snapshot still brings the same-titled track in"
        );
        cx.executor().advance_clock(RISE);
        drawn(cx, window);
        assert_slot_shows(cx, window, "Song");
        settle_state(
            cx,
            window,
            confirmed(&resolving(&start, "Song"), 2),
            &states,
        );
        let playing_frame = frame(cx, window, &view);
        assert!(
            playing_frame.rise.is_none(),
            "confirming the title already in the slot starts no second flight"
        );
        assert_slot_shows(cx, window, "Song");
        if reduced {
            assert_eq!(playing_frame, Frame::default());
        } else {
            cx.executor().advance_clock(RISE);
            assert!(
                resting(cx, window, &view),
                "the same-title confirmation settles"
            );
        }
        assert_slot_shows(cx, window, "Song");
        cx.update(|cx| cx.set_reduce_motion(false));
    }
}

#[gpui_kit::test]
fn a_front_removal_arriving_directly_in_playing_slides_from_the_slot(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 2, 0);
    let (window, view, _received, states) = open(cx, initial.clone());
    let mut playing = track(Phase::Playing, 1, 5);
    playing.queue = initial.queue;
    settle_state(cx, window, playing.clone(), &states);
    cx.executor().advance_clock(RISE);
    drawn(cx, window);
    settle_state(cx, window, risen(&playing, 2, "Queued 10"), &states);
    let landing = frame(cx, window, &view);
    let rise = landing
        .rise
        .unwrap_or_else(|| unreachable!("the confirmed track still enters the slot"));
    assert_eq!(rise.title, "Queued 10");
    let RiseLook::Flight { bounds: flight, .. } = rise.look else {
        unreachable!("a direct Playing removal still slides");
    };
    let slot = bounds(cx, window, "title");
    assert_eq!(flight.left(), slot.left());
    assert!(
        flight.top() > slot.top(),
        "without the Connecting or Resolving step the row flight never starts, so the title slides from the slot"
    );
    assert_eq!(
        landing.gap, None,
        "no gap is held without the Connecting or Resolving step"
    );
    assert_eq!(
        held_gap(cx, &view),
        None,
        "no space is reserved without the Connecting or Resolving step"
    );
}
