use super::*;
use crate::app::components::{ComponentsAction, RemoteCheck};
use crate::media::{
    Tool,
    components::{
        Need,
        channel::{Accepted, CheckError},
        download::Progress,
        status::{ComponentReport, ComponentState},
    },
};

fn text(cx: &mut TestAppContext, window: AnyWindowHandle, id: &'static str) -> String {
    let mut text = String::new();
    act(cx, window, |window, _| {
        text = window.find(id).label().unwrap_or_default().to_owned();
    });
    text
}

#[gpui_kit::test]
fn missing_components_prompt_can_be_deferred_and_reopened_by_a_new_request(
    cx: &mut TestAppContext,
) {
    let ((window, _app, _commands, snapshots), _) = open_full(cx, state(Phase::Ready));
    snapshots.send_replace(State {
        components_request: 1,
        ..state(Phase::Ready)
    });
    cx.run_until_parked();
    assert!(present(cx, window, "components-dialog"));
    click(cx, window, "components-later");
    assert!(!present(cx, window, "components-dialog"));
    snapshots.send_replace(State {
        components_request: 1,
        ..state(Phase::Ready)
    });
    cx.run_until_parked();
    assert!(!present(cx, window, "components-dialog"));
    snapshots.send_replace(State {
        components_request: 2,
        ..state(Phase::Ready)
    });
    cx.run_until_parked();
    assert!(present(cx, window, "components-dialog"));
}

fn reports() -> Vec<ComponentReport> {
    vec![
        ComponentReport {
            tool: Tool::YtDlp,
            state: ComponentState::Missing,
            version: None,
        },
        ComponentReport {
            tool: Tool::Deno,
            state: ComponentState::Ready,
            version: Some("deno 2.9.8".into()),
        },
    ]
}

fn ready_reports() -> Vec<ComponentReport> {
    reports()
        .into_iter()
        .map(|mut report| {
            report.state = ComponentState::Ready;
            report
        })
        .collect()
}

#[gpui_kit::test]
fn background_download_keeps_progress_when_closed_and_reopened(cx: &mut TestAppContext) {
    let ((window, app, mut commands, snapshots), _) = open_full(cx, state(Phase::Ready));
    app.update(cx, |app, cx| {
        app.open_components(cx);
        app.components.reports = reports();
        app.components.progress = crate::media::components::download::Progress::Downloading {
            bytes: 12_000_000,
            total: 66_803_068,
        };
        cx.notify();
    });
    cx.run_until_parked();
    assert!(present(cx, window, "components-cancel"));
    assert!(text(cx, window, "components-later").contains("background"));
    click(cx, window, "components-later");
    snapshots.send_replace(State {
        components_request: 1,
        ..state(Phase::Ready)
    });
    cx.run_until_parked();
    assert!(text(cx, window, "components-progress").contains("12.0 / 66.8 MB"));
    assert!(commands.try_recv().is_err());
}

#[gpui_kit::test]
fn components_repair_is_available_in_first_run_settings_without_a_token(cx: &mut TestAppContext) {
    let ((window, app, mut commands, _), _) = open_full(cx, State::default());
    app.update(cx, |app, cx| {
        app.components.reports = reports();
        cx.notify();
    });
    click(cx, window, "settings");
    cx.run_until_parked();
    assert!(present(cx, window, "manage-components"));
    assert!(present(cx, window, "check-components"));
    act(cx, window, |window, cx| {
        for _ in 0..16 {
            window.press("tab", cx);
            window.render_frame(cx);
            if window.find("manage-components").focused() == Some(true) {
                let action = window.find("manage-components").bounds();
                assert!(
                    action.top() >= px(16.) && action.bottom() <= DEFAULT_WINDOW.height - px(16.)
                );
                window.press("enter", cx);
                return;
            }
        }
    });
    cx.run_until_parked();
    assert!(present(cx, window, "components-dialog"));
    assert!(commands.try_recv().is_err());
}

#[gpui_kit::test]
fn recovery_lists_each_tool_and_deferring_restores_focus_without_commands(cx: &mut TestAppContext) {
    let ((window, app, mut commands, _), _) = open_full(cx, state(Phase::Ready));
    app.update(cx, |app, cx| {
        app.open_components(cx);
        app.components.reports = reports();
    });
    cx.run_until_parked();
    assert!(present(cx, window, "component-yt-dlp"));
    assert!(present(cx, window, "component-deno"));
    assert!(text(cx, window, "component-yt-dlp").contains("Missing"));
    assert!(text(cx, window, "component-deno").contains("Ready"));
    assert!(text(cx, window, "components-download").contains("Download missing"));
    act(cx, window, |window, cx| window.press("escape", cx));
    assert!(!present(cx, window, "components-dialog"));
    act(cx, window, |window, cx| {
        assert!(
            app.read(cx)
                .input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        );
    });
    assert!(commands.try_recv().is_err());
}

#[gpui_kit::test]
fn recovery_keeps_actions_visible_with_details_and_long_errors_at_both_sizes(
    cx: &mut TestAppContext,
) {
    for (width, height) in window_sizes() {
        let ((window, app, mut commands, _), _) = open_at(cx, state(Phase::Ready), width, height);
        app.update(cx, |app, cx| {
            app.settings_open = true;
            app.open_components(cx);
            app.components.reports = reports();
            app.components.progress = crate::media::components::download::Progress::Failed("The download failed. Check your internet connection, firewall and file permissions before trying again. ".repeat(8));
            cx.notify();
        });
        cx.run_until_parked();
        click(cx, window, "components-details-toggle");
        assert!(present(cx, window, "components-details"));
        let action = bounds(cx, window, "components-download");
        let later = bounds(cx, window, "components-later");
        assert!(action.top() >= px(16.) && action.bottom() <= px(height - 16.));
        assert!(later.left() >= px(16.) && later.right() <= px(width - 16.));
        click(cx, window, "components-later");
        act(cx, window, |window, cx| {
            assert!(
                app.read(cx)
                    .token
                    .read(cx)
                    .focus_handle(cx)
                    .is_focused(window)
            );
        });
        assert!(commands.try_recv().is_err());
    }
}

#[gpui_kit::test]
fn failed_download_can_be_retried_and_success_returns_without_playing(cx: &mut TestAppContext) {
    let ((window, app, mut commands, _), _) = open_full(cx, state(Phase::Ready));
    app.update(cx, |app, cx| {
        app.open_components(cx);
        app.components.reports = reports();
        app.components.progress =
            crate::media::components::download::Progress::Failed("Offline".into());
        cx.notify();
    });
    cx.run_until_parked();
    assert!(text(cx, window, "components-download").contains("Try again"));
    click(cx, window, "components-download");
    assert!(text(cx, window, "components-progress").contains("Restart"));
    app.update(cx, |app, cx| {
        app.components.progress = crate::media::components::download::Progress::Complete;
        app.components.reports = reports()
            .into_iter()
            .map(|mut r| {
                r.state = ComponentState::Ready;
                r
            })
            .collect();
        cx.notify();
    });
    cx.run_until_parked();
    assert!(text(cx, window, "components-later").contains("Back to music"));
    click(cx, window, "components-later");
    assert!(commands.try_recv().is_err());
}

#[gpui_kit::test]
fn without_a_bot_the_settings_screen_keeps_exactly_one_accent_button(cx: &mut TestAppContext) {
    let ((window, app, _commands, _), _) = open_full(cx, State::default());
    app.update(cx, |app, cx| {
        app.settings_open = true;
        app.components.reports = ready_reports();
        app.components.need = None;
        cx.notify();
    });
    cx.run_until_parked();
    assert!(!cx.update(|cx| app.read(cx).components_action().takes_accent()));
    assert!(!present(cx, window, "manage-components"));
    assert!(present(cx, window, "connect-token"));

    app.update(cx, |app, cx| {
        app.components.reports = reports();
        cx.notify();
    });
    cx.run_until_parked();
    assert!(cx.update(|cx| app.read(cx).components_action().takes_accent()));
    assert!(present(cx, window, "manage-components"));
    assert!(present(cx, window, "check-components"));
    assert!(present(cx, window, "connect-token"));
}

#[gpui_kit::test]
#[expect(
    clippy::expect_used,
    clippy::needless_pass_by_ref_mut,
    reason = "test runtime and window setup failures must fail the test with context"
)]
fn components_open_at_startup_whenever_a_need_exists(cx: &mut TestAppContext) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("test runtime");
    let (commands, _received) = mpsc::channel(16);
    let (volume, _volume_rx) = watch::channel(VolumeRequest::default());
    let (_states, updates) = watch::channel(state(Phase::Ready));
    let (_window, app) = cx.update(|cx| {
        gpui_kit::init(cx);
        crate::style::init(cx);
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(
                        px(DEFAULT_WINDOW.width.as_f32()),
                        px(DEFAULT_WINDOW.height.as_f32()),
                    ),
                    cx,
                ))),
                ..Default::default()
            },
            cx,
            |window, cx| {
                cx.new(|cx| {
                    PlayerApp::new(window, cx, commands, volume, updates)
                        .with_components(runtime.handle().clone())
                })
            },
        )
        .expect("test window should open")
    });
    cx.update(|cx| {
        let app = app.read(cx);
        assert_eq!(app.components.open, app.components.need.is_some());
    });
    cx.run_until_parked();
}

#[gpui_kit::test]
fn check_is_ignored_while_busy_and_stale_results_are_dropped(cx: &mut TestAppContext) {
    let ((_window, app, _commands, _), _) = open_full(cx, state(Phase::Ready));
    app.update(cx, |app, cx| {
        app.components.progress = Progress::Downloading { bytes: 0, total: 1 };
        app.check_component_updates(cx);
        assert_eq!(app.components.remote, RemoteCheck::Idle);
        app.components.progress = Progress::Ready;
        app.components.remote = RemoteCheck::Checking { generation: 5 };
        app.check_component_updates(cx);
        assert_eq!(
            app.components.remote,
            RemoteCheck::Checking { generation: 5 }
        );
        app.finish_component_update_check(4, Ok(Accepted::Stored));
        assert_eq!(
            app.components.remote,
            RemoteCheck::Checking { generation: 5 }
        );
        app.finish_component_update_check(5, Err(CheckError::Unavailable));
        assert_eq!(
            app.components.remote,
            RemoteCheck::Failed("Couldn't check for updates. Try again later.")
        );
    });
}

#[gpui_kit::test]
fn available_update_offers_existing_download_action(cx: &mut TestAppContext) {
    let ((_window, app, _commands, _), _) = open_full(cx, state(Phase::Ready));
    app.update(cx, |app, _| {
        app.components.reports = ready_reports();
        app.components.need = Some(Need::Update);
        app.components.remote = RemoteCheck::Available;
        let action = app.components_action();
        assert_eq!(action, ComponentsAction::Update);
        assert_eq!(action.surface_label(), "Update components");
        assert_eq!(action.settings_label(), Some("Update"));
        assert!(action.takes_accent());
    });
}

#[gpui_kit::test]
fn available_update_takes_the_settings_accent_action(cx: &mut TestAppContext) {
    let ((window, app, _commands, _), _) = open_full(cx, State::default());
    app.update(cx, |app, cx| {
        app.components.reports = ready_reports();
        app.components.need = Some(Need::Update);
        app.components.pins = crate::media::components::embedded_pins().ok();
        app.components.remote = RemoteCheck::Available;
        cx.notify();
    });
    click(cx, window, "settings");
    cx.run_until_parked();
    assert_eq!(text(cx, window, "manage-components"), "Update");
    assert!(cx.update(|cx| app.read(cx).components_action().takes_accent()));
    assert!(present(cx, window, "connect-token"));
}

#[gpui_kit::test]
fn settings_hides_component_updates_for_system_tools(cx: &mut TestAppContext) {
    let ((window, app, _commands, _), _) = open_full(cx, State::default());
    app.update(cx, |app, cx| {
        app.settings_open = true;
        app.components.reports = ready_reports();
        app.components.need = None;
        app.components.remote = RemoteCheck::UpToDate;
        cx.notify();
    });
    cx.run_until_parked();
    assert!(!present(cx, window, "check-component-updates"));
    assert!(!present(cx, window, "component-update-status"));
    assert!(present(cx, window, "component-update-detail"));
    assert_eq!(
        text(cx, window, "component-update-detail"),
        "System tools are updated outside Grajek."
    );
}

#[gpui_kit::test]
fn settings_component_update_check_and_status_follow_the_remote_state(cx: &mut TestAppContext) {
    let pins = crate::media::components::embedded_pins().ok();
    let available_status = format!(
        "yt-dlp {} is available.",
        pins.as_ref().map_or("", |pins| pins.ytdlp.version.as_str())
    );
    let ((window, app, _commands, _), _) = open_full(cx, State::default());
    app.update(cx, |app, cx| {
        app.settings_open = true;
        app.components.reports = ready_reports();
        app.components.need = Some(Need::Missing);
        app.components.pins = pins;
        app.components.remote = RemoteCheck::Checking { generation: 3 };
        cx.notify();
    });
    cx.run_until_parked();
    let (label, disabled) = button(cx, window, "check-component-updates");
    assert_eq!(label, "Check for component updates");
    assert!(disabled);
    assert_eq!(text(cx, window, "component-update-status"), "Checking…");

    app.update(cx, |app, cx| {
        app.components.remote = RemoteCheck::Failed("Couldn't check for updates. Try again later.");
        cx.notify();
    });
    cx.run_until_parked();
    assert!(!button(cx, window, "check-component-updates").1);
    assert_eq!(
        text(cx, window, "component-update-status"),
        "Couldn't check for updates. Try again later."
    );

    app.update(cx, |app, cx| {
        app.components.remote = RemoteCheck::Available;
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(
        text(cx, window, "component-update-status"),
        available_status
    );
}

#[gpui_kit::test]
fn settings_update_action_opens_the_consent_flow(cx: &mut TestAppContext) {
    let ((window, app, mut commands, _), _) = open_full(cx, State::default());
    app.update(cx, |app, cx| {
        app.components.reports = ready_reports();
        app.components.need = Some(Need::Update);
        app.components.pins = crate::media::components::embedded_pins().ok();
        app.components.remote = RemoteCheck::Available;
        cx.notify();
    });
    click(cx, window, "settings");
    cx.run_until_parked();
    assert_eq!(text(cx, window, "manage-components"), "Update");
    act(cx, window, |window, cx| {
        for _ in 0..40 {
            window.press("tab", cx);
            window.render_frame(cx);
            if window.find("manage-components").focused() == Some(true) {
                window.press("enter", cx);
                return;
            }
        }
    });
    cx.run_until_parked();
    assert!(present(cx, window, "components-dialog"));
    let (label, disabled) = button(cx, window, "components-download");
    assert_eq!(label, "Update components");
    assert!(!disabled);
    assert!(commands.try_recv().is_err());
    click(cx, window, "components-download");
    cx.run_until_parked();
    assert!(text(cx, window, "components-progress").contains("Download runtime is unavailable"));
    assert!(commands.try_recv().is_err());
}
