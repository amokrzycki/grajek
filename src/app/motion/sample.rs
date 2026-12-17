use std::time::{Duration, Instant};

use gpui_kit::base::animation::ease_out_cubic;

use super::{DimTravel, Pulse, SAVED_RESPONSE, SAVED_SETTLE, spring_progress, spring_settled};

pub(super) fn sample_keyed<K: Copy>(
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
pub(super) fn sample_spring_keyed<K: Copy>(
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

pub(super) fn sample_saved(
    slot: &mut Option<(String, Pulse)>,
    now: Instant,
) -> Option<(String, f32)> {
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
/// Each travel moves from the opacity it started at to the way's target and
/// settles into the caller's static dim, so the slot empties once it ends.
pub(super) fn sample_dim(
    slot: &mut Option<DimTravel>,
    now: Instant,
    response: f32,
    settle: Duration,
    reduced: bool,
) -> Option<f32> {
    let travel = (*slot)?;
    let progress = if reduced {
        let Some(progress) = travel.pulse.progress(now, settle) else {
            *slot = None;
            return None;
        };
        ease_out_cubic(progress)
    } else {
        let elapsed = now.saturating_duration_since(travel.pulse.started);
        let progress = spring_progress(elapsed, response);
        if spring_settled(elapsed, settle, progress) {
            *slot = None;
            return None;
        }
        progress
    };
    let value = travel.start + (travel.way.target() - travel.start) * progress;
    if let Some(travel) = slot.as_mut() {
        travel.shown = value;
    }
    Some(value)
}

pub(super) fn sample(slot: &mut Option<Pulse>, now: Instant, length: Duration) -> Option<f32> {
    let pulse = (*slot)?;
    let progress = pulse.progress(now, length);
    if progress.is_none() {
        *slot = None;
    }
    progress
}
