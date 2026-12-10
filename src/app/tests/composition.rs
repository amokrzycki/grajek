//! Main-player composition: composer recognition and confirmed-add feedback, queue row
//! keyboard model, focus after removal, and the state-specific skeletons.
use super::support::{results, snapshot};
use super::*;
use crate::app::composer::LinkKind;

const CANONICAL: &str = "https://www.youtube.com/watch?v=aqz-KE-bpKQ";
const VIDEO: &str = "https://youtu.be/aqz-KE-bpKQ";
const PLAYLIST_WATCH: &str =
    "https://www.youtube.com/watch?v=aqz-KE-bpKQ&list=PLx0sYbCqOb8TBPRdmBHs5Iftvv9TPboYG";
const PLAYLIST: &str = "https://www.youtube.com/playlist?list=PLx0sYbCqOb8TBPRdmBHs5Iftvv9TPboYG";

pub(super) fn tab_until(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    id: impl Into<ElementId>,
) {
    let id = id.into();
    for _ in 0..40 {
        if focused(cx, window, id.clone()) {
            return;
        }
        act(cx, window, |window, cx| {
            window.press("tab", cx);
            window.simulate_next_frame(cx);
            window.render_frame(cx);
        });
    }
    assert!(
        focused(cx, window, id.clone()),
        "keyboard focus never reached {id:?}"
    );
}

#[test]
fn links_are_recognized_locally() {
    assert_eq!(LinkKind::of(""), LinkKind::Empty);
    assert_eq!(LinkKind::of("   "), LinkKind::Empty);
    assert_eq!(LinkKind::of(VIDEO), LinkKind::Video);
    assert_eq!(LinkKind::of(PLAYLIST_WATCH), LinkKind::VideoInPlaylist);
    assert_eq!(LinkKind::of(PLAYLIST), LinkKind::Playlist);
    assert_eq!(LinkKind::of("not a link"), LinkKind::Query);
    assert_eq!(
        LinkKind::of("https://example.com/watch?v=aqz-KE-bpKQ"),
        LinkKind::Other
    );
}

#[gpui_kit::test]
fn enqueue_result_releases_a_repeated_refusal(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 100, 0);
    let (window, _view, mut received, states) = open(cx, initial.clone());
    type_link(cx, window, VIDEO);
    let mut refused = initial;
    refused.error = Some(format!(
        "The queue is full ({} tracks).",
        crate::queue::QUEUE_LIMIT
    ));
    for request_id in 1..=2 {
        act(cx, window, |window, cx| window.press("ctrl-enter", cx));
        assert!(matches!(
            received.try_recv(),
            Ok(Command::EnqueueRequest {
                placement: crate::player::Placement::End,
                ..
            })
        ));
        refused.enqueue_result = Some(crate::player::EnqueueResult {
            request_id,
            item_id: None,
        });
        states.send_replace(refused.clone());
        settle(cx, window);
    }
}

#[gpui_kit::test]
fn enqueue_result_survives_consumption_before_the_ui_reads_it(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Playing, 1, 0);
    let (window, _view, mut received, states) = open(cx, initial.clone());
    type_link(cx, window, VIDEO);
    act(cx, window, |window, cx| window.press("enter", cx));
    assert!(matches!(
        received.try_recv(),
        Ok(Command::EnqueueRequest {
            placement: crate::player::Placement::End,
            ..
        })
    ));
    let mut consumed = initial;
    consumed.queue.clear();
    consumed.enqueue_result = Some(crate::player::EnqueueResult {
        request_id: 1,
        item_id: Some(99),
    });
    states.send_replace(consumed);
    settle(cx, window);
    assert_eq!(input(cx, window), "");
    type_link(cx, window, VIDEO);
    act(cx, window, |window, cx| window.press("enter", cx));
    assert!(matches!(
        received.try_recv(),
        Ok(Command::EnqueueRequest { id: 2, .. })
    ));
}

#[gpui_kit::test]
fn enter_and_ctrl_enter_follow_the_phase(cx: &mut TestAppContext) {
    for phase in [Phase::Playing, Phase::Paused] {
        let (window, _, mut received, _) = open(cx, with_lists(phase, 1, 0));
        type_link(cx, window, VIDEO);
        act(cx, window, |window, cx| window.press("enter", cx));
        assert!(
            matches!(received.try_recv(), Ok(Command::EnqueueRequest { placement: crate::player::Placement::End, value: url, .. }) if url == VIDEO),
            "{phase:?}: Enter adds to the queue"
        );
        act(cx, window, |window, cx| window.press("ctrl-enter", cx));
        assert!(
            matches!(received.try_recv(), Ok(Command::Play(url)) if url == VIDEO),
            "{phase:?}: Ctrl+Enter plays now"
        );
    }
    // Every other phase keeps the original mapping.
    for phase in [Phase::Ready, Phase::Error] {
        let (window, _, mut received, _) = open(cx, with_lists(phase, 1, 0));
        type_link(cx, window, VIDEO);
        act(cx, window, |window, cx| window.press("enter", cx));
        assert!(
            matches!(received.try_recv(), Ok(Command::Play(url)) if url == VIDEO),
            "{phase:?}: Enter plays now"
        );
        act(cx, window, |window, cx| window.press("ctrl-enter", cx));
        assert!(
            matches!(received.try_recv(), Ok(Command::EnqueueRequest { placement: crate::player::Placement::End, value: url, .. }) if url == VIDEO),
            "{phase:?}: Ctrl+Enter adds to the queue"
        );
    }
}

#[gpui_kit::test]
fn query_enter_searches_in_every_phase(cx: &mut TestAppContext) {
    for phase in [Phase::Playing, Phase::Paused, Phase::Ready, Phase::Error] {
        let (window, _, mut received, _) = open(cx, with_lists(phase, 1, 0));
        type_link(cx, window, "Bach cello");
        act(cx, window, |window, cx| window.press("enter", cx));
        assert!(
            matches!(received.try_recv(), Ok(Command::Search { query, .. }) if query == "Bach cello"),
            "{phase:?}: Enter searches"
        );
        act(cx, window, |window, cx| window.press("ctrl-enter", cx));
        assert!(
            received.try_recv().is_err(),
            "{phase:?}: Ctrl+Enter never sends a playback or queue command"
        );
        assert_eq!(
            status(cx, window),
            "Search, then select a result to add or queue next."
        );
    }
}

#[gpui_kit::test]
fn pasting_a_link_only_describes_it(cx: &mut TestAppContext) {
    let (window, _view, mut received, _) = open(cx, state(Phase::Ready));
    assert_eq!(status(cx, window), "");
    type_link(cx, window, VIDEO);
    for id in ["play-now", "enqueue", "enqueue-next", "import-playlist"] {
        assert!(
            present(cx, window, id),
            "a video link offers the {id} capsule"
        );
    }
    type_link(cx, window, PLAYLIST_WATCH);
    assert!(
        !button(cx, window, "import-playlist").1,
        "a watch link inside a playlist enables Import playlist"
    );
    type_link(cx, window, PLAYLIST);
    assert!(!button(cx, window, "import-playlist").1);
    type_link(cx, window, "half-typed");
    assert_eq!(status(cx, window), "", "unrecognized text is never scolded");
    assert_eq!(input(cx, window), "half-typed", "the text is untouched");
    assert!(
        received.try_recv().is_err(),
        "recognition never plays or imports"
    );
}

#[gpui_kit::test]
fn the_composer_is_one_frame_with_play_attached(cx: &mut TestAppContext) {
    for (width, height) in window_sizes() {
        let ((window, _, _, _), _) = open_at(cx, state(Phase::Ready), width, height);
        type_link(cx, window, PLAYLIST);
        let frame = bounds(cx, window, "url");
        let play = bounds(cx, window, "play");
        let editor = bounds(cx, window, "url-editor");
        assert!(play.left() > frame.left() && play.right() <= frame.right());
        assert!(play.top() >= frame.top() && play.bottom() <= frame.bottom());
        assert!(
            editor.size.width >= px(width - 32. - 140.),
            "{width}: a long link keeps at least {} px to edit in",
            width - 32. - 140.
        );
        assert!(!present(cx, window, "url-more"), "no one-item More menu");
        assert!(
            present(cx, window, "import-playlist"),
            "import stays visible"
        );
        let add = bounds(cx, window, "enqueue");
        assert!(
            add.top() >= frame.bottom(),
            "queue and import actions sit under the frame"
        );
    }
}

#[gpui_kit::test]
fn an_empty_idle_player_has_no_headline_or_transport_but_keeps_footer_volume(
    cx: &mut TestAppContext,
) {
    let (window, _, _, _) = open(cx, state(Phase::Ready));
    for id in ["title", "pause-resume", "stop", "next", "seek-status"] {
        assert!(
            !present(cx, window, id),
            "{id} must not appear in an empty idle player"
        );
    }
    assert!(present(cx, window, "play") && present(cx, window, "queue-empty"));
    // Volume stays settable before anything plays, in the same right-hand slot as elsewhere.
    let volume = bounds(cx, window, "volume-percent");
    let inset = DEFAULT_WINDOW.width - px(16.);
    assert!(volume.right() <= inset + px(1.) && volume.right() >= inset - px(1.));
    let footer = bounds(cx, window, "audio-footer");
    assert!(volume.top() >= footer.top() && volume.bottom() <= footer.bottom());
}

#[gpui_kit::test]
fn an_idle_pending_queue_starts_above_the_collection_with_footer_volume(cx: &mut TestAppContext) {
    let (window, _, mut received, _) = open(cx, with_lists(Phase::Ready, 3, 0));
    assert!(!present(cx, window, "title"));
    let start = bounds(cx, window, "next");
    assert!(
        start.size.width < px(160.),
        "Play Queue is not a full-width bar"
    );
    assert!(bounds(cx, window, "volume-percent").top() > start.bottom());
    click(cx, window, "next");
    assert!(matches!(received.try_recv(), Ok(Command::Next)));
}

#[gpui_kit::test]
fn the_idle_headline_matches_the_title_scale_and_fits_the_minimum_window(cx: &mut TestAppContext) {
    for ((width, height), headline) in window_sizes().into_iter().zip([27., 25.]) {
        let ((window, _, _, _), _) = open_at(
            cx,
            State {
                available: false,
                ..state(Phase::Error)
            },
            width,
            height,
        );
        let title = bounds(cx, window, "title");
        assert_eq!(
            title.size.height,
            px(headline),
            "{width}x{height}: the idle headline follows the title scale"
        );
        assert!(
            bounds(cx, window, "setup-next-step").bottom()
                <= bounds(cx, window, "audio-footer").top(),
            "{width}x{height}: idle guidance stays above the footer"
        );
    }
}

#[gpui_kit::test]
fn a_confirmed_add_clears_the_field_and_is_acknowledged(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 2, 0);
    let (window, _view, mut received, states) = open(cx, initial.clone());
    type_link(cx, window, VIDEO);
    act(cx, window, |window, cx| window.press("ctrl-enter", cx));
    assert!(
        matches!(received.try_recv(), Ok(Command::EnqueueRequest { value: url, placement: crate::player::Placement::End, .. }) if url == VIDEO)
    );
    // Nothing is claimed before the controller answers; the text stays and a repeat is ignored.
    assert_eq!(input(cx, window), VIDEO);
    act(cx, window, |window, cx| window.press("ctrl-enter", cx));
    assert!(
        received.try_recv().is_err(),
        "a repeat of the unanswered text is ignored"
    );
    states.send_replace(State {
        position: Duration::from_secs(1),
        ..initial.clone()
    });
    settle(cx, window);
    assert_eq!(
        input(cx, window),
        VIDEO,
        "an unrelated snapshot is not an acknowledgement"
    );
    let mut acknowledged = initial;
    acknowledged.enqueue_result = Some(crate::player::EnqueueResult {
        request_id: 1,
        item_id: Some(99),
    });
    acknowledged.queue.push(QueueItem {
        id: 99,
        url: CANONICAL.into(),
        title: Some("Aqua".into()),
        title_unavailable: false,
    });
    states.send_replace(acknowledged);
    settle(cx, window);
    assert_eq!(
        input(cx, window),
        "",
        "the submitted text is cleared on confirmation"
    );
    assert_eq!(status(cx, window), "Added as #3, Aqua");
    // Typing starts a new entry and retires the confirmation.
    type_link(cx, window, "x");
    assert_eq!(status(cx, window), "");
}

#[gpui_kit::test]
fn a_refused_add_keeps_the_text_and_can_be_retried(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 1, 0);
    let (window, _view, mut received, states) = open(cx, initial.clone());
    type_link(cx, window, "https://youtu.be/zzzzzzzzzzz");
    act(cx, window, |window, cx| window.press("ctrl-enter", cx));
    assert!(matches!(
        received.try_recv(),
        Ok(Command::EnqueueRequest {
            placement: crate::player::Placement::End,
            ..
        })
    ));
    states.send_replace(State {
        error: Some("Could not add that link.".into()),
        enqueue_result: Some(crate::player::EnqueueResult {
            request_id: 1,
            item_id: None,
        }),
        ..initial
    });
    settle(cx, window);
    assert_eq!(
        input(cx, window),
        "https://youtu.be/zzzzzzzzzzz",
        "validation failure keeps the text"
    );
    assert!(
        !status(cx, window).starts_with("Added to queue"),
        "a refusal never claims an add"
    );
    act(cx, window, |window, cx| window.press("ctrl-enter", cx));
    assert!(
        matches!(
            received.try_recv(),
            Ok(Command::EnqueueRequest {
                placement: crate::player::Placement::End,
                ..
            })
        ),
        "retry is allowed after a refusal"
    );
}

#[gpui_kit::test]
fn text_typed_after_submitting_survives_the_acknowledgement(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 1, 0);
    let (window, _view, mut received, states) = open(cx, initial.clone());
    type_link(cx, window, VIDEO);
    act(cx, window, |window, cx| window.press("ctrl-enter", cx));
    assert!(matches!(
        received.try_recv(),
        Ok(Command::EnqueueRequest {
            placement: crate::player::Placement::End,
            ..
        })
    ));
    act(cx, window, |window, cx| window.input("&t=30", cx));
    let mut acknowledged = initial;
    acknowledged.enqueue_result = Some(crate::player::EnqueueResult {
        request_id: 1,
        item_id: Some(99),
    });
    acknowledged.queue.push(QueueItem {
        id: 99,
        url: CANONICAL.into(),
        title: None,
        title_unavailable: false,
    });
    states.send_replace(acknowledged);
    settle(cx, window);
    assert_eq!(input(cx, window), format!("{VIDEO}&t=30"));
}

#[gpui_kit::test]
fn adding_nothing_says_so_locally(cx: &mut TestAppContext) {
    let (window, _, mut received, _) = open(cx, state(Phase::Ready));
    act(cx, window, |window, cx| window.press("ctrl-enter", cx));
    assert!(received.try_recv().is_err(), "an empty field sends nothing");
    assert_eq!(status(cx, window), "Paste a link first.");
}

#[gpui_kit::test]
fn the_placeholder_follows_the_window_across_420px(cx: &mut TestAppContext) {
    let ((window, view, ..), _) = open_full(cx, state(Phase::Ready));
    let placeholder = |cx: &TestAppContext, view: &Entity<PlayerApp>| {
        cx.update(|cx| {
            view.read(cx)
                .input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string()
        })
    };
    assert_eq!(
        placeholder(cx, &view),
        "Add a link or search YouTube",
        "the default width keeps the long placeholder"
    );
    act(cx, window, |window, cx| {
        window.resize(MIN_WINDOW);
        window.bounds_changed(cx);
    });
    settle(cx, window);
    assert_eq!(
        placeholder(cx, &view),
        "Add a link or search",
        "the minimum width shortens the placeholder"
    );
    act(cx, window, |window, cx| {
        window.resize(DEFAULT_WINDOW);
        window.bounds_changed(cx);
    });
    settle(cx, window);
    assert_eq!(
        placeholder(cx, &view),
        "Add a link or search YouTube",
        "growing back restores the long placeholder"
    );
}

#[gpui_kit::test]
fn a_playlist_link_names_its_video_in_the_row(cx: &mut TestAppContext) {
    for (width, height) in window_sizes() {
        let ((window, ..), _) = open_at(cx, with_lists(Phase::Playing, 2, 0), width, height);
        type_link(cx, window, PLAYLIST_WATCH);
        assert_eq!(
            text(cx, window, "video-note-text"),
            "Video in a playlist. Play and queue actions use this video only.",
            "{width}: the note rides the row beside the capsules"
        );
        assert!(
            present(cx, window, "import-playlist"),
            "{width}: the capsules stay"
        );
        type_link(cx, window, VIDEO);
        assert!(
            !present(cx, window, "video-note"),
            "{width}: a plain video link carries no note"
        );
    }
}

#[gpui_kit::test]
fn a_refused_enqueue_shows_the_controller_error_in_the_row(cx: &mut TestAppContext) {
    let (window, _, mut received, states) = open(cx, with_lists(Phase::Ready, 2, 0));
    act(cx, window, |window, cx| {
        window.click("url", cx);
        window.input(CANONICAL, cx);
        window.press("ctrl-enter", cx);
    });
    assert!(
        matches!(received.try_recv(), Ok(Command::EnqueueRequest { .. })),
        "the request is sent"
    );
    let mut refused = with_lists(Phase::Playing, 2, 0);
    refused.error = Some("The queue is full (100 tracks).".into());
    states.send_replace(answered(refused, 1, None));
    settle(cx, window);
    assert_eq!(
        status(cx, window),
        "The queue is full (100 tracks).",
        "the refusal stays visible in the row"
    );
    assert!(
        !present(cx, window, "error"),
        "the row already shows the refusal, so the stage callout does not repeat it"
    );
    act(cx, window, |window, cx| {
        window.click("url", cx);
        window.press("ctrl-a", cx);
        window.input("https://youtu.be/dQw4w9WgXcQ", cx);
    });
    assert_eq!(status(cx, window), "", "any edit retires the refusal");
}

#[gpui_kit::test]
fn the_row_keeps_its_8px_gap_under_the_field(cx: &mut TestAppContext) {
    for (width, height) in window_sizes() {
        let ((window, ..), _) = open_at(cx, with_lists(Phase::Playing, 6, 0), width, height);
        let field = bounds(cx, window, "url");
        let row = bounds(cx, window, "link-status");
        assert_eq!(
            row.top() - field.bottom(),
            px(8.),
            "{width}: the field and the 32 px row keep their gap"
        );
        assert_eq!(row.size.height, px(32.), "{width}: the row stays 32 px");
    }
}

#[gpui_kit::test]
fn the_status_line_never_moves_the_queue(cx: &mut TestAppContext) {
    for (width, height) in window_sizes() {
        let ((window, _, _, states), _) =
            open_at(cx, with_lists(Phase::Playing, 6, 0), width, height);
        let before = bounds(cx, window, "queue-region");
        type_link(cx, window, PLAYLIST);
        assert_eq!(
            bounds(cx, window, "queue-region"),
            before,
            "{width}: recognition shifts nothing"
        );
        act(cx, window, |window, cx| window.press("ctrl-enter", cx));
        assert_eq!(
            bounds(cx, window, "queue-region"),
            before,
            "{width}: feedback shifts nothing"
        );
        // A phase change re-cards the stage without moving the composer: the card
        // reserves the title, channel, seek and times slots.
        let long_title = "Żółć Привет 音楽 a long Unicode stage title ".repeat(6);
        let stage = playing(Phase::Playing, Some(&long_title), 84);
        let mut six = with_lists(Phase::Playing, 6, 0);
        six.track = stage.track.clone();
        six.track_id = 1;
        six.position = stage.position;
        let composer = bounds(cx, window, "link-entry");
        for snapshot in [
            stage.clone(),
            State {
                phase: Phase::Paused,
                ..stage.clone()
            },
            State {
                phase: Phase::Connecting,
                track: None,
                position: Duration::ZERO,
                ..six.clone()
            },
            State {
                phase: Phase::Resolving,
                track: None,
                position: Duration::ZERO,
                ..six.clone()
            },
            State {
                phase: Phase::Error,
                track: None,
                position: Duration::ZERO,
                ..six.clone()
            },
            stage,
        ] {
            let (expected_title, expected_word) = match snapshot.phase {
                Phase::Connecting => (Some("Joining voice…"), Some("Joining voice…")),
                Phase::Resolving => (Some("Preparing your track…"), Some("Preparing…")),
                // The last confirmed title survives the error, per the stage contract.
                Phase::Error => (Some(long_title.as_str()), Some("Error")),
                _ => (None, None),
            };
            states.send_replace(snapshot);
            settle(cx, window);
            assert!(
                present(cx, window, "stage-card"),
                "{width}: the card is on stage"
            );
            if let Some(expected) = expected_word {
                assert_eq!(text(cx, window, "seek-status"), expected);
            }
            if let Some(expected) = expected_title {
                assert_eq!(text(cx, window, "title"), expected);
            }
            assert_eq!(
                bounds(cx, window, "link-entry"),
                composer,
                "{width}: a phase change never moves the composer"
            );
            assert_eq!(
                bounds(cx, window, "queue-region"),
                before,
                "{width}: a phase change never moves the queue"
            );
        }
    }
}

#[gpui_kit::test]
fn the_ready_card_reserves_the_stage_card_height(cx: &mut TestAppContext) {
    for (width, height) in window_sizes() {
        let ((window, _, _, states), _) =
            open_at(cx, with_lists(Phase::Ready, 6, 0), width, height);
        assert!(
            present(cx, window, "stage-card"),
            "{width}: the ready card is on stage"
        );
        assert_eq!(text(cx, window, "stage-ready"), "6 tracks in Up next");
        let composer = bounds(cx, window, "link-entry");

        states.send_replace(with_lists(Phase::Initializing, 6, 0));
        settle(cx, window);
        assert_eq!(text(cx, window, "title"), "Starting Grajek…");
        assert_eq!(
            bounds(cx, window, "link-entry"),
            composer,
            "{width}: Initializing keeps the composer seated"
        );

        let long_title = "Żółć Привет 音楽 a long Unicode stage title ".repeat(6);
        states.send_replace(playing(Phase::Playing, Some(&long_title), 84));
        settle(cx, window);
        assert_eq!(text(cx, window, "seek-status"), "Playing");
        assert_eq!(
            bounds(cx, window, "link-entry"),
            composer,
            "{width}: Playing keeps the composer seated"
        );
    }
}

#[gpui_kit::test]
fn the_round_transport_keeps_its_anatomy_at_both_sizes(cx: &mut TestAppContext) {
    for (width, height) in window_sizes() {
        let ((window, _, _, states), _) =
            open_at(cx, playing(Phase::Playing, Some("Song"), 84), width, height);
        let compact = height < DEFAULT_WINDOW.height.as_f32();
        let (edge, accent) = if compact { (32., 44.) } else { (36., 52.) };
        for (id, expected) in [("stop", edge), ("pause-resume", accent), ("next", edge)] {
            let button = bounds(cx, window, id);
            assert_eq!(
                button.size.width,
                gpui_kit::px(expected),
                "{width}: {id} keeps its fixed edge"
            );
            assert_eq!(
                button.size.height, button.size.width,
                "{width}: {id} stays square"
            );
        }
        let stop = bounds(cx, window, "stop");
        let toggle = bounds(cx, window, "pause-resume");
        let next = bounds(cx, window, "next");
        assert_eq!(
            toggle.left() - stop.right(),
            gpui_kit::px(20.),
            "{width}: the transport keeps its gap"
        );
        assert_eq!(
            next.left() - toggle.right(),
            gpui_kit::px(20.),
            "{width}: the transport keeps its gap"
        );
        let slider = bounds(cx, window, "seek-slider");
        for snapshot in [
            playing(Phase::Paused, Some("Song"), 84),
            playing(Phase::Playing, Some("Song"), 90),
        ] {
            states.send_replace(snapshot);
            settle(cx, window);
            assert_eq!(
                bounds(cx, window, "seek-slider").size.width,
                slider.size.width,
                "{width}: the slider width never changes between states"
            );
        }
    }
}

#[gpui_kit::test]
fn alt_arrows_and_delete_act_on_the_focused_entry(cx: &mut TestAppContext) {
    let (window, _, mut received, _) = open(cx, with_lists(Phase::Ready, 3, 0));
    tab_until(cx, window, ("queue-more", 10_u64));
    act(cx, window, |window, cx| window.press("alt-up", cx));
    assert!(
        received.try_recv().is_err(),
        "the first entry cannot move up"
    );
    act(cx, window, |window, cx| window.press("alt-down", cx));
    assert!(matches!(
        received.try_recv(),
        Ok(Command::Shift { id: 10, up: false })
    ));
    act(cx, window, |window, cx| window.press("delete", cx));
    assert!(matches!(received.try_recv(), Ok(Command::Dequeue(10))));
    tab_until(cx, window, ("queue-more", 12_u64));
    act(cx, window, |window, cx| window.press("alt-down", cx));
    assert!(
        received.try_recv().is_err(),
        "the last entry cannot move down"
    );
    act(cx, window, |window, cx| window.press("alt-up", cx));
    assert!(matches!(
        received.try_recv(),
        Ok(Command::Shift { id: 12, up: true })
    ));
}

#[gpui_kit::test]
fn removing_the_focused_entry_keeps_focus_in_the_list(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 3, 0);
    let (window, _, mut received, states) = open(cx, initial.clone());
    tab_until(cx, window, ("queue-more", 11_u64));
    act(cx, window, |window, cx| window.press("delete", cx));
    assert!(matches!(received.try_recv(), Ok(Command::Dequeue(11))));
    let mut after = initial;
    after.queue.remove(1);
    states.send_replace(after.clone());
    settle(cx, window);
    assert!(
        focused(cx, window, ("queue-more", 12_u64)),
        "focus lands on the entry that took its place"
    );
    // Removing the last entry moves focus to the new last one.
    act(cx, window, |window, cx| window.press("delete", cx));
    assert!(matches!(received.try_recv(), Ok(Command::Dequeue(12))));
    after.queue.remove(1);
    states.send_replace(after.clone());
    settle(cx, window);
    assert!(focused(cx, window, ("queue-more", 10_u64)));
    // An emptied queue hands focus back to the link field.
    act(cx, window, |window, cx| window.press("delete", cx));
    assert!(matches!(received.try_recv(), Ok(Command::Dequeue(10))));
    after.queue.clear();
    states.send_replace(after);
    settle(cx, window);
    assert!(focused(cx, window, "url-editor"));
}

#[gpui_kit::test]
fn a_moved_entry_keeps_keyboard_focus(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 3, 0);
    let (window, _, mut received, states) = open(cx, initial.clone());
    tab_until(cx, window, ("queue-more", 10_u64));
    act(cx, window, |window, cx| window.press("alt-down", cx));
    assert!(matches!(
        received.try_recv(),
        Ok(Command::Shift { id: 10, up: false })
    ));
    let mut after = initial;
    after.queue.swap(0, 1);
    states.send_replace(after);
    settle(cx, window);
    assert!(
        focused(cx, window, ("queue-more", 10_u64)),
        "focus follows the entry, not the slot"
    );
}

#[gpui_kit::test]
fn the_next_entry_is_marked_and_the_empty_queue_is_calm(cx: &mut TestAppContext) {
    let (window, _view, _, _) = open(cx, with_lists(Phase::Playing, 3, 0));
    let first = bounds(cx, window, ("queue-title", 10_u64));
    let second = bounds(cx, window, ("queue-title", 11_u64));
    assert!(second.top() > first.top());
    assert!(present(cx, window, ("queue-row", 12_u64)));
    assert!(!present(cx, window, "queue-empty"));
    let (window, _, _, _) = open(cx, with_lists(Phase::Playing, 0, 0));
    let mut empty = String::new();
    act(cx, window, |window, _| {
        empty = window
            .find("queue-empty")
            .label()
            .unwrap_or_default()
            .to_owned();
    });
    assert!(
        !empty.to_lowercase().contains("paste"),
        "the empty queue does not repeat the composer: {empty}"
    );
}

#[gpui_kit::test]
fn both_native_sizes_keep_the_three_regions_ordered(cx: &mut TestAppContext) {
    for (width, height) in window_sizes() {
        for initial in [
            with_lists(Phase::Playing, 6, 3),
            with_lists(Phase::Paused, 0, 0),
            with_lists(Phase::Ready, 4, 2),
            state(Phase::Ready),
        ] {
            let ((window, _, _, _), _) = open_at(cx, initial, width, height);
            let header = bounds(cx, window, "player-header");
            let composer = bounds(cx, window, "link-entry");
            let queue = bounds(cx, window, "queue-region");
            assert!(header.bottom() <= composer.top() && composer.bottom() <= queue.top());
            assert!(
                composer.bottom() + px(8.) < queue.top() + px(1.),
                "{width}: regions are separated"
            );
            assert!(queue.bottom() <= px(height - 16. + 1.));
            assert!(
                queue.size.height >= px(96.),
                "{width}: the queue keeps room for rows"
            );
        }
    }
}

#[gpui_kit::test]
fn another_command_retires_the_added_line(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 1, 0);
    let (window, _view, mut received, states) = open(cx, initial.clone());
    type_link(cx, window, VIDEO);
    act(cx, window, |window, cx| window.press("ctrl-enter", cx));
    assert!(matches!(
        received.try_recv(),
        Ok(Command::EnqueueRequest {
            placement: crate::player::Placement::End,
            ..
        })
    ));
    let mut acknowledged = initial;
    acknowledged.enqueue_result = Some(crate::player::EnqueueResult {
        request_id: 1,
        item_id: Some(99),
    });
    acknowledged.queue.push(QueueItem {
        id: 99,
        url: CANONICAL.into(),
        title: Some("Aqua".into()),
        title_unavailable: false,
    });
    states.send_replace(acknowledged);
    settle(cx, window);
    assert!(status(cx, window).starts_with("Added as #"));
    click(cx, window, "next");
    assert!(matches!(received.try_recv(), Ok(Command::Next)));
    assert_eq!(status(cx, window), "");
}

#[gpui_kit::test]
fn only_the_matching_entry_confirms_an_add(cx: &mut TestAppContext) {
    let initial = with_lists(Phase::Ready, 1, 0);
    let (window, _view, mut received, states) = open(cx, initial.clone());
    type_link(cx, window, VIDEO);
    act(cx, window, |window, cx| window.press("ctrl-enter", cx));
    assert!(matches!(
        received.try_recv(),
        Ok(Command::EnqueueRequest {
            placement: crate::player::Placement::End,
            ..
        })
    ));
    // A playlist import or History add lands first: someone else's entry.
    let mut other = initial;
    other.queue.push(QueueItem {
        id: 50,
        url: CANONICAL.into(),
        title: Some("Someone else".into()),
        title_unavailable: false,
    });
    states.send_replace(other.clone());
    settle(cx, window);
    assert_eq!(
        input(cx, window),
        VIDEO,
        "the text is kept until this request is answered"
    );
    assert_eq!(status(cx, window), "");
    // Then the controller refuses the Enqueue: the text must still be there.
    other.error = Some("Could not add that link.".into());
    other.enqueue_result = Some(crate::player::EnqueueResult {
        request_id: 1,
        item_id: None,
    });
    states.send_replace(other.clone());
    settle(cx, window);
    assert_eq!(input(cx, window), VIDEO);
    // A retry that is accepted is confirmed by its own entry only.
    act(cx, window, |window, cx| window.press("ctrl-enter", cx));
    assert!(matches!(
        received.try_recv(),
        Ok(Command::EnqueueRequest {
            placement: crate::player::Placement::End,
            ..
        })
    ));
    other.queue.push(QueueItem {
        id: 51,
        url: CANONICAL.into(),
        title: Some("Aqua".into()),
        title_unavailable: false,
    });
    other.enqueue_result = Some(crate::player::EnqueueResult {
        request_id: 2,
        item_id: Some(51),
    });
    states.send_replace(other);
    settle(cx, window);
    assert_eq!(input(cx, window), "");
    assert_eq!(status(cx, window), "Added as #3, Aqua");
}

#[gpui_kit::test]
fn focus_survives_moves_to_both_boundaries_and_shortcuts_still_work(cx: &mut TestAppContext) {
    for up in [true, false] {
        let initial = with_lists(Phase::Ready, 3, 0);
        let (window, _, mut received, states) = open(cx, initial.clone());
        tab_until(cx, window, ("queue-more", 11_u64));
        act(cx, window, |window, cx| {
            window.press(if up { "alt-up" } else { "alt-down" }, cx);
        });
        assert!(
            matches!(received.try_recv(), Ok(Command::Shift { id: 11, up: sent }) if sent == up)
        );
        let mut after = initial;
        after.queue.swap(1, if up { 0 } else { 2 });
        states.send_replace(after);
        settle(cx, window);
        assert!(
            focused(cx, window, ("queue-more", 11_u64)),
            "stable trigger retains usable focus at the boundary"
        );
        act(cx, window, |window, cx| {
            window.press(if up { "alt-up" } else { "alt-down" }, cx);
        });
        assert!(received.try_recv().is_err(), "boundary move is ignored");
        act(cx, window, |window, cx| window.press("tab", cx));
        assert!(
            !focused(cx, window, ("queue-more", 11_u64)),
            "Tab is not stranded"
        );
    }
}

#[test]
fn queries_never_swallow_url_recovery() {
    for value in [
        "Bach: cello suites",
        "巴赫 大提琴",
        "--help",
        "ordinary words",
    ] {
        assert_eq!(LinkKind::of(value), LinkKind::Query, "{value}");
    }
    for value in [
        "https:/youtu.be/x",
        "youtu.be/short",
        "youtube.com/watch?v=bad",
        "https://example.com/music",
        "file:/tmp/music",
        "data:audio",
        "javascript:alert(1)",
        "Bach:Cello",
        "m.youtube.com",
        "music.youtube.com",
        "www.example.com",
        "example.com/music",
        "youtube.com.evil/watch",
        "https://user:password@youtube.com/watch?v=aqz-KE-bpKQ",
    ] {
        assert_eq!(LinkKind::of(value), LinkKind::Other, "{value}");
    }
}

#[gpui_kit::test]
fn the_row_keeps_its_32_px_in_every_state(cx: &mut TestAppContext) {
    for (width, height) in window_sizes() {
        let initial = with_lists(Phase::Playing, 6, 0);
        let ((window, _, mut received, states), _) = open_at(cx, initial.clone(), width, height);
        let before = bounds(cx, window, "queue-region");
        let row = px(32.);
        assert_eq!(
            bounds(cx, window, "link-status").size.height,
            row,
            "{width}: the empty row is reserved"
        );
        type_link(cx, window, VIDEO);
        assert_eq!(
            bounds(cx, window, "link-status").size.height,
            row,
            "{width}: capsules keep the row's height"
        );
        assert_eq!(bounds(cx, window, "queue-region"), before);
        // A confirmed insertion replaces the capsules with the status capsule;
        // while Playing, plain Enter queues.
        act(cx, window, |window, cx| window.press("enter", cx));
        assert!(received.try_recv().is_ok());
        let mut acknowledged = initial;
        acknowledged.queue.push(QueueItem {
            id: 99,
            url: CANONICAL.into(),
            title: Some("Aqua".into()),
            title_unavailable: false,
        });
        acknowledged.enqueue_result = Some(crate::player::EnqueueResult {
            request_id: 1,
            item_id: Some(99),
        });
        states.send_replace(acknowledged.clone());
        settle(cx, window);
        assert_eq!(status(cx, window), "Added as #7, Aqua");
        assert_eq!(
            bounds(cx, window, "link-status").size.height,
            row,
            "{width}: the confirmation keeps the row's height"
        );
        assert_eq!(bounds(cx, window, "queue-region"), before);
        acknowledged.import = crate::playlist::ImportStatus::Importing;
        states.send_replace(acknowledged.clone());
        settle(cx, window);
        assert_eq!(status(cx, window), "Importing playlist…");
        acknowledged.import = crate::playlist::ImportStatus::Failed("Playlist unavailable.".into());
        states.send_replace(acknowledged);
        settle(cx, window);
        assert_eq!(
            bounds(cx, window, "link-status").size.height,
            row,
            "{width}: an error keeps the row's height"
        );
        assert_eq!(bounds(cx, window, "queue-region"), before);
        // The search states own the same row.
        type_link(cx, window, "Bach cello");
        act(cx, window, |window, cx| window.press("enter", cx));
        assert!(received.try_recv().is_ok());
        states.send_replace(snapshot(Phase::Playing, results()));
        settle(cx, window);
        assert_eq!(
            bounds(cx, window, "link-status").size.height,
            row,
            "{width}: the choose hint keeps the row's height"
        );
        click(cx, window, "search-row-0");
        assert_eq!(
            bounds(cx, window, "link-status").size.height,
            row,
            "{width}: search capsules keep the row's height"
        );
        assert!(present(cx, window, "search-play"));
    }
}

#[gpui_kit::test]
fn the_trailing_button_follows_the_phase(cx: &mut TestAppContext) {
    for phase in [
        Phase::Initializing,
        Phase::Ready,
        Phase::Connecting,
        Phase::Resolving,
        Phase::Stopping,
        Phase::Disconnecting,
        Phase::Error,
    ] {
        let (window, _, mut received, _) = open(cx, with_lists(phase, 1, 0));
        assert_eq!(
            button(cx, window, "play").0,
            "Play now",
            "{phase:?}: nothing is playing"
        );
        assert!(received.try_recv().is_err(), "no command was sent");
    }
    for phase in [Phase::Playing, Phase::Paused] {
        let (window, _, mut received, _) = open(cx, with_lists(phase, 1, 0));
        assert_eq!(
            button(cx, window, "play").0,
            "Add to queue",
            "{phase:?}: audio is live"
        );
        assert!(received.try_recv().is_err());
    }
    for phase in [Phase::Playing, Phase::Ready] {
        let (window, _, mut received, _) = open(cx, with_lists(phase, 1, 0));
        type_link(cx, window, "Bach cello");
        assert_eq!(
            button(cx, window, "play").0,
            "Search YouTube",
            "{phase:?}: a query always searches"
        );
        assert!(received.try_recv().is_err());
    }
}

#[gpui_kit::test]
fn the_minimum_width_shortens_capsule_text_but_keeps_whole_names(cx: &mut TestAppContext) {
    let ((window, ..), _) = open_at(cx, with_lists(Phase::Playing, 2, 0), 420., 620.);
    type_link(cx, window, CANONICAL);
    for (id, name) in [
        ("play-now", "Play now"),
        ("enqueue", "Add to queue"),
        ("enqueue-next", "Queue next"),
        ("import-playlist", "Import playlist"),
    ] {
        assert_eq!(
            button(cx, window, id).0,
            name,
            "{id} keeps its accessible name"
        );
    }
    let row = bounds(cx, window, "link-status");
    assert!(
        bounds(cx, window, "import-playlist").right() <= row.right(),
        "the four capsules fit the row at 420 px"
    );
}
