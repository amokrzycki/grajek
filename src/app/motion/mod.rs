//! Controller-confirmed colour pulses. The clock lives on the window, not in element
//! state: GPUI drops element state when a virtualized row scrolls away or Settings
//! replaces the player, so element-keyed one-shots would replay on return. Frames are
//! requested only while a pulse runs; reduced motion jumps straight to the resting
//! values and requests nothing.
use std::time::{Duration, Instant};

use gpui_kit::base::animation::{Lerp, ease_out_cubic};
use gpui_kit::{App, Context, Div, Hsla, Styled, Window, px};

mod pulse;
mod reveal;
mod status;
mod swap;

use super::PlayerApp;
use crate::player::{Phase, State};

use pulse::PlayingPulse;
pub(super) use pulse::{DotSample, REST_SIZE};
pub(super) use reveal::{HeightReveals, RevealFrame};
use swap::SwapPulse;
use swap::sample_swap;
use swap::spring_scale;
pub(super) use swap::{SwapSample, SwapWay};

pub(super) const MENU_ENTER: Duration = Duration::from_millis(120);
/// Reduced-motion stand-in for `ROUTE_SPRING`.
pub(super) const ROUTE_FADE: Duration = Duration::from_millis(150);
pub(super) const ROUTE_SPRING: gpui_kit::SpringConfig = {
    let omega = std::f32::consts::TAU / 0.30;
    gpui_kit::SpringConfig::new(omega * omega, 2. * omega, 1.)
};
pub(super) const ROUTE_SLIDE: gpui_kit::Pixels = px(-6.);
pub(super) const CALLOUT: Duration = Duration::from_millis(150);
pub(super) const LISTENERS: Duration = Duration::from_millis(150);
pub(super) const VIEW: Duration = Duration::from_millis(160);
pub(super) const REVEAL: Duration = Duration::from_millis(180);
pub(super) const ARRIVAL: Duration = Duration::from_millis(200);
pub(super) const SAVED: Duration = Duration::from_millis(200);
pub(super) const MARK: Duration = Duration::from_millis(240);

/// A move request the controller has not answered within this long is forgotten.
pub(super) const SHIFT_WAIT: Duration = Duration::from_secs(2);
const MARK_PEAK: f32 = 0.16;
const VIEW_SLIDE: f32 = 12.0;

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

/// The listener count fading in over the digits it replaced.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Crossfade {
    pub(super) from: Option<u32>,
    pub(super) progress: f32,
}

#[cfg(test)]
pub(super) use status::STATUS;
/// The composer's status capsule entrance: opacity and vertical offset.
pub(super) use status::StatusEnter;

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
    pub(super) pulse: Option<DotSample>,
    pub(super) swap: Option<SwapSample>,
    pub(super) listeners: Option<Crossfade>,
    pub(super) status: Option<StatusEnter>,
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

    pub(super) fn saved_scale(&self, url: &str) -> f32 {
        match &self.saved {
            Some((key, progress)) if key == url => spring_scale(SAVED.mul_f32(*progress)),
            _ => 1.,
        }
    }

    pub(super) fn error_fade(&self) -> Option<f32> {
        self.error.map(ease_out_cubic)
    }

    /// The confirmed-status capsule's entrance, `None` at rest.
    pub(super) fn status_enter(&self) -> Option<StatusEnter> {
        self.status
    }

    pub(super) fn notice_fade(&self) -> Option<f32> {
        self.notice.map(ease_out_cubic)
    }

    pub(super) fn listeners(&self) -> Option<Crossfade> {
        self.listeners.map(|crossfade| Crossfade {
            progress: ease_out_cubic(crossfade.progress),
            ..crossfade
        })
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
    swap: Option<SwapPulse>,
    status: Option<Pulse>,
    pulse: PlayingPulse,
    /// The entry the user asked to move, its position then, and when.
    shift: Option<(u64, usize, Instant)>,
    /// The confirmed listener count, and the digits it is replacing.
    listeners: Option<(Option<u32>, Pulse)>,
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
        if previous.listeners != next.listeners {
            self.listeners = next
                .listeners
                .map(|_| (previous.listeners, Pulse { started: now }));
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

    pub(super) fn status_shown(&mut self, now: Instant) {
        self.status = Some(Pulse { started: now });
    }

    /// Samples the clock and asks for the next frame only while a pulse runs.
    pub(super) fn frame(&mut self, window: &Window, cx: &App) -> Frame {
        if cx.reduce_motion() {
            // Reduced motion keeps the capsule's plain 150 ms fade; nothing else moves.
            let now = cx.background_executor().now();
            let fading = sample(&mut self.status, now, CALLOUT);
            *self = Self {
                status: self.status,
                ..Self::default()
            };
            let frame = Frame {
                status: fading.map(status::fade),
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
        let frame = Frame {
            arrival: sample_keyed(&mut self.arrival, now, ARRIVAL),
            mark: sample_keyed(&mut self.mark, now, MARK),
            saved,
            error: sample(&mut self.error, now, CALLOUT),
            notice: sample(&mut self.notice, now, CALLOUT),
            view: sample_keyed(&mut self.view, now, VIEW),
            pulse: self.pulse.sample(now),
            swap: sample_swap(&mut self.swap, now),
            listeners: sample_keyed(&mut self.listeners, now, LISTENERS)
                .map(|(from, progress)| Crossfade { from, progress }),
            status: status::sample_enter(&mut self.status, now),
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

/// The capsule entrance: a critically damped spring with a 0.25 s response slides
/// 4 px up while fading in, sampled until it settles.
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
    fn the_saved_scale_springs_only_for_the_confirmed_url() {
        let frame = Frame {
            saved: Some(("https://youtu.be/a".into(), 0.0)),
            ..Frame::default()
        };
        assert_eq!(frame.saved_scale("https://youtu.be/a"), 0.8);
        assert_eq!(frame.saved_scale("https://youtu.be/b"), 1.);
        assert_eq!(Frame::default().saved_scale("https://youtu.be/a"), 1.);
    }

    #[test]
    fn only_a_new_confirmed_count_starts_a_crossfade() {
        let start = Instant::now();
        let mut motion = Motion::default();
        let quiet = State::default();
        let counted = State {
            listeners: Some(4),
            ..State::default()
        };
        motion.observe(&quiet, &counted, start);
        assert_eq!(motion.listeners, Some((None, Pulse { started: start })));
        motion.observe(&counted, &counted, at(start, 50));
        assert_eq!(
            motion.listeners,
            Some((None, Pulse { started: start })),
            "an unchanged count keeps its running crossfade"
        );
        let mut changed = counted.clone();
        changed.listeners = Some(3);
        motion.observe(&counted, &changed, at(start, 80));
        assert_eq!(
            motion.listeners,
            Some((
                Some(4),
                Pulse {
                    started: at(start, 80)
                }
            ))
        );
        motion.observe(&changed, &quiet, at(start, 90));
        assert_eq!(motion.listeners, None, "a hidden count has nothing to fade");
        let frame = Frame {
            listeners: Some(Crossfade {
                from: Some(4),
                progress: 0.5,
            }),
            ..Frame::default()
        };
        assert_eq!(
            frame.listeners(),
            Some(Crossfade {
                from: Some(4),
                progress: ease_out_cubic(0.5)
            })
        );
        assert_eq!(Frame::default().listeners(), None);
    }
}
