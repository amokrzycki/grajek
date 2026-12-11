use std::time::{Duration, Instant};

use gpui_kit::base::animation::ease_out_cubic;

use super::{DimWay, Pulse, SAVED_RESPONSE, SAVED_SETTLE, spring_progress, spring_settled};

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
/// Covering travels from clear to the dim rest, revealing back; each settles
/// into the caller's static dim, so the slot empties once the travel ends.
pub(super) fn sample_dim(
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

pub(super) fn sample(slot: &mut Option<Pulse>, now: Instant, length: Duration) -> Option<f32> {
    let pulse = (*slot)?;
    let progress = pulse.progress(now, length);
    if progress.is_none() {
        *slot = None;
    }
    progress
}
