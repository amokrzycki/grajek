use super::{Command, PlayerApp, Popup, Section, State, VolumeRequest};
use crate::app::fmt::{DEFAULT_WINDOW, MIN_WINDOW, clock, format_remaining};
use crate::player::Phase;
use crate::{history::HistoryEntry, media::TrackInfo, queue::QueueItem};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AnyWindowHandle, AppContext, Bounds, ClipboardItem, ElementId, Entity, Focusable, ScrollDelta,
    TestAppContext, WindowBounds, WindowOptions, point, px, size,
};
use std::time::Duration;
use support::{focused, menu_button, settle};
use tokio::sync::{mpsc, watch};

pub(in crate::app) mod animation_fixes;
mod cohesion;
mod components;
#[cfg(windows)]
mod components_live;
mod composition;
mod copy;
mod experience;
mod favorites;
mod height_reveal;
mod menu_motion;
mod motion;
mod native_favorites;
mod native_search;
mod native_ui;
mod queue_next;
mod queue_next_native;
mod route;
mod search;
mod seek;
mod support;
mod view_transition;

fn state(phase: Phase) -> State {
    State {
        phase,
        available: true,
        controller_ready: true,
        ..State::default()
    }
}

fn playing(phase: Phase, title: Option<&str>, seconds: u64) -> State {
    State {
        track_id: 1,
        track: Some(TrackInfo {
            channel: None,
            title: title.map(Into::into),
            duration: Some(Duration::from_secs(225)),
            seekable: true,
        }),
        position: Duration::from_secs(seconds),
        ..state(phase)
    }
}

type Harness = (AnyWindowHandle, Entity<PlayerApp>, TestCommands, Snapshots);

// Model the controller's transport envelope while keeping assertions about its actual action.
struct TestCommands {
    receiver: mpsc::Receiver<Command>,
    acknowledged: std::rc::Rc<std::cell::Cell<u64>>,
}

impl TestCommands {
    fn try_recv(&mut self) -> Result<Command, mpsc::error::TryRecvError> {
        match self.receiver.try_recv()? {
            Command::Transport { id, command } => {
                self.acknowledged.set(id);
                Ok(*command)
            }
            command => Ok(command),
        }
    }
}

struct Snapshots {
    sender: watch::Sender<State>,
    acknowledged: std::rc::Rc<std::cell::Cell<u64>>,
}

impl Snapshots {
    fn send_replace(&self, mut state: State) {
        state.transport_ack = self.acknowledged.get();
        self.sender.send_replace(state);
    }
}

fn open_full(cx: &mut TestAppContext, initial: State) -> (Harness, watch::Receiver<VolumeRequest>) {
    open_at(
        cx,
        initial,
        DEFAULT_WINDOW.width.as_f32(),
        DEFAULT_WINDOW.height.as_f32(),
    )
}

/// Every size-dependent test renders at the shared default and minimum window constants.
fn window_sizes() -> [(f32, f32); 2] {
    [
        (
            DEFAULT_WINDOW.width.as_f32(),
            DEFAULT_WINDOW.height.as_f32(),
        ),
        (MIN_WINDOW.width.as_f32(), MIN_WINDOW.height.as_f32()),
    ]
}

fn open_min(cx: &mut TestAppContext, initial: State) -> (Harness, watch::Receiver<VolumeRequest>) {
    open_at(
        cx,
        initial,
        MIN_WINDOW.width.as_f32(),
        MIN_WINDOW.height.as_f32(),
    )
}

#[expect(
    clippy::expect_used,
    reason = "GPUI window setup failures must fail the test with context"
)]
fn open_at(
    cx: &mut TestAppContext,
    initial: State,
    width: f32,
    height: f32,
) -> (Harness, watch::Receiver<VolumeRequest>) {
    let (commands, received) = mpsc::channel(16);
    let (volume, volume_rx) = watch::channel(VolumeRequest::default());
    let (states, updates) = watch::channel(initial);
    let (window, view) = cx.update(|cx| {
        gpui_kit::init(cx);
        crate::style::init(cx);
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(width), px(height)),
                    cx,
                ))),
                ..Default::default()
            },
            cx,
            |window, cx| {
                cx.new(|cx| {
                    let mut app = PlayerApp::new(window, cx, commands, volume, updates);
                    app.settings_open = false;
                    window.focus(&app.input.read(cx).focus_handle(cx), cx);
                    app
                })
            },
        )
        .expect("test window should open")
    });
    cx.update_window(window, |_, window, cx| window.render_frame(cx))
        .expect("test window should render");
    let acknowledged = std::rc::Rc::new(std::cell::Cell::new(0));
    let received = TestCommands {
        receiver: received,
        acknowledged: acknowledged.clone(),
    };
    let states = Snapshots {
        sender: states,
        acknowledged,
    };
    ((window, view, received, states), volume_rx)
}

fn open(cx: &mut TestAppContext, initial: State) -> Harness {
    open_full(cx, initial).0
}

fn status(cx: &mut TestAppContext, window: AnyWindowHandle) -> String {
    text(cx, window, "link-status")
}

fn text(cx: &mut TestAppContext, window: AnyWindowHandle, id: impl Into<ElementId>) -> String {
    let id = id.into();
    let mut text = String::new();
    act(cx, window, |window, cx| {
        window.render_frame(cx);
        let snapshot = window.find(id);
        text = snapshot.label().unwrap_or_default().to_owned();
    });
    text
}

fn tooltip(cx: &mut TestAppContext, window: AnyWindowHandle, id: impl Into<ElementId>) -> String {
    let id = id.into();
    act(cx, window, |window, cx| {
        window.hover("player-header", cx);
        window.hover(id, cx);
    });
    cx.executor().advance_clock(Duration::from_millis(600));
    cx.run_until_parked();
    text(cx, window, "help-popup")
}

fn input(cx: &mut TestAppContext, window: AnyWindowHandle) -> String {
    let mut text = String::new();
    act(cx, window, |window, cx| {
        window.render_frame(cx);
        let snapshot = window.find("url-editor");
        text = snapshot.value().unwrap_or_default().to_owned();
    });
    text
}

fn value(cx: &mut TestAppContext, window: AnyWindowHandle, id: impl Into<ElementId>) -> String {
    let id = id.into();
    let mut text = String::new();
    act(cx, window, |window, cx| {
        window.render_frame(cx);
        let snapshot = window.find(id);
        text = snapshot.value().unwrap_or_default().to_owned();
    });
    text
}

fn type_link(cx: &mut TestAppContext, window: AnyWindowHandle, text: &str) {
    act(cx, window, |window, cx| {
        window.click("url", cx);
        window.press("ctrl-a", cx);
        window.input(text, cx);
    });
}

fn answered(mut state: State, request_id: u64, item_id: Option<u64>) -> State {
    state.enqueue_result = Some(crate::player::EnqueueResult {
        request_id,
        item_id,
    });
    state
}

fn entry(id: u64, url: &str, title: &str) -> QueueItem {
    QueueItem {
        id,
        url: url.into(),
        title: Some(title.into()),
        title_unavailable: false,
    }
}

// Secondary actions are reached through the same native disclosure as production.
fn reveal_action(cx: &mut TestAppContext, window: AnyWindowHandle, id: &ElementId) -> ElementId {
    if let ElementId::NamedInteger(name, key) = id {
        let row_trigger = match name.as_ref() {
            "queue-next" | "queue-up" | "queue-down" | "queue-remove" | "queue-favorite" => {
                Some("queue-more")
            }
            "history-queue" | "history-next" | "history-remove" | "history-favorite" => {
                Some("history-more")
            }
            _ => None,
        };
        if let Some(trigger) = row_trigger {
            if !present(cx, window, id.clone()) {
                act(cx, window, |window, cx| window.press("escape", cx));
                act(cx, window, |window, cx| {
                    window.render_frame(cx);
                    window.click((trigger, *key), cx);
                });
            }
            return id.clone();
        }
    }
    if let ElementId::Name(name) = id {
        const FAVORITE_MENU_ACTIONS: [&str; 3] =
            ["favorite-queue", "favorite-next", "favorite-remove"];
        let menu_trigger = FAVORITE_MENU_ACTIONS.iter().find_map(|action| {
            name.as_ref()
                .strip_prefix(&format!("{action}:"))
                .map(|url| format!("favorite-more:{url}"))
        });
        if let Some(trigger) = menu_trigger {
            if !present(cx, window, id.clone()) {
                act(cx, window, |window, cx| window.press("escape", cx));
                act(cx, window, |window, cx| {
                    window.render_frame(cx);
                    window.click(trigger, cx);
                });
            }
            return id.clone();
        }
    }
    let menu = match id {
        ElementId::Name(name)
            if matches!(
                name.as_ref(),
                "remember-queue" | "continue-on-error" | "queue-clear"
            ) =>
        {
            Some("queue-options")
        }
        ElementId::NamedInteger(name, _) if matches!(name.as_ref(), "repeat") => {
            Some("queue-options")
        }
        _ => None,
    };
    if let Some(menu) = menu {
        if !present(cx, window, id.clone()) {
            act(cx, window, |window, cx| {
                window.click(menu, cx);
                window.render_frame(cx);
            });
        }
    } else if !present(cx, window, "search-region")
        && (present(cx, window, ("repeat", 0_usize)) || present(cx, window, "import-playlist"))
    {
        act(cx, window, |window, cx| {
            window.press("escape", cx);
            window.render_frame(cx);
        });
    }
    id.clone()
}

#[expect(
    clippy::expect_used,
    reason = "GPUI's test macro requires a unit-returning callback; window setup failures must fail the test"
)]
fn click(cx: &mut TestAppContext, window: AnyWindowHandle, id: impl Into<ElementId>) {
    let id = id.into();
    let id = reveal_action(cx, window, &id);
    cx.update_window(window, |_, window, cx| window.click(id, cx))
        .expect("test window should dispatch the click");
}

#[expect(
    clippy::expect_used,
    reason = "GPUI's test macro requires a unit-returning callback; window setup failures must fail the test"
)]
fn pick(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    group: impl Into<ElementId>,
    index: usize,
) {
    let group = group.into();
    cx.update_window(window, move |_, window, cx| {
        window.within(group).click(index, cx);
    })
    .expect("test window should dispatch the radio click");
}

#[expect(
    clippy::expect_used,
    reason = "GPUI's test macro requires a unit-returning callback; window setup failures must fail the test"
)]
fn button(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    id: impl Into<ElementId>,
) -> (String, bool) {
    let id = id.into();
    let id = reveal_action(cx, window, &id);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let snapshot = window.find(id);
        (
            snapshot.label().unwrap_or_default().to_owned(),
            // GPUI Kit's Button reports no `disabled` flag; a disabled button is not focusable.
            snapshot
                .disabled()
                .unwrap_or_else(|| snapshot.focused().is_none()),
        )
    })
    .expect("test window should expose the button")
}

/// Opens the Playback menu when the target is not on screen, like `button`.
fn menu_target(cx: &mut TestAppContext, window: AnyWindowHandle, id: ElementId) -> ElementId {
    reveal_action(cx, window, &id);
    id
}

/// The checked state of a menu Switch, `None` when it is not on screen.
fn switch(cx: &mut TestAppContext, window: AnyWindowHandle, id: &'static str) -> Option<bool> {
    menu_target(cx, window, id.into());
    let mut state = None;
    act(cx, window, |window, cx| {
        window.render_frame(cx);
        state = window.find(id).checked();
    });
    state
}

fn switch_disabled(cx: &mut TestAppContext, window: AnyWindowHandle, id: &'static str) -> bool {
    menu_target(cx, window, id.into());
    let mut disabled = true;
    act(cx, window, |window, cx| {
        window.render_frame(cx);
        let snapshot = window.find(id);
        disabled = snapshot
            .disabled()
            .unwrap_or_else(|| snapshot.focused().is_none());
    });
    disabled
}

/// The selected state of one repeat radio item, `None` when the menu is closed.
fn radio(cx: &mut TestAppContext, window: AnyWindowHandle, index: usize) -> Option<bool> {
    menu_target(cx, window, ("repeat", index).into());
    let mut state = None;
    act(cx, window, |window, cx| {
        window.render_frame(cx);
        if window.try_find(("repeat", index)).is_some() {
            state = Some(window.try_find(("repeat-mark", index)).is_some());
        }
    });
    state
}

fn radio_disabled(cx: &mut TestAppContext, window: AnyWindowHandle, index: usize) -> bool {
    menu_target(cx, window, ("repeat", index).into());
    let mut disabled = true;
    act(cx, window, |window, cx| {
        window.render_frame(cx);
        let snapshot = window.find(("repeat", index));
        disabled = snapshot
            .disabled()
            .unwrap_or_else(|| snapshot.focused().is_none());
    });
    disabled
}

#[test]
fn position_is_formatted_as_minutes_and_seconds() {
    assert_eq!(clock(Duration::ZERO), "00:00");
    assert_eq!(clock(Duration::from_millis(59_999)), "00:59");
    assert_eq!(clock(Duration::from_secs(84)), "01:24");
    assert_eq!(clock(Duration::from_secs(75 * 60 + 3)), "75:03");
    assert_eq!(
        format_remaining(Duration::from_secs(84), Duration::from_secs(225)),
        "\u{2212}2:21"
    );
    assert_eq!(
        format_remaining(Duration::from_secs(300), Duration::from_secs(225)),
        "\u{2212}0:00"
    );
}

#[gpui_kit::test]
#[expect(
    clippy::expect_used,
    reason = "GPUI's test macro requires a unit-returning callback; window setup failures must fail the test"
)]
fn paste_enter_duplicate_play_and_stop(cx: &mut TestAppContext) {
    let (window, _view, mut received, states) = open(cx, state(Phase::Ready));
    cx.update_window(window, |_, window, cx| {
        window.click("url", cx);
        cx.write_to_clipboard(ClipboardItem::new_string(
            "https://youtu.be/aqz-KE-bpKQ".into(),
        ));
        window.press("ctrl-v", cx);
    })
    .expect("test window should accept clipboard paste");
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| {
        window.press("enter", cx);
        window.press("enter", cx);
        window.click("play", cx);
    })
    .expect("test window should dispatch Enter and Play");
    assert!(
        matches!(received.try_recv(), Ok(Command::Play(url)) if url == "https://youtu.be/aqz-KE-bpKQ")
    );
    assert!(
        received.try_recv().is_err(),
        "busy UI must reject duplicate Play"
    );
    states.send_replace(state(Phase::Connecting));
    cx.run_until_parked();
    click(cx, window, "stop");
    assert!(matches!(received.try_recv(), Ok(Command::Stop)));
    states.send_replace(state(Phase::Ready));
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| {
        window.click("url", cx);
        window.press("ctrl-a", cx);
        window.input("https://music.youtube.com/watch?v=BaW_jenozKc", cx);
        window.click("play", cx);
    })
    .expect("test window should accept a replacement URL and Play");
    assert!(
        matches!(received.try_recv(), Ok(Command::Play(url)) if url.contains("music.youtube.com"))
    );
}

#[gpui_kit::test]
fn pause_resume_button_follows_controller_state(cx: &mut TestAppContext) {
    let (window, _view, mut received, states) = open(cx, playing(Phase::Playing, Some("Song"), 84));
    assert_eq!(button(cx, window, "pause-resume"), ("Pause".into(), false));
    click(cx, window, "pause-resume");
    assert!(matches!(received.try_recv(), Ok(Command::Pause)));
    // Rapid repeat clicks are ignored until the controller answers.
    click(cx, window, "pause-resume");
    click(cx, window, "pause-resume");
    assert!(received.try_recv().is_err());
    assert_eq!(button(cx, window, "pause-resume"), ("Pause".into(), true));
    states.send_replace(playing(Phase::Paused, Some("Song"), 85));
    cx.run_until_parked();
    assert_eq!(button(cx, window, "pause-resume"), ("Resume".into(), false));
    click(cx, window, "pause-resume");
    assert!(matches!(received.try_recv(), Ok(Command::Resume)));
    click(cx, window, "pause-resume");
    assert!(received.try_recv().is_err());
    states.send_replace(playing(Phase::Playing, Some("Song"), 85));
    cx.run_until_parked();
    assert_eq!(button(cx, window, "pause-resume"), ("Pause".into(), false));
}

#[gpui_kit::test]
fn failed_pause_never_leaves_a_false_paused_state(cx: &mut TestAppContext) {
    let (window, _view, mut received, states) = open(cx, playing(Phase::Playing, Some("Song"), 12));
    click(cx, window, "pause-resume");
    assert!(matches!(received.try_recv(), Ok(Command::Pause)));
    // The GUI did not guess Paused while waiting.
    assert_eq!(button(cx, window, "pause-resume"), ("Pause".into(), true));
    states.send_replace(State {
        error: Some("Could not pause playback. The track is no longer active.".into()),
        ..state(Phase::Error)
    });
    cx.run_until_parked();
    assert!(
        button(cx, window, "pause-resume").1,
        "a failed pause never leaves a usable or claimed transport"
    );
    assert!(received.try_recv().is_err());
}

#[gpui_kit::test]
fn stop_works_while_paused(cx: &mut TestAppContext) {
    let (window, _view, mut received, _states) = open(cx, playing(Phase::Paused, Some("Song"), 30));
    assert!(!button(cx, window, "stop").1);
    click(cx, window, "stop");
    assert!(matches!(received.try_recv(), Ok(Command::Stop)));
    assert!(button(cx, window, "pause-resume").1);
}

#[gpui_kit::test]
#[expect(
    clippy::expect_used,
    reason = "GPUI's test macro requires a unit-returning callback; window setup failures must fail the test"
)]
fn new_url_replaces_a_paused_track(cx: &mut TestAppContext) {
    let (window, _view, mut received, _states) = open(cx, playing(Phase::Paused, Some("Old"), 30));
    cx.update_window(window, |_, window, cx| {
        window.click("url", cx);
        window.input("https://youtu.be/BaW_jenozKc", cx);
        window.click("play-now", cx);
    })
    .expect("test window should accept a URL while paused");
    assert!(
        matches!(received.try_recv(), Ok(Command::Play(url)) if url == "https://youtu.be/BaW_jenozKc")
    );
    assert_eq!(
        text(cx, window, "title"),
        "Old",
        "a submitted link does not replace the paused track before the controller answers"
    );
    assert!(button(cx, window, "pause-resume").1);
}

#[gpui_kit::test]
fn missing_title_duration_and_long_titles_render(cx: &mut TestAppContext) {
    let (window, _view, _received, states) = open(cx, playing(Phase::Playing, None, 5));
    let long = "Very long title ".repeat(80);
    for track in [
        TrackInfo {
            channel: None,
            title: None,
            duration: None,
            seekable: true,
        },
        TrackInfo {
            channel: None,
            title: Some(long.clone()),
            duration: Some(Duration::from_hours(3)),
            seekable: true,
        },
        TrackInfo {
            channel: None,
            title: Some("ż".repeat(5000)),
            duration: None,
            seekable: true,
        },
    ] {
        states.send_replace(State {
            track: Some(track),
            error: Some(long.clone()),
            ..playing(Phase::Paused, None, 3725)
        });
        cx.run_until_parked();
        // Layout must survive the frame; the window never grows or panics.
        assert_eq!(button(cx, window, "pause-resume"), ("Resume".into(), false));
    }
}

#[gpui_kit::test]
#[expect(
    clippy::expect_used,
    reason = "GPUI's test macro requires a unit-returning callback; window setup failures must fail the test"
)]
fn unavailable_configuration_disables_actions_but_keeps_input_usable(cx: &mut TestAppContext) {
    let (commands, mut received) = mpsc::channel(4);
    let (volume, _) = watch::channel(VolumeRequest::default());
    let (_, updates) = watch::channel(State {
        phase: Phase::Error,
        error: Some("Set DISCORD_BOT_TOKEN in .env, then restart.".into()),
        available: false,
        ..State::default()
    });
    let (window, _view) = cx.update(|cx| {
        gpui_kit::init(cx);
        crate::style::init(cx);
        gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| PlayerApp::new(window, cx, commands, volume, updates))
        })
        .expect("test window should open")
    });
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("settings", cx);
        window.render_frame(cx);
        window.click("url", cx);
        window.input("https://youtu.be/aqz-KE-bpKQ", cx);
        window.press("enter", cx);
        window.click("play", cx);
        assert!(window.try_find("pause-resume").is_none());
        assert!(window.try_find("stop").is_none());
    })
    .expect("test window should accept input and disabled actions");
    assert!(received.try_recv().is_err());
    assert_eq!(
        input(cx, window),
        "https://youtu.be/aqz-KE-bpKQ",
        "the field stays editable without Discord"
    );
}

fn queue_item(id: u64) -> QueueItem {
    QueueItem {
        id,
        title_unavailable: false,
        url: format!("https://www.youtube.com/watch?v={id:0>11}"),
        title: Some(format!("Queued {id}")),
    }
}

fn history_entry(index: usize) -> HistoryEntry {
    HistoryEntry {
        url: format!("https://www.youtube.com/watch?v={index:0>11}"),
        title: Some(format!("Played {index}")),
        duration_secs: Some(225),
    }
}

fn with_lists(phase: Phase, queued: u64, played: usize) -> State {
    State {
        queue: (10..10 + queued).map(queue_item).collect(),
        history: (0..played).map(history_entry).collect(),
        ..state(phase)
    }
}

fn present(cx: &mut TestAppContext, window: AnyWindowHandle, id: impl Into<ElementId>) -> bool {
    let id = id.into();
    cx.update_window(window, move |_, window, cx| {
        window.render_frame(cx);
        window.try_find(id).is_some()
    })
    .unwrap_or(false)
}

#[expect(
    clippy::expect_used,
    reason = "GPUI's test macro requires a unit-returning callback; window setup failures must fail the test"
)]
fn bounds(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    id: impl Into<ElementId>,
) -> Bounds<gpui_kit::Pixels> {
    let id = id.into();
    cx.update_window(window, move |_, window, cx| {
        window.render_frame(cx);
        window.find(id).bounds()
    })
    .expect("test window should expose the element")
}

#[expect(
    clippy::expect_used,
    reason = "window access failure must fail the frame-count assertion"
)]
fn requested(cx: &mut TestAppContext, window: AnyWindowHandle) -> usize {
    cx.update_window(window, |_, window, cx| window.simulate_next_frame(cx))
        .expect("test window should simulate the frame")
}

fn drawn(cx: &mut TestAppContext, window: AnyWindowHandle) {
    act(cx, window, |window, cx| {
        window.render_frame(cx);
    });
}

#[expect(
    clippy::expect_used,
    reason = "GPUI's test macro requires a unit-returning callback; window setup failures must fail the test"
)]
fn act(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    action: impl FnOnce(&mut gpui_kit::Window, &mut gpui_kit::App),
) {
    cx.update_window(window, |_, window, cx| action(window, cx))
        .expect("test window should accept the interaction");
}

fn show(cx: &TestAppContext, view: &Entity<PlayerApp>, section: Section) {
    cx.update(|cx| {
        view.update(cx, |app, cx| app.select_section(section, cx));
    });
}

fn slider_id(cx: &TestAppContext, view: &Entity<PlayerApp>) -> (&'static str, gpui_kit::EntityId) {
    cx.update(|cx| ("slider", view.read(cx).volume.entity_id()))
}

fn shown_volume(cx: &TestAppContext, view: &Entity<PlayerApp>) -> f32 {
    cx.update(|cx| view.read(cx).volume.read(cx).value().end())
}

#[gpui_kit::test]
#[expect(
    clippy::expect_used,
    reason = "GPUI's test macro requires a unit-returning callback; window setup failures must fail the test"
)]
fn add_to_queue_button_and_ctrl_enter_do_not_play(cx: &mut TestAppContext) {
    let (window, _view, mut received, states) = open(cx, state(Phase::Ready));
    cx.update_window(window, |_, window, cx| {
        window.click("url", cx);
        window.input("https://youtu.be/aqz-KE-bpKQ", cx);
        window.click("enqueue", cx);
        window.press("ctrl-enter", cx);
    })
    .expect("test window should accept a URL and Add to queue");
    assert!(
        matches!(received.try_recv(), Ok(Command::EnqueueRequest { value: url, placement: crate::player::Placement::End, .. }) if url == "https://youtu.be/aqz-KE-bpKQ")
    );
    assert!(matches!(
        received.try_recv(),
        Ok(Command::EnqueueRequest {
            placement: crate::player::Placement::End,
            ..
        })
    ));
    assert!(received.try_recv().is_err());
    // It stays available while another request is in flight, but not before Discord is up.
    for phase in [
        Phase::Connecting,
        Phase::Resolving,
        Phase::Playing,
        Phase::Paused,
    ] {
        states.send_replace(state(phase));
        cx.run_until_parked();
        assert!(!button(cx, window, "enqueue").1, "{phase:?}");
    }
    states.send_replace(State {
        available: false,
        ..state(Phase::Error)
    });
    cx.run_until_parked();
    assert!(button(cx, window, "enqueue").1);
    click(cx, window, "enqueue");
    assert!(received.try_recv().is_err());
}

#[gpui_kit::test]
fn next_follows_the_queue_and_ignores_rapid_clicks(cx: &mut TestAppContext) {
    let (window, _view, mut received, states) = open(cx, with_lists(Phase::Ready, 0, 0));
    assert!(!present(cx, window, "next"), "nothing queued");
    assert!(received.try_recv().is_err());
    states.send_replace(with_lists(Phase::Ready, 2, 0));
    cx.run_until_parked();
    assert_eq!(button(cx, window, "next"), ("Play queue".into(), false));
    click(cx, window, "next");
    click(cx, window, "next");
    assert!(matches!(received.try_recv(), Ok(Command::Next)));
    assert!(received.try_recv().is_err(), "a double click is one Next");
    assert!(button(cx, window, "next").1);
    // The controller's answer re-enables it for the remaining entry.
    states.send_replace(with_lists(Phase::Resolving, 1, 0));
    cx.run_until_parked();
    assert!(
        !button(cx, window, "next").1,
        "Next works during extraction too"
    );
    for phase in [Phase::Stopping, Phase::Initializing] {
        states.send_replace(with_lists(phase, 1, 0));
        cx.run_until_parked();
        assert!(button(cx, window, "next").1, "{phase:?}");
    }
}

#[gpui_kit::test]
fn tabs_switch_between_queue_and_history(cx: &mut TestAppContext) {
    let (window, _view, _received, states) = open(cx, with_lists(Phase::Ready, 2, 3));
    assert!(present(cx, window, ("queue-row", 10_u64)));
    assert!(!present(cx, window, ("history-row", 0_usize)));
    assert!(
        present(cx, window, ("section-count", 0_usize)),
        "Up next carries its own count"
    );
    act(cx, window, |window, cx| {
        window.click(("section-tab", 1_usize), cx);
    });
    assert!(present(cx, window, ("history-row", 0_usize)));
    assert!(!present(cx, window, ("queue-row", 10_u64)));
    assert!(present(cx, window, ("section-count", 1_usize)));
    assert!(
        present(cx, window, "history-actions"),
        "History exposes its actions beside the tabs"
    );
    act(cx, window, |window, cx| {
        window.click(("section-tab", 0_usize), cx);
    });
    assert!(present(cx, window, ("queue-row", 11_u64)));
    assert!(
        !present(cx, window, "history-actions"),
        "the actions button belongs to History alone"
    );
    // The count follows controller updates and hides at zero.
    states.send_replace(with_lists(Phase::Ready, 0, 3));
    cx.run_until_parked();
    assert!(present(cx, window, "queue-empty"));
    assert!(!present(cx, window, ("section-count", 0_usize)));
}

#[gpui_kit::test]
fn tab_segments_switch_from_the_keyboard(cx: &mut TestAppContext) {
    let (window, _view, _received, _states) = open(cx, with_lists(Phase::Ready, 1, 1));
    act(cx, window, |window, cx| {
        window.click(("section-tab", 0_usize), cx);
    });
    assert!(focused(cx, window, ("section-tab", 0_usize)));
    act(cx, window, |window, cx| window.press("right", cx));
    assert!(present(cx, window, ("history-row", 0_usize)));
    assert!(focused(cx, window, ("section-tab", 1_usize)));
    act(cx, window, |window, cx| window.press("left", cx));
    assert!(present(cx, window, ("queue-row", 10_u64)));
    act(cx, window, |window, cx| window.press("end", cx));
    assert!(focused(cx, window, ("section-tab", 2_usize)));
    assert!(present(cx, window, "favorites-empty"));
    act(cx, window, |window, cx| window.press("home", cx));
    assert!(focused(cx, window, ("section-tab", 0_usize)));
    assert!(present(cx, window, ("queue-row", 10_u64)));
}

#[gpui_kit::test]
fn ctrl_digits_switch_sections_from_the_keyboard(cx: &mut TestAppContext) {
    let (window, _view, _received, _states) = open(cx, with_lists(Phase::Ready, 1, 1));
    act(cx, window, |window, cx| window.press("ctrl-2", cx));
    assert!(present(cx, window, ("history-row", 0_usize)));
    assert!(!present(cx, window, ("queue-row", 10_u64)));
    act(cx, window, |window, cx| window.press("ctrl-1", cx));
    assert!(present(cx, window, ("queue-row", 10_u64)));
    assert!(!present(cx, window, ("history-row", 0_usize)));
    // Plain digits belong to the URL field.
    act(cx, window, |window, cx| window.press("2", cx));
    assert!(present(cx, window, ("queue-row", 10_u64)));
    assert!(!present(cx, window, ("history-row", 0_usize)));
}

#[gpui_kit::test]
fn queue_rows_send_their_own_commands(cx: &mut TestAppContext) {
    let (window, _view, mut received, _states) = open(cx, with_lists(Phase::Playing, 3, 0));
    assert!(
        button(cx, window, ("queue-up", 10_u64)).1,
        "first row cannot move up"
    );
    assert!(
        button(cx, window, ("queue-down", 12_u64)).1,
        "last row cannot move down"
    );
    assert!(!button(cx, window, ("queue-up", 11_u64)).1);
    click(cx, window, ("queue-up", 10_u64));
    assert!(received.try_recv().is_err());
    click(cx, window, ("queue-up", 11_u64));
    assert!(matches!(
        received.try_recv(),
        Ok(Command::Shift { id: 11, up: true })
    ));
    click(cx, window, ("queue-down", 10_u64));
    assert!(matches!(
        received.try_recv(),
        Ok(Command::Shift { id: 10, up: false })
    ));
    click(cx, window, ("queue-remove", 12_u64));
    assert!(matches!(received.try_recv(), Ok(Command::Dequeue(12))));
    click(cx, window, "queue-clear");
    assert!(matches!(received.try_recv(), Ok(Command::ClearQueue)));
    // Row actions never touch playback, so the window keeps showing it.
    assert!(received.try_recv().is_err());
}

#[gpui_kit::test]
fn an_empty_queue_explains_itself_and_disables_clear(cx: &mut TestAppContext) {
    let (window, _view, mut received, _states) = open(cx, with_lists(Phase::Ready, 0, 0));
    assert!(present(cx, window, "queue-empty"));
    assert!(button(cx, window, "queue-clear").1);
    click(cx, window, "queue-clear");
    assert!(received.try_recv().is_err());
}

#[gpui_kit::test]
fn history_rows_play_queue_and_forget(cx: &mut TestAppContext) {
    let (window, view, mut received, states) = open(cx, with_lists(Phase::Ready, 0, 3));
    show(cx, &view, Section::History);
    let url = history_entry(1).url;
    click(cx, window, ("history-queue", 1_usize));
    assert!(
        matches!(received.try_recv(), Ok(Command::EnqueueRequest { value: sent, placement: crate::player::Placement::End, .. }) if sent == url)
    );
    click(cx, window, ("history-remove", 1_usize));
    assert!(matches!(received.try_recv(), Ok(Command::ForgetHistory(sent)) if sent == url));
    click(cx, window, ("history-play", 1_usize));
    assert!(matches!(received.try_recv(), Ok(Command::Play(sent)) if sent == url));
    // While a request is in flight Play now is unavailable; queueing still works.
    assert!(button(cx, window, ("history-play", 0_usize)).1);
    assert!(!button(cx, window, ("history-queue", 0_usize)).1);
    click(cx, window, ("history-play", 0_usize));
    assert!(received.try_recv().is_err());
    states.send_replace(with_lists(Phase::Playing, 0, 3));
    cx.run_until_parked();
    assert!(
        !button(cx, window, ("history-play", 0_usize)).1,
        "replaces a playing track"
    );
}

#[gpui_kit::test]
fn clearing_history_confirms_inside_its_menu(cx: &mut TestAppContext) {
    let (window, view, mut received, _states) = open(cx, with_lists(Phase::Ready, 0, 3));
    show(cx, &view, Section::History);
    assert!(
        !present(cx, window, "history-clear"),
        "the confirmation lives inside the History actions menu"
    );
    click(cx, window, "history-actions");
    assert_eq!(button(cx, window, "history-clear").0, "Clear history");
    click(cx, window, "history-clear");
    assert!(received.try_recv().is_err(), "the first click only asks");
    assert!(present(cx, window, "history-clear-question"));
    click(cx, window, "history-clear-cancel");
    assert!(!present(cx, window, "history-clear-question"));
    assert!(received.try_recv().is_err());
    // Leaving the section closes the menu and forgets the question.
    click(cx, window, "history-clear");
    show(cx, &view, Section::Queue);
    show(cx, &view, Section::History);
    assert!(!present(cx, window, "history-clear-question"));
    click(cx, window, "history-actions");
    click(cx, window, "history-clear");
    click(cx, window, "history-clear");
    assert!(matches!(received.try_recv(), Ok(Command::ClearHistory)));
    assert!(received.try_recv().is_err());
}

#[gpui_kit::test]
fn opening_the_playback_menu_closes_the_history_confirmation(cx: &mut TestAppContext) {
    let (window, view, mut received, _states) = open(cx, with_lists(Phase::Ready, 0, 3));
    show(cx, &view, Section::History);
    click(cx, window, "history-actions");
    click(cx, window, "history-clear");
    assert!(present(cx, window, "history-clear-question"));
    click(cx, window, "queue-options");
    assert!(!present(cx, window, "history-clear-question"));
    assert!(!present(cx, window, "history-actions-menu"));
    assert!(present(cx, window, "queue-options-menu"));
    assert!(received.try_recv().is_err());
    click(cx, window, "history-actions");
    assert!(
        !present(cx, window, "history-clear-question"),
        "reopening starts from the action list"
    );
}

#[gpui_kit::test]
fn an_empty_history_explains_itself(cx: &mut TestAppContext) {
    let (window, view, mut received, _states) = open(cx, with_lists(Phase::Ready, 0, 0));
    show(cx, &view, Section::History);
    assert!(present(cx, window, "history-empty"));
    click(cx, window, "history-actions");
    assert!(button(cx, window, "history-clear").1);
    click(cx, window, "history-clear");
    assert!(received.try_recv().is_err());
    assert!(!present(cx, window, "history-clear-question"));
}

#[gpui_kit::test]
fn a_recovered_history_file_is_reported(cx: &mut TestAppContext) {
    let (window, view, _received, _states) = open(
        cx,
        State {
            notice: Some("Saved history was unreadable; starting empty.".into()),
            ..with_lists(Phase::Ready, 0, 0)
        },
    );
    show(cx, &view, Section::History);
    assert!(present(cx, window, "notice"));
}

#[gpui_kit::test]
#[expect(
    clippy::expect_used,
    reason = "GPUI's test macro requires a unit-returning callback; window setup failures must fail the test"
)]
fn long_lists_scroll_inside_the_window(cx: &mut TestAppContext) {
    let (window, view, _received, _states) = open(cx, with_lists(Phase::Ready, 100, 50));
    assert!(!present(cx, window, ("queue-row", 109_u64)));
    cx.update_window(window, |_, window, cx| {
        window.scroll(
            ("queue-row", 10_u64),
            ScrollDelta::Pixels(point(px(0.), px(-10000.))),
            cx,
        );
    })
    .expect("test window should scroll");
    let after = bounds(cx, window, ("queue-row", 109_u64));
    assert!(
        after.origin.y < DEFAULT_WINDOW.height,
        "last queue row is visible"
    );
    show(cx, &view, Section::History);
    assert!(!present(cx, window, ("history-row", 49_usize)));
    cx.update_window(window, |_, window, cx| {
        window.scroll(
            ("history-row", 0_usize),
            ScrollDelta::Pixels(point(px(0.), px(-10000.))),
            cx,
        );
    })
    .expect("test window should scroll");
    assert!(bounds(cx, window, ("history-row", 49_usize)).origin.y < DEFAULT_WINDOW.height);
    assert!(!present(cx, window, "pause-resume"));
    assert!(present(cx, window, "next"));
}

#[gpui_kit::test]
fn long_titles_and_errors_keep_the_layout(cx: &mut TestAppContext) {
    let long = "Very long title ".repeat(60);
    let mut initial = with_lists(Phase::Error, 2, 2);
    initial.queue[0].title = Some(long.clone());
    initial.history[0].title = Some("ż".repeat(4000));
    initial.error = Some(long);
    let (window, view, _received, _states) = open(cx, initial);
    type_link(cx, window, "https://youtu.be/aqz-KE-bpKQ");
    let window_width = DEFAULT_WINDOW.width;
    let title = bounds(cx, window, ("queue-title", 10_u64));
    assert!(title.size.width < window_width, "queue title is truncated");
    assert_eq!(
        bounds(cx, window, ("queue-row", 10_u64)).size.height,
        crate::app::sections::next_row::NEXT_ROW,
        "the first row is the taller Next row"
    );
    assert_eq!(
        bounds(cx, window, ("queue-row", 11_u64)).size.height,
        crate::app::sections::lists::ROW_HEIGHT
    );
    let error = bounds(cx, window, "error");
    assert!(
        error.size.height < px(70.),
        "error is clamped to a few lines"
    );
    assert!(error.size.width <= window_width);
    for id in ["next", "play", "enqueue"] {
        let button = bounds(cx, window, id);
        assert!(
            button.bottom() < DEFAULT_WINDOW.height && button.right() <= window_width,
            "{id} is clipped"
        );
    }
    show(cx, &view, Section::History);
    let title = bounds(cx, window, ("history-title", 0_usize));
    assert!(
        title.size.width < window_width,
        "history title is truncated"
    );
    assert_eq!(
        bounds(cx, window, ("history-row", 0_usize)).size.height,
        bounds(cx, window, ("history-row", 1_usize)).size.height
    );
}

#[gpui_kit::test]
fn focus_leaves_a_control_that_turns_off(cx: &mut TestAppContext) {
    let (window, view, _received, states) = open(cx, playing(Phase::Playing, Some("Song"), 3));
    let on_stop = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, window, _| {
            window.try_find("stop").and_then(|button| button.focused())
        })
        .ok()
        .flatten()
        .unwrap_or(false)
    };
    for _ in 0..12 {
        if on_stop(cx) {
            break;
        }
        act(cx, window, |window, cx| window.press("tab", cx));
    }
    assert!(on_stop(cx), "Tab reaches Stop");
    // Stop turns off; typing focus must not stay on the dead button.
    states.send_replace(state(Phase::Ready));
    cx.run_until_parked();
    assert!(!on_stop(cx));
    let input_focused = cx.update_window(window, |_, window, cx| {
        view.read(cx)
            .input
            .read(cx)
            .focus_handle(cx)
            .is_focused(window)
    });
    assert_eq!(input_focused.ok(), Some(true));
}

#[gpui_kit::test]
fn stopping_from_the_keyboard_returns_focus_to_the_input(cx: &mut TestAppContext) {
    let (window, view, mut received, _states) = open(cx, playing(Phase::Playing, Some("Song"), 3));
    let on_stop = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, window, _| {
            window.try_find("stop").and_then(|button| button.focused())
        })
        .ok()
        .flatten()
        .unwrap_or(false)
    };
    for _ in 0..12 {
        if on_stop(cx) {
            break;
        }
        act(cx, window, |window, cx| window.press("tab", cx));
    }
    assert!(on_stop(cx));
    act(cx, window, |window, cx| window.press("enter", cx));
    assert!(matches!(received.try_recv(), Ok(Command::Stop)));
    let input_focused = cx.update_window(window, |_, window, cx| {
        view.read(cx)
            .input
            .read(cx)
            .focus_handle(cx)
            .is_focused(window)
    });
    assert_eq!(input_focused.ok(), Some(true));
}

#[gpui_kit::test]
fn the_url_input_has_focus_and_keeps_it(cx: &mut TestAppContext) {
    let (window, view, mut received, _states) = open(cx, state(Phase::Ready));
    let focused = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, window, cx| {
            view.read(cx)
                .input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        })
        .unwrap_or(false)
    };
    assert!(focused(cx), "the input starts focused");
    act(cx, window, |window, cx| {
        window.input("https://youtu.be/aqz-KE-bpKQ", cx);
    });
    click(cx, window, "enqueue");
    assert!(received.try_recv().is_ok());
    click(cx, window, "enqueue");
    assert!(focused(cx), "buttons do not steal typing focus");
}

#[gpui_kit::test]
#[expect(
    clippy::expect_used,
    reason = "GPUI's test macro requires a unit-returning callback; window setup failures must fail the test"
)]
fn the_slider_follows_mouse_drags_and_commits_on_release(cx: &mut TestAppContext) {
    let ((window, view, _received, _states), volume) = open_full(cx, state(Phase::Playing));
    let slider = slider_id(cx, &view);
    assert!(
        (shown_volume(cx, &view) - 100.0).abs() < f32::EPSILON,
        "existing users keep full volume"
    );
    let track = bounds(cx, window, slider);
    // A click anywhere on the track jumps there and is final.
    cx.update_window(window, |_, window, cx| window.click(slider, cx))
        .expect("test window should click the slider");
    let request = *volume.borrow();
    assert!((40..=60).contains(&request.percent), "{request:?}");
    assert!(request.commit && request.seq >= 1);
    // A drag emits live values, but only the newest is kept, and it commits on release.
    let y = track.center().y;
    cx.update_window(window, |_, window, cx| {
        window.drag(
            point(track.center().x, y),
            point(track.left() + track.size.width * 0.2, y),
            cx,
        );
    })
    .expect("test window should drag the slider");
    let request = *volume.borrow();
    assert!((15..=25).contains(&request.percent), "{request:?}");
    assert!(request.commit);
    assert!(
        request.seq >= 3,
        "intermediate values were produced, then coalesced"
    );
    assert!((shown_volume(cx, &view) - f32::from(request.percent)).abs() < f32::EPSILON);
}

#[gpui_kit::test]
fn the_slider_works_from_the_keyboard(cx: &mut TestAppContext) {
    let ((window, view, _received, _states), volume) = open_full(cx, state(Phase::Paused));
    let slider = slider_id(cx, &view);
    // Clicking the slider focuses it; start from a known value.
    act(cx, window, |window, cx| {
        window.click(slider, cx);
        view.update(cx, |app, cx| {
            app.volume
                .update(cx, |slider, cx| slider.set_value(50.0, window, cx));
        });
    });
    let press = |cx: &mut TestAppContext, key: &'static str| {
        act(cx, window, move |window, cx| window.press(key, cx));
        *volume.borrow()
    };
    assert_eq!(press(cx, "right").percent, 55);
    assert_eq!(press(cx, "up").percent, 60);
    assert_eq!(press(cx, "left").percent, 55);
    assert_eq!(press(cx, "down").percent, 50);
    assert_eq!(press(cx, "pageup").percent, 60);
    assert_eq!(press(cx, "pagedown").percent, 50);
    assert_eq!(press(cx, "home").percent, 0);
    assert_eq!(press(cx, "left").percent, 0, "never below zero");
    let request = press(cx, "end");
    assert_eq!(request.percent, 100);
    assert_eq!(press(cx, "right").percent, 100, "never above one hundred");
    assert!(request.commit, "key presses are final values");
    let seq = press(cx, "x").seq;
    assert_eq!(press(cx, "a").seq, seq, "other keys are ignored");
    assert!((shown_volume(cx, &view) - 100.0).abs() < f32::EPSILON);
    assert_eq!(volume.borrow().percent, 100);
}

#[gpui_kit::test]
fn the_slider_shows_what_the_controller_applied(cx: &mut TestAppContext) {
    let ((window, view, _received, states), volume) = open_full(cx, state(Phase::Playing));
    let slider = slider_id(cx, &view);
    // Unprompted changes (restored preference) move the slider.
    states.send_replace(State {
        volume: 20,
        ..state(Phase::Playing)
    });
    cx.run_until_parked();
    assert!((shown_volume(cx, &view) - 20.0).abs() < f32::EPSILON);
    act(cx, window, |window, cx| {
        window.click(slider, cx);
        window.press("left", cx);
    });
    let seq = volume.borrow().seq;
    let wanted = shown_volume(cx, &view);
    // A snapshot from before the controller saw the request must not undo it.
    states.send_replace(State {
        volume: 20,
        volume_seq: seq - 1,
        ..state(Phase::Playing)
    });
    cx.run_until_parked();
    assert!((shown_volume(cx, &view) - wanted).abs() < f32::EPSILON);
    // When it answers having refused (track gone), the slider goes back.
    states.send_replace(State {
        volume: 20,
        volume_seq: seq,
        ..state(Phase::Error)
    });
    cx.run_until_parked();
    assert!(
        (shown_volume(cx, &view) - 20.0).abs() < f32::EPSILON,
        "a refused request returns the slider to the applied volume"
    );
}

#[gpui_kit::test]
#[expect(
    clippy::expect_used,
    reason = "GPUI's test macro requires a unit-returning callback; window setup failures must fail the test"
)]
fn the_slider_is_inert_without_discord(cx: &mut TestAppContext) {
    let ((window, view, _received, _states), volume) = open_full(
        cx,
        State {
            available: false,
            ..playing(Phase::Paused, Some("Disconnected track"), 2)
        },
    );
    let slider = slider_id(cx, &view);
    cx.update_window(window, |_, window, cx| {
        window.click(slider, cx);
        window.press("left", cx);
        window.press("home", cx);
    })
    .expect("test window should accept input");
    assert_eq!(volume.borrow().seq, 0);
    assert_eq!(volume.borrow().percent, 100);
}

#[gpui_kit::test]
fn compact_windows_keep_input_and_actions_usable(cx: &mut TestAppContext) {
    for (width, height) in window_sizes() {
        for phase in [
            Phase::Ready,
            Phase::Initializing,
            Phase::Connecting,
            Phase::Resolving,
            Phase::Playing,
            Phase::Paused,
            Phase::Stopping,
            Phase::Disconnecting,
            Phase::Error,
        ] {
            let mut initial = with_lists(phase, 3, 3);
            initial.error = (phase == Phase::Error).then(|| "Playback failed. ".repeat(40));
            let ((window, view, _, _), _) = open_at(cx, initial, width, height);
            type_link(cx, window, "https://youtu.be/aqz-KE-bpKQ");
            let input = bounds(cx, window, "url");
            assert!(
                input.size.width >= px(width - 40.),
                "URL input needs room to edit a link"
            );
            for id in [
                "play",
                "enqueue",
                "import-playlist",
                "queue-options",
                "pause-resume",
                "next",
                "stop",
                "volume-percent",
                "route-pill",
            ] {
                if !present(cx, window, id) {
                    assert!(matches!(id, "pause-resume" | "stop"));
                    continue;
                }
                let control = bounds(cx, window, id);
                assert!(
                    control.right() <= px(width) && control.bottom() < px(height),
                    "{phase:?}: {id} is clipped"
                );
            }
            for section in [Section::Queue, Section::History] {
                show(cx, &view, section);
                let second_row = if section == Section::Queue {
                    bounds(cx, window, ("queue-row", 11_u64))
                } else {
                    bounds(cx, window, ("history-row", 1_usize))
                };
                assert!(
                    second_row.bottom() <= px(height - 16.),
                    "{phase:?}: list needs room for two rows"
                );
            }
        }
    }
}

#[gpui_kit::test]
fn continue_on_error_uses_the_controller_preference(cx: &mut TestAppContext) {
    let (window, _view, mut received, states) = open(cx, state(Phase::Ready));
    click(cx, window, "queue-options");
    assert_eq!(switch(cx, window, "continue-on-error"), Some(false));
    click(cx, window, "continue-on-error");
    assert!(matches!(
        received.try_recv(),
        Ok(Command::ContinueOnError(true))
    ));
    // The switch waits for the controller's snapshot.
    assert_eq!(switch(cx, window, "continue-on-error"), Some(false));
    states.send_replace(State {
        preferences: crate::preferences::Preferences {
            continue_on_error: true,
            ..Default::default()
        },
        ..state(Phase::Ready)
    });
    cx.run_until_parked();
    assert_eq!(switch(cx, window, "continue-on-error"), Some(true));
    click(cx, window, "continue-on-error");
    assert!(matches!(
        received.try_recv(),
        Ok(Command::ContinueOnError(false))
    ));
}

#[gpui_kit::test]
fn queue_preferences_follow_snapshots_and_work_from_keyboard(cx: &mut TestAppContext) {
    use crate::player::RepeatMode;
    let (window, view, mut received, states) = open(cx, with_lists(Phase::Ready, 2, 0));
    // The trigger names the repeat mode in words, so repeat never needs color.
    assert_eq!(text(cx, window, "queue-options-mode"), "Repeat off");
    click(cx, window, "queue-options");
    for (index, mode) in [RepeatMode::Off, RepeatMode::Track, RepeatMode::Queue]
        .iter()
        .enumerate()
    {
        states.send_replace(State {
            preferences: crate::preferences::Preferences {
                repeat: *mode,
                ..Default::default()
            },
            ..with_lists(Phase::Ready, 2, 0)
        });
        cx.run_until_parked();
        assert_eq!(radio(cx, window, index), Some(true));
        for other in 0..3 {
            if other != index {
                assert_eq!(radio(cx, window, other), Some(false));
            }
        }
        // Native Tab reaches the radio items; Enter activates the item's own mode.
        for _ in 0..20 {
            let focused = cx
                .update_window(window, |_, window, _| {
                    window.find(("repeat", index)).focused()
                })
                .ok()
                .flatten();
            if focused == Some(true) {
                break;
            }
            act(cx, window, |window, cx| window.press("tab", cx));
        }
        act(cx, window, |window, cx| window.press("enter", cx));
        let sent = received.try_recv();
        assert!(
            matches!(sent, Ok(Command::Repeat(next)) if next == *mode),
            "repeat {mode:?}: command was not the item's own mode"
        );
        assert_eq!(
            radio(cx, window, index),
            Some(true),
            "the selected radio still follows the snapshot"
        );
    }
    click(cx, window, "remember-queue");
    assert!(matches!(
        received.try_recv(),
        Ok(Command::RememberQueue(true))
    ));
    states.send_replace(State {
        preferences: crate::preferences::Preferences {
            remember_queue: true,
            ..Default::default()
        },
        ..with_lists(Phase::Ready, 2, 0)
    });
    cx.run_until_parked();
    assert_eq!(switch(cx, window, "remember-queue"), Some(true));
    click(cx, window, "remember-queue");
    assert!(matches!(
        received.try_recv(),
        Ok(Command::RememberQueue(false))
    ));
    show(cx, &view, Section::History);
    assert!(!present(cx, window, "remember-queue"));
    click(cx, window, "queue-options");
    assert!(present(cx, window, "remember-queue"));
    states.send_replace(State {
        available: false,
        ..state(Phase::Error)
    });
    cx.run_until_parked();
    assert!(!present(cx, window, "next"));
    for id in ["repeat", "remember-queue"] {
        if id == "repeat" {
            for index in 0..3 {
                assert!(radio_disabled(cx, window, index));
                click(cx, window, ("repeat", index));
            }
        } else {
            assert!(switch_disabled(cx, window, id));
            click(cx, window, id);
        }
    }
    assert!(received.try_recv().is_err());
}

#[gpui_kit::test]
fn restored_lists_are_read_only_after_startup_failure_but_editable_after_gateway_loss(
    cx: &mut TestAppContext,
) {
    let restored = State {
        phase: Phase::Error,
        error: Some("Set a real DISCORD_BOT_TOKEN in .env, then restart.".into()),
        queue: vec![queue_item(10), queue_item(11)],
        history: vec![history_entry(0)],
        ..State::default()
    };
    let (window, view, mut received, states) = open(cx, restored.clone());
    for id in [
        ("queue-up", 11_u64),
        ("queue-down", 10),
        ("queue-remove", 10),
    ] {
        assert!(button(cx, window, id).1);
        click(cx, window, id);
    }
    assert!(button(cx, window, "queue-clear").1);
    click(cx, window, "queue-clear");
    show(cx, &view, Section::History);
    let id = ElementId::from(("history-remove", 0_usize));
    assert!(button(cx, window, id.clone()).1);
    click(cx, window, id);
    click(cx, window, "history-actions");
    assert!(button(cx, window, "history-clear").1);
    click(cx, window, "history-clear");
    assert!(received.try_recv().is_err());
    // An initialized controller stays able to handle local edits when Discord goes down.
    states.send_replace(State {
        controller_ready: true,
        ..restored
    });
    cx.run_until_parked();
    assert!(!button(cx, window, ("history-remove", 0_usize)).1);
    click(cx, window, ("history-remove", 0_usize));
    assert!(matches!(received.try_recv(), Ok(Command::ForgetHistory(_))));
    show(cx, &view, Section::Queue);
    assert!(!button(cx, window, "queue-clear").1);
    click(cx, window, "queue-clear");
    assert!(matches!(received.try_recv(), Ok(Command::ClearQueue)));
}

#[gpui_kit::test]
fn escape_then_clicking_the_playback_trigger_still_opens_the_menu(cx: &mut TestAppContext) {
    let (window, _view, _received, _states) = open(cx, with_lists(Phase::Ready, 2, 0));
    act(cx, window, |window, cx| window.press("escape", cx));
    act(cx, window, |window, cx| window.press("escape", cx));
    assert!(!present(cx, window, "queue-options-menu"));
    act(cx, window, |window, cx| window.press("tab", cx));
    act(cx, window, |window, cx| window.press("escape", cx));
    click(cx, window, "queue-options");
    assert!(present(cx, window, "queue-options-menu"));
}

#[gpui_kit::test]
fn keyboard_can_leave_a_preference_disabled_by_gateway_loss(cx: &mut TestAppContext) {
    for id in [
        ElementId::from(("repeat", 0_usize)),
        ElementId::from("remember-queue"),
    ] {
        let (window, view, _received, states) = open(cx, state(Phase::Ready));
        click(cx, window, "queue-options");
        for _ in 0..20 {
            if cx
                .update_window(window, |_, window, _| window.find(id.clone()).focused())
                .ok()
                .flatten()
                == Some(true)
            {
                break;
            }
            act(cx, window, |window, cx| window.press("tab", cx));
        }
        assert_eq!(
            cx.update_window(window, |_, window, _| window.find(id.clone()).focused())
                .ok()
                .flatten(),
            Some(true)
        );
        states.send_replace(State {
            available: false,
            ..state(Phase::Error)
        });
        cx.run_until_parked();
        for _ in 0..8 {
            act(cx, window, |window, cx| window.press("tab", cx));
            if cx
                .update_window(window, |_, window, cx| {
                    view.read(cx)
                        .input
                        .read(cx)
                        .focus_handle(cx)
                        .is_focused(window)
                })
                .ok()
                == Some(true)
            {
                break;
            }
        }
        let focused = cx
            .update_window(window, |_, window, cx| {
                view.read(cx)
                    .input
                    .read(cx)
                    .focus_handle(cx)
                    .is_focused(window)
            })
            .ok();
        assert_eq!(
            focused,
            Some(true),
            "{id}: Tab cycles through local import and returns to the input"
        );
    }
}

#[gpui_kit::test]
fn leave_voice_is_native_keyboard_accessible_and_waits_for_controller(cx: &mut TestAppContext) {
    let initial = State {
        voice_connected: true,
        ..playing(Phase::Paused, Some("Żółć Привет 🎵"), 12)
    };
    let (window, view, mut received, states) = open(cx, initial.clone());
    click(cx, window, "route-pill");
    settle(cx, window);
    assert_eq!(
        menu_button(cx, window, "leave-voice"),
        ("Leave voice".into(), false)
    );
    for _ in 0..20 {
        if cx
            .update_window(window, |_, window, _| window.find("leave-voice").focused())
            .ok()
            .flatten()
            == Some(true)
        {
            break;
        }
        act(cx, window, |window, cx| window.press("tab", cx));
    }
    assert_eq!(
        cx.update_window(window, |_, window, _| window.find("leave-voice").focused())
            .ok()
            .flatten(),
        Some(true)
    );
    act(cx, window, |window, cx| window.press("space", cx));
    assert!(matches!(received.try_recv(), Ok(Command::LeaveVoice)));
    assert!(!present(cx, window, "leave-voice"), "the menu closed");
    assert_eq!(
        cx.update_window(window, |_, window, cx| view
            .read(cx)
            .input
            .read(cx)
            .focus_handle(cx)
            .is_focused(window))
            .ok(),
        Some(true)
    );
    click(cx, window, "route-pill");
    settle(cx, window);
    assert_eq!(
        menu_button(cx, window, "leave-voice"),
        ("Leave voice".into(), true),
        "the control waits for the controller and stays on its track"
    );
    for phase in [Phase::Disconnecting, Phase::Ready] {
        states.send_replace(State {
            phase,
            voice_connected: phase == Phase::Disconnecting,
            ..initial.clone()
        });
        cx.run_until_parked();
        if !present(cx, window, "route-menu") {
            click(cx, window, "route-pill");
            settle(cx, window);
        }
        assert!(menu_button(cx, window, "leave-voice").1);
        assert!(received.try_recv().is_err());
    }
}

#[gpui_kit::test]
fn queue_metadata_states_and_unicode_keep_row_actions_visible(cx: &mut TestAppContext) {
    for (width, height) in window_sizes() {
        for title in [
            None,
            Some("Żółć Привет 🎵".repeat(30)),
            Some("x".repeat(300)),
        ] {
            for failed in [false, true] {
                let mut initial = with_lists(Phase::Playing, 3, 0);
                initial.voice_connected = true;
                initial.queue[0].title = title.clone();
                initial.queue[0].title_unavailable = failed;
                let ((window, _, _, _), _) = open_at(cx, initial, width, height);
                let row = bounds(cx, window, ("queue-row", 10_u64));
                let title = bounds(cx, window, ("queue-title", 10_u64));
                let more = bounds(cx, window, ("queue-more", 10_u64));
                assert!(title.right() <= more.left());
                assert!(more.right() <= row.right() && row.right() <= px(width));
                assert!(title.size.width > px(100.));
                assert!(button(cx, window, ("queue-up", 10_u64)).1);
                assert!(button(cx, window, ("queue-down", 12_u64)).1);
                let pill = bounds(cx, window, "route-pill");
                let card = bounds(cx, window, "stage-card");
                assert!(
                    pill.left() >= card.left() && pill.right() <= card.right(),
                    "width={width} pill={pill:?} card={card:?}"
                );
                let settings = bounds(cx, window, "settings");
                assert!(
                    pill.right() <= settings.left(),
                    "width={width} pill={pill:?} settings={settings:?}"
                );
            }
        }
    }
}

#[gpui_kit::test]
fn playlist_import_is_explicit_and_cancellation_recovers_focus(cx: &mut TestAppContext) {
    use crate::playlist::ImportStatus;
    let initial = playing(Phase::Playing, Some("Current track"), 27);
    let (window, view, mut received, states) = open(cx, initial.clone());
    act(cx, window, |window, cx| {
        window.click("url", cx);
        window.input(
            "https://youtube.com/watch?v=aaaaaaaaaaa&list=PL_test123",
            cx,
        );
    });
    assert!(
        received.try_recv().is_err(),
        "pasting never starts playback"
    );
    click(cx, window, "import-playlist");
    assert!(
        matches!(received.try_recv(), Ok(Command::ImportPlaylist(url)) if url.contains("list=PL_test123"))
    );
    click(cx, window, "import-playlist");
    assert!(received.try_recv().is_err());
    assert_eq!(
        button(cx, window, "import-playlist"),
        ("Import playlist".into(), true)
    );
    states.send_replace(State {
        import: ImportStatus::Importing,
        ..initial.clone()
    });
    cx.run_until_parked();
    assert_eq!(
        button(cx, window, "import-playlist"),
        ("Cancel import".into(), false)
    );
    assert!(!button(cx, window, "pause-resume").1);
    assert!(
        !button(cx, window, "queue-clear").1,
        "even an empty queue can invalidate import"
    );
    for _ in 0..20 {
        if cx
            .update_window(window, |_, window, _| {
                window.find("import-playlist").focused()
            })
            .ok()
            .flatten()
            == Some(true)
        {
            break;
        }
        act(cx, window, |window, cx| window.press("tab", cx));
    }
    assert_eq!(
        cx.update_window(window, |_, window, _| window
            .find("import-playlist")
            .focused())
            .ok()
            .flatten(),
        Some(true)
    );
    act(cx, window, |window, cx| window.press("space", cx));
    assert!(matches!(received.try_recv(), Ok(Command::CancelImport)));
    states.send_replace(State {
        import: ImportStatus::Cancelled,
        ..initial
    });
    cx.run_until_parked();
    assert_eq!(
        cx.update_window(window, |_, window, cx| view
            .read(cx)
            .input
            .read(cx)
            .focus_handle(cx)
            .is_focused(window))
            .ok(),
        Some(true)
    );
    act(cx, window, |window, cx| window.press("enter", cx));
    assert!(
        matches!(received.try_recv(), Ok(Command::EnqueueRequest { value: url, placement: crate::player::Placement::End, .. }) if url.contains("list="))
    );
    act(cx, window, |window, cx| window.press("ctrl-enter", cx));
    assert!(matches!(received.try_recv(), Ok(Command::Play(url)) if url.contains("list=")));
    assert_eq!(
        value(cx, window, "seek-slider"),
        "00:27",
        "submitting a link does not jump the shown playback position"
    );
}

#[gpui_kit::test]
fn import_feedback_and_actions_fit_both_native_sizes(cx: &mut TestAppContext) {
    use crate::playlist::ImportStatus;
    for (width, height) in window_sizes() {
        for import in [
            ImportStatus::Importing,
            ImportStatus::Cancelled,
            ImportStatus::Finished {
                added: 12,
                unavailable: 3,
                omitted: 77,
                limited: true,
            },
            ImportStatus::Failed(
                "Playlist unavailable. Check the public link and network, then try again.".into(),
            ),
        ] {
            let mut initial = with_lists(Phase::Paused, 3, 3);
            initial.error = Some("A long playback error. ".repeat(40));
            initial.import = import.clone();
            initial.preferences.repeat = crate::player::RepeatMode::Queue;
            let ((window, view, _, _), _) = open_at(cx, initial, width, height);
            let right = bounds(cx, window, "url").right();
            let play = bounds(cx, window, "play");
            assert!(
                play.right() <= right && play.left() > bounds(cx, window, "url").left(),
                "{width}: the trailing button sits inside the link frame"
            );
            // The empty field leaves the row to the import feedback alone.
            let status = cx
                .update_window(window, |_, window, _| {
                    window
                        .find("link-status")
                        .label()
                        .unwrap_or_default()
                        .to_owned()
                })
                .ok();
            assert_eq!(status, Some(import.message()));
            if import == ImportStatus::Importing {
                type_link(
                    cx,
                    window,
                    "https://www.youtube.com/playlist?list=PLx0sYbCqOb8TBPRdmBHs5Iftvv9TPboYG",
                );
                let mut edge = px(0.);
                for id in ["play-now", "enqueue", "enqueue-next", "import-playlist"] {
                    let button = bounds(cx, window, id);
                    assert!(
                        button.left() >= edge && button.right() <= right,
                        "{width}: overlapping {id}, edge={edge:?}, bounds={button:?}"
                    );
                    edge = button.right();
                }
            }
            for section in [Section::Queue, Section::History] {
                show(cx, &view, section);
                let second = if section == Section::Queue {
                    bounds(cx, window, ("queue-row", 11_u64))
                } else {
                    bounds(cx, window, ("history-row", 1_usize))
                };
                assert!(
                    second.bottom() <= px(height - 16.),
                    "import + error must leave two rows"
                );
            }
        }
    }
    let mut full = state(Phase::Ready);
    full.queue = (0..100)
        .map(|id| QueueItem {
            id,
            url: "https://www.youtube.com/watch?v=aaaaaaaaaaa".into(),
            title: Some("Track".into()),
            title_unavailable: false,
        })
        .collect();
    let (window, _, mut received, _) = open(cx, full.clone());
    type_link(
        cx,
        window,
        "https://www.youtube.com/playlist?list=PLx0sYbCqOb8TBPRdmBHs5Iftvv9TPboYG",
    );
    assert!(button(cx, window, "import-playlist").1);
    click(cx, window, "import-playlist");
    assert!(received.try_recv().is_err());
    full.import = ImportStatus::Importing;
    let (window, _, _, _) = open(cx, full);
    type_link(
        cx,
        window,
        "https://www.youtube.com/playlist?list=PLx0sYbCqOb8TBPRdmBHs5Iftvv9TPboYG",
    );
    assert!(
        !button(cx, window, "import-playlist").1,
        "cancel stays available at capacity"
    );
}

#[gpui_kit::test]
#[expect(
    clippy::expect_used,
    reason = "GPUI test setup failure must fail the test"
)]
fn first_run_token_controls_fit_minimum_size_and_clear_secret_after_submit(
    cx: &mut TestAppContext,
) {
    let ((window, view, mut received, _), _) = open_min(cx, State::default());
    click(cx, window, "settings");
    for id in ["bot-token", "token-storage", "connect-token", "setup-help"] {
        let control = bounds(cx, window, id);
        assert!(
            control.right() <= MIN_WINDOW.width && control.bottom() <= MIN_WINDOW.height,
            "{id} must be reachable on first run"
        );
    }
    cx.update_window(window, |_, window, cx| {
        view.update(cx, |app, cx| {
            app.token.update(cx, |input, cx| {
                input.set_value("test-bot-secret", window, cx);
            });
        });
        window.render_frame(cx);
    })
    .expect("test window should render token entry");
    pick(cx, window, "storage-options", 1);
    click(cx, window, "connect-token");
    assert!(
        matches!(received.try_recv(), Ok(Command::Setup(crate::discord::setup::Request::Authenticate { token, remember: false })) if token == "test-bot-secret")
    );
    cx.update(|cx| assert_eq!(view.read(cx).token.read(cx).value().as_ref(), ""));
}

#[gpui_kit::test]
#[expect(
    clippy::expect_used,
    reason = "GPUI test setup failure must fail the test"
)]
fn token_storage_defaults_to_the_keychain(cx: &mut TestAppContext) {
    let (window, view, mut received, _) = open(cx, State::default());
    click(cx, window, "settings");
    cx.update_window(window, |_, window, cx| {
        view.update(cx, |app, cx| {
            app.token.update(cx, |input, cx| {
                input.set_value("test-bot-secret", window, cx);
            });
        });
        window.render_frame(cx);
    })
    .expect("test window should render token entry");
    click(cx, window, "connect-token");
    assert!(matches!(
        received.try_recv(),
        Ok(Command::Setup(
            crate::discord::setup::Request::Authenticate { remember: true, .. }
        ))
    ));
}

#[gpui_kit::test]
fn secondary_actions_are_disclosed_and_activate_from_the_keyboard(cx: &mut TestAppContext) {
    let (window, _view, mut received, _) = open(cx, state(Phase::Ready));
    for id in [
        ElementId::from(("repeat", 0_usize)),
        ElementId::from("remember-queue"),
        ElementId::from("continue-on-error"),
        ElementId::from("queue-clear"),
    ] {
        assert!(
            !present(cx, window, id.clone()),
            "{id:?} must not clutter the default surface"
        );
    }
    act(cx, window, |window, cx| {
        window.click("url", cx);
        window.input(
            "https://youtube.com/watch?v=aaaaaaaaaaa&list=PL_test123",
            cx,
        );
    });
    assert!(received.try_recv().is_err());
    // Exercise native trigger activation instead of the disclosure-aware helpers.
    for _ in 0..20 {
        if focused(cx, window, "queue-options") {
            break;
        }
        act(cx, window, |window, cx| window.press("tab", cx));
    }
    assert!(focused(cx, window, "queue-options"));
    act(cx, window, |window, cx| window.press("enter", cx));
    let repeat_track = ElementId::from(("repeat", 1_usize));
    assert!(present(cx, window, ("repeat", 0_usize)));
    for _ in 0..8 {
        if focused(cx, window, repeat_track.clone()) {
            break;
        }
        act(cx, window, |window, cx| window.press("tab", cx));
    }
    assert!(focused(cx, window, repeat_track.clone()));
    act(cx, window, |window, cx| window.press("space", cx));
    assert!(matches!(
        received.try_recv(),
        Ok(Command::Repeat(crate::player::RepeatMode::Track))
    ));
    act(cx, window, |window, cx| window.press("escape", cx));
    assert!(!present(cx, window, repeat_track));
    assert!(
        focused(cx, window, "queue-options"),
        "Escape returns to the menu trigger"
    );
    // Import playlist is a visible action; pasting never starts it, Space/Enter does.
    for _ in 0..20 {
        if focused(cx, window, "import-playlist") {
            break;
        }
        act(cx, window, |window, cx| window.press("shift-tab", cx));
    }
    assert!(focused(cx, window, "import-playlist"));
    act(cx, window, |window, cx| window.press("space", cx));
    assert!(
        matches!(received.try_recv(), Ok(Command::ImportPlaylist(url)) if url.contains("list="))
    );
    assert_eq!(
        button(cx, window, "import-playlist").0,
        "Import playlist",
        "the window waits for the controller before showing an import"
    );
}

#[gpui_kit::test]
fn full_queue_and_long_discord_context_fit_with_real_transport(cx: &mut TestAppContext) {
    for (width, height) in window_sizes() {
        let mut snapshot = playing(
            Phase::Paused,
            Some(&"Żółć an unbroken title ".repeat(30)),
            84,
        );
        snapshot.voice_connected = true;
        snapshot.queue = with_lists(Phase::Paused, 100, 3).queue;
        snapshot.history = with_lists(Phase::Paused, 0, 3).history;
        snapshot.import = crate::playlist::ImportStatus::Importing;
        snapshot.error = Some("A failed seek with a long diagnosis and recovery. ".repeat(10));
        snapshot.preferences.repeat = crate::player::RepeatMode::Queue;
        snapshot.setup.destination = Some(crate::discord::setup::Destination {
            bot: serenity::all::UserId::new(1),
            guild: serenity::all::GuildId::new(2),
            channel: serenity::all::ChannelId::new(3),
            guild_name: "A very long server name ".repeat(30),
            channel_name: "音楽チャンネル".repeat(30),
        });
        let ((window, view, _, _), _) = open_at(cx, snapshot, width, height);
        type_link(
            cx,
            window,
            "https://www.youtube.com/playlist?list=PLx0sYbCqOb8TBPRdmBHs5Iftvv9TPboYG",
        );
        for id in [
            "title",
            "route-pill",
            "route-pill-text",
            "settings",
            "pause-resume",
            "next",
            "stop",
            "volume-percent",
            "import-playlist",
            "queue-options",
            "import-playlist",
        ] {
            let rect = bounds(cx, window, id);
            assert!(
                rect.left() >= px(0.) && rect.right() <= px(width),
                "{width}: {id} fits horizontally"
            );
        }
        assert!(
            !button(cx, window, "enqueue").1,
            "enqueue keeps its controller-validated semantics at capacity"
        );
        for section in [Section::Queue, Section::History] {
            show(cx, &view, section);
            let id = if section == Section::Queue {
                ElementId::from(("queue-row", 11_u64))
            } else {
                ElementId::from(("history-row", 1_usize))
            };
            let second = bounds(cx, window, id);
            assert!(
                second.bottom() <= px(height - 16.),
                "{width} {section:?}: two rows remain visible: {second:?}"
            );
        }
    }
}

#[gpui_kit::test]
fn no_track_headline_follows_the_actual_phase(cx: &mut TestAppContext) {
    // A ready bot needs no card: the composer leads. Only setup, transitions and errors speak.
    for (phase, available, expected) in [
        (Phase::Ready, true, None),
        (Phase::Initializing, false, Some("Starting Grajek…")),
        (Phase::Connecting, true, Some("Joining voice…")),
        (Phase::Resolving, true, Some("Preparing your track…")),
        (Phase::Stopping, true, Some("Stopping playback…")),
        (Phase::Disconnecting, false, Some("Leaving voice…")),
        (Phase::Error, true, Some("Playback stopped")),
        (Phase::Error, false, Some("Connect your Discord bot")),
    ] {
        let (window, _, _, _) = open(
            cx,
            State {
                available,
                ..state(phase)
            },
        );
        let mut actual = None;
        act(cx, window, |window, _| {
            actual = window
                .try_find("title")
                .map(|title| title.label().unwrap_or_default().to_owned());
        });
        assert_eq!(
            actual.as_deref(),
            expected,
            "{phase:?} available={available}"
        );
    }
}
