use gpui_kit::base::animation::Lerp;
use gpui_kit::component::{
    ActiveTheme,
    slider::{Slider, SliderEvent},
};
use gpui_kit::{
    AccessibleAction, App, Context, Hsla, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, StatefulInteractiveElement, Styled, TestSupportExt, Window, div,
    prelude::FluentBuilder,
};
use std::time::Duration;

use super::PlayerApp;
use super::fmt::clock;
use super::motion::SwapWay;
use super::ui::help::HelpExt;
use crate::player::{Command, Phase, SeekStatus, seek_target};
use crate::style;

/// Slider positions are normalized to this range; seconds come from the track duration.
pub(super) const SLIDER_MAX: f32 = 1000.;
const SEEK_STEP: Duration = Duration::from_secs(5);
const SEEK_PAGE: Duration = Duration::from_secs(10);

impl PlayerApp {
    pub(super) fn progress_accessibility(
        &self,
        action: AccessibleAction,
        data: Option<&gpui_kit::accesskit::ActionData>,
        cx: &mut Context<Self>,
    ) {
        if !self.state.can_seek() {
            return;
        }
        match action {
            AccessibleAction::Increment => {
                self.progress_key("right", cx);
            }
            AccessibleAction::Decrement => {
                self.progress_key("left", cx);
            }
            AccessibleAction::SetValue => {
                if let Some(gpui_kit::accesskit::ActionData::NumericValue(seconds)) = data
                    && let Ok(position) = Duration::try_from_secs_f64(*seconds)
                    && let Some(position) = self
                        .state
                        .track
                        .as_ref()
                        .and_then(|track| seek_target(position, track.duration))
                {
                    self.send(Command::Seek {
                        track_id: self.state.track_id,
                        position,
                    });
                }
            }
            _ => {}
        }
    }

    fn progress_accessibility_listener(
        action: AccessibleAction,
        cx: &Context<Self>,
    ) -> impl FnMut(Option<&gpui_kit::accesskit::ActionData>, &mut Window, &mut App) + use<> {
        let entity = cx.entity().downgrade();
        move |data, _, cx| {
            let _ = entity.update(cx, |this, cx| this.progress_accessibility(action, data, cx));
        }
    }
    fn progress_target(&self, value: f32) -> Option<Duration> {
        let duration = self.state.visible_track()?.duration?;
        if !value.is_finite() {
            return None;
        }
        let seconds =
            duration.as_secs_f64() * f64::from(value.clamp(0., SLIDER_MAX)) / f64::from(SLIDER_MAX);
        seek_target(Duration::try_from_secs_f64(seconds).ok()?, Some(duration))
    }

    pub(super) fn progress_event(
        &mut self,
        event: &SliderEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            SliderEvent::Change(value) => {
                let id = *self.progress_gesture.get_or_insert(self.state.track_id);
                if id == self.state.track_id && self.state.can_seek() {
                    self.progress_preview = self.progress_target(value.end());
                } else {
                    self.progress_preview = None;
                    self.sync_progress(window, cx);
                }
            }
            SliderEvent::Release(value) => {
                let id = self.progress_gesture.take();
                self.progress_preview = None;
                if id == Some(self.state.track_id)
                    && self.state.can_seek()
                    && let Some(position) = self.progress_target(value.end())
                {
                    self.send(Command::Seek {
                        track_id: self.state.track_id,
                        position,
                    });
                }
                // Release always returns to confirmed audio position until the controller answers.
                self.sync_progress(window, cx);
            }
        }
        cx.notify();
    }

    pub(super) fn sync_progress(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.progress_preview.is_some() {
            return;
        }
        let value = self
            .state
            .visible_track()
            .and_then(|track| track.duration)
            .filter(|duration| !duration.is_zero())
            .map_or(0., |duration| {
                (self.state.position.as_secs_f64() / duration.as_secs_f64()).clamp(0., 1.)
                    * f64::from(SLIDER_MAX)
            });
        #[expect(
            clippy::cast_possible_truncation,
            reason = "normalized slider range is 0..=1000"
        )]
        let value = value as f32;
        if (self.progress.read(cx).value().end() - value).abs() > f32::EPSILON {
            self.progress
                .update(cx, |slider, cx| slider.set_value(value, window, cx));
        }
    }

    fn progress_key(&self, key: &str, cx: &mut Context<Self>) -> bool {
        if !self.state.can_seek() {
            return false;
        }
        let current = match self.state.seek {
            SeekStatus::Pending(target) => target,
            _ => self.state.position,
        };
        let target = match key {
            "left" => current.saturating_sub(SEEK_STEP),
            "right" => current.saturating_add(SEEK_STEP),
            "pagedown" => current.saturating_sub(SEEK_PAGE),
            "pageup" => current.saturating_add(SEEK_PAGE),
            "home" => Duration::ZERO,
            "end" => Duration::MAX,
            _ => return false,
        };
        if let Some(position) = self
            .state
            .track
            .as_ref()
            .and_then(|track| seek_target(target, track.duration))
        {
            self.send(Command::Seek {
                track_id: self.state.track_id,
                position,
            });
            cx.notify();
        }
        true
    }

    /// The slider's accessible name: the gesture instructions, or the honest
    /// refusal when this stream cannot be seeked.
    fn seek_label(&self, status: &str) -> String {
        if self.state.can_seek() {
            format!(
                "Playback position {}. {status} Left/Right: {} seconds; Page Up/Down: {} seconds; Home: start; End: one second before end.",
                clock(self.state.position),
                SEEK_STEP.as_secs(),
                SEEK_PAGE.as_secs()
            )
        } else {
            "This stream can't be seeked.".into()
        }
    }

    pub(super) fn progress_status(&self, resting: &str) -> String {
        if self.progress_preview.is_some() || matches!(self.state.seek, SeekStatus::Pending(_)) {
            "Seeking…".into()
        } else {
            resting.into()
        }
    }

    /// The kit's slider colours while playing; greyed while paused, blended
    /// over the confirmed Pause/Resume of the current track.
    fn seek_colors(&self, cx: &Context<Self>) -> (Hsla, Hsla) {
        let theme = cx.theme();
        let playing = (theme.colors.slider_bar, theme.colors.slider_thumb);
        let paused = (style::tertiary(), theme.muted_foreground);
        match self
            .frame
            .swap
            .filter(|swap| swap.track_id == self.state.track_id)
        {
            Some(swap) => match swap.way {
                SwapWay::Pausing => (
                    playing.0.lerp(&paused.0, swap.color),
                    playing.1.lerp(&paused.1, swap.color),
                ),
                SwapWay::Resuming => (
                    paused.0.lerp(&playing.0, swap.color),
                    paused.1.lerp(&playing.1, swap.color),
                ),
            },
            None if self.state.phase == Phase::Paused => paused,
            None => playing,
        }
    }

    pub(super) fn progress_row(
        &self,
        window: &Window,
        cx: &Context<Self>,
        status: &str,
    ) -> Option<impl IntoElement> {
        let theme = cx.theme();
        let visible = self
            .state
            .visible_track()
            .and_then(|track| track.duration)
            .is_some_and(|duration| !duration.is_zero());
        if !visible {
            return None;
        }
        let enabled = self.state.can_seek();
        let (fill, thumb) = self.seek_colors(cx);
        let focus = self.progress_focus.clone().tab_stop(enabled);
        let label = self.seek_label(status);
        Some(
            div().flex_1().min_w_0().flex().items_center().child(
                div()
                    .id("seek-slider")
                    .flex_1()
                    .min_w_0()
                    .px_1()
                    .rounded(theme.radius)
                    .border_1()
                    .border_color(
                        if self.focus.keyboard && self.progress_focus.is_focused(window) {
                            theme.ring
                        } else {
                            theme.transparent
                        },
                    )
                    .track_focus(&self.progress_focus)
                    .role(gpui_kit::Role::Slider)
                    .aria_label(label)
                    .when(!enabled, |row| {
                        row.help("This stream can't be seeked.", &self.help)
                    })
                    .a11y_synthetic_children(move |builder| {
                        if !enabled {
                            builder.parent_node().set_disabled();
                        }
                    })
                    .on_a11y_action(
                        AccessibleAction::Increment,
                        Self::progress_accessibility_listener(AccessibleAction::Increment, cx),
                    )
                    .on_a11y_action(
                        AccessibleAction::Decrement,
                        Self::progress_accessibility_listener(AccessibleAction::Decrement, cx),
                    )
                    .on_a11y_action(
                        AccessibleAction::SetValue,
                        Self::progress_accessibility_listener(AccessibleAction::SetValue, cx),
                    )
                    .aria_numeric_value(self.state.position.as_secs_f64())
                    .aria_numeric_value_step(SEEK_STEP.as_secs_f64())
                    .aria_min_numeric_value(0.)
                    .aria_max_numeric_value(
                        self.state
                            .track
                            .as_ref()
                            .and_then(|track| seek_target(Duration::MAX, track.duration))
                            .unwrap_or_default()
                            .as_secs_f64(),
                    )
                    .aria_value(clock(self.state.position))
                    .capture_any_mouse_down(cx.listener(move |this, _, window, cx| {
                        if enabled {
                            this.progress_gesture = Some(this.state.track_id);
                            window.focus(&focus, cx);
                        }
                    }))
                    .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                        if !event.keystroke.modifiers.control
                            && !event.keystroke.modifiers.alt
                            && !event.keystroke.modifiers.platform
                            && this.progress_key(event.keystroke.key.as_str(), cx)
                        {
                            cx.stop_propagation();
                        }
                    }))
                    // Present one authoritative accessible control, not the kit's normalized inner slider.
                    .child(
                        div()
                            .id("seek-visual")
                            .role(gpui_kit::Role::Group)
                            .a11y_synthetic_children(|builder| builder.parent_node().set_hidden())
                            .child(
                                Slider::new(&self.progress)
                                    .disabled(!enabled)
                                    .bg(fill)
                                    .text_color(thumb),
                            ),
                    )
                    .test_support(),
            ),
        )
    }
}
