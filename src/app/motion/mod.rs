//! Controller-confirmed colour pulses. The clock lives on the window, not in element
//! state: GPUI drops element state when a virtualized row scrolls away or Settings
//! replaces the player, so element-keyed one-shots would replay on return. Frames are
//! requested only while a pulse runs; reduced motion jumps straight to the resting
//! values and requests nothing.
use std::time::{Duration, Instant};

use gpui_kit::base::animation::{Lerp, ease_out_cubic};
use gpui_kit::{App, Context, Div, Hsla, Pixels, Styled, Window, px};

mod pulse;
mod reveal;

use super::PlayerApp;
use crate::player::{Phase, State};

use pulse::PlayingPulse;
pub(super) use pulse::REST_SIZE;
pub(super) use reveal::{HeightReveals, RevealFrame};

pub(super) const MENU_ENTER: Duration = Duration::from_millis(120);
pub(super) const CALLOUT: Duration = Duration::from_millis(150);
pub(super) const VIEW: Duration = Duration::from_millis(160);
pub(super) const REVEAL: Duration = Duration::from_millis(180);
pub(super) const ARRIVAL: Duration = Duration::from_millis(200);
pub(super) const SAVED: Duration = Duration::from_millis(200);
pub(super) const MARK: Duration = Duration::from_millis(240);
/// The title and slider colours travel this far on a confirmed Pause/Resume.
pub(super) const SWAP: Duration = Duration::from_millis(200);

/// A move request the controller has not answered within this long is forgotten.
pub(super) const SHIFT_WAIT: Duration = Duration::from_secs(2);
const MARK_PEAK: f32 = 0.16;
const VIEW_SLIDE: f32 = 12.0;
/// The accent icon's swap spring: 0.8 to 1, response 0.25 s, no overshoot.
const SWAP_RESPONSE: f32 = 0.25;
const SWAP_FROM_SCALE: f32 = 0.8;
const SPRING_EPSILON: f32 = 0.001;

/// The edge the incoming surface enters from: Settings arrives from the right,
/// the player returns from the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Direction {
    Right,
    Left,
}

#[derive(Clone, Copy)]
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

/// The direction of a confirmed Pause/Resume of the same track.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SwapWay {
    Pausing,
    Resuming,
}

/// The confirmed Pause/Resume of one track: the accent icon springs to its new
/// glyph while the title and slider colours travel between their rests.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct SwapSample {
    pub(super) track_id: u64,
    pub(super) way: SwapWay,
    /// The accent icon's scale, 0.8 to 1.
    pub(super) scale: f32,
    /// The colour progress between the rests, eased 0 to 1.
    pub(super) color: f32,
}

/// What this frame should look like. `Default` is the resting presentation.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Frame {
    arrival: Option<(u64, f32)>,
    mark: Option<(u64, f32)>,
    saved: Option<(String, f32)>,
    error: Option<f32>,
    notice: Option<f32>,
    view: Option<(Direction, f32)>,
    /// The Playing dot while it pulses: opacity and size.
    pub(super) pulse: Option<(f32, Pixels)>,
    pub(super) swap: Option<SwapSample>,
}

impl Frame {
    pub(super) fn settle(&self, track_id: u64, from: Hsla, rest: Hsla) -> Hsla {
        match self.arrival {
            Some((key, progress)) if key == track_id => from.lerp(&rest, ease_out_cubic(progress)),
            _ => rest,
        }
    }

    /// The wash for a queue entry: brass fading to nothing, `None` at rest.
    pub(super) fn wash(&self, entry: u64, brass: Hsla) -> Option<Hsla> {
        match self.mark {
            Some((key, progress)) if key == entry => {
                Some(brass.opacity(MARK_PEAK * (1.0 - ease_out_cubic(progress))))
            }
            _ => None,
        }
    }

    pub(super) fn saved(&self, url: &str, from: Hsla, rest: Hsla) -> Hsla {
        match &self.saved {
            Some((key, progress)) if key == url => from.lerp(&rest, ease_out_cubic(*progress)),
            _ => rest,
        }
    }

    /// The colour between the Playing and Paused rests while `track_id`'s
    /// confirmed Pause/Resume travels.
    pub(super) fn swap_color(&self, track_id: u64, playing: Hsla, paused: Hsla) -> Option<Hsla> {
        let swap = self.swap?;
        if swap.track_id != track_id {
            return None;
        }
        match swap.way {
            SwapWay::Pausing => Some(playing.lerp(&paused, swap.color)),
            SwapWay::Resuming => Some(paused.lerp(&playing, swap.color)),
        }
    }

    pub(super) fn error_fade(&self) -> Option<f32> {
        self.error.map(ease_out_cubic)
    }

    pub(super) fn notice_fade(&self) -> Option<f32> {
        self.notice.map(ease_out_cubic)
    }

    #[cfg(test)]
    pub(super) fn view(&self) -> Option<(Direction, f32)> {
        self.view
    }

    /// Opacity and horizontal offset (px) for the incoming surface root.
    pub(super) fn view_shift(&self) -> Option<(f32, f32)> {
        self.view.map(|(direction, progress)| {
            let eased = ease_out_cubic(progress);
            let slide = match direction {
                Direction::Right => VIEW_SLIDE,
                Direction::Left => -VIEW_SLIDE,
            };
            (eased, slide * (1.0 - eased))
        })
    }
}

#[derive(Default)]
pub(super) struct Motion {
    arrival: Option<(u64, Pulse)>,
    mark: Option<(u64, Pulse)>,
    saved: Option<(String, Pulse)>,
    error: Option<Pulse>,
    notice: Option<Pulse>,
    view: Option<(Direction, Pulse)>,
    swap: Option<(u64, SwapWay, Pulse)>,
    pulse: PlayingPulse,
    /// The entry the user asked to move, its position then, and when.
    shift: Option<(u64, usize, Instant)>,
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
        if previous.track_id == next.track_id {
            match (previous.phase, next.phase) {
                (Phase::Playing, Phase::Paused) => {
                    self.swap = Some((next.track_id, SwapWay::Pausing, Pulse { started: now }));
                }
                (Phase::Paused, Phase::Playing) => {
                    self.swap = Some((next.track_id, SwapWay::Resuming, Pulse { started: now }));
                }
                _ => {}
            }
        }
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

    /// Samples the clock and asks for the next frame only while a pulse runs.
    pub(super) fn frame(&mut self, window: &Window, cx: &App) -> Frame {
        if cx.reduce_motion() {
            *self = Self::default();
            return Frame::default();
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
        let frame = Frame {
            arrival: sample_keyed(&mut self.arrival, now, ARRIVAL),
            mark: sample_keyed(&mut self.mark, now, MARK),
            saved,
            error: sample(&mut self.error, now, CALLOUT),
            notice: sample(&mut self.notice, now, CALLOUT),
            view: sample_keyed(&mut self.view, now, VIEW),
            pulse: self.pulse.sample(now),
            swap: sample_swap(&mut self.swap, now),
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

/// Samples the icon spring and the colour progress of a confirmed Pause/Resume.
fn sample_swap(slot: &mut Option<(u64, SwapWay, Pulse)>, now: Instant) -> Option<SwapSample> {
    let (track_id, way, pulse) = (*slot)?;
    let elapsed = now.saturating_duration_since(pulse.started);
    // Critically damped spring: x(t) = 1 - (1 - x0)(1 + ωt)e^(-ωt).
    let omega = std::f32::consts::TAU / SWAP_RESPONSE;
    let step = omega * elapsed.as_secs_f32();
    let remaining = (1. - SWAP_FROM_SCALE) * (1. + step) * (-step).exp();
    if elapsed >= SWAP && remaining < SPRING_EPSILON {
        *slot = None;
        return None;
    }
    Some(SwapSample {
        track_id,
        way,
        scale: 1. - remaining,
        color: ease_out_cubic((elapsed.as_secs_f32() / SWAP.as_secs_f32()).min(1.)),
    })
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

    #[test]
    fn settle_applies_only_to_the_arriving_track() {
        let from = gpui_kit::hsla(0.0, 0.0, 0.2, 1.0);
        let rest = gpui_kit::hsla(0.0, 0.0, 0.9, 1.0);
        let frame = Frame {
            arrival: Some((7, 0.0)),
            ..Frame::default()
        };
        assert_eq!(frame.settle(7, from, rest), from);
        assert_eq!(frame.settle(8, from, rest), rest, "another track rests");
        assert_eq!(Frame::default().settle(7, from, rest), rest);
    }

    #[test]
    fn wash_fades_to_nothing_for_one_entry_only() {
        let brass = gpui_kit::hsla(0.1, 0.5, 0.7, 1.0);
        let frame = Frame {
            mark: Some((3, 0.0)),
            ..Frame::default()
        };
        assert!(frame.wash(3, brass).is_some_and(|wash| wash.a > 0.1));
        assert!(frame.wash(4, brass).is_none());
        let late = Frame {
            mark: Some((3, 0.999)),
            ..Frame::default()
        };
        assert!(late.wash(3, brass).is_some_and(|wash| wash.a < 0.01));
    }

    #[test]
    fn saved_settles_only_for_the_confirmed_url() {
        let from = gpui_kit::hsla(0.0, 0.0, 0.2, 1.0);
        let rest = gpui_kit::hsla(0.0, 0.0, 0.9, 1.0);
        let frame = Frame {
            saved: Some(("https://youtu.be/a".into(), 0.0)),
            ..Frame::default()
        };
        assert_eq!(frame.saved("https://youtu.be/a", from, rest), from);
        assert_eq!(frame.saved("https://youtu.be/b", from, rest), rest);
    }

    #[test]
    fn the_swap_springs_the_icon_without_overshoot_and_settles() {
        let start = Instant::now();
        let mut slot = Some((7, SwapWay::Pausing, Pulse { started: start }));
        assert_eq!(
            sample_swap(&mut slot, start).map(|sample| (sample.scale, sample.color)),
            Some((SWAP_FROM_SCALE, 0.0)),
            "the swap starts at 0.8"
        );
        let mut previous = SWAP_FROM_SCALE;
        let mut settled = None;
        for millis in [50, 100, 150, 200, 250, 300, 350, 400] {
            let Some(sample) = sample_swap(&mut slot, at(start, millis)) else {
                settled = Some(millis);
                break;
            };
            assert!(
                sample.scale > previous && sample.scale <= 1.0,
                "monotonic toward 1, never overshooting, at {millis} ms"
            );
            assert!(
                (0.0..=1.0).contains(&sample.color),
                "the colour progress stays in range at {millis} ms"
            );
            previous = sample.scale;
        }
        assert!(settled.is_some(), "the swap settles and requests no frame");
        assert!(
            sample_swap(&mut slot, at(start, 10_000)).is_none(),
            "a settled swap stays settled"
        );
    }

    #[test]
    fn the_swap_colour_travels_only_for_its_own_track() {
        let playing = gpui_kit::hsla(0.0, 0.0, 0.9, 1.0);
        let paused = gpui_kit::hsla(0.0, 0.0, 0.2, 1.0);
        let frame = Frame {
            swap: Some(SwapSample {
                track_id: 7,
                way: SwapWay::Pausing,
                scale: 0.9,
                color: 0.5,
            }),
            ..Frame::default()
        };
        let mid = frame.swap_color(7, playing, paused).map(|colour| colour.l);
        assert!(
            mid.is_some_and(|lightness| (lightness - 0.55).abs() < 0.001),
            "half way between rests"
        );
        assert!(frame.swap_color(8, playing, paused).is_none());
        assert!(Frame::default().swap_color(7, playing, paused).is_none());
    }
}
