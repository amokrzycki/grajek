use super::support::{focused, results, settle, snapshot, tab_until};
use super::*;

#[gpui_kit::test]
fn volume_has_a_permanent_home_outside_the_scrolling_collection(cx: &mut TestAppContext) {
    for (width, height) in window_sizes() {
        let mut bottom = None;
        for initial in [
            state(Phase::Ready),
            with_lists(Phase::Ready, 3, 3),
            playing(Phase::Playing, Some("Music"), 10),
            playing(Phase::Paused, Some("Music"), 10),
            state(Phase::Resolving),
        ] {
            let ((window, _, _, _), _) = open_at(cx, initial, width, height);
            let footer = bounds(cx, window, "audio-footer");
            let collection = bounds(cx, window, "queue-region");
            let volume = bounds(cx, window, "volume-percent");
            assert!(collection.bottom() <= footer.top());
            assert!(volume.top() >= footer.top() && volume.bottom() <= footer.bottom());
            assert_eq!(
                *bottom.get_or_insert_with(|| volume.bottom()),
                volume.bottom()
            );
            assert!(footer.bottom() <= px(height - 16.));
        }
    }
}

#[gpui_kit::test]
fn empty_submission_feedback_retires_on_every_edit(cx: &mut TestAppContext) {
    let (window, _view, mut received, _) = open(cx, state(Phase::Ready));
    act(cx, window, |window, cx| window.press("ctrl-enter", cx));
    assert_eq!(status(cx, window), "Paste a link first.");
    act(cx, window, |window, cx| {
        window.input(" ", cx);
        window.press("backspace", cx);
    });
    assert_eq!(status(cx, window), "", "any edit retires the feedback");
    assert!(received.try_recv().is_err());
}

#[gpui_kit::test]
fn history_actions_are_explicit_and_secondary_operations_are_contextual(cx: &mut TestAppContext) {
    let (window, _, mut received, _) = open(cx, with_lists(Phase::Ready, 2, 3));
    act(cx, window, |window, cx| window.press("ctrl-2", cx));
    assert!(present(cx, window, ("history-play", 0_usize)));
    assert!(
        button(cx, window, ("history-more", 0_usize))
            .0
            .contains("Played 0"),
        "focused action names its track"
    );
    assert!(!present(cx, window, ("history-remove", 0_usize)));
    assert!(!present(cx, window, ("history-queue", 0_usize)));
    click(cx, window, ("history-more", 0_usize));
    assert!(present(cx, window, ("history-queue", 0_usize)));
    click(cx, window, ("history-queue", 0_usize));
    assert!(
        matches!(received.try_recv(), Ok(Command::EnqueueRequest { value: url, placement: crate::player::Placement::End, .. }) if url == history_entry(0).url)
    );
    assert!(!present(cx, window, ("history-remove", 0_usize)));
    assert!(
        received.try_recv().is_err(),
        "opening a row/menu never plays"
    );
}

#[gpui_kit::test]
fn native_modality_changes_emphasis_without_clearing_real_focus(cx: &mut TestAppContext) {
    use gpui_kit::component::FocusableExt;
    let (window, view, _, _) = open(cx, state(Phase::Ready));
    let keyboard_ring = |cx: &mut TestAppContext| {
        act(cx, window, TestWindowExt::render_frame);
        cx.update(|cx| view.read(cx).focus.button("probe").is_focus_ring_enabled())
    };
    act(cx, window, |window, cx| window.click("url", cx));
    assert!(!keyboard_ring(cx));
    act(cx, window, |window, cx| window.press("tab", cx));
    assert!(focused(cx, window, "play"));
    assert!(keyboard_ring(cx));
    act(cx, window, |window, cx| window.hover("play", cx));
    assert!(
        focused(cx, window, "play"),
        "pointer modality does not blur"
    );
    assert!(!keyboard_ring(cx));
    act(cx, window, |window, cx| window.press("shift-tab", cx));
    assert!(keyboard_ring(cx));
    act(cx, window, |window, cx| {
        window.click("url", cx);
        window.input("x", cx);
    });
    assert!(focused(cx, window, "url-editor"));
    assert!(
        !focused(cx, window, "play"),
        "text entry cannot style a different control"
    );
}

#[gpui_kit::test]
fn row_menu_keyboard_dismissal_restores_visible_focus(cx: &mut TestAppContext) {
    let (window, _, mut received, _) = open(cx, with_lists(Phase::Ready, 3, 3));
    for _ in 0..12 {
        if focused(cx, window, ("queue-more", 11_u64)) {
            break;
        }
        act(cx, window, |window, cx| {
            window.press("tab", cx);
            window.simulate_next_frame(cx);
            window.render_frame(cx);
        });
    }
    assert!(focused(cx, window, ("queue-more", 11_u64)));
    act(cx, window, |window, cx| {
        window.press("enter", cx);
        window.simulate_next_frame(cx);
        window.render_frame(cx);
    });
    assert!(focused(cx, window, ("queue-next", 11_u64)));
    act(cx, window, |window, cx| window.press("down", cx));
    assert!(focused(cx, window, ("queue-up", 11_u64)));
    act(cx, window, |window, cx| window.press("escape", cx));
    assert!(focused(cx, window, ("queue-more", 11_u64)));
    assert!(received.try_recv().is_err());
}

#[gpui_kit::test]
fn forgetting_last_history_row_restores_the_neighbour_then_input(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 0, 2);
    let (window, view, mut received, states) = open(cx, initial.clone());
    show(cx, &view, Section::History);
    click(cx, window, ("history-remove", 1_usize));
    assert!(matches!(received.try_recv(), Ok(Command::ForgetHistory(_))));
    let mut after = initial;
    after.history.pop();
    states.send_replace(after.clone());
    cx.run_until_parked();
    act(cx, window, |window, cx| {
        window.simulate_next_frame(cx);
        window.render_frame(cx);
    });
    assert!(focused(cx, window, ("history-more", 0_usize)));
    click(cx, window, ("history-remove", 0_usize));
    assert!(matches!(received.try_recv(), Ok(Command::ForgetHistory(_))));
    after.history.clear();
    states.send_replace(after);
    cx.run_until_parked();
    act(cx, window, |window, cx| {
        window.simulate_next_frame(cx);
        window.render_frame(cx);
    });
    assert!(focused(cx, window, "url-editor"));
}

#[gpui_kit::test]
fn real_playback_with_import_and_error_keeps_two_complete_rows_above_footer(
    cx: &mut TestAppContext,
) {
    for (width, height) in window_sizes() {
        let mut initial = playing(Phase::Paused, Some("Żółć · 音楽 · a long track title"), 84);
        initial.queue = with_lists(Phase::Paused, 3, 3).queue;
        initial.history = with_lists(Phase::Paused, 3, 3).history;
        initial.error =
            Some("The previous seek failed. Playback remains paused. Try another position.".into());
        initial.import = crate::playlist::ImportStatus::Importing;
        let ((window, view, _, _), _) = open_at(cx, initial, width, height);
        for section in [Section::Queue, Section::History] {
            show(cx, &view, section);
            let list = bounds(
                cx,
                window,
                if section == Section::Queue {
                    "queue-list"
                } else {
                    "history-list"
                },
            );
            let second = bounds(
                cx,
                window,
                if section == Section::Queue {
                    ElementId::from(("queue-row", 11_u64))
                } else {
                    ElementId::from(("history-row", 1_usize))
                },
            );
            assert!(
                second.bottom() <= list.bottom(),
                "{width} {section:?}: second row must fit inside the actual viewport"
            );
            assert!(list.bottom() <= bounds(cx, window, "audio-footer").top());
        }
    }
}

#[gpui_kit::test]
fn idle_play_queue_and_section_switches_do_not_strand_keyboard_focus(cx: &mut TestAppContext) {
    let (window, _, mut received, _) = open(cx, with_lists(Phase::Ready, 3, 3));
    for _ in 0..20 {
        if focused(cx, window, "next") {
            break;
        }
        act(cx, window, |window, cx| {
            window.press("tab", cx);
            window.simulate_next_frame(cx);
        });
    }
    assert!(focused(cx, window, "next"));
    act(cx, window, |window, cx| window.press("enter", cx));
    assert!(matches!(received.try_recv(), Ok(Command::Next)));
    assert!(focused(cx, window, "url-editor"));
    let (window, _, _, _) = open(cx, with_lists(Phase::Ready, 3, 3));
    for _ in 0..20 {
        if focused(cx, window, ("queue-more", 10_u64)) {
            break;
        }
        act(cx, window, |window, cx| {
            window.press("tab", cx);
            window.simulate_next_frame(cx);
        });
    }
    act(cx, window, |window, cx| window.press("ctrl-2", cx));
    assert!(focused(cx, window, "url-editor"));
}

#[gpui_kit::test]
fn clearing_history_and_cancelling_confirmation_keep_a_usable_focus_target(
    cx: &mut TestAppContext,
) {
    let initial = with_lists(Phase::Ready, 0, 2);
    let (window, view, mut received, states) = open(cx, initial.clone());
    show(cx, &view, Section::History);
    tab_until(cx, window, "history-actions");
    act(cx, window, |window, cx| {
        window.press("enter", cx);
        window.simulate_next_frame(cx);
        window.render_frame(cx);
    });
    assert!(focused(cx, window, "history-clear"));
    act(cx, window, |window, cx| {
        window.press("enter", cx);
        window.simulate_next_frame(cx);
        window.render_frame(cx);
    });
    assert!(present(cx, window, "history-clear-question"));
    tab_until(cx, window, "history-clear-cancel");
    act(cx, window, |window, cx| {
        window.press("enter", cx);
        window.simulate_next_frame(cx);
        window.render_frame(cx);
    });
    assert!(!present(cx, window, "history-clear-question"));
    assert!(focused(cx, window, "history-clear"));
    act(cx, window, |window, cx| {
        window.press("enter", cx);
        window.press("enter", cx);
    });
    assert!(matches!(received.try_recv(), Ok(Command::ClearHistory)));
    let mut after = initial;
    after.history.clear();
    states.send_replace(after);
    cx.run_until_parked();
    assert!(focused(cx, window, "url-editor"));
}

#[gpui_kit::test]
fn controller_removing_an_open_menu_target_retires_menu_and_restores_focus(
    cx: &mut TestAppContext,
) {
    for section in [Section::Queue, Section::History] {
        let initial = with_lists(Phase::Ready, 3, 3);
        let (window, view, _, states) = open(cx, initial.clone());
        show(cx, &view, section);
        click(
            cx,
            window,
            if section == Section::Queue {
                ElementId::from(("queue-more", 10_u64))
            } else {
                ElementId::from(("history-more", 0_usize))
            },
        );
        assert!(present(cx, window, "track-options-menu"));
        // An interrupted operation can restore input focus before the snapshot removes a row.
        act(cx, window, |window, cx| {
            view.update(cx, |app, cx| {
                window.focus(&app.input.read(cx).focus_handle(cx), cx);
            });
        });
        let mut after = initial;
        if section == Section::Queue {
            after.queue.remove(0);
        } else {
            after.history.remove(0);
        }
        states.send_replace(after);
        cx.run_until_parked();
        act(cx, window, |window, cx| {
            window.simulate_next_frame(cx);
            window.render_frame(cx);
        });
        assert!(!present(cx, window, "track-options-menu"));
        assert!(focused(
            cx,
            window,
            if section == Section::Queue {
                ElementId::from(("queue-more", 11_u64))
            } else {
                ElementId::from(("history-more", 0_usize))
            }
        ));
    }
}

#[gpui_kit::test]
fn history_insertion_closes_old_menu_and_follows_the_same_track(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 0, 3);
    let (window, view, _, states) = open(cx, initial.clone());
    show(cx, &view, Section::History);
    click(cx, window, ("history-more", 1_usize));
    let mut after = initial;
    after.history.insert(0, history_entry(9));
    states.send_replace(after);
    cx.run_until_parked();
    act(cx, window, |window, cx| {
        window.simulate_next_frame(cx);
        window.render_frame(cx);
    });
    assert!(!present(cx, window, "track-options-menu"));
    assert!(focused(cx, window, ("history-more", 2_usize)));
}

#[gpui_kit::test]
fn switching_sections_from_either_open_menu_returns_to_the_input(cx: &mut TestAppContext) {
    for trigger in [
        ElementId::from("queue-options"),
        ElementId::from(("queue-more", 10_u64)),
    ] {
        let (window, _view, _, _) = open(cx, with_lists(Phase::Ready, 3, 3));
        click(cx, window, trigger);
        act(cx, window, |window, cx| window.press("ctrl-2", cx));
        assert!(focused(cx, window, "url-editor"));
        assert!(present(cx, window, ("history-row", 0_usize)));
        assert!(!present(cx, window, ("queue-row", 10_u64)));
        assert!(!present(cx, window, "track-options-menu"));
        assert!(!present(cx, window, "queue-options-menu"));
    }
}

#[gpui_kit::test]
fn keyboard_focus_paints_the_transport_inner_line_only_while_visible(cx: &mut TestAppContext) {
    let (window, _, _, _) = open(cx, playing(Phase::Playing, Some("Song"), 5));
    act(cx, window, |window, cx| {
        for _ in 0..20 {
            if window.find("pause-resume").focused() == Some(true) {
                break;
            }
            window.press("tab", cx);
        }
    });
    assert!(focused(cx, window, "pause-resume"));
    assert!(
        present(cx, window, "pause-resume-focus"),
        "keyboard focus paints the accent button's inner line"
    );
    assert!(
        !present(cx, window, "stop-focus") && !present(cx, window, "next-focus"),
        "only the focused button carries a line"
    );
    act(cx, window, |window, cx| window.hover("pause-resume", cx));
    assert!(
        focused(cx, window, "pause-resume"),
        "pointer modality does not blur"
    );
    assert!(
        !present(cx, window, "pause-resume-focus"),
        "pointer modality hides the keyboard line"
    );
}

/// The window's full tab cycle, as GPUI registers the stops: the spec order
/// settings, route pill, heart, seek, Stop, play or pause, Next, the field and
/// its trailing action, the collections, the rows, Playback, volume. Any stop
/// the walk cannot name fails the test.
fn walk_tab_cycle(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    view: &Entity<PlayerApp>,
    expected: &[(&'static str, ElementId)],
) {
    let names: Vec<&'static str> = expected.iter().map(|(name, _)| *name).collect();
    let mut seen: Vec<&'static str> = Vec::new();
    for _ in 0..(names.len() + 4) {
        let mut stop: Option<&'static str> = None;
        act(cx, window, |window, cx| {
            window.simulate_next_frame(cx);
            window.render_frame(cx);
            let (seek_focused, volume_focused) = {
                let app = view.read(cx);
                (
                    app.progress_focus.contains_focused(window, cx),
                    app.volume_focus.contains_focused(window, cx),
                )
            };
            if seek_focused {
                stop = Some("seek");
            } else if volume_focused {
                stop = Some("volume");
            }
            for (name, id) in expected {
                if stop.is_none()
                    && window
                        .try_find(id.clone())
                        .is_some_and(|element| element.focused() == Some(true))
                {
                    stop = Some(name);
                }
            }
        });
        let stop = stop.unwrap_or_else(|| unreachable!("the tab cycle reached an unknown stop"));
        if seen.first().is_some_and(|first| *first == stop) && seen.len() > 1 {
            break;
        }
        seen.push(stop);
        act(cx, window, |window, cx| window.press("tab", cx));
    }
    let first = names
        .iter()
        .position(|name| *name == seen[0])
        .unwrap_or_else(|| unreachable!("the cycle started on an unexpected stop"));
    let rotated: Vec<&'static str> = names
        .iter()
        .cycle()
        .skip(first)
        .take(seen.len())
        .copied()
        .collect();
    assert_eq!(seen, rotated, "the tab cycle follows the specified order");
    assert_eq!(
        seen.len(),
        names.len(),
        "the cycle covers every stop exactly once"
    );
}

fn controls_above_lists() -> Vec<(&'static str, ElementId)> {
    vec![
        ("settings", ElementId::from("settings")),
        ("route pill", ElementId::from("route-pill")),
        ("heart", ElementId::from("now-playing-favorite")),
        ("seek", ElementId::from("__seek")),
        ("Stop", ElementId::from("stop")),
        ("play or pause", ElementId::from("pause-resume")),
        ("Next", ElementId::from("next")),
        ("field", ElementId::from("url-editor")),
        ("field action", ElementId::from("play")),
    ]
}

fn footer_controls() -> Vec<(&'static str, ElementId)> {
    vec![
        ("Playback", ElementId::from("queue-options")),
        ("volume", ElementId::from("__volume")),
    ]
}

fn playing_with_queue() -> State {
    let mut initial = playing(Phase::Playing, Some("Song"), 5);
    initial.queue = with_lists(Phase::Ready, 2, 0).queue;
    initial.current_url = Some("https://www.youtube.com/watch?v=00000000010".into());
    initial
}

#[gpui_kit::test]
fn tab_order_walks_the_specified_cycle(cx: &mut TestAppContext) {
    let (window, view, _received, _states) = open(cx, playing_with_queue());
    let mut expected = controls_above_lists();
    expected.push(("collections", ElementId::from(("section-tab", 0_u64))));
    expected.push(("queue row 10", ElementId::from(("queue-more", 10_u64))));
    expected.push(("queue row 11", ElementId::from(("queue-more", 11_u64))));
    expected.extend(footer_controls());
    walk_tab_cycle(cx, window, &view, &expected);
}

#[gpui_kit::test]
fn tab_order_with_search_open_keeps_results_after_the_controls(cx: &mut TestAppContext) {
    let initial = playing_with_queue();
    let (window, view, mut received, states) = open(cx, initial.clone());
    act(cx, window, |window, cx| {
        window.click("url", cx);
        window.input("Bach cello", cx);
        window.press("enter", cx);
    });
    assert!(matches!(
        received.try_recv(),
        Ok(Command::Search { id: 1, query }) if query == "Bach cello"
    ));
    let mut found = snapshot(Phase::Playing, results());
    found.track = initial.track.clone();
    found.track_id = initial.track_id;
    found.current_url = initial.current_url.clone();
    found.queue = initial.queue;
    states.send_replace(found);
    settle(cx, window);
    let mut expected = controls_above_lists();
    expected.push(("search Back", ElementId::from("search-cancel")));
    let rows = [
        "search row 0",
        "search row 1",
        "search row 2",
        "search row 3",
        "search row 4",
    ];
    for (index, name) in rows.into_iter().enumerate() {
        expected.push((name, ElementId::from(format!("search-row-{index}"))));
    }
    expected.extend(footer_controls());
    walk_tab_cycle(cx, window, &view, &expected);
}

#[gpui_kit::test]
fn tab_order_on_the_history_tab_walks_history_rows(cx: &mut TestAppContext) {
    let mut initial = playing_with_queue();
    initial.history = with_lists(Phase::Ready, 0, 2).history;
    let (window, view, _, _) = open(cx, initial);
    show(cx, &view, Section::History);
    let mut expected = controls_above_lists();
    expected.push(("collections", ElementId::from(("section-tab", 1_u64))));
    expected.push(("history actions", ElementId::from("history-actions")));
    expected.push((
        "history row 0 play",
        ElementId::from(("history-play", 0_usize)),
    ));
    expected.push((
        "history row 0 more",
        ElementId::from(("history-more", 0_usize)),
    ));
    expected.push((
        "history row 1 play",
        ElementId::from(("history-play", 1_usize)),
    ));
    expected.push((
        "history row 1 more",
        ElementId::from(("history-more", 1_usize)),
    ));
    expected.extend(footer_controls());
    walk_tab_cycle(cx, window, &view, &expected);
}

#[gpui_kit::test]
fn the_smallest_targets_keep_their_promised_sizes(cx: &mut TestAppContext) {
    for (width, height) in window_sizes() {
        let ((window, _, _, _), _) = open_at(cx, with_lists(Phase::Ready, 2, 0), width, height);
        let more = bounds(cx, window, ("queue-more", 10_u64));
        assert!(
            more.size.height >= px(24.),
            "{width}: the row's More action keeps its 24 px target"
        );
        let trailing = bounds(cx, window, "play");
        assert_eq!(
            trailing.size.height,
            crate::style::size::ROW,
            "{width}: the field's trailing hit area stays the fixed row size"
        );
    }
}
