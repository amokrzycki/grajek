use super::*;
use crate::app::sections::TrackTarget;
use support::{configured, frame};

/// Runs the pending frame callbacks until none remain, failing after a bounded
/// number of rounds so a never-settling frame loop cannot hang the test.
fn drained(cx: &mut TestAppContext, window: AnyWindowHandle) -> usize {
    for _ in 0..8 {
        let pending = requested(cx, window);
        if pending == 0 {
            return 0;
        }
        drawn(cx, window);
    }
    requested(cx, window)
}

fn open_queue_options(cx: &TestAppContext, view: &Entity<PlayerApp>, open: bool) {
    cx.update(|cx| {
        view.update(cx, |app, cx| {
            app.popup = open.then_some(Popup::QueueOptions);
            cx.notify();
        });
    });
}

fn open_row_menu(cx: &TestAppContext, view: &Entity<PlayerApp>, row: Option<u64>) {
    cx.update(|cx| {
        view.update(cx, |app, cx| {
            app.popup = row.map(|row| Popup::Row(TrackTarget::Queue(row)));
            cx.notify();
        });
    });
}

fn open_route_menu(cx: &TestAppContext, view: &Entity<PlayerApp>, open: bool) {
    cx.update(|cx| {
        view.update(cx, |app, cx| {
            app.popup = open.then_some(Popup::Route);
            cx.notify();
        });
    });
}

/// The content bounds from the first frame that mounts the menu.
fn mount_top(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    content: impl Into<ElementId> + Clone,
) -> Option<gpui_kit::Pixels> {
    let content = content.into();
    cx.update_window(window, move |_, window, cx| {
        for _ in 0..4 {
            window.render_frame(cx);
            if let Some(content) = window.try_find(content.clone()) {
                return Some(content.bounds().top());
            }
        }
        None
    })
    .ok()
    .flatten()
}

#[gpui_kit::test]
#[expect(
    clippy::expect_used,
    reason = "the menu must mount for the motion assertion to be meaningful"
)]
fn the_queue_options_menu_slides_down_on_open(cx: &mut TestAppContext) {
    let (window, view, _received, _states) = open(cx, state(Phase::Ready));
    open_queue_options(cx, &view, true);
    let mounting = mount_top(cx, window, "queue-options-menu").expect("the menu mounts");
    open_queue_options(cx, &view, false);
    drawn(cx, window);
    open_queue_options(cx, &view, true);
    let reopening = mount_top(cx, window, "queue-options-menu").expect("the menu mounts again");
    cx.update(|cx| cx.set_reduce_motion(true));
    let resting = bounds(cx, window, "queue-options-menu").top();
    let slide = f32::from(mounting - resting);
    assert!(
        slide < -1.0,
        "the content starts above its resting position before settling, got {slide}"
    );
    assert!(
        reopening < resting,
        "closing and reopening replays the enter"
    );
}

#[gpui_kit::test]
#[expect(
    clippy::expect_used,
    reason = "the menu must mount for the motion assertion to be meaningful"
)]
fn a_row_menu_slides_down_on_open(cx: &mut TestAppContext) {
    let (window, view, _received, _states) = open(cx, with_lists(Phase::Ready, 2, 0));
    open_row_menu(cx, &view, Some(10));
    let mounting = mount_top(cx, window, "track-options-menu").expect("the row menu mounts");
    cx.update(|cx| cx.set_reduce_motion(true));
    let resting = bounds(cx, window, "track-options-menu").top();
    let slide = f32::from(mounting - resting);
    assert!(
        slide < -1.0,
        "the row menu starts above its resting position before settling, got {slide}"
    );
}

#[gpui_kit::test]
#[expect(
    clippy::expect_used,
    reason = "the route menu must mount for the motion assertion to be meaningful"
)]
fn the_route_menu_slides_down_on_open(cx: &mut TestAppContext) {
    let (window, view, _received, _states) = open(cx, configured());
    open_route_menu(cx, &view, true);
    let mounting = mount_top(cx, window, "route-menu").expect("the route menu mounts");
    open_route_menu(cx, &view, false);
    drawn(cx, window);
    open_route_menu(cx, &view, true);
    let reopening = mount_top(cx, window, "route-menu").expect("the route menu mounts again");
    cx.update(|cx| cx.set_reduce_motion(true));
    let resting = bounds(cx, window, "route-menu").top();
    let slide = f32::from(mounting - resting);
    assert!(
        slide < -1.0,
        "the route menu starts above its resting position before settling, got {slide}"
    );
    assert!(
        reopening < resting,
        "closing and reopening replays the route menu enter"
    );
}

#[gpui_kit::test]
#[expect(
    clippy::expect_used,
    reason = "the menus must mount for the reduced-motion assertions to be meaningful"
)]
fn reduced_motion_fades_the_menus_in_and_then_requests_no_frame(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let (window, view, _received, _states) = open(cx, with_lists(Phase::Ready, 2, 0));

    open_queue_options(cx, &view, true);
    let mounting = mount_top(cx, window, "queue-options-menu").expect("the menu mounts");
    assert_eq!(
        bounds(cx, window, "queue-options-menu").top(),
        mounting,
        "reduced motion renders the menu at its resting position"
    );
    assert!(
        requested(cx, window) > 0,
        "the menu's fade keeps the frame loop alive"
    );
    cx.executor().advance_clock(crate::app::motion::MENU_FADE);
    assert_eq!(
        drained(cx, window),
        0,
        "the finished fade requests no further frame"
    );

    open_queue_options(cx, &view, false);
    open_row_menu(cx, &view, Some(10));
    let mounting = mount_top(cx, window, "track-options-menu").expect("the row menu mounts");
    assert_eq!(
        bounds(cx, window, "track-options-menu").top(),
        mounting,
        "reduced motion renders the row menu at its resting position"
    );
    assert!(
        requested(cx, window) > 0,
        "the row menu's fade keeps the frame loop alive"
    );
    cx.executor().advance_clock(crate::app::motion::MENU_FADE);
    assert_eq!(
        drained(cx, window),
        0,
        "the finished fade requests no further frame"
    );
}

#[gpui_kit::test]
#[expect(
    clippy::expect_used,
    reason = "the route menu must mount for the re-render assertion to be meaningful"
)]
fn the_route_menu_enter_does_not_replay_on_a_later_render(cx: &mut TestAppContext) {
    let (window, view, _received, _states) = open(cx, configured());
    open_route_menu(cx, &view, true);
    let mounting = mount_top(cx, window, "route-menu").expect("the route menu mounts");
    cx.executor().advance_clock(Duration::from_millis(50));
    drawn(cx, window);
    let travelled = bounds(cx, window, "route-menu").top();
    assert!(
        travelled > mounting,
        "the route menu's enter runs while it stays open"
    );
    cx.update(|cx| {
        view.update(cx, |_, cx| cx.notify());
    });
    act(cx, window, |window, cx| {
        window.render_frame(cx);
    });
    let after = bounds(cx, window, "route-menu").top();
    assert!(
        after >= travelled,
        "a render while the menu stays open never replays the enter"
    );
}

#[gpui_kit::test]
fn the_route_dim_reverses_from_its_current_opacity(cx: &mut TestAppContext) {
    let (window, view, _received, _states) = open(cx, configured());
    open_route_menu(cx, &view, true);
    drawn(cx, window);
    let opening = frame(cx, window, &view)
        .dim()
        .unwrap_or_else(|| unreachable!("opening the route menu starts the dim"));
    assert_eq!(opening, 1.0, "covering starts clear");
    cx.executor().advance_clock(Duration::from_millis(100));
    drawn(cx, window);
    let mid = frame(cx, window, &view)
        .dim()
        .unwrap_or_else(|| unreachable!("the dim is still travelling"));
    assert!(
        mid > crate::style::DIM && mid < 1.0,
        "the dim is mid-travel, got {mid}"
    );
    open_route_menu(cx, &view, false);
    drawn(cx, window);
    let reversed = frame(cx, window, &view)
        .dim()
        .unwrap_or_else(|| unreachable!("closing starts the reveal"));
    assert!(
        (reversed - mid).abs() < 0.001,
        "reversing mid-travel starts from the current opacity: {mid} to {reversed}"
    );
    cx.executor().advance_clock(Duration::from_millis(700));
    drawn(cx, window);
    assert!(
        frame(cx, window, &view).dim().is_none(),
        "the reveal settles to the clear rest"
    );
}

#[gpui_kit::test]
fn reduced_motion_clears_the_finished_dim(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let (window, view, _received, _states) = open(cx, configured());
    open_route_menu(cx, &view, true);
    drawn(cx, window);
    assert!(
        frame(cx, window, &view).dim().is_some(),
        "the reduced-motion dim fade starts"
    );
    cx.executor().advance_clock(crate::app::motion::MENU_FADE);
    drawn(cx, window);
    assert!(
        frame(cx, window, &view).dim().is_none(),
        "the finished reduced-motion dim clears its slot"
    );
    open_route_menu(cx, &view, false);
    drawn(cx, window);
    let closing = frame(cx, window, &view)
        .dim()
        .unwrap_or_else(|| unreachable!("closing the menu starts the reveal fade"));
    assert!(
        (closing - crate::style::DIM).abs() < 0.001,
        "the reveal starts from the dimmed rest, not a stale travel: {closing}"
    );
    cx.executor().advance_clock(crate::app::motion::MENU_FADE);
    drawn(cx, window);
    assert!(
        frame(cx, window, &view).dim().is_none(),
        "the finished reveal fade clears its slot"
    );
    assert_eq!(
        drained(cx, window),
        0,
        "the finished reduced-motion dim requests no further frame"
    );
}
