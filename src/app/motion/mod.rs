//! Controller-confirmed colour pulses. The clock lives on the window, not in element
//! state: GPUI drops element state when a virtualized row scrolls away or Settings
//! replaces the player, so element-keyed one-shots would replay on return. Frames are
//! requested only while a pulse runs; reduced motion jumps straight to the resting
//! values and requests nothing.
use std::time::{Duration, Instant};

use gpui_kit::{App, Context, Div, Styled, Window, px};

mod frame;
mod listeners;
mod pulse;
mod reveal;
mod stage;
mod status;
mod swap;

use super::PlayerApp;
use crate::player::{Phase, State};

pub(super) use frame::Frame;
use pulse::PlayingPulse;
pub(super) use pulse::{DotSample, REST_SIZE};
pub(super) use reveal::{HeightReveals, RevealFrame};
use swap::SwapPulse;
pub(super) use swap::SwapWay;
use swap::sample_swap;

#[cfg(test)]
pub(in crate::app) use stage::RISE;
use stage::{Pending, Rise};
pub(in crate::app) use stage::{RiseLook, RiseSample};

/// The reduced-motion fade every menu enter falls back to.
pub(super) const MENU_FADE: Duration = Duration::from_millis(150);
/// The critically damped 0.3 s spring every popover content enter shares.
pub(super) const POPOVER_SPRING: gpui_kit::SpringConfig = {
    let omega = std::f32::consts::TAU / 0.30;
    gpui_kit::SpringConfig::new(omega * omega, 2. * omega, 1.)
};
pub(super) const MENU_SLIDE: gpui_kit::Pixels = px(-4.);
/// The route menu enters 6 px above its resting place.
pub(super) const ROUTE_SLIDE: gpui_kit::Pixels = px(-6.);
pub(super) const CALLOUT: Duration = Duration::from_millis(150);
pub(super) const VIEW: Duration = Duration::from_millis(160);
pub(super) const REVEAL: Duration = Duration::from_millis(180);
pub(super) const ARRIVAL: Duration = Duration::from_millis(200);
pub(super) const SAVED: Duration = Duration::from_millis(200);
pub(super) const MARK: Duration = Duration::from_millis(240);

/// A move request the controller has not answered within this long is forgotten.
pub(super) const SHIFT_WAIT: Duration = Duration::from_secs(2);
pub(super) const MARK_PEAK: f32 = 0.16;
pub(super) const VIEW_SLIDE: f32 = 12.0;

/// The critically damped spring both entrances share: 0 to 1 with the given
/// response, x(t) = 1 - (1 + ωt)e^(-ωt), no overshoot.
pub(super) fn spring_progress(elapsed: Duration, response: f32) -> f32 {
    let omega = std::f32::consts::TAU / response;
    let t = elapsed.as_secs_f32();
    1.0 - (1.0 + omega * t) * (-omega * t).exp()
}

/// Springs settle only once their length has passed and the remaining distance is
/// below one part in a thousand.
pub(super) const SPRING_EPSILON: f32 = 0.001;

pub(super) fn spring_settled(elapsed: Duration, length: Duration, progress: f32) -> bool {
    elapsed >= length && (1.0 - progress) < SPRING_EPSILON
}

/// The edge the incoming surface enters from: Settings arrives from the right,
/// the player returns from the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Direction {
    Right,
    Left,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pulse {
    pub(super) started: Instant,
}

impl Pulse {
    /// `None` once the pulse has finished.
    pub(super) fn progress(self, now: Instant, length: Duration) -> Option<f32> {
        let elapsed = now.saturating_duration_since(self.started);
        (elapsed < length).then(|| elapsed.as_secs_f32() / length.as_secs_f32())
    }
}

#[cfg(test)]
pub(super) use status::STATUS;

#[derive(Default)]
pub(super) struct Motion {
    arrival: Option<(u64, Pulse)>,
    mark: Option<(u64, Pulse)>,
    saved: Option<(String, Pulse)>,
    error: Option<Pulse>,
    notice: Option<Pulse>,
    view: Option<(Direction, Pulse)>,
    swap: Option<SwapPulse>,
    status: Option<Pulse>,
    pulse: PlayingPulse,
    /// The entry the user asked to move, its position then, and when.
    shift: Option<(u64, usize, Instant)>,
    /// The confirmed listener count, and the digits it is replacing.
    listeners: Option<(Option<u32>, Pulse)>,
    /// The front row that left the queue, awaiting its confirming snapshot.
    pending: Option<Pending>,
    /// The confirmed track whose title rises into the stage title slot.
    rise: Option<Rise>,
    /// The queue list closing the gap behind the risen row.
    gap: Option<Pulse>,
}

impl Motion {
    /// Called with every controller snapshot, before it replaces the previous one.
    pub(super) fn observe(&mut self, previous: &State, next: &State, now: Instant) {
        let playing = |state: &State| state.visible_track().is_some();
        if playing(next) && !(playing(previous) && previous.track_id == next.track_id) {
            self.arrival = Some((next.track_id, Pulse { started: now }));
        } else if !playing(next) || self.arrival.is_some_and(|(key, _)| key != next.track_id) {
            self.arrival = None;
        }
        if let Some((id, position, asked)) = self.shift {
            if now.saturating_duration_since(asked) >= SHIFT_WAIT {
                self.shift = None;
            } else {
                match next.queue.iter().position(|item| item.id == id) {
                    Some(now_at) if now_at != position => {
                        self.mark = Some((id, Pulse { started: now }));
                        self.shift = None;
                    }
                    Some(_) => {}
                    None => self.shift = None,
                }
            }
        }
        if let Some((key, _)) = self.mark
            && !next.queue.iter().any(|item| item.id == key)
        {
            self.mark = None;
        }
        self.pulse.observe(previous, next, now);
        let pausing = matches!(
            (previous.phase, next.phase),
            (Phase::Playing, Phase::Paused)
        );
        let resuming = matches!(
            (previous.phase, next.phase),
            (Phase::Paused, Phase::Playing)
        );
        if previous.track_id == next.track_id && (pausing || resuming) {
            self.swap = Some(SwapPulse {
                track_id: next.track_id,
                way: if pausing {
                    SwapWay::Pausing
                } else {
                    SwapWay::Resuming
                },
                pulse: Pulse { started: now },
            });
        }
        listeners::observe(&mut self.listeners, previous.listeners, next.listeners, now);
        stage::observe(
            &mut self.pending,
            &mut self.rise,
            &mut self.gap,
            previous,
            next,
            now,
        );
    }

    pub(super) fn added(&mut self, entry: u64, now: Instant) {
        self.mark = Some((entry, Pulse { started: now }));
    }

    /// Only a snapshot that shows `entry` away from `position` produces a mark.
    pub(super) fn asked_to_move(&mut self, entry: u64, position: usize, now: Instant) {
        self.shift = Some((entry, position, now));
    }

    pub(super) fn saved(&mut self, url: String, now: Instant) {
        self.saved = Some((url, Pulse { started: now }));
    }

    pub(super) fn error_shown(&mut self, now: Instant) {
        self.error = Some(Pulse { started: now });
    }

    pub(super) fn notice_shown(&mut self, now: Instant) {
        self.notice = Some(Pulse { started: now });
    }

    pub(super) fn view_entered(&mut self, direction: Direction, now: Instant) {
        self.view = Some((direction, Pulse { started: now }));
    }

    pub(super) fn status_shown(&mut self, now: Instant) {
        self.status = Some(Pulse { started: now });
    }

    /// Samples the clock and asks for the next frame only while a pulse runs.
    pub(super) fn frame(&mut self, window: &Window, cx: &App) -> Frame {
        if cx.reduce_motion() {
            // Reduced motion keeps the plain fades: the capsule and the title
            // crossfade; nothing else moves, and the gap closes without a pulse.
            let now = cx.background_executor().now();
            let fading = sample(&mut self.status, now, CALLOUT);
            let crossfade = stage::sample_crossfade(&mut self.rise, now);
            *self = Self {
                status: self.status,
                rise: self.rise.clone(),
                pending: self.pending.clone(),
                ..Self::default()
            };
            let frame = Frame {
                status: fading.map(status::fade),
                rise: crossfade,
                ..Frame::default()
            };
            if frame != Frame::default() {
                window.request_animation_frame();
            }
            return frame;
        }
        let now = cx.background_executor().now();
        let saved = self.saved.as_ref().and_then(|(url, pulse)| {
            pulse
                .progress(now, SAVED)
                .map(|progress| (url.clone(), progress))
        });
        if saved.is_none() {
            self.saved = None;
        }
        let compact = crate::app::fmt::compact(window);
        let frame = Frame {
            arrival: sample_keyed(&mut self.arrival, now, ARRIVAL),
            mark: sample_keyed(&mut self.mark, now, MARK),
            saved,
            error: sample(&mut self.error, now, CALLOUT),
            notice: sample(&mut self.notice, now, CALLOUT),
            view: sample_keyed(&mut self.view, now, VIEW),
            pulse: self.pulse.sample(now),
            swap: sample_swap(&mut self.swap, now),
            listeners: listeners::sample(&mut self.listeners, now),
            status: status::sample_enter(&mut self.status, now),
            rise: stage::sample_rise(&mut self.rise, now, compact),
            gap: stage::sample_gap(&mut self.gap, now, stage::gap_height(compact)),
        };
        if frame != Frame::default() {
            window.request_animation_frame();
        }
        frame
    }
}

fn sample_keyed<K: Copy>(
    slot: &mut Option<(K, Pulse)>,
    now: Instant,
    length: Duration,
) -> Option<(K, f32)> {
    let (key, pulse) = (*slot)?;
    let progress = pulse.progress(now, length);
    if progress.is_none() {
        *slot = None;
    }
    progress.map(|progress| (key, progress))
}

fn sample(slot: &mut Option<Pulse>, now: Instant, length: Duration) -> Option<f32> {
    let pulse = (*slot)?;
    let progress = pulse.progress(now, length);
    if progress.is_none() {
        *slot = None;
    }
    progress
}

impl PlayerApp {
    /// A `settings_open` flip since the last render starts the incoming
    /// surface's pulse here, so no toggle site needs its own animation call;
    /// the first render only records.
    pub(super) fn motion_frame(&mut self, window: &Window, cx: &Context<Self>) -> Frame {
        if self
            .shown_view
            .is_some_and(|previous| previous != self.settings_open)
        {
            let direction = if self.settings_open {
                Direction::Right
            } else {
                Direction::Left
            };
            self.motion
                .view_entered(direction, cx.background_executor().now());
        }
        self.shown_view = Some(self.settings_open);
        let status = self.composer_status_key(cx);
        if status != self.shown_status {
            if status.is_some() {
                self.motion.status_shown(cx.background_executor().now());
            }
            self.shown_status = status;
        }
        self.sample_reveals(window, cx);
        self.motion.frame(window, cx)
    }

    pub(super) fn entering_surface(&self, root: Div) -> Div {
        match self.frame.view_shift() {
            Some((opacity, shift)) => root.opacity(opacity).left(px(shift)),
            None => root,
        }
    }

    pub(super) fn observe_callouts(&mut self, next: &State, now: Instant) {
        let error = displayed_error(next);
        if error != self.shown_error {
            if error.is_some() {
                self.motion.error_shown(now);
            }
            self.shown_error = error;
        }
        let notice = next.notice.clone();
        if notice != self.shown_notice {
            if notice.is_some() {
                self.motion.notice_shown(now);
            }
            self.shown_notice = notice;
        }
    }
}

pub(super) fn displayed_error(state: &State) -> Option<String> {
    if let Some(error) = &state.error {
        return Some(error.clone());
    }
    match &state.seek {
        crate::player::SeekStatus::Failed(message) => Some(message.clone()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::base::animation::ease_out_cubic;

    fn at(start: Instant, millis: u64) -> Instant {
        start + Duration::from_millis(millis)
    }

    #[test]
    fn pulses_finish_and_never_overshoot() {
        let start = Instant::now();
        let pulse = Pulse { started: start };
        assert_eq!(pulse.progress(start, ARRIVAL), Some(0.0));
        assert!(
            pulse
                .progress(at(start, 100), ARRIVAL)
                .is_some_and(|p| p > 0.0 && p < 1.0)
        );
        assert_eq!(pulse.progress(at(start, 200), ARRIVAL), None);
        let samples = [0.0_f32, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0];
        assert!(
            samples
                .iter()
                .all(|&t| (0.0..=1.0).contains(&ease_out_cubic(t)))
        );
        assert!(
            samples
                .windows(2)
                .all(|pair| ease_out_cubic(pair[0]) < ease_out_cubic(pair[1])),
            "monotonic: no overshoot or bounce"
        );
    }
}
