//! The route pill's menu: keyboard focus flow, the destination switch confirmation,
//! and the pill states that live in the header.
use super::support::{configured, tab_until};
use super::*;

#[gpui_kit::test]
fn the_menu_opens_by_keyboard_and_escape_returns_to_the_pill(cx: &mut TestAppContext) {
    let (window, _, mut received, _) = open(cx, configured());
    tab_until(cx, window, "route-pill");
    act(cx, window, |window, cx| {
        window.press("enter", cx);
        window.simulate_next_frame(cx);
        window.render_frame(cx);
    });
    assert!(present(cx, window, "route-menu"));
    assert!(present(cx, window, "leave-voice"));
    assert!(present(cx, window, "route-settings"));
    act(cx, window, |window, cx| window.press("escape", cx));
    assert!(!present(cx, window, "route-menu"));
    assert!(focused(cx, window, "route-pill"));
    assert!(
        received.try_recv().is_err(),
        "the menu sends nothing itself"
    );
}

#[gpui_kit::test]
fn a_channel_change_from_the_menu_confirms_through_settings(cx: &mut TestAppContext) {
    let mut snapshot = playing(Phase::Playing, Some("Says"), 84);
    snapshot.voice_connected = true;
    snapshot.setup = configured().setup;
    let (window, _, mut received, states) = open(cx, snapshot.clone());
    click(cx, window, "route-pill");
    settle(cx, window);
    act(cx, window, |window, cx| {
        window.click("channel-selector", cx);
        window.press("down", cx);
        window.press("enter", cx);
    });
    cx.run_until_parked();
    assert!(
        matches!(received.try_recv(), Ok(Command::Setup(crate::discord::setup::Request::Select(destination))) if destination.channel.get() == 6),
        "the menu's channel Select sends the same setup request"
    );
    assert!(
        !present(cx, window, "confirm-setup"),
        "nothing is claimed before the controller answers"
    );
    let mut confirming = snapshot;
    confirming.confirm_setup = true;
    states.send_replace(confirming);
    cx.run_until_parked();
    assert!(present(cx, window, "confirm-setup"));
    assert!(
        focused(cx, window, "confirm-setup"),
        "the confirmation receives focus wherever the change was made"
    );
}

#[gpui_kit::test]
fn the_setup_pill_opens_settings_instead_of_a_menu(cx: &mut TestAppContext) {
    let mut no_bot = State {
        available: false,
        ..state(Phase::Error)
    };
    no_bot.setup.status = crate::discord::setup::Status::NeedsToken;
    let (window, _, mut received, _) = open(cx, no_bot);
    assert!(
        button(cx, window, "route-pill")
            .0
            .contains("Set up your bot"),
        "the pill names its honest next step"
    );
    click(cx, window, "route-pill");
    cx.run_until_parked();
    assert!(present(cx, window, "bot-token"), "settings opened");
    assert!(
        received.try_recv().is_err(),
        "no playback command leaves the pill"
    );
}

#[gpui_kit::test]
fn the_save_heart_ends_the_route_row_at_both_sizes(cx: &mut TestAppContext) {
    for (width, height) in window_sizes() {
        let mut snapshot = playing(Phase::Playing, Some("Says"), 84);
        snapshot.voice_connected = true;
        snapshot.current_url = Some("https://www.youtube.com/watch?v=kJQP7kiw5Fk".into());
        snapshot.setup = configured().setup;
        let ((window, _, _, _), _) = open_at(cx, snapshot, width, height);
        let route = bounds(cx, window, "stage-route");
        let heart = bounds(cx, window, "now-playing-favorite");
        let pill = bounds(cx, window, "route-pill");
        assert_eq!(
            route.size.height,
            px(24.),
            "{width}: the route row keeps its slot"
        );
        assert_eq!(pill.size.height, px(24.), "{width}: the pill fills the row");
        assert!(
            heart.right() <= route.right()
                && heart.top() >= route.top()
                && heart.bottom() <= route.bottom(),
            "{width}: the heart sits inside the route row: {heart:?} in {route:?}"
        );
        assert!(
            pill.right() < heart.left(),
            "{width}: the heart ends the row"
        );
    }
}

#[gpui_kit::test]
fn the_menu_names_the_playing_destination_in_full_lines(cx: &mut TestAppContext) {
    let mut snapshot = playing(Phase::Playing, Some("Says"), 84);
    snapshot.voice_connected = true;
    snapshot.setup = configured().setup;
    let (window, _, _, _) = open(cx, snapshot);
    click(cx, window, "route-pill");
    settle(cx, window);
    let channel = bounds(cx, window, "route-channel");
    assert_eq!(
        channel.size.height,
        px(20.),
        "the channel line keeps its height instead of collapsing under truncation"
    );
    assert_eq!(
        bounds(cx, window, "route-server").size.height,
        px(16.),
        "the server line keeps its height instead of collapsing to a clipped fragment"
    );
}

#[gpui_kit::test]
fn the_menu_selects_show_the_playing_destination(cx: &mut TestAppContext) {
    let mut snapshot = playing(Phase::Playing, Some("Says"), 84);
    snapshot.voice_connected = true;
    snapshot.setup = configured().setup;
    snapshot.setup.browsing = None;
    let (window, view, _, _) = open(cx, snapshot);
    click(cx, window, "route-pill");
    settle(cx, window);
    cx.update(|cx| {
        let app = view.read(cx);
        assert_eq!(
            app.server_select.read(cx).selected_value(),
            Some(&2),
            "the server Select names the playing destination's guild"
        );
        assert_eq!(
            app.channel_select.read(cx).selected_value(),
            Some(&3),
            "the channel Select names the playing destination's channel"
        );
    });
}

#[gpui_kit::test]
fn the_pill_follows_the_header_settings_button_in_tab_order(cx: &mut TestAppContext) {
    let (window, _, _, _) = open(cx, configured());
    tab_until(cx, window, "settings");
    act(cx, window, |window, cx| {
        window.press("tab", cx);
        window.simulate_next_frame(cx);
        window.render_frame(cx);
    });
    assert!(
        focused(cx, window, "route-pill"),
        "the route pill is the tab stop right after the header settings button"
    );
}

#[gpui_kit::test]
fn opening_the_menu_browses_the_destination_server_when_nothing_is_browsed(
    cx: &mut TestAppContext,
) {
    let mut snapshot = configured();
    snapshot.setup.browsing = None;
    let guild = snapshot.setup.destination.as_ref().map(|d| d.guild);
    let (window, _, mut received, _) = open(cx, snapshot);
    click(cx, window, "route-pill");
    assert!(
        matches!(received.try_recv(), Ok(Command::Setup(crate::discord::setup::Request::Channels(id))) if Some(id) == guild),
        "the channel Select needs the destination server's channels"
    );
}
