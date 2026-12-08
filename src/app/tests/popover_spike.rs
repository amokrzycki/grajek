//! Throwaway spike for #30 (S1: custom popover shadow) and #32 (S3: popover
//! exit animation). This branch is never merged; the verdicts live in the
//! issue comments, which cite the kit sources this module exercises.

use super::*;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::{button::Button, popover::Popover};
use gpui_kit::{
    Anchor, BoxShadow, Context, InteractiveElement, IntoElement, ParentElement, Render,
    StyleRefinement, Styled, TestSupportExt, Window, div, hsla, rgb,
};

/// Target surface from the issue: background #282C24, radius 12 px.
const SURFACE: u32 = 0x0028_2C24;
const RADIUS: f32 = 12.;

fn custom_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(30.), hsla(0., 0., 0., 1.)).blur_radius(px(10.)),
        BoxShadow::new(px(0.), px(2.), hsla(0., 0., 0., 0.3)).blur_radius(px(6.)),
    ]
}

struct Spike {
    /// S1: refine our own surface (bg, radius, shadow) onto the popover.
    styled: bool,
    /// S3: keep passing `open(true)` after a close request for a few frames.
    hold_open_during_exit: bool,
    open: bool,
    exit_frames: u32,
    changes: std::rc::Rc<std::cell::RefCell<Vec<bool>>>,
}

impl Spike {
    fn new(styled: bool, hold_open_during_exit: bool) -> Self {
        Self {
            styled,
            hold_open_during_exit,
            open: true,
            exit_frames: 0,
            changes: std::rc::Rc::new(std::cell::RefCell::new(vec![])),
        }
    }
}

impl Render for Spike {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // A controlled exit "animation": count down one frame per render.
        if self.exit_frames > 0 {
            self.exit_frames -= 1;
            if self.exit_frames == 0 {
                self.open = false;
            }
            cx.notify();
        }
        let mut popover = Popover::new("spike-popover")
            .open(self.open)
            .anchor(Anchor::TopLeft)
            .on_open_change(cx.listener(|this, open, _, cx| {
                this.changes.borrow_mut().push(*open);
                if !*open && this.hold_open_during_exit {
                    this.exit_frames = 12;
                } else {
                    this.open = *open;
                }
                cx.notify();
            }))
            .trigger(Button::new("spike-trigger").label("Trigger"));
        if self.styled {
            popover = popover
                .bg(rgb(SURFACE))
                .rounded(px(RADIUS))
                .shadow(custom_shadow());
        }
        popover.child(
            div()
                .id("spike-content")
                .w(px(120.))
                .h(px(80.))
                .test_support(),
        )
    }
}

#[expect(
    clippy::expect_used,
    reason = "GPUI window setup failures must fail the spike test"
)]
fn open_spike(cx: &TestAppContext, spike: Spike) -> (AnyWindowHandle, Entity<Spike>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::style::init(cx);
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(400.), px(400.)),
                    cx,
                ))),
                ..Default::default()
            },
            cx,
            |_, cx| cx.new(|_| spike),
        )
        .expect("spike window should open")
    })
}

#[expect(
    clippy::expect_used,
    reason = "GPUI frame failures must fail the spike test"
)]
fn frames(cx: &mut TestAppContext, window: AnyWindowHandle, count: usize) {
    for _ in 0..count {
        cx.update_window(window, |_, window, cx| {
            window.simulate_next_frame(cx);
            window.render_frame(cx);
        })
        .expect("spike window should render");
    }
}

/// S1, part 1: the exact mechanism `gpui-component Popover::render` uses on the
/// content surface. `popover_style()` paints the kit shadow first
/// (styled.rs `popover_shadow`), then `.refine_style(&style)` applies the
/// caller's `Popover` refinement (popover.rs, `impl RenderOnce for Popover`).
/// `StyledExt::refine_style` is a last-write-wins merge, so our shadow
/// replaces the kit's.
#[test]
fn s1_a_refinement_replaces_the_box_shadow_set_before_it() {
    // The kit's popover_shadow(): 1px ring plus two low blurs.
    let kit = vec![
        BoxShadow::new(px(0.), px(0.), hsla(0., 0., 0., 0.1)).spread_radius(px(1.)),
        BoxShadow::new(px(0.), px(4.), hsla(0., 0., 0., 0.1)).blur_radius(px(3.)),
    ];
    let refinement = StyleRefinement {
        box_shadow: Some(custom_shadow()),
        ..StyleRefinement::default()
    };

    // The exact order the kit applies: popover_style() first, our refinement
    // second. Last write wins.
    let mut surface = div().id("surface").shadow(kit);
    surface = surface.refine_style(&refinement);
    assert_eq!(surface.style().box_shadow, Some(custom_shadow()));
}

/// S1, part 2: end to end with the real kit `Popover`. Headless tests cannot
/// read painted shadow primitives, so the proof rides on the background and
/// corner radii that travel through the same refinement to the same surface
/// quad. If the refinement did not apply, the quad would carry the theme's
/// popover color and radius instead.
#[gpui_kit::test]
#[expect(
    clippy::expect_used,
    reason = "GPUI observation failures must fail the spike test"
)]
fn s1_the_popover_surface_paints_our_refined_background_and_radius(cx: &mut TestAppContext) {
    let (window, _view) = open_spike(cx, Spike::new(true, false));
    frames(cx, window, 4);

    let expected: gpui_kit::Hsla = rgb(SURFACE).into();
    let (quads, scale) = cx
        .update_window(window, |_, window, _| {
            (window.painted_quads(), window.scale_factor())
        })
        .expect("spike window should expose quads");
    let surface = quads
        .iter()
        .find(|quad| quad.background.as_solid() == Some(expected))
        .expect("the popover surface quad carries our refined background");
    assert!(
        (surface.corner_radii.top_left.0 - RADIUS * scale).abs() < 0.5 * scale,
        "the popover surface keeps our 12px radius, got {:?} at scale {scale}",
        surface.corner_radii,
    );
}

/// S3, part 1: without the hold-open workaround, the content unmounts in the
/// first frame after the close request. There is no exit window at all.
#[gpui_kit::test]
#[expect(
    clippy::expect_used,
    reason = "GPUI observation failures must fail the spike test"
)]
fn s3_the_content_unmounts_in_the_frame_the_state_flips(cx: &mut TestAppContext) {
    let (window, view) = open_spike(cx, Spike::new(false, false));
    frames(cx, window, 2);
    cx.update_window(window, |_, window, _| {
        assert!(
            window.try_find("spike-content").is_some(),
            "content starts mounted"
        );
    })
    .expect("spike window should observe content");

    cx.update_window(window, |_, window, cx| {
        window.press("escape", cx);
        window.render_frame(cx);
        assert!(
            window.try_find("spike-content").is_none(),
            "the content unmounts in the close frame"
        );
    })
    .expect("spike window should close");
    let changes = cx.read(|cx| view.read(cx).changes.borrow().clone());
    assert_eq!(changes, vec![false], "the close was announced once");
}

/// S3, part 2: the workaround that keeps the surface mounted. Passing
/// `open(true)` again after the close request re-syncs the popover open every
/// render, so the content survives while our exit frames count down. A render
/// pass can paint the view more than once, so the countdown starts high.
/// The cost, from gpui-base `PopoverState::transition_to`: the dismissal
/// restored focus to the trigger, and the re-open moves it back onto the dying
/// surface; and every extra Escape re-announces a close and restarts the exit.
#[gpui_kit::test]
#[expect(
    clippy::expect_used,
    reason = "GPUI observation failures must fail the spike test"
)]
fn s3_the_hold_open_hack_keeps_the_surface_mounted_at_a_cost(cx: &mut TestAppContext) {
    let (window, view) = open_spike(cx, Spike::new(false, true));
    frames(cx, window, 2);
    cx.update_window(window, |_, window, cx| window.press("escape", cx))
        .expect("first escape");
    // Still mounted after the close request: the exit has frames to run.
    cx.update_window(window, |_, window, _| {
        assert!(
            window.try_find("spike-content").is_some(),
            "the content stays mounted while exiting"
        );
    })
    .expect("exit frame");

    // A second Escape during the exit re-dismisses the same surface.
    cx.update_window(window, |_, window, cx| window.press("escape", cx))
        .expect("second escape");
    frames(cx, window, 2);
    cx.update_window(window, |_, window, _| {
        assert!(
            window.try_find("spike-content").is_some(),
            "the second escape restarts the exit instead of closing"
        );
    })
    .expect("second escape check");

    // Left alone, the exit drains and the content finally unmounts.
    for _ in 0..10 {
        frames(cx, window, 1);
        let mounted = cx
            .update_window(window, |_, window, _| {
                window.try_find("spike-content").is_some()
            })
            .expect("drain frame");
        if !mounted {
            break;
        }
    }
    cx.update_window(window, |_, window, _| {
        assert!(
            window.try_find("spike-content").is_none(),
            "the content unmounts once the exit drains"
        );
    })
    .expect("final frame");
    let changes = cx.read(|cx| view.read(cx).changes.borrow().clone());
    assert_eq!(
        changes,
        vec![false, false],
        "each escape re-announced a close"
    );
}
