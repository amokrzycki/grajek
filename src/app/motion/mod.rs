//! Controller-confirmed colour pulses. The clock lives on the window, not in element
//! state: GPUI drops element state when a virtualized row scrolls away or Settings
//! replaces the player, so element-keyed one-shots would replay on return. Frames are
//! requested only while a pulse runs; reduced motion jumps straight to the resting
//! values and requests nothing.
use std::time::{Duration, Instant};

use gpui_kit::base::animation::ease_out_cubic;
use gpui_kit::{App, Context, Div, Styled, Window, px};

mod frame;
mod listeners;
mod pulse;
mod reveal;
mod stage;
mod status;
mod swap;

use super::PlayerApp;
use super::Popup;
use crate::player::{Phase, State};

pub(super) use frame::Frame;
pub(in crate::app) use frame::ViewEnter;
use pulse::PlayingPulse;
pub(super) use pulse::{DotSample, REST_SIZE};
pub(super) use reveal::{HeightReveals, RevealFrame};
use swap::SwapPulse;
pub(super) use swap::SwapWay;
use swap::sample_swap;

#[cfg(test)]
pub(in crate::app) use stage::RISE;
pub(in crate::app) use stage::RiseLook;
pub(in crate::app) use stage::bounds_probe;
use stage::{Painted, Stage};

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
/// The view spring's settle window: by this long the spring is within its epsilon.
pub(super) const VIEW_SETTLE: Duration = Duration::from_millis(600);
pub(super) const REVEAL: Duration = Duration::from_millis(180);
/// The save spring's settle window: by this long the spring is within its epsilon.
pub(super) const SAVED_SETTLE: Duration = Duration::from_millis(400);
pub(super) const MARK: Duration = Duration::from_millis(240);
/// The arrival colour settle rides M1's 0.35 s spring.
const ARRIVAL_RESPONSE: f32 = 0.35;
/// The save heart's spring response.
const SAVED_RESPONSE: f32 = 0.25;
/// The settings/player slide's spring response.
const VIEW_RESPONSE: f32 = 0.30;

/// A move request the controller has not answered within this long is forgotten.
pub(super) const SHIFT_WAIT: Duration = Duration::from_secs(2);
pub(super) const MARK_PEAK: f32 = 0.16;
pub(super) const VIEW_SLIDE: f32 = 12.0;

/// A critically damped spring from 0 to 1 with the given response:
/// x(t) = 1 - (1 + ωt)e^(-ωt), no overshoot.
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

/// What the route menu does to the stage and composer's dim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DimWay {
    /// Covering while the menu opens.
    Covering,
    /// Revealing while it closes.
    Revealing,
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
    /// The menu content's reduced-motion fade, started when a popup opens.
    menu: Option<Pulse>,
    /// The route menu's cover or reveal of the stage and composer.
    dim: Option<(DimWay, Pulse)>,
    swap: Option<SwapPulse>,
    status: Option<Pulse>,
    pulse: PlayingPulse,
    /// The entry the user asked to move, its position then, and when.
    shift: Option<(u64, usize, Instant)>,
    /// The confirmed listener count, and the digits it is replacing.
    listeners: Option<(Option<u32>, Pulse)>,
    /// The rise of a confirmed track into the stage title slot, the gap the
    /// queue list closes behind it, and the row awaiting its confirmation.
    stage: Stage,
    /// The bounds the prepaints record for the flight.
    pub(super) painted: Painted,
}

impl Motion {
    /// The gap the queue list still holds open while a start has not confirmed.
    pub(super) fn queue_gap(&self) -> Option<f32> {
        self.stage.held_offset()
    }

    /// Called with every controller snapshot, before it replaces the previous one.
    pub(super) fn observe(
        &mut self,
        previous: &State,
        next: &State,
        now: Instant,
        compact: bool,
        remembered: Option<&crate::media::TrackInfo>,
    ) {
        if stage::confirmed(previous, next) {
            self.arrival = Some((next.track_id, Pulse { started: now }));
        } else if next.visible_track().is_none()
            || self.arrival.is_some_and(|(key, _)| key != next.track_id)
        {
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
        self.stage
            .observe(previous, next, now, &self.painted, compact, remembered);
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

    /// A popup opened; its content fades under reduced motion.
    pub(super) fn menu_shown(&mut self, now: Instant) {
        self.menu = Some(Pulse { started: now });
    }

    /// The route menu opened or closed: the dim travels to or from its rest.
    pub(super) fn dim_travel(&mut self, covering: bool, now: Instant) {
        self.dim = Some((
            if covering {
                DimWay::Covering
            } else {
                DimWay::Revealing
            },
            Pulse { started: now },
        ));
    }

    /// Samples the clock and asks for the next frame only while a pulse runs.
    pub(super) fn frame(&mut self, window: &Window, cx: &App) -> Frame {
        if cx.reduce_motion() {
            // Reduced motion keeps the plain fades: the capsule and the title
            // crossfade run on the clock, the stage and composer dim with the
            // route menu, and the menu content fades in. The list never
            // animates, so the queue's reserved gap closes at once; pending and
            // rise survive because the confirming snapshot still decides
            // whether anything fades at all.
            let now = cx.background_executor().now();
            let fading = sample(&mut self.status, now, CALLOUT);
            let crossfade = self.stage.sample_crossfade(now);
            self.stage.rest_gap();
            let view = sample_keyed(&mut self.view, now, MENU_FADE);
            let menu = sample(&mut self.menu, now, MENU_FADE);
            let dim = sample_dim(&mut self.dim, now, 0., MENU_FADE, true);
            *self = Self {
                status: self.status,
                view: self.view,
                menu: self.menu,
                dim: self.dim,
                stage: std::mem::take(&mut self.stage),
                painted: self.painted.clone(),
                ..Self::default()
            };
            let frame = Frame {
                status: fading.map(status::fade),
                rise: crossfade,
                view: view.map(|(_, progress)| ViewEnter::Fade(ease_out_cubic(progress))),
                menu: menu.map(ease_out_cubic),
                dim,
                ..Frame::default()
            };
            if frame != Frame::default() || self.stage.flight_pending() {
                window.request_animation_frame();
            }
            return frame;
        }
        let now = cx.background_executor().now();
        let frame = Frame {
            arrival: sample_spring_keyed(&mut self.arrival, now, ARRIVAL_RESPONSE, stage::RISE),
            mark: sample_keyed(&mut self.mark, now, MARK),
            saved: sample_saved(&mut self.saved, now),
            error: sample(&mut self.error, now, CALLOUT),
            notice: sample(&mut self.notice, now, CALLOUT),
            view: sample_spring_keyed(&mut self.view, now, VIEW_RESPONSE, VIEW_SETTLE).map(
                |(direction, progress)| ViewEnter::Slide {
                    direction,
                    progress,
                },
            ),
            menu: None,
            dim: sample_dim(&mut self.dim, now, VIEW_RESPONSE, VIEW_SETTLE, false),
            pulse: self.pulse.sample(now),
            swap: sample_swap(&mut self.swap, now),
            listeners: listeners::sample(&mut self.listeners, now),
            status: status::sample_enter(&mut self.status, now),
            rise: self.stage.sample_rise(&self.painted, now),
            gap: self.stage.sample_closing(now),
        };
        if frame != Frame::default() || self.stage.flight_pending() {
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

/// A keyed pulse whose progress is a critically damped spring instead of a
/// linear ramp; `length` is only the settle window's lower bound.
fn sample_spring_keyed<K: Copy>(
    slot: &mut Option<(K, Pulse)>,
    now: Instant,
    response: f32,
    length: Duration,
) -> Option<(K, f32)> {
    let (key, pulse) = (*slot)?;
    let elapsed = now.saturating_duration_since(pulse.started);
    let progress = spring_progress(elapsed, response);
    if spring_settled(elapsed, length, progress) {
        *slot = None;
        return None;
    }
    Some((key, progress))
}

fn sample_saved(slot: &mut Option<(String, Pulse)>, now: Instant) -> Option<(String, f32)> {
    let settled = slot.as_ref().is_some_and(|(_, pulse)| {
        let elapsed = now.saturating_duration_since(pulse.started);
        spring_settled(
            elapsed,
            SAVED_SETTLE,
            spring_progress(elapsed, SAVED_RESPONSE),
        )
    });
    if settled {
        *slot = None;
    }
    let (url, pulse) = slot.as_ref()?;
    let elapsed = now.saturating_duration_since(pulse.started);
    Some((url.clone(), spring_progress(elapsed, SAVED_RESPONSE)))
}

/// The dim of the stage and composer while the route menu covers or reveals.
/// Covering travels from clear to the dim rest, revealing back; each settles
/// into the caller's static dim, so the slot empties once the travel ends.
fn sample_dim(
    slot: &mut Option<(DimWay, Pulse)>,
    now: Instant,
    response: f32,
    settle: Duration,
    reduced: bool,
) -> Option<f32> {
    let (way, pulse) = (*slot)?;
    let rest = crate::style::DIM;
    let progress = if reduced {
        let progress = pulse.progress(now, settle)?;
        ease_out_cubic(progress)
    } else {
        let elapsed = now.saturating_duration_since(pulse.started);
        let progress = spring_progress(elapsed, response);
        if spring_settled(elapsed, settle, progress) {
            *slot = None;
            return None;
        }
        progress
    };
    Some(match way {
        DimWay::Covering => 1.0 - (1.0 - rest) * progress,
        DimWay::Revealing => rest + (1.0 - rest) * progress,
    })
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
        let now = cx.background_executor().now();
        let status = self.composer_status_key(cx);
        if status != self.shown_status {
            if status.is_some() {
                self.motion.status_shown(now);
            }
            self.shown_status = status;
        }
        let route_open = matches!(self.popup, Some(Popup::Route));
        let route_was = matches!(self.shown_popup, Some(Popup::Route));
        if route_open != route_was {
            self.motion.dim_travel(route_open, now);
        }
        if self.popup != self.shown_popup && self.popup.is_some() {
            self.motion.menu_shown(now);
        }
        self.shown_popup = self.popup.clone();
        self.sample_reveals(window, cx);
        self.motion.frame(window, cx)
    }

    /// The dim over the stage and composer: travelling while the route menu
    /// covers or reveals, the static rest while it stays open.
    pub(super) fn dimmed(&self) -> Option<f32> {
        self.frame
            .dim()
            .or_else(|| self.route_menu_open().then_some(crate::style::DIM))
    }

    pub(super) fn entering_surface(&self, root: Div) -> Div {
        match self.frame.view {
            Some(ViewEnter::Slide {
                direction,
                progress,
            }) => {
                let slide = match direction {
                    Direction::Right => VIEW_SLIDE,
                    Direction::Left => -VIEW_SLIDE,
                };
                root.opacity(progress).left(px(slide * (1.0 - progress)))
            }
            Some(ViewEnter::Fade(fade)) => root.opacity(fade),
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
        assert_eq!(pulse.progress(start, MARK), Some(0.0));
        assert!(
            pulse
                .progress(at(start, 100), MARK)
                .is_some_and(|p| p > 0.0 && p < 1.0)
        );
        assert_eq!(pulse.progress(at(start, 240), MARK), None);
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
