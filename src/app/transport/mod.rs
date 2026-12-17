//! Transport commands and the window's primary controls.

#[cfg(test)]
mod tests;

use gpui_kit::assets::IconName as AudioIcon;
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, Sizable, Size, button::Button, button::ButtonRounded,
    button::ButtonVariants,
};
use gpui_kit::{
    Context, Div, FocusHandle, Focusable, Hsla, InteractiveElement, IntoElement, ParentElement,
    Pixels, Styled, TestSupportExt, Transformation, Window, div, prelude::FluentBuilder, px, size,
};

use crate::player::{Command, Phase, State};
use crate::style::space;

use super::PlayerApp;
use super::composer::LinkKind;
use super::fmt::compact;
use super::ui::FocusPresentation;
use super::ui::focus::order;
use super::ui::help::HelpExt;

/// The transport row's compact and rest heights; the accent button fills the row.
const COMPACT_ROW: Pixels = px(44.);
const ROW: Pixels = px(52.);
/// The raised Stop and Next edges and their icon.
const COMPACT_EDGE: Pixels = px(32.);
const EDGE: Pixels = px(36.);
const RAISED_ICON: Pixels = px(16.);
/// The accent play/pause icon; its edge is the row's height.
const COMPACT_ACCENT_ICON: Pixels = px(20.);
const ACCENT_ICON: Pixels = px(22.);
/// The kit sizes an icon-only button's icon at three quarters of its edge.
const EDGE_OF_ICON: f32 = 4. / 3.;

/// The accessible names and tooltips of the three transport buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ControlCopy {
    next_name: &'static str,
    next_tip: &'static str,
    toggle_tip: &'static str,
    stop_tip: &'static str,
}

/// The toggle's glyph: Pause only while Playing is confirmed; a disabled
/// button in any other phase shows Play.
/// A fixed-size round transport button. The kit sizes an icon-only button's
/// icon at three quarters of its edge, so the kit size is scaled to the
/// requested icon and the edge is pinned after it. The kit's own focus ring
/// stays off; the app paints the keyboard line on the wrapper.
fn round_button(
    id: &'static str,
    icon: impl Into<Icon>,
    edge: Pixels,
    icon_size: Pixels,
) -> Button {
    FocusPresentation::plain_button(id)
        .icon(icon)
        .with_size(Size::Size(icon_size * EDGE_OF_ICON))
        .size(edge)
        .rounded(ButtonRounded::Size(edge / 2.))
}

fn toggle_glyph(phase: Phase) -> AudioIcon {
    if phase == Phase::Playing {
        AudioIcon::Pause
    } else {
        AudioIcon::Play
    }
}

fn control_copy(state: &State, pending: Option<Pending>, enabled: [bool; 3]) -> ControlCopy {
    let [toggle_enabled, next_enabled, stop_enabled] = enabled;
    let waiting = "Waiting for the player to answer.";
    let skip = "Skip to the next queued track. Repeat is bypassed.";
    let reason = if state.queue.is_empty() {
        "Nothing is queued."
    } else {
        waiting
    };
    let (next_name, next_tip) = if state.next_starts_queue() {
        (
            "Play queue",
            if next_enabled {
                "Start the first pending track"
            } else {
                reason
            },
        )
    } else if next_enabled {
        (skip, skip)
    } else {
        (skip, reason)
    };
    let toggle_tip = if !toggle_enabled {
        if matches!(state.phase, Phase::Playing | Phase::Paused) {
            waiting
        } else {
            "Playback hasn't started."
        }
    } else if state.phase == Phase::Paused {
        "Resume"
    } else {
        "Pause"
    };
    let stop_tip = if matches!(pending, Some(Pending::Stop | Pending::Leave)) {
        "Stopping is already on its way."
    } else if !stop_enabled {
        "Nothing is playing."
    } else {
        "Stop playback and keep the queue"
    };
    ControlCopy {
        next_name,
        next_tip,
        toggle_tip,
        stop_tip,
    }
}

#[derive(Clone, Copy)]
pub(super) enum Pending {
    Play,
    Next,
    Pause,
    Stop,
    Leave,
}

impl PlayerApp {
    pub(super) fn play_enabled(&self) -> bool {
        self.state.can_play() && matches!(self.pending, None | Some(Pending::Pause))
    }

    pub(super) fn send_transport(&mut self, command: Command, pending: Pending) -> bool {
        let id = self.transport_seq + 1;
        if !self.send(Command::Transport {
            id,
            command: Box::new(command),
        }) {
            return false;
        }
        self.transport_seq = id;
        self.pending = Some(pending);
        // Any other command retires the confirmed-add line.
        self.added = None;
        true
    }

    pub(super) fn play(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let url = self.input_text(cx);
        if LinkKind::of(&url) == LinkKind::Query {
            self.submit_search(window, cx);
            return;
        }
        if url.trim().is_empty() {
            self.local_hint = Some("Paste a YouTube link to play.".into());
            window.focus(&self.input.read(cx).focus_handle(cx), cx);
            cx.notify();
            return;
        }
        self.local_hint = None;
        self.play_url(url, window, cx);
    }

    pub(super) fn play_url(&mut self, url: String, window: &mut Window, cx: &mut Context<Self>) {
        if !self.play_enabled() {
            return;
        }
        if self.send_transport(Command::Play(url), Pending::Play) {
            // Keep typing ready for the next link; native buttons also preserve input focus.
            window.focus(&self.input.read(cx).focus_handle(cx), cx);
            cx.notify();
        }
    }

    fn next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.pending.is_some() || !self.state.can_next() {
            return;
        }
        let before = self.controls_enabled();
        if self.send_transport(Command::Next, Pending::Next) {
            self.rescue_focus(before, window, cx);
            cx.notify();
        }
    }

    pub(in crate::app) fn leave_voice(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.pending, Some(Pending::Leave)) || !self.state.can_leave_voice() {
            return;
        }
        if self.send_transport(Command::LeaveVoice, Pending::Leave) {
            window.focus(&self.input.read(cx).focus_handle(cx), cx);
            cx.notify();
        }
    }

    pub(super) fn leave_button(&self, cx: &Context<Self>) -> Button {
        self.focus
            .button("leave-voice")
            .icon(AudioIcon::LogOut)
            .label("Leave voice")
            .child(div().flex_1())
            .ghost()
            .small()
            .w_full()
            .flex_none()
            .accessibility_label("Leave voice")
            .disabled(matches!(self.pending, Some(Pending::Leave)) || !self.state.can_leave_voice())
            .help("Stop playback and leave Discord voice. Keeps the queue; Play now or Play queue reconnects.", &self.help)
            .on_click(cx.listener(|this, _, window, cx| {
                this.leave_voice_from_menu(window, cx);
            }))
    }

    /// Leave voice from a menu: the popup closes so the leaving state reads true.
    pub(in crate::app) fn leave_voice_from_menu(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_popups();
        self.leave_voice(window, cx);
    }

    fn stop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let before = self.controls_enabled();
        if self.controls_enabled()[2] && self.send_transport(Command::Stop, Pending::Stop) {
            self.rescue_focus(before, window, cx);
            cx.notify();
        }
    }

    /// Sends Pause or Resume without guessing the outcome: the button keeps its label
    /// (and is disabled against repeat clicks) until the controller reports the real state.
    fn toggle_pause(&mut self, cx: &mut Context<Self>) {
        if self.pending.is_some() {
            return;
        }
        let command = if self.state.can_pause() {
            Command::Pause
        } else if self.state.can_resume() {
            Command::Resume
        } else {
            return;
        };
        if self.send_transport(command, Pending::Pause) {
            cx.notify();
        }
    }

    /// Pause/Resume, Next and Stop as the controller currently allows them.
    pub(super) fn controls_enabled(&self) -> [bool; 3] {
        [
            self.pending.is_none() && (self.state.can_pause() || self.state.can_resume()),
            self.pending.is_none() && self.state.can_next(),
            !matches!(self.pending, Some(Pending::Stop | Pending::Leave))
                && (self.state.can_stop()
                    || matches!(self.pending, Some(Pending::Play | Pending::Next))),
        ]
    }

    /// A focused button that becomes disabled would keep focus and block Tab, so focus
    /// moves back to the URL field instead.
    pub(super) fn rescue_focus(
        &self,
        before: [bool; 3],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let lost = before
            .iter()
            .zip(self.controls_enabled())
            .any(|(was, now)| *was && !now);
        if lost && self.controls_focus.contains_focused(window, cx) {
            window.focus(&self.input.read(cx).focus_handle(cx), cx);
        }
    }

    pub(super) fn transport_height(window: &Window) -> Pixels {
        if compact(window) { COMPACT_ROW } else { ROW }
    }

    /// Wraps a transport button and paints a 2px inner line while keyboard
    /// focus is on it: on-accent on the accent button, accent on raised ones.
    fn focus_wrap(
        &self,
        (handle, line_id): (&FocusHandle, &'static str),
        edge: Pixels,
        color: Hsla,
        button: Button,
        window: &Window,
        cx: &Context<Self>,
    ) -> Div {
        div()
            .relative()
            .flex_none()
            .track_focus(handle)
            .when(
                self.focus.keyboard && handle.contains_focused(window, cx),
                |wrap| {
                    wrap.child(
                        div()
                            .id(line_id)
                            .absolute()
                            .top_0()
                            .left_0()
                            .right_0()
                            .bottom_0()
                            .border_2()
                            .border_color(color)
                            .rounded(edge / 2. - px(1.))
                            .test_support(),
                    )
                },
            )
            .child(button)
    }

    /// Stop, play/pause and Next as the controller currently allows them.
    pub(super) fn controls(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let resume = self.state.phase == Phase::Paused;
        let enabled = self.controls_enabled();
        let [toggle_enabled, next_enabled, stop_enabled] = enabled;
        let (edge, accent_edge, accent_icon) = if compact(window) {
            (COMPACT_EDGE, COMPACT_ROW, COMPACT_ACCENT_ICON)
        } else {
            (EDGE, ROW, ACCENT_ICON)
        };
        let copy = control_copy(&self.state, self.pending, enabled);
        let swap_scale = self
            .frame
            .swap_for(self.state.track_id)
            .map_or(1., |swap| swap.scale);
        let toggle_icon = Icon::new(toggle_glyph(self.state.phase))
            .transform(Transformation::scale(size(swap_scale, swap_scale)));
        let [stop_focus, toggle_focus, next_focus] = &self.transport_focus;
        let theme = cx.theme();
        let stop = round_button("stop", AudioIcon::Square, edge, RAISED_ICON)
            .tab_index(order::STOP)
            .secondary()
            .accessibility_label("Stop playback and keep the queue")
            .help(copy.stop_tip, &self.help)
            .disabled(!stop_enabled)
            .on_click(cx.listener(|this, _, window, cx| this.stop(window, cx)));
        let toggle = round_button("pause-resume", toggle_icon, accent_edge, accent_icon)
            .tab_index(order::TOGGLE)
            .when(toggle_enabled, ButtonVariants::primary)
            .accessibility_label(if resume { "Resume" } else { "Pause" })
            .help(copy.toggle_tip, &self.help)
            .disabled(!toggle_enabled)
            .on_click(cx.listener(|this, _, _, cx| this.toggle_pause(cx)));
        let next = round_button(
            "next",
            if self.state.next_starts_queue() {
                AudioIcon::Play
            } else {
                AudioIcon::SkipForward
            },
            edge,
            RAISED_ICON,
        )
        .tab_index(order::NEXT)
        .secondary()
        .accessibility_label(copy.next_name)
        .help(copy.next_tip, &self.help)
        .disabled(!next_enabled)
        .on_click(cx.listener(|this, _, window, cx| this.next(window, cx)));
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(space::LOOSE)
            .track_focus(&self.controls_focus)
            .tab_stop(false)
            .child(self.focus_wrap(
                (stop_focus, "stop-focus"),
                edge,
                theme.primary,
                stop,
                window,
                cx,
            ))
            .child(self.focus_wrap(
                (toggle_focus, "pause-resume-focus"),
                accent_edge,
                theme.primary_foreground,
                toggle,
                window,
                cx,
            ))
            .child(self.focus_wrap(
                (next_focus, "next-focus"),
                edge,
                theme.primary,
                next,
                window,
                cx,
            ))
    }

    pub(super) fn play_queue_button(&self, cx: &Context<Self>) -> impl IntoElement {
        self.focus
            .button("next")
            .tab_index(order::NEXT)
            .primary()
            .label("Play queue")
            .icon(AudioIcon::Play)
            .disabled(!self.controls_enabled()[1])
            .help("Start the first pending track", &self.help)
            .on_click(cx.listener(|this, _, window, cx| this.next(window, cx)))
    }

    pub(super) fn audio_footer(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        div()
            .id("audio-footer")
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .gap(space::GROUP)
            .mt(px(10.))
            .h(crate::style::size::CAPSULE)
            .child(self.playback_menu(cx))
            .child(
                div()
                    .w(crate::app::volume::WIDTH)
                    .when(
                        window.viewport_size().width <= super::fmt::WINDOW_MIN_WIDTH,
                        |group| group.w(crate::app::volume::WIDTH_MIN),
                    )
                    .flex_none()
                    .child(self.volume_row(window, cx)),
            )
            .test_support()
    }
}
