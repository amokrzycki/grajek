//! Transport commands and the window's primary controls.

use gpui_kit::assets::IconName as AudioIcon;
use gpui_kit::component::{
    Disableable, Icon, Sizable, Size, button::ButtonRounded, button::ButtonVariants,
};
use gpui_kit::{
    Context, Focusable, InteractiveElement, IntoElement, ParentElement, Pixels, Styled,
    TestSupportExt, Transformation, Window, div, prelude::FluentBuilder, px, size,
};

use crate::player::{Command, Phase};
use crate::style::space;

use super::PlayerApp;
use super::composer::LinkKind;
use super::fmt::compact;
use super::ui::help::HelpExt;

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

    fn leave_voice(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.pending, Some(Pending::Leave)) || !self.state.can_leave_voice() {
            return;
        }
        if self.send_transport(Command::LeaveVoice, Pending::Leave) {
            window.focus(&self.input.read(cx).focus_handle(cx), cx);
            cx.notify();
        }
    }

    pub(super) fn leave_button(&self, cx: &Context<Self>) -> impl IntoElement {
        self.focus
            .button("leave-voice")
            .label("Leave voice")
            .accessibility_label("Leave voice")
            .ghost()
            .small()
            .flex_none()
            .disabled(matches!(self.pending, Some(Pending::Leave)) || !self.state.can_leave_voice())
            .help("Stop playback and leave Discord voice. Keeps the queue; Play now or Play queue reconnects.", &self.help)
            .on_click(cx.listener(|this, _, window, cx| this.leave_voice(window, cx)))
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

    /// The transport row's height, which the ready card's action slot reserves.
    pub(super) fn transport_height(window: &Window) -> Pixels {
        if compact(window) { px(44.) } else { px(52.) }
    }

    /// A fixed-size round transport button. The kit sizes an icon-only button's
    /// icon at three quarters of its edge, so the kit size is scaled to the
    /// requested icon and the edge is pinned after it.
    fn round_button(
        &self,
        id: &'static str,
        icon: impl Into<Icon>,
        edge: Pixels,
        icon_size: Pixels,
    ) -> gpui_kit::component::button::Button {
        self.focus
            .button(id)
            .icon(icon)
            .with_size(Size::Size(icon_size * 4. / 3.))
            .size(edge)
            .rounded(ButtonRounded::Size(edge / 2.))
    }

    /// Stop, play/pause and Next as the controller currently allows them.
    pub(super) fn controls(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let resume = self.state.phase == Phase::Paused;
        let [toggle_enabled, next_enabled, stop_enabled] = self.controls_enabled();
        let (edge, accent_edge, accent_icon) = if compact(window) {
            (px(32.), px(44.), px(20.))
        } else {
            (px(36.), px(52.), px(22.))
        };
        let idle_next = self.state.next_label() == "Play Queue";
        let waiting = "Waiting for the player to answer.";
        let skip = "Skip to the next queued track. Repeat is bypassed.";
        let reason = if self.state.queue.is_empty() {
            "Nothing is queued."
        } else {
            waiting
        };
        let (next_name, next_tip) = if idle_next {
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
            if matches!(self.state.phase, Phase::Playing | Phase::Paused) {
                waiting
            } else {
                "Playback hasn't started."
            }
        } else if resume {
            "Resume"
        } else {
            "Pause"
        };
        let stop_tip = if matches!(self.pending, Some(Pending::Stop | Pending::Leave)) {
            "Stopping is already on its way."
        } else if !stop_enabled {
            "Nothing is playing."
        } else {
            "Stop playback and keep the queue"
        };
        // The confirmed Pause/Resume of this track springs the icon to its new glyph.
        let swap_scale = self
            .frame
            .swap
            .filter(|swap| swap.track_id == self.state.track_id)
            .map_or(1., |swap| swap.scale);
        let toggle_icon = Icon::new(if resume {
            AudioIcon::Play
        } else {
            AudioIcon::Pause
        })
        .transform(Transformation::scale(size(swap_scale, swap_scale)));
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(space::LOOSE)
            .track_focus(&self.controls_focus)
            .tab_stop(false)
            .child(
                self.round_button("stop", AudioIcon::Square, edge, px(16.))
                    .secondary()
                    .accessibility_label("Stop playback and keep the queue")
                    .help(stop_tip, &self.help)
                    .disabled(!stop_enabled)
                    .on_click(cx.listener(|this, _, window, cx| this.stop(window, cx))),
            )
            .child(
                self.round_button("pause-resume", toggle_icon, accent_edge, accent_icon)
                    .when(toggle_enabled, ButtonVariants::primary)
                    .accessibility_label(if resume { "Resume" } else { "Pause" })
                    .help(toggle_tip, &self.help)
                    .disabled(!toggle_enabled)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_pause(cx))),
            )
            .child(
                self.round_button(
                    "next",
                    if idle_next {
                        AudioIcon::Play
                    } else {
                        AudioIcon::SkipForward
                    },
                    edge,
                    px(16.),
                )
                .secondary()
                .accessibility_label(next_name)
                .help(next_tip, &self.help)
                .disabled(!next_enabled)
                .on_click(cx.listener(|this, _, window, cx| this.next(window, cx))),
            )
    }

    pub(super) fn play_queue_button(&self, cx: &Context<Self>) -> impl IntoElement {
        self.focus
            .button("next")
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
            .mt(space::GROUP)
            .pt(space::TIGHT)
            .border_t_1()
            .border_color(crate::style::separator())
            .child(self.queue_options(cx))
            .child(
                div()
                    .w(px(220.))
                    .flex_none()
                    .child(self.volume_row(window, cx)),
            )
            .test_support()
    }
}
