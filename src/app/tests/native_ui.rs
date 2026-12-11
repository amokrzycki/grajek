//! Opt-in offline native window: no Discord, configuration, network, or persisted files.
use super::*;
use crate::app::ui::stage::Listening;
use crate::media::{
    Tool,
    components::{
        download::Progress,
        status::{ComponentReport, ComponentState},
    },
};
use gpui_kit::{TitlebarOptions, application};

#[test]
#[ignore = "opens an offline native window for 12 seconds; needs compositor access"]
#[expect(
    clippy::print_stderr,
    reason = "opt-in native check reports renderer/capture errors"
)]
fn native_offline_animation_check() {
    let mut snapshot = with_lists(Phase::Playing, 100, 50);
    snapshot.track = playing(Phase::Playing, Some("Offline native check"), 0).track;
    snapshot.track_id = 1;
    for item in &mut snapshot.queue {
        item.title = Some("Long queue title · Żółć 🎵 ".repeat(15));
    }
    for item in &mut snapshot.history {
        item.title = Some("Long history title · Żółć 🎵 ".repeat(15));
    }
    let (commands, mut receiver) = mpsc::channel(16);
    let (volume, _volume_rx) = watch::channel(VolumeRequest::default());
    let (states, updates) = watch::channel(snapshot.clone());
    application().with_assets(crate::AppAssets).run(move |cx| {
        gpui_kit::init(cx);
        crate::style::init(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None, MIN_WINDOW, cx,
            ))),
            titlebar: Some(TitlebarOptions {
                title: Some("Grajek · offline animation check".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        let result = gpui_kit::open_window(options, cx, |window, cx| {
            cx.new(|cx| PlayerApp::new(window, cx, commands, volume, updates))
        });
        let (window, view) = match result {
            Ok(window) => window,
            Err(error) => {
                eprintln!("NATIVE OPEN FAILED: {error}");
                cx.quit();
                return;
            }
        };
        eprintln!(
            "NATIVE WINDOW OPENED: {}x{}, 100 queue / 50 history, offline Playing, 1Hz updates",
            MIN_WINDOW.width, MIN_WINDOW.height
        );
        let executor = cx.background_executor().clone();
        cx.spawn(async move |cx| {
            for frame in 0..720 {
                executor.timer(Duration::from_nanos(16_666_667)).await;
                while let Ok(command) = receiver.try_recv() {
                    let command = match command {
                        Command::Transport { id, command } => {
                            snapshot.transport_ack = id;
                            *command
                        }
                        command => command,
                    };
                    match command {
                        Command::Pause => snapshot.phase = Phase::Paused,
                        Command::Resume => snapshot.phase = Phase::Playing,
                        Command::Play(_) => {
                            snapshot.phase = Phase::Playing;
                            snapshot.track_id += 1;
                        }
                        Command::Dequeue(id) => snapshot.queue.retain(|item| item.id != id),
                        Command::ForgetHistory(url) => {
                            snapshot.history.retain(|entry| entry.url != url);
                        }
                        _ => {}
                    }
                    states.send_replace(snapshot.clone());
                }
                if frame % 60 == 0 {
                    snapshot.position += Duration::from_secs(1);
                    states.send_replace(snapshot.clone());
                }
                if frame == 180 || frame == 360 {
                    let name = if frame == 180 {
                        "plans/native-queue.png"
                    } else {
                        "plans/native-history.png"
                    };
                    let capture = cx.update_window(window, |_, window, _| {
                        window
                            .render_to_image()
                            .and_then(|image| image.save(name).map_err(Into::into))
                    });
                    eprintln!("NATIVE CAPTURE {name}: {capture:?}");
                    if frame == 180 {
                        view.update(cx, |app, cx| app.select_section(Section::History, cx));
                    }
                }
            }
            cx.update(|cx| cx.quit());
        })
        .detach();
    });
}

/// Capture actual GPUI pixels on the host compositor using labelled offline snapshots.
#[test]
#[ignore = "opens an offline native state matrix; needs compositor and GPU access"]
#[expect(
    clippy::expect_used,
    clippy::too_many_lines,
    clippy::panic,
    clippy::print_stderr,
    reason = "opt-in native state matrix keeps compositor and capture lifecycle together and fails on capture errors"
)]
fn native_player_redesign_evidence() {
    use crate::player::RepeatMode;
    use crate::playlist::ImportStatus;
    use gpui_kit::component::ActiveTheme;
    use gpui_kit::{InputEvent as _, MouseButton, MouseDownEvent, MouseUpEvent};
    let directory = std::env::var_os("GRAJEK_CAPTURE_DIR").map_or_else(
        || std::path::PathBuf::from(".impeccable/review/refinement/after"),
        std::path::PathBuf::from,
    );
    std::fs::create_dir_all(&directory).expect("capture directory");
    let (commands, mut receiver) = mpsc::channel(16);
    let (volume, _volume_rx) = watch::channel(VolumeRequest::default());
    let (snapshots, updates) = watch::channel(state(Phase::Ready));
    application().with_assets(crate::AppAssets).run(move |cx| {
        gpui_kit::init(cx);
        crate::style::init(cx);
        std::fs::write(directory.join("renderer.txt"), format!(
            "OS: {}\nPID: {}\nFont: {}\nMono: {}\nRem: {:?}\nOffline snapshots; no Discord audio.\n",
            std::env::consts::OS, std::process::id(), cx.theme().font_family, cx.theme().mono_font_family, cx.theme().font_size,
        )).expect("renderer metadata");
        let dimensions = if std::env::var("GRAJEK_CAPTURE_WIDTH").is_ok_and(|width| width == "420") { MIN_WINDOW } else { DEFAULT_WINDOW };
        let mut initial_bounds = Bounds::centered(None, dimensions, cx);
        if let Ok(corner) = std::env::var("GRAJEK_CAPTURE_CORNER") && let Some(display) = cx.primary_display() {
            let screen = display.bounds();
            initial_bounds.origin = if corner == "bottom-right" { gpui_kit::point(screen.right() - dimensions.width, screen.bottom() - dimensions.height) } else { screen.origin };
        }
        let (window, view) = gpui_kit::open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(initial_bounds)),
            titlebar: Some(TitlebarOptions { title: Some("Grajek · offline UX evidence".into()), ..Default::default() }),
            ..Default::default()
        }, cx, |window, cx| cx.new(|cx| {
            let mut app = PlayerApp::new(window, cx, commands, volume, updates);
            app.setup_starting = false;
            app.settings_open = false;
            window.focus(&app.input.read(cx).focus_handle(cx), cx);
            app
        })).expect("native window");
        let executor = cx.background_executor().clone();
        cx.spawn(async move |cx| {
            let mut cases = vec!["idle", "playing", "playing-empty", "focused", "unfocused", "paused", "connecting", "resolving", "importing", "error", "disconnected", "full", "history", "options", "setup", "settings", "destination", "credentials", "help", "options-hover", "server-selector", "channel-selector", "selector-keyboard", "permission", "setup-help", "auth-error", "idle-queued", "idle-queued-card", "long-title", "link-video", "link-playlist", "added", "composer-empty", "status-error", "query", "reordered", "removed", "removed-keyboard", "settings-long", "onboarding-player", "destination-player", "settings-scroll", "confirmation", "help-bottom", "idle-history", "playing-history", "queue-hover", "history-hover", "history-keyboard", "queue-menu", "history-menu", "focus-action-unfocused", "focus-action-hover", "focus-action-pressed", "focus-action-pointer", "focus-action-tab", "focus-action-activated", "focus-action-restored", "play-pointer", "play-keyboard", "focused-pointer", "focused-keyboard", "history-unicode", "stage-joining", "stage-preparing", "stage-error", "stage-playing", "stage-paused", "stage-live", "route-menu", "route-unavailable", "route-joining", "channel-line", "queue-empty", "next-countdown", "next-after-current", "next-repeat-track", "history-clear-menu", "favorites", "tabs-keyboard", "playback-repeat", "keyboard-row", "listeners-unknown", "listeners-count"];
            cases.extend(super::native_search::CASES);
            cases.extend(super::native_favorites::CASES);
            cases.extend(super::queue_next_native::CASES);
            cases.extend(["components-notice", "components-notice-long", "components-checking", "components-downloading", "components-broken", "components-success"]);
            if std::env::var_os("GRAJEK_CAPTURE_INTERACTIONS").is_some() {
                cases.extend(["hover-input", "hover-button", "pressed-button", "keyboard-button"]);
            }
            if let Ok(filter) = std::env::var("GRAJEK_CAPTURE_CASES") {
                cases.retain(|name| filter.split(',').any(|selected| selected == *name));
            }
            assert!(!cases.is_empty(), "capture filter selected no cases");
            std::fs::write(directory.join("cases.txt"), cases.join("\n")).expect("case list");
            for (width, height) in window_sizes() {
                if std::env::var("GRAJEK_CAPTURE_WIDTH").is_ok_and(|filter| filter != format!("{width:.0}")) { continue; }
                cx.update_window(window, |_, window, _| window.resize(size(px(width), px(height)))).expect("resize");
                executor.timer(Duration::from_millis(350)).await;
                #[cfg(target_os = "linux")]
                if std::env::var_os("GRAJEK_CAPTURE_CORNER").is_some() {
                    // KWin places new XWayland windows itself; request an explicit move after mapping.
                    let mut position = std::process::Command::new("xdotool").args([
                        "search", "--pid", &std::process::id().to_string(), "--name", "offline UX evidence",
                        "windowmove", "--sync", "%1", &format!("{:.0}", initial_bounds.origin.x.as_f32()), &format!("{:.0}", initial_bounds.origin.y.as_f32())
                    ]).spawn().expect("move only the offline fixture to the requested monitor edge");
                    let mut status = None;
                    for _ in 0..100 {
                        status = position.try_wait().expect("fixture position status");
                        if status.is_some() { break; }
                        executor.timer(Duration::from_millis(20)).await;
                    }
                    if status.is_none() { position.kill().expect("stop stalled fixture move"); }
                    assert!(status.is_some_and(|status| status.success()), "compositor fixture move failed");
                    executor.timer(Duration::from_millis(250)).await;
                }
                for name in cases.iter().copied() {
                    eprintln!("NATIVE CASE {name} {width:.0}x{height:.0}");
                    let mut snapshot = if matches!(name, "setup" | "setup-help" | "auth-error" | "onboarding-player") {
                        let mut snapshot = State::default();
                        if matches!(name, "auth-error" | "onboarding-player") { snapshot.controller_ready = true; snapshot.phase = Phase::Ready; }
                        if name == "auth-error" { snapshot.setup.status = crate::discord::setup::Status::Failed("Discord rejected this bot token. Copy the token from the Bot page in the Developer Portal, then connect again.".into()); }
                        snapshot
                    } else if matches!(name, "settings" | "destination" | "credentials" | "server-selector" | "channel-selector" | "selector-keyboard" | "permission" | "settings-long" | "destination-player" | "settings-scroll" | "confirmation") {
                        let mut snapshot = super::support::configured();
                        if matches!(name, "destination" | "destination-player") { snapshot.setup.destination = None; snapshot.available = false; snapshot.setup.status = crate::discord::setup::Status::NeedsDestination; }
                        snapshot
                    } else if matches!(name, "idle" | "composer-empty" | "idle-queued" | "idle-queued-card" | "idle-history" | "play-pointer" | "play-keyboard" | "qn-idle") || name.starts_with("focus-action-") {
                        let mut snapshot = super::support::configured();
                        if matches!(name, "idle-queued" | "idle-queued-card" | "qn-idle") { snapshot.queue = with_lists(Phase::Ready, 3, 0).queue; }
                        if name == "idle-queued-card" {
                            snapshot.queue = with_lists(Phase::Ready, 12, 0).queue;
                            snapshot.queue[0].title = Some("Ólafur Arnalds — Near Light (Official Music Video), Żółć Привет 音楽を楽しむ a long first title that must truncate gracefully".into());
                        }
                        if name == "idle-history" { snapshot.history = with_lists(Phase::Ready, 0, 12).history; }
                        snapshot
                    } else if matches!(name, "stage-joining" | "stage-preparing" | "stage-error" | "stage-playing" | "stage-paused" | "stage-live" | "route-joining") {
                        let phase = match name {
                            "stage-joining" | "route-joining" => Phase::Connecting,
                            "stage-preparing" => Phase::Resolving,
                            "stage-playing" => Phase::Playing,
                            "stage-paused" => Phase::Paused,
                            _ => Phase::Error,
                        };
                        let mut snapshot = with_lists(phase, 12, 12);
                        if matches!(name, "stage-playing" | "stage-paused" | "stage-live") {
                            let mut track = playing(phase, Some("Nils Frahm — Says (Live at the Funkhaus Berlin)"), 84).track;
                            if name == "stage-live" && let Some(track) = &mut track {
                                // A live stream has no duration and cannot be seeked.
                                track.duration = None;
                                track.seekable = false;
                            }
                            snapshot.track = track;
                            snapshot.track_id = 1;
                            snapshot.position = Duration::from_secs(84);
                        }
                        if name == "stage-error" {
                            snapshot.error = Some("Offline fixture: cannot join Discord voice. Check Connect/Speak permissions and channel capacity.".into());
                        }
                        snapshot.voice_connected = name != "stage-error";
                        snapshot
                    } else {
                        let phase = match name {
                            "paused" | "importing" | "qn-paused" => Phase::Paused,
                            "resolving" | "qn-resolving" => Phase::Resolving,
                            "connecting" | "qn-connecting" => Phase::Connecting,
                            "error" | "disconnected" | "route-unavailable" => Phase::Error,
                            _ => Phase::Playing,
                        };
                        let mut snapshot = with_lists(phase, 12, 12);
                        snapshot.track = playing(phase, Some("Nils Frahm — Says (Live at the Funkhaus Berlin)"), 84).track;
                        for (index, item) in snapshot.queue.iter_mut().enumerate() {
                            let titles = [
                                "Ólafur Arnalds — Near Light (Official Music Video)",
                                "Hania Rani — Glass | Live from Studio S2",
                                "坂本龍一 — Merry Christmas Mr. Lawrence",
                                "Portico Quartet — Prickly Pear",
                                "GoGo Penguin — Hopopono (Live at the Roundhouse)",
                                "Żółć · Привет · A very long title that should truncate gracefully",
                            ];
                            item.title = Some(titles[index % titles.len()].into());
                        }
                        snapshot.track_id = 1;
                        snapshot.position = Duration::from_secs(84);
                        snapshot.voice_connected = true;
                        snapshot
                    };
                    if !matches!(name, "setup" | "setup-help" | "auth-error" | "onboarding-player" | "settings" | "destination" | "credentials" | "server-selector" | "channel-selector" | "selector-keyboard" | "permission" | "settings-long" | "destination-player" | "settings-scroll" | "confirmation") {
                        snapshot.setup.destination = Some(crate::discord::setup::Destination {
                            bot: serenity::all::UserId::new(1),
                                guild: serenity::all::GuildId::new(2), channel: serenity::all::ChannelId::new(3),
                            guild_name: "Friends’ listening room".into(),
                            channel_name: "Music room".into(),
                        });
                    }
                    if name == "route-menu" {
                        snapshot.setup.servers = vec![crate::discord::setup::Server {
                            id: serenity::all::GuildId::new(2),
                            name: "Friends’ listening room".into(),
                            available: true,
                        }];
                        snapshot.setup.channels = vec![crate::discord::setup::Channel {
                            id: serenity::all::ChannelId::new(3),
                            name: "Music room".into(),
                            reason: None,
                        }];
                    }
                    if name == "listeners-count" { snapshot.listeners = Some(4); }
                    if name == "permission" { snapshot.setup.channels[2].name = "Private listening room · 夜の音楽 · A very long unavailable channel name".into(); }
                    if name == "confirmation" { snapshot.confirm_setup = true; snapshot.phase = Phase::Paused; snapshot.track = playing(Phase::Paused, Some("Nils Frahm — Says"), 84).track; snapshot.voice_connected = true; }
                    // The stage card leaves room for the Next row plus three more;
                    // the partially visible boundary row is the fourth at both sizes.
                    if name == "help-bottom" { snapshot.queue[3].title = Some("A longer title near the window boundary · Żółć · 音楽を楽しむ · Привет".into()); }
                    if name == "importing" {
                        snapshot.import = ImportStatus::Importing;
                        snapshot.error = Some("Offline fixture: the previous seek failed. Playback remains paused. Try a different position.".into());
                    }
                    if name == "error" {
                        snapshot.error = Some("Offline fixture: unable to play this video. Check the link, then try Play now or the next queued track.".into());
                        snapshot.queue[0].title = Some("Żółć Привет 🎵 a long queue title ".repeat(20));
                    }
                    if matches!(name, "disconnected" | "route-unavailable") {
                        snapshot.available = false;
                        snapshot.voice_connected = false;
                        snapshot.track = None;
                    }
                    if matches!(name, "playing-empty" | "queue-empty") { snapshot.queue.clear(); }
                    if name == "long-title" { snapshot.track = playing(Phase::Playing, Some("Nils Frahm & Ólafur Arnalds — Collaborative Improvisation Sessions, Full Concert Recording (Live at the Funkhaus Berlin, 2019 — Remastered)"), 84).track; }
                    if name == "next-after-current" { snapshot.phase = Phase::Paused; }
                    if name == "favorites" {
                        snapshot.favorites = snapshot.history.iter().take(3).map(|entry| crate::favorites::FavoriteEntry {
                            url: entry.url.clone(),
                            title: entry.title.clone(),
                            duration_secs: entry.duration_secs,
                            channel: None,
                            live: false,
                        }).collect();
                    }
                    if name == "channel-line" && let Some(track) = &mut snapshot.track {
                        track.channel = Some("Nils Frahm, recorded live at the Funkhaus Berlin, a long channel name that must stay on one line".into());
                    }
                    if name == "history-unicode" { snapshot.history[0].title = Some("Żółć · 音楽を楽しむ · Привет · A long Unicode track title ".repeat(12)); }
                    if matches!(name, "full" | "qn-full") { snapshot.queue = with_lists(Phase::Playing, 100, 0).queue; }
                    if name == "qn-move-deep" { snapshot.queue = with_lists(Phase::Playing, 60, 0).queue; }
                    if matches!(name, "qn-repeat-track" | "next-repeat-track") { snapshot.preferences.repeat = RepeatMode::Track; }
                    if name == "options" { snapshot.preferences.repeat = RepeatMode::Queue; }
                    if snapshot.track.is_some() || matches!(snapshot.phase, Phase::Connecting | Phase::Resolving) {
                        snapshot.current_url = Some("https://www.youtube.com/watch?v=aqz-KE-bpKQ".into());
                    }
                    if name.starts_with("fav-") { snapshot = super::native_favorites::snapshot(name, snapshot); }
                    let expected_phase = snapshot.phase;
                    let mut expected_count = snapshot.queue.len();
                    let after_commands = snapshot.clone();
                    cx.update_window(window, |_, window, cx| view.update(cx, |app, cx| {
                        app.components.open = name.starts_with("components-");
                        if app.components.open {
                            app.open_components(cx);
                            app.components.reports = vec![
                                ComponentReport { tool: Tool::YtDlp, state: ComponentState::Missing, version: None },
                                ComponentReport { tool: Tool::Deno, state: ComponentState::Ready, version: Some("deno 2.9.8".into()) },
                            ];
                            app.components.details = name == "components-notice-long";
                            app.components.progress = if app.components.details { Progress::Failed("Couldn't download playback components. Check your connection and try again. ".repeat(5)) } else { Progress::Ready };
                            match name {
                                "components-checking" => for report in &mut app.components.reports { report.state = ComponentState::Checking; },
                                "components-downloading" => app.components.progress = Progress::Downloading { bytes: 12_000_000, total: 66_803_068 },
                                "components-broken" => app.components.reports[0].state = ComponentState::NeedsRepair("Couldn't run yt-dlp. Download it again or check file permissions.".into()),
                                "components-success" => {
                                    app.components.progress = Progress::Complete;
                                    for report in &mut app.components.reports { report.state = ComponentState::Ready; }
                                },
                                _ => {},
                            }
                        }
                        app.settings_open = !matches!(name, "onboarding-player" | "destination-player") && matches!(name, "setup" | "setup-help" | "auth-error" | "onboarding-player" | "settings" | "destination" | "credentials" | "server-selector" | "channel-selector" | "selector-keyboard" | "permission" | "settings-long" | "destination-player" | "settings-scroll" | "confirmation");
                        app.credentials_open = matches!(name, "credentials" | "settings-scroll");
                        app.preferences_open = matches!(name, "settings-long" | "settings-scroll");
                        app.input.update(cx, |input, cx| input.set_value("", window, cx));
                        app.pending = None;
                        app.added = None;
                        app.enqueue_pending = None;
                        app.favorite_pending = None;
                        app.favorite_seq = 0;
                        app.search_ui = super::super::search::SearchUi::default();
                        app.queue_scroll.state.scroll_to_reveal_item(0);
                        app.history_scroll.state.scroll_to_reveal_item(0);
                        app.favorites_scroll.state.scroll_to_reveal_item(0);
                        app.local_hint = None;
                        app.settings_scroll.set_offset(gpui_kit::point(px(0.), px(0.)));
                        app.setup_help = matches!(name, "setup-help" | "settings-long" | "settings-scroll");
                        app.help.dismiss(cx);
                        app.select_section(if matches!(name, "history" | "idle-history" | "playing-history" | "history-hover" | "history-keyboard" | "history-menu" | "history-unicode" | "qn-history" | "qn-keyboard-history" | "history-clear-menu") { Section::History } else if name == "favorites" { Section::Favorites } else { Section::Queue }, cx);
                        if matches!(name, "setup" | "setup-help" | "auth-error" | "credentials") {
                            window.focus(&app.token.read(cx).focus_handle(cx), cx);
                        } else if matches!(name, "focused" | "tabs-keyboard") {
                            window.focus(&app.input.read(cx).focus_handle(cx), cx);
                        } else {
                            window.blur(cx);
                        }
                        window.refresh();
                        window.on_next_frame(|_, _| {});
                    })).expect("configure fixture surface");
                    snapshots.send_replace(snapshot.clone());
                    executor.timer(Duration::from_millis(500)).await;
                    if name.starts_with("search-") {
                        cx.update_window(window, |_, window, cx| {
                            view.update(cx, |app, cx| window.focus(&app.input.read(cx).focus_handle(cx), cx));
                            window.input("Bach cello", cx);
                        }).expect("native search text");
                        executor.timer(Duration::from_millis(100)).await;
                        assert!(receiver.try_recv().is_err(), "typing search never submits");
                        cx.update_window(window, |_, window, cx| window.press("enter", cx)).expect("submit native search");
                        executor.timer(Duration::from_millis(100)).await;
                        let Command::Search { id, query } = receiver.try_recv().expect("search intent") else { panic!("expected explicit search"); };
                        assert_eq!(query, "Bach cello");
                        snapshots.send_replace(super::native_search::snapshot(name, snapshot.clone(), id));
                        executor.timer(Duration::from_millis(200)).await;
                        cx.update_window(window, |_, window, cx| {
                            if matches!(name, "search-selected" | "search-queue-next") { window.click("search-row-0", cx); }
                            if name == "search-keyboard" {
                                for _ in 0..30 {
                                    if window.find("search-row-0").focused() == Some(true) { break; }
                                    window.press("tab", cx);
                                    window.render_frame(cx);
                                }
                                assert_eq!(window.find("search-row-0").focused(), Some(true));
                                window.press("end", cx);
                                window.press("space", cx);
                            }
                        }).expect("native search selection");
                        executor.timer(Duration::from_millis(100)).await;
                        assert!(receiver.try_recv().is_err(), "selecting results never mutates playback or queue");
                        cx.update_window(window, |_, window, _| super::native_search::assert_geometry(name, window)).expect("native search geometry");
                        std::fs::write(directory.join(format!("{name}-{width:.0}.interaction.txt")), "Explicit Enter search; no paste/typing or selection mutations; native geometry passed. Offline snapshots, no network/audio.\n").expect("search interaction evidence");
                    }
                    if matches!(name, "link-video" | "link-playlist" | "added" | "status-error") {
                        let link = if name == "link-playlist" { "https://www.youtube.com/watch?v=aqz-KE-bpKQ&list=PLx0sYbCqOb8TBPRdmBHs5Iftvv9TPboYG" } else { "https://youtu.be/aqz-KE-bpKQ" };
                        cx.update_window(window, |_, window, cx| {
                            view.update(cx, |app, cx| window.focus(&app.input.read(cx).focus_handle(cx), cx));
                            window.input(link, cx);
                            // While audio is live plain Enter queues (decision D7);
                            // Ctrl+Enter would play instead and never enqueue.
                            if matches!(name, "added" | "status-error") { window.press("enter", cx); }
                        }).expect("type a link");
                        if name == "added" {
                            executor.timer(Duration::from_millis(150)).await;
                            let Command::EnqueueRequest { id: request_id, value, .. } = receiver.try_recv().expect("enqueue intent") else { panic!("expected enqueue request"); };
                            assert_eq!(value, "https://youtu.be/aqz-KE-bpKQ");
                            let mut acknowledged = after_commands.clone();
                            let id = acknowledged.queue.iter().map(|item| item.id).max().unwrap_or(0) + 1;
                            acknowledged.enqueue_result = Some(crate::player::EnqueueResult { request_id, item_id: Some(id) });
                            acknowledged.queue.push(crate::queue::QueueItem { id, url: link.into(), title: Some("Aqua Mundi — Live from the Funkhaus (acknowledged by the controller)".into()), title_unavailable: false });
                            expected_count = acknowledged.queue.len();
                            snapshots.send_replace(acknowledged);
                            executor.timer(Duration::from_millis(300)).await;
                        }
                    }
                    if name == "status-error" {
                        executor.timer(Duration::from_millis(150)).await;
                        let Command::EnqueueRequest { id: request_id, value, .. } = receiver.try_recv().expect("enqueue intent") else { panic!("expected enqueue request"); };
                        assert_eq!(value, "https://youtu.be/aqz-KE-bpKQ");
                        let mut refused = after_commands.clone();
                        refused.error = Some("Queue full (100 tracks). Remove a track to add another.".into());
                        refused.enqueue_result = Some(crate::player::EnqueueResult { request_id, item_id: None });
                        snapshots.send_replace(refused);
                        executor.timer(Duration::from_millis(300)).await;
                    }
                    if name == "query" {
                        cx.update_window(window, |_, window, cx| {
                            view.update(cx, |app, cx| window.focus(&app.input.read(cx).focus_handle(cx), cx));
                            window.input("Bach cello", cx);
                        }).expect("type a query");
                        executor.timer(Duration::from_millis(100)).await;
                        assert!(receiver.try_recv().is_err(), "typing a query sends nothing");
                    }
                    if name.starts_with("fav-") {
                        let mut fixture = super::native_favorites::Fixture { view: &view, window, executor: &executor, snapshots: &snapshots, receiver: &mut receiver, directory: &directory, width };
                        expected_count = fixture.drive(name, &after_commands, cx).await;
                    }
                    if name.starts_with("qn-") {
                        let mut fixture = super::queue_next_native::Fixture { view: &view, window, executor: &executor, snapshots: &snapshots, receiver: &mut receiver, directory: &directory, width };
                        if name == "qn-full" {
                            fixture.full(&after_commands, cx);
                        } else {
                            expected_count = fixture.drive(name, &after_commands, cx).await;
                        }
                    }
                    if matches!(name, "reordered" | "removed" | "removed-keyboard") {
                        let ids: Vec<u64> = after_commands.queue.iter().map(|item| item.id).collect();
                        let mut acknowledged = after_commands.clone();
                        if name == "reordered" {
                            cx.update_window(window, |_, window, cx| { window.click(("queue-more", ids[0]), cx); window.render_frame(cx); window.click(("queue-down", ids[0]), cx); }).expect("move first row down");
                            executor.timer(Duration::from_millis(150)).await;
                            assert!(matches!(receiver.try_recv(), Ok(Command::Shift { id, up: false }) if id == ids[0]), "reordered: Shift intent sent");
                            acknowledged.queue.swap(0, 1);
                        } else {
                            if name == "removed-keyboard" {
                                // Keyboard removal: focus the second row's Remove by Tab, then press Delete.
                                cx.update_window(window, |_, window, cx| {
                                    view.update(cx, |app, cx| window.focus(&app.input.read(cx).focus_handle(cx), cx));
                                    for _ in 0..40 {
                                        if window.find(("queue-more", ids[1])).focused() == Some(true) { break; }
                                        window.press("tab", cx);
                                    }
                                    assert_eq!(window.find(("queue-more", ids[1])).focused(), Some(true), "keyboard focus reached Remove");
                                    window.press("delete", cx);
                                }).expect("remove second row from the keyboard");
                            } else {
                                cx.update_window(window, |_, window, cx| { window.click(("queue-more", ids[1]), cx); window.render_frame(cx); window.click(("queue-remove", ids[1]), cx); }).expect("remove second row");
                            }
                            executor.timer(Duration::from_millis(150)).await;
                            assert!(matches!(receiver.try_recv(), Ok(Command::Dequeue(id)) if id == ids[1]), "removed: Dequeue intent sent");
                            acknowledged.queue.remove(1);
                            expected_count = acknowledged.queue.len();
                        }
                        snapshots.send_replace(acknowledged);
                        executor.timer(Duration::from_millis(300)).await;
                    }
                    if matches!(name, "options" | "options-hover" | "playback-repeat") {
                        cx.update_window(window, |_, window, cx| window.click("queue-options", cx)).expect("open native options");
                        executor.timer(Duration::from_millis(500)).await;
                    }
                    if name == "history-clear-menu" {
                        cx.update_window(window, |_, window, cx| {
                            window.click("history-actions", cx);
                            for _ in 0..4 {
                                window.render_frame(cx);
                                if window.try_find("history-clear").is_some() { break; }
                            }
                            assert!(window.try_find("history-clear").is_some(), "history-clear-menu: the menu mounted");
                            window.click("history-clear", cx);
                        }).expect("open the History actions confirmation");
                        executor.timer(Duration::from_millis(300)).await;
                    }
                    if name == "route-menu" {
                        cx.update_window(window, |_, window, cx| {
                            window.click("route-pill", cx);
                            for _ in 0..4 {
                                window.render_frame(cx);
                                if window.try_find("route-menu").is_some() { break; }
                            }
                            assert!(window.try_find("route-menu").is_some(), "route-menu: the menu mounted");
                            assert!(window.try_find("leave-voice").is_some(), "route-menu: Leave voice is offered");
                        }).expect("open native route menu");
                        assert!(matches!(receiver.try_recv(), Ok(Command::Setup(crate::discord::setup::Request::Channels(_)))), "route-menu: opening browses the destination server");
                        executor.timer(Duration::from_millis(500)).await;
                    }
                    cx.update_window(window, |_, window, cx| {
                        window.simulate_mouse_move(gpui_kit::point(px(2.), px(2.)), cx);
                        if name == "tabs-keyboard" {
                            // The capture must show the inner keyboard focus line, so
                            // focus arrives through real Tab and arrow keys after the
                            // pointer move, keeping the keyboard modality.
                            view.update(cx, |app, cx| {
                                window.focus(&app.input.read(cx).focus_handle(cx), cx);
                            });
                            for _ in 0..32 {
                                window.render_frame(cx);
                                if window.find(("section-tab", 0_usize)).focused() == Some(true) {
                                    break;
                                }
                                window.press("tab", cx);
                            }
                            assert_eq!(
                                window.find(("section-tab", 0_usize)).focused(),
                                Some(true),
                                "tabs-keyboard: Tab reaches the active segment"
                            );
                            window.press("right", cx);
                        }
                        if name == "hover-input" { window.hover("url", cx); }
                        if matches!(name, "hover-button" | "pressed-button") {
                            window.hover("pause-resume", cx);
                        }
                        if name == "pressed-button" {
                            window.dispatch_event(MouseDownEvent {
                                button: MouseButton::Left,
                                position: window.find("pause-resume").bounds().center(),
                                ..Default::default()
                            }.to_platform_input(), cx);
                        }
                        if matches!(name, "keyboard-button" | "keyboard-row") {
                            view.update(cx, |app, cx| window.focus(&app.input.read(cx).focus_handle(cx), cx));
                            let target: ElementId = if name == "keyboard-button" {
                                "pause-resume".into()
                            } else { ("queue-more", 10_u64).into() };
                            for _ in 0..32 {
                                if window.find(target.clone()).focused() == Some(true) { break; }
                                window.press(if name == "keyboard-button" { "shift-tab" } else { "tab" }, cx);
                            }
                            assert_eq!(window.find(target).focused(), Some(true), "{name}: native keyboard focus reached target");
                        }
                    }).expect("configure native pointer and keyboard state");
                    if matches!(name, "server-selector" | "channel-selector" | "selector-keyboard" | "permission") {
                        cx.update_window(window, |_, window, cx| {
                            if name == "server-selector" { window.click("server-selector", cx); }
                            else { window.click("channel-selector", cx); }
                            if name == "selector-keyboard" { window.press("down", cx); }
                        }).expect("open native destination selector");
                        executor.timer(Duration::from_millis(250)).await;
                    }
                    if name == "settings-scroll" {
                        cx.update_window(window, |_, window, cx| {
                            window.blur(cx);
                            window.scroll("discord-settings", gpui_kit::ScrollDelta::Pixels(gpui_kit::point(px(0.), px(-1000.))), cx);
                        }).expect("scroll longer settings");
                    }
                    if name == "help-bottom" {
                        cx.update_window(window, |_, window, cx| window.hover(("queue-title", 13_u64), cx)).expect("hover boundary help");
                        executor.timer(Duration::from_millis(800)).await;
                    }
                    if matches!(name, "help" | "options-hover") {
                        cx.update_window(window, |_, window, cx| window.hover(if name == "help" { "title" } else { "continue-on-error" }, cx)).expect("hover native help");
                        executor.timer(Duration::from_millis(800)).await;
                    }
                    // The 2.0 composer shows the insertion capsules only while the
                    // field holds a link, so the focus-action matrix types one first.
                    if name.starts_with("focus-action-") {
                        cx.update_window(window, |_, window, cx| {
                            view.update(cx, |app, cx| window.focus(&app.input.read(cx).focus_handle(cx), cx));
                            window.input("https://youtu.be/aqz-KE-bpKQ", cx);
                        }).expect("type a link for the row actions");
                        executor.timer(Duration::from_millis(100)).await;
                    }
                    if matches!(name, "queue-hover" | "history-hover" | "history-keyboard" | "queue-menu" | "history-menu") || name.starts_with("focus-action-") || matches!(name, "play-pointer" | "play-keyboard" | "focused-pointer" | "focused-keyboard") {
                        cx.update_window(window, |_, window, cx| {
                            if matches!(name, "queue-hover" | "history-hover") {
                                window.hover(if name == "queue-hover" { ElementId::from(("queue-row", 10_u64)) } else { ElementId::from(("history-row", 0_usize)) }, cx);
                            }
                            if name == "focused-pointer" { window.click("url", cx); }
                            if name == "focused-keyboard" { window.press("tab", cx); view.update(cx, |app, cx| window.focus(&app.input.read(cx).focus_handle(cx), cx)); }
                            if name.starts_with("focus-action-") || matches!(name, "play-pointer" | "play-keyboard" | "history-keyboard") {
                                let target: ElementId = if name == "history-keyboard" { ("history-play", 0_usize).into() } else if name.starts_with("play-") { "play".into() } else { "enqueue".into() };
                                let navigated = !matches!(name, "focus-action-unfocused" | "focus-action-hover" | "focus-action-pressed");
                                if navigated {
                                    view.update(cx, |app, cx| window.focus(&app.input.read(cx).focus_handle(cx), cx));
                                    for _ in 0..40 { if window.find(target.clone()).focused() == Some(true) { break; } window.press("tab", cx); }
                                    assert_eq!(window.find(target.clone()).focused(), Some(true));
                                }
                                match name {
                                    "focus-action-hover" => window.hover(target, cx),
                                    "focus-action-pressed" => {
                                        window.hover(target.clone(), cx);
                                        window.dispatch_event(MouseDownEvent { button: MouseButton::Left, position: window.find(target).bounds().center(), ..Default::default() }.to_platform_input(), cx);
                                    }
                                    "focus-action-pointer" | "play-pointer" => window.click(target, cx),
                                    "focus-action-activated" => window.press("space", cx),
                                    "focus-action-restored" => { window.click("queue-options", cx); window.render_frame(cx); window.press("escape", cx); },
                                    _ => {}
                                }
                            }
                            if matches!(name, "queue-menu" | "history-menu") {
                                window.click(if name == "queue-menu" { ElementId::from(("queue-more", 10_u64)) } else { ElementId::from(("history-more", 0_usize)) }, cx);
                            }
                        }).expect("cohesion pointer and keyboard matrix");
                        executor.timer(Duration::from_millis(200)).await;
                    }
                    // Settle X11's buffered presentation before reading native pixels.
                    for _ in 0..3 {
                        let (presented, frame) = tokio::sync::oneshot::channel();
                        cx.update_window(window, |_, window, _| {
                            window.refresh();
                            window.on_next_frame(move |_, _| { let _ = presented.send(()); });
                        }).expect("request capture frame");
                        let rendered = futures_lite::future::race(async { frame.await.is_ok() }, async {
                            executor.timer(Duration::from_secs(3)).await;
                            false
                        }).await;
                        assert!(rendered, "native fixture must render the requested state");
                        executor.timer(Duration::from_millis(100)).await;
                    }
                    cx.update_window(window, |_, window, cx| {
                        assert_eq!(view.read(cx).state.phase, expected_phase, "{name}: controller snapshot applied");
                        assert_eq!(view.read(cx).state.queue.len(), expected_count);
                        if name.starts_with("components-") {
                            assert!(window.try_find("components-later").is_some());
                            return;
                        }
                        if view.read(cx).settings_open { assert!(window.try_find("bot-token").is_some() || window.try_find("server-selector").is_some() || window.try_find("confirm-setup").is_some()); } else if matches!(view.read(cx).listening(), Listening::Stage(phase) if phase != crate::app::ui::stage::StagePhase::Ready) {
                            assert_eq!(window.find("pause-resume").label(), Some(if expected_phase == Phase::Paused { "Resume" } else { "Pause" }), "{name}: rendered transport matches snapshot");
                        }
                        if name == "history" { assert!(window.try_find(("section-count", 1_usize)).is_some()); }
                        if name == "tabs-keyboard" { assert!(window.try_find(("section-tab-focus", 1_usize)).is_some(), "the focused segment paints its inner accent line"); }
                        if name == "listeners-count" {
                            assert!(window.try_find("route-capsule").is_some(), "listeners-count: the capsule mounts");
                            assert!(window.try_find("route-listeners").is_some(), "listeners-count: the count shows");
                        }
                        if name == "listeners-unknown" { assert!(window.try_find("route-capsule").is_none(), "listeners-unknown: no capsule without a confirmed count"); }
                    }).expect("verify rendered fixture state");
                    let geometry = cx.update_window(window, |_, window, _| {
                        let mut geometry = serde_json::Map::new();
                        let b = window.bounds();
                        geometry.insert("scale-factor".into(), serde_json::json!(window.scale_factor()));
                        geometry.insert("window-on-display".into(), serde_json::json!({ "x": b.origin.x.as_f32(), "y": b.origin.y.as_f32(), "width": b.size.width.as_f32(), "height": b.size.height.as_f32() }));
                        for id in ["favorites-list", "history-actions", "sections-pill", "sections", "now-playing-favorite", "now-playing-saved", "search-favorite", "search-saved", "history-clear", "history-clear-cancel", "search-region", "search-list", "search-row-0", "search-row-4", "search-actions", "search-cancel", "search-play", "search-enqueue", "search-enqueue-next", "enqueue", "enqueue-next", "import-playlist", "link-status", "components-content", "components-download", "components-later", "player-header", "stage-card", "stage-route", "route-pill", "route-menu", "route-capsule", "title", "stage-channel", "stage-elapsed", "seek-status", "stage-remaining", "active-player", "idle-player", "link-entry", "url", "play", "pause-resume", "next", "queue-region", "queue-options-menu", "help-popup", "discord-settings", "server-selector", "channel-selector", "active-destination", "audio-footer", "volume", "volume-percent", "queue-list", "history-list", "track-options-menu"] {
                            if let Some(element) = window.try_find(id) {
                                let b = element.bounds();
                                geometry.insert(id.into(), serde_json::json!({ "x": b.origin.x.as_f32(), "y": b.origin.y.as_f32(), "width": b.size.width.as_f32(), "height": b.size.height.as_f32() }));
                            }
                        }
                        geometry
                    }).expect("native geometry");
                    std::fs::write(directory.join(format!("{name}-{width:.0}.geometry.json")), serde_json::to_vec_pretty(&geometry).expect("geometry json")).expect("write geometry");
                    let path = directory.join(format!("{name}-{width:.0}.png"));
                    #[cfg(target_os = "linux")]
                    {
                        // Target the fixture UUID: active-window capture races desktop focus changes.
                        let mut capture = std::process::Command::new("python3")
                            .arg("scripts/capture-native-window.py")
                            .arg(std::process::id().to_string()).arg(&path)
                            .arg(format!("{width:.0}")).arg(format!("{height:.0}"))
                            .spawn().expect("capture fixture compositor pixels");
                        let mut captured = None;
                        for _ in 0..200 {
                            captured = capture.try_wait().expect("capture status");
                            if captured.is_some() { break; }
                            executor.timer(Duration::from_millis(50)).await;
                        }
                        if captured.is_none() { capture.kill().expect("stop stalled capture"); }
                        assert!(captured.is_some_and(|status| status.success()), "fixture compositor capture failed");
                    }
                    #[cfg(not(target_os = "linux"))]
                    cx.update_window(window, |_, window, _| window.render_to_image().expect("native pixels").save(&path).expect("save native image")).expect("capture window");
                    if name.starts_with("fav-") {
                        cx.update_window(window, |_, window, cx| super::native_favorites::assert_after_capture(name, window, &view.read(cx).state)).expect("Favorites captured acceptance");
                    }
                    if name.starts_with("components-") {
                        cx.update_window(window, |_, window, cx| {
                            if name == "components-notice" { window.press("escape", cx); }
                            else { window.click("components-later", cx); }
                        }).expect("native notice dismissal");
                        executor.timer(Duration::from_millis(100)).await;
                        cx.update_window(window, |_, window, cx| {
                            assert!(!view.read(cx).components.open);
                            assert!(view.read(cx).input.read(cx).focus_handle(cx).is_focused(window));
                        }).expect("native notice focus recovery");
                        assert!(receiver.try_recv().is_err(), "notice dismissal sends no playback or repair command");
                    }
                    if matches!(name, "search-selected" | "search-keyboard" | "search-queue-next") {
                        let search_id = cx.update_window(window, |_, _, cx| view.read(cx).state.search.id).expect("current native search identity");
                        cx.update_window(window, |_, window, cx| window.click(match name { "search-selected" => "search-enqueue", "search-queue-next" => "search-enqueue-next", _ => "search-play" }, cx)).expect("explicit native selected action");
                        executor.timer(Duration::from_millis(100)).await;
                        let mut accepted = super::native_search::snapshot(name, snapshot.clone(), search_id);
                        accepted.search.phase = crate::search::SearchPhase::Idle;
                        if name == "search-keyboard" {
                            let Command::Transport { id, command } = receiver.try_recv().expect("selected play transport") else { panic!("expected selected play transport"); };
                            assert!(matches!(*command, Command::SearchAction { search_id: selected_id, video_id, action: crate::search::SearchAction::Play } if selected_id == search_id && video_id == "aaaaaaaaaa4"));
                            accepted.transport_ack = id;
                        } else {
                            let Command::SearchAction { search_id: selected_id, video_id, action: crate::search::SearchAction::Enqueue { id, placement } } = receiver.try_recv().expect("selected enqueue intent") else { panic!("expected selected enqueue"); };
                            assert_eq!(placement, if name == "search-queue-next" { crate::player::Placement::Next } else { crate::player::Placement::End });
                            assert_eq!(selected_id, search_id);
                            assert_eq!(video_id, "aaaaaaaaaa0");
                            let entry = QueueItem { id: 900, url: "https://www.youtube.com/watch?v=aaaaaaaaaa0".into(), title: None, title_unavailable: false };
                            if placement == crate::player::Placement::Next { accepted.queue.insert(0, entry); } else { accepted.queue.push(entry); }
                            accepted.enqueue_result = Some(crate::player::EnqueueResult { request_id: id, item_id: Some(900) });
                        }
                        assert!(receiver.try_recv().is_err(), "one selected action only");
                        cx.update_window(window, |_, window, _| assert!(window.try_find("search-region").is_some(), "action waits for controller acknowledgement")).expect("native pending search");
                        snapshots.send_replace(accepted);
                        executor.timer(Duration::from_millis(150)).await;
                        cx.update_window(window, |_, window, cx| {
                            assert!(window.try_find("search-region").is_none());
                            assert!(view.read(cx).input.read(cx).focus_handle(cx).is_focused(window));
                        }).expect("native selected-action acknowledgement and focus");
                        let path = directory.join(format!("{name}-{width:.0}.interaction.txt"));
                        let mut evidence = std::fs::read_to_string(&path).expect("read selection evidence");
                        evidence.push_str("After capture: one explicit identity-bound selected action; kept results while pending; controller acknowledgement closed results and restored editor focus.\n");
                        std::fs::write(path, evidence).expect("native selected action evidence");
                    }
                    cx.update_window(window, |_, window, cx| {
                        if matches!(name, "pressed-button" | "focus-action-pressed") {
                            window.dispatch_event(MouseUpEvent {
                                button: MouseButton::Left,
                                position: gpui_kit::point(px(2.), px(2.)),
                                ..Default::default()
                            }.to_platform_input(), cx);
                        }
                        window.press("escape", cx);
                        if (name.starts_with("search-") || name == "fav-search") && view.read(cx).searching() { window.press("escape", cx); }
                    }).expect("dismiss menus and release pointer");
                    // The pointer and keyboard activations leave an unacknowledged
                    // enqueue pending; answer it after the capture so the fixture
                    // never ends the case in a half-open request.
                    if matches!(name, "focus-action-pointer" | "focus-action-activated") {
                        let Command::EnqueueRequest { id, .. } = receiver.try_recv().expect("row action enqueue intent") else { panic!("expected enqueue"); };
                        let mut acknowledged = snapshot.clone();
                        acknowledged.queue.push(QueueItem { id: 900, url: "https://youtu.be/aqz-KE-bpKQ".into(), title: Some("Says".into()), title_unavailable: false });
                        acknowledged.enqueue_result = Some(crate::player::EnqueueResult { request_id: id, item_id: Some(900) });
                        snapshots.send_replace(acknowledged);
                        executor.timer(Duration::from_millis(150)).await;
                    }
                    if (name.starts_with("search-") || name == "fav-search") && !matches!(name, "search-selected" | "search-keyboard" | "search-queue-next") {
                        let expected_id = cx.update_window(window, |_, _, cx| view.read(cx).state.search.id).expect("captured search identity");
                        assert!(matches!(receiver.try_recv(), Ok(Command::CancelSearch { id }) if id == expected_id), "native Escape cancels only the current search");
                        assert!(receiver.try_recv().is_err(), "search fixture leaves no mutation commands");
                    }
                    if name == "confirmation" { assert!(matches!(receiver.try_recv(), Ok(Command::ConfirmSetup(false))), "fixture confirmation cancellation"); }
                }
            }
            while let Ok(command) = receiver.try_recv() {
                assert!(matches!(command, Command::ConfirmSetup(false)), "capture-state Escape may only cancel a destination confirmation");
            }
            // Exercise transport against the actual native event loop, without optimistic state.
            let mut response = playing(Phase::Playing, Some("Native interaction check"), 84);
            response.queue = with_lists(Phase::Playing, 2, 0).queue;
            cx.update_window(window, |_, _, cx| view.update(cx, |app, cx| {
                app.components.open = false;
                app.settings_open = false;
                app.select_section(Section::Queue, cx);
            })).expect("return to player");
            snapshots.send_replace(response.clone());
            executor.timer(Duration::from_millis(150)).await;
            cx.update_window(window, |_, window, cx| window.click("pause-resume", cx)).expect("native Pause click");
            executor.timer(Duration::from_millis(150)).await;
            let Command::Transport { id, command } = receiver.try_recv().expect("native transport intent") else { panic!("expected transport"); };
            assert!(matches!(*command, Command::Pause));
            cx.update_window(window, |_, window, _| {
                assert_eq!(window.find("pause-resume").label(), Some("Pause"));
                assert!(window.find("pause-resume").focused().is_none());
            }).expect("pending control retains confirmed state");
            response.phase = Phase::Paused;
            response.transport_ack = id;
            snapshots.send_replace(response);
            executor.timer(Duration::from_millis(150)).await;
            cx.update_window(window, |_, window, cx| {
                assert_eq!(window.find("pause-resume").label(), Some("Resume"));
                assert!(window.find("pause-resume").focused().is_some());
                view.update(cx, |app, cx| window.focus(&app.input.read(cx).focus_handle(cx), cx));
                window.press("ctrl-a", cx);
                window.input("https://youtu.be/aqz-KE-bpKQ", cx);
                window.press("enter", cx);
            }).expect("native input and shortcut");
            assert!(matches!(receiver.try_recv(), Ok(Command::EnqueueRequest { value, .. }) if value == "https://youtu.be/aqz-KE-bpKQ"));
            std::fs::write(directory.join("interactions.txt"), "Native Pause: one intent; confirmed Playing retained while pending.\nAcknowledged Paused snapshot: Resume rendered and enabled.\nNative typing + Enter while paused: Enqueue submitted with unchanged URL.\n").expect("interaction evidence");
            // Follow the real selector event/focus path, then acknowledge only controller snapshots.
            let mut destination = super::support::configured();
            snapshots.send_replace(destination.clone());
            executor.timer(Duration::from_millis(150)).await;
            cx.update_window(window, |_, window, cx| {
                window.click("settings", cx);
                window.press("enter", cx);
                window.press("down", cx);
                window.press("enter", cx);
            }).expect("native server keyboard selection");
            executor.timer(Duration::from_millis(150)).await;
            assert!(matches!(receiver.try_recv(), Ok(Command::Setup(crate::discord::setup::Request::Channels(id))) if id.get() == 4));
            destination.setup.browsing = Some(serenity::all::GuildId::new(4));
            snapshots.send_replace(destination.clone());
            executor.timer(Duration::from_millis(150)).await;
            cx.update_window(window, |_, window, cx| {
                window.click("channel-selector", cx);
                window.press("down", cx);
                window.press("down", cx);
                window.press("enter", cx);
            }).expect("native channel keyboard selection");
            executor.timer(Duration::from_millis(150)).await;
            assert!(matches!(receiver.try_recv(), Ok(Command::Setup(crate::discord::setup::Request::Select(selected))) if selected.guild.get() == 4 && selected.channel.get() == 6));
            assert!(receiver.try_recv().is_err(), "selection alone must never send playback");
            destination.confirm_setup = true;
            snapshots.send_replace(destination);
            executor.timer(Duration::from_millis(150)).await;
            cx.update_window(window, |_, window, cx| {
                assert_eq!(window.find("confirm-setup").focused(), Some(true));
                window.press("escape", cx);
            }).expect("native destination cancellation");
            executor.timer(Duration::from_millis(100)).await;
            assert!(matches!(receiver.try_recv(), Ok(Command::ConfirmSetup(false))));
            std::fs::write(directory.join("selector-interactions.txt"), "Native keyboard server selection: Channels(guild 4), no destination/playback mutation.\nNative keyboard voice-channel selection: Select(guild 4, channel 6), no Play/Next/voice join.\nController confirmation focuses Stop and switch; Escape submits ConfirmSetup(false).\n").expect("selector interaction evidence");
            let mut music = with_lists(Phase::Playing, 3, 3);
            music.track = playing(Phase::Playing, Some("Native replay check"), 84).track;
            music.transport_ack = cx.update_window(window, |_, _, cx| view.read(cx).transport_seq).expect("current transport serial");
            cx.update_window(window, |_, _, cx| view.update(cx, |app, cx| { app.settings_open = false; app.select_section(Section::History, cx); })).expect("return to History");
            snapshots.send_replace(music.clone());
            executor.timer(Duration::from_millis(150)).await;
            cx.update_window(window, |_, window, cx| window.click(("history-play", 0_usize), cx)).expect("native Replay click");
            executor.timer(Duration::from_millis(100)).await;
            let Command::Transport { id, command } = receiver.try_recv().expect("native Replay intent") else { panic!("expected replay transport"); };
            assert!(matches!(*command, Command::Play(url) if url == music.history[0].url));
            cx.update_window(window, |_, _, cx| assert_eq!(view.read(cx).state.track, music.track, "Replay cannot claim success before acknowledgment")).expect("confirmed track retained");
            music.transport_ack = id;
            snapshots.send_replace(music.clone());
            executor.timer(Duration::from_millis(150)).await;
            cx.update_window(window, |_, window, cx| {
                view.update(cx, |app, cx| app.select_section(Section::Queue, cx));
                window.render_frame(cx);
                window.click(("queue-more", 11_u64), cx);
                window.render_frame(cx);
                window.click(("queue-up", 11_u64), cx);
            }).expect("native reorder menu");
            assert!(matches!(receiver.try_recv(), Ok(Command::Shift { id: 11, up: true })));
            cx.update_window(window, |_, _, cx| assert_eq!(view.read(cx).state.queue[0].id, 10)).expect("queue waits for acknowledgment");
            music.queue.swap(0, 1);
            snapshots.send_replace(music);
            executor.timer(Duration::from_millis(150)).await;
            cx.update_window(window, |_, window, cx| {
                assert_eq!(view.read(cx).state.queue[0].id, 11);
                window.click("volume", cx);
                window.press("home", cx);
                assert_eq!(view.read(cx).volume_requests.borrow().percent, 0);
                window.press("right", cx);
                assert_eq!(view.read(cx).volume_requests.borrow().percent, 5);
                assert!(view.read(cx).volume_requests.borrow().commit);
            }).expect("native volume pointer and keyboard transition");
            std::fs::write(directory.join("music-interactions.txt"), "Native Replay sends one URL-specific intent and retains the confirmed track while pending.\nNative row menu sends one Shift; only the acknowledged snapshot changes FIFO order.\nPointer volume focus followed by Home/Right submits committed 0/5 percent bot-volume requests.\n").expect("music interaction evidence");
            // The acknowledged Replay starts the 700 ms rise; let the window's
            // motion settle before the app drops, or the teardown destroys the
            // Wayland swapchain with a frame still in flight and crashes.
            executor.timer(Duration::from_millis(750)).await;
            cx.update(|cx| cx.quit());
        }).detach();
    });
}
