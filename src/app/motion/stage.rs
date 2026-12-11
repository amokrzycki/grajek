//! The rise of the first Up next row's title into the stage card's title slot,
//! the old title's fade and the queue list closing the gap behind the risen
//! row (movement M1). The confirming snapshot starts all three; the spring is
//! the critically damped 0.35 s one, no overshoot.
use std::time::{Duration, Instant};

use gpui_kit::SharedString;
use gpui_kit::base::animation::ease_out_cubic;

use super::{MENU_FADE, Pulse, spring_progress, spring_settled};
use crate::app::queue::next_row::{NEXT_ROW, NEXT_ROW_COMPACT};
use crate::player::State;

/// The rise's critically damped spring response.
const RESPONSE: f32 = 0.35;
/// The flight's settle window: the spring is within its epsilon by then.
pub(in crate::app) const RISE: Duration = Duration::from_millis(700);
/// shortcut: constants, not measurements of a scrolled list; a test pins the landing
const DISTANCE: f32 = 343.5;
const DISTANCE_COMPACT: f32 = 324.5;
/// The slide up from the slot when no Next row rose (Play now from the field).
const SLIDE: f32 = 12.;
/// The title slot's top edge in window coordinates, per window scale.
/// shortcut: measured constants; a test fails when the layout moves them
const SLOT_TOP: f32 = 100.;
const SLOT_TOP_COMPACT: f32 = 94.;
/// The stage card's inner padding, the title slot's horizontal inset.
const CARD_INSET: f32 = 32.;
const CARD_INSET_COMPACT: f32 = 28.;

/// The front row that left the queue, remembered until the snapshot confirms
/// the track it became, or shows it never played.
#[derive(Clone)]
pub(super) struct Pending {
    url: String,
    title: Option<SharedString>,
    /// The title the slot showed at the rotation: the track that was playing then.
    old: Option<SharedString>,
}

/// The confirmed track whose title travels into the stage title slot.
#[derive(Clone)]
pub(super) struct Rise {
    pub(super) track_id: u64,
    title: SharedString,
    /// The title the slot fades out while the new one arrives.
    old: Option<SharedString>,
    /// Whether the title flies from the risen row or only slides up from the slot.
    flew: bool,
    pulse: Pulse,
}

/// What the rise looks like this frame.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::app) struct RiseSample {
    pub(in crate::app) title: SharedString,
    pub(in crate::app) old: Option<SharedString>,
    pub(in crate::app) look: RiseLook,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::app) enum RiseLook {
    /// The title flies `offset` px below its slot; the slot fades the old title.
    Flight { offset: f32, old_opacity: f32 },
    /// Reduced motion: the slot crossfades to the new title over 150 ms.
    Crossfade { progress: f32 },
}

impl RiseSample {
    /// The flight's current top offset in window coordinates, `None` at rest
    /// and while the reduced-motion crossfade runs.
    pub(in crate::app) fn overlay_top(&self, compact: bool) -> Option<f32> {
        match self.look {
            RiseLook::Flight { offset, .. } => {
                Some(offset + if compact { SLOT_TOP_COMPACT } else { SLOT_TOP })
            }
            RiseLook::Crossfade { .. } => None,
        }
    }

    /// The overlay's horizontal inset from the window edges.
    pub(in crate::app) fn overlay_inset(compact: bool) -> f32 {
        if compact {
            CARD_INSET_COMPACT
        } else {
            CARD_INSET
        }
    }
}

/// Observes one snapshot pair: remembers a front row that leaves the queue,
/// closes the gap behind it, and starts the rise when the controller confirms
/// the new track in Playing.
pub(super) fn observe(
    pending: &mut Option<Pending>,
    rise: &mut Option<Rise>,
    gap: &mut Option<Pulse>,
    previous: &State,
    next: &State,
    now: Instant,
) {
    if let Some(front) = previous.queue.first()
        && !next.queue.iter().any(|item| item.id == front.id)
    {
        *gap = Some(Pulse { started: now });
        *pending = Some(Pending {
            url: front.url.clone(),
            title: front.title.clone().map(SharedString::from),
            old: previous
                .visible_track()
                .and_then(|track| track.title.clone())
                .map(SharedString::from),
        });
    }
    let playing = |state: &State| state.visible_track().is_some();
    if playing(next) && !(playing(previous) && previous.track_id == next.track_id) {
        let risen = pending
            .take()
            .filter(|row| next.current_url.as_deref() == Some(row.url.as_str()));
        let title = risen
            .as_ref()
            .and_then(|row| row.title.clone())
            .or_else(|| {
                next.visible_track()
                    .and_then(|track| track.title.clone())
                    .map(SharedString::from)
            });
        if let Some(title) = title {
            let flew = risen.as_ref().is_some_and(|row| row.title.is_some());
            *rise = Some(Rise {
                track_id: next.track_id,
                title,
                old: risen.as_ref().and_then(|row| row.old.clone()).or_else(|| {
                    previous
                        .visible_track()
                        .and_then(|track| track.title.clone())
                        .map(SharedString::from)
                }),
                flew,
                pulse: Pulse { started: now },
            });
        }
    } else if rise
        .as_ref()
        .is_some_and(|rise| rise.track_id != next.track_id || !playing(next))
    {
        *rise = None;
    }
}

pub(super) fn sample_rise(
    slot: &mut Option<Rise>,
    now: Instant,
    compact: bool,
) -> Option<RiseSample> {
    let rise = slot.as_ref()?;
    let elapsed = now.saturating_duration_since(rise.pulse.started);
    let progress = spring_progress(elapsed, RESPONSE);
    if spring_settled(elapsed, RISE, progress) {
        *slot = None;
        return None;
    }
    let distance = if !rise.flew {
        SLIDE
    } else if compact {
        DISTANCE_COMPACT
    } else {
        DISTANCE
    };
    Some(RiseSample {
        title: rise.title.clone(),
        old: rise.old.clone(),
        look: RiseLook::Flight {
            offset: distance * (1.0 - progress),
            old_opacity: 1.0 - progress,
        },
    })
}

/// Reduced motion keeps a plain crossfade in the slot; nothing flies.
pub(super) fn sample_crossfade(slot: &mut Option<Rise>, now: Instant) -> Option<RiseSample> {
    let rise = slot.as_ref()?;
    let Some(progress) = rise.pulse.progress(now, MENU_FADE) else {
        *slot = None;
        return None;
    };
    Some(RiseSample {
        title: rise.title.clone(),
        old: rise.old.clone(),
        look: RiseLook::Crossfade {
            progress: ease_out_cubic(progress),
        },
    })
}

/// The queue list's closing gap: the removed Next row's height, decaying to 0.
pub(super) fn sample_gap(slot: &mut Option<Pulse>, now: Instant, height: f32) -> Option<f32> {
    let pulse = (*slot)?;
    let elapsed = now.saturating_duration_since(pulse.started);
    let progress = spring_progress(elapsed, RESPONSE);
    if spring_settled(elapsed, RISE, progress) {
        *slot = None;
        return None;
    }
    Some(height * (1.0 - progress))
}

/// The Next row's height at the window's scale.
pub(super) fn gap_height(compact: bool) -> f32 {
    f32::from(if compact { NEXT_ROW_COMPACT } else { NEXT_ROW })
}
