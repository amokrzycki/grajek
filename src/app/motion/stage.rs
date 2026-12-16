//! The rise of the first Up next row's title into the stage card's title slot,
//! the slot's fade of what it showed, and the queue list closing the gap the
//! risen row leaves. The rise and gap start at the Resolving snapshot that
//! shows the new track; the arrival colour settles on Playing; the spring is
//! critically damped, no overshoot.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui_kit::base::animation::ease_out_cubic;
use gpui_kit::{Bounds, Pixels, Point, SharedString, Size, Styled, canvas, px};

use super::{MENU_FADE, Pulse, spring_progress, spring_settled};
use crate::app::queue::next_row::{NEXT_ROW, NEXT_ROW_COMPACT};
use crate::app::ui::stage::slot_title;
use crate::media::TrackInfo;
use crate::player::{Phase, State};

const RESPONSE: f32 = 0.35;
/// The rise's settle window: the spring is within its epsilon by then.
pub(in crate::app) const RISE: Duration = Duration::from_millis(700);
/// The slide up from the slot when no Next row rose (Play now from the field).
const SLIDE: f32 = 12.;

/// The bounds the prepaints record for the flight: where the Next row's title,
/// the queue list and the stage card's title slot last painted. The window
/// clears the entries every render, so a row that was not on screen never
/// becomes an origin.
#[derive(Clone, Default)]
pub(in crate::app) struct Painted {
    pub(in crate::app) next_title: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub(in crate::app) queue_list: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub(in crate::app) slot: Rc<Cell<Option<Bounds<Pixels>>>>,
}

/// A canvas that reports its parent's bounds on every paint, pinned to the
/// parent's top-left so a text child cannot shift the reading: the flight
/// needs the window the row and the slot really occupy.
pub(in crate::app) fn bounds_probe(
    painted: Rc<Cell<Option<Bounds<Pixels>>>>,
) -> gpui_kit::Canvas<()> {
    canvas(
        move |bounds, _, _| painted.set(Some(bounds)),
        |_, (), _, _| (),
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// The snapshot pair confirms a new track in Playing. It starts the arrival
/// colour, and the rise only when no Resolving snapshot came first.
pub(super) fn confirmed(previous: &State, next: &State) -> bool {
    let playing = |state: &State| state.visible_track().is_some();
    playing(next) && !(playing(previous) && previous.track_id == next.track_id)
}

/// The controller is still starting `url`: a Connecting or Resolving snapshot
/// whose exact request is that URL.
fn start_in_progress(state: &State, url: &str) -> bool {
    matches!(state.phase, Phase::Connecting | Phase::Resolving)
        && state.current_url.as_deref() == Some(url)
}

/// A row title's bounds relative to the queue list's painted bounds.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ListRelative(Bounds<Pixels>);

/// Where the incoming track's title starts its flight, in window coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Origin {
    /// The risen row's title at its window bounds.
    Row(Bounds<Pixels>),
    /// The slot itself, when no row was on screen to rise from.
    Slot,
}

fn relative_to(row: Bounds<Pixels>, list: Bounds<Pixels>) -> ListRelative {
    ListRelative(Bounds::new(
        Point::new(row.left() - list.left(), row.top() - list.top()),
        row.size,
    ))
}

fn placed_in(relative: ListRelative, list: Bounds<Pixels>) -> Bounds<Pixels> {
    let relative = relative.0;
    Bounds::new(
        Point::new(list.left() + relative.left(), list.top() + relative.top()),
        relative.size,
    )
}

/// How the incoming track's title travels this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Flight {
    /// From the origin into the slot along the spring; the slot fades what it showed.
    Flying { origin: Origin, started: Instant },
    /// The track was lost mid-flight; the overlay fades out in place.
    Fading {
        bounds: Bounds<Pixels>,
        started: Instant,
    },
}

/// The incoming track whose title travels into the stage title slot.
#[derive(Clone)]
struct Rise {
    /// The text the slot will show once the flight lands.
    title: SharedString,
    /// The text the slot fades out while the flight runs.
    old: Option<SharedString>,
    flight: Flight,
}

/// The queue list's reserved gap behind removed front rows. A plain removal
/// (the row menu's Remove, Clear queue) never holds space: the controller was
/// not starting the row's URL, so the list closes it at once. Only a rotation
/// holds the space until the snapshot resolves the track, then closes it along
/// the rise.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Gap {
    #[default]
    Closed,
    /// The removed rows' space, held until the resolved snapshot.
    Held(f32),
    /// `offset` px when the close began, running down along the rise's spring.
    Closing { offset: f32, started: Instant },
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
    /// The title flies from `bounds` toward the slot; the slot fades the old title.
    Flight {
        bounds: Bounds<Pixels>,
        old_opacity: f32,
    },
    /// The track was lost mid-flight; the overlay fades out at `bounds`.
    Fade {
        bounds: Bounds<Pixels>,
        opacity: f32,
    },
    /// Reduced motion: the slot crossfades to the new title over 150 ms.
    Crossfade { progress: f32 },
}

impl RiseSample {
    /// The flying overlay's bounds this frame, `None` while nothing flies.
    pub(in crate::app) fn overlay_bounds(&self) -> Option<Bounds<Pixels>> {
        match self.look {
            RiseLook::Flight { bounds, .. } | RiseLook::Fade { bounds, .. } => Some(bounds),
            RiseLook::Crossfade { .. } => None,
        }
    }
}

/// Observes one snapshot pair: a front row that leaves while the controller
/// starts exactly its URL holds its space until the Resolving snapshot shows
/// the track it became; that snapshot starts the flight and the gap's close.
#[derive(Default)]
pub(super) struct Stage {
    pending: Option<Pending>,
    rise: Option<Rise>,
    gap: Gap,
}

/// The front row that left the queue, awaiting its resolved snapshot.
#[derive(Clone)]
struct Pending {
    url: String,
    origin: Option<ListRelative>,
}

impl Stage {
    pub(super) fn observe(
        &mut self,
        previous: &State,
        next: &State,
        now: Instant,
        painted: &Painted,
        compact: bool,
        remembered: Option<&TrackInfo>,
    ) {
        if let Some(front) = previous.queue.first()
            && !next.queue.iter().any(|item| item.id == front.id)
            && start_in_progress(next, &front.url)
        {
            let origin = match (painted.next_title.get(), painted.queue_list.get()) {
                (Some(row), Some(list)) => Some(relative_to(row, list)),
                _ => None,
            };
            self.pending = Some(Pending {
                url: front.url.clone(),
                origin,
            });
            // A rotation inside the rise window keeps the space the previous
            // gap has not closed yet and adds the new row's height to it.
            self.gap = Gap::Held(self.offset(now) + gap_height(compact));
        }
        if next.phase == Phase::Resolving && next.track.is_some() {
            let row = self
                .pending
                .take()
                .filter(|row| next.current_url.as_deref() == Some(row.url.as_str()));
            let origin = match (row.and_then(|row| row.origin), painted.queue_list.get()) {
                (Some(relative), Some(list)) => Origin::Row(placed_in(relative, list)),
                _ => Origin::Slot,
            };
            self.start_rise(previous, next, remembered, origin, now);
            self.begin_close(now);
        } else if confirmed(previous, next) {
            if previous.phase != Phase::Resolving {
                self.start_rise(previous, next, remembered, Origin::Slot, now);
            }
            self.pending = None;
            self.begin_close(now);
        } else if next.visible_track().is_none()
            && let Some(rise) = self.rise.as_mut()
            && let Flight::Flying { origin, started } = rise.flight
        {
            // The track was lost mid-flight; freeze the flight where it is and
            // fade the overlay out instead of dropping it.
            let progress = spring_progress(now.saturating_duration_since(started), RESPONSE);
            if let Some(bounds) = painted.slot.get().map(|slot| match origin {
                Origin::Row(from) => flown(from, slot, progress),
                Origin::Slot => slidden(slot, progress),
            }) {
                rise.flight = Flight::Fading {
                    bounds,
                    started: now,
                };
            } else {
                self.rise = None;
            }
        }
        if self
            .pending
            .as_ref()
            .is_some_and(|row| !start_in_progress(next, &row.url))
        {
            self.pending = None;
            self.begin_close(now);
        }
    }

    fn start_rise(
        &mut self,
        previous: &State,
        next: &State,
        remembered: Option<&TrackInfo>,
        origin: Origin,
        now: Instant,
    ) {
        let title = slot_title(next, remembered);
        let old = slot_title(previous, remembered);
        if old != title {
            self.rise = Some(Rise {
                title,
                old: Some(old),
                flight: Flight::Flying {
                    origin,
                    started: now,
                },
            });
        }
    }

    /// The gap the queue list still holds open, in px: held while a start is
    /// unresolved, closing behind the rise once the track resolved.
    pub(super) fn held_offset(&self) -> Option<f32> {
        match self.gap {
            Gap::Held(offset) => Some(offset),
            _ => None,
        }
    }

    /// Starts closing whatever the list holds; never snaps or restarts a close.
    fn begin_close(&mut self, now: Instant) {
        if let Gap::Held(offset) = self.gap {
            self.gap = Gap::Closing {
                offset,
                started: now,
            };
        }
    }

    fn offset(&self, now: Instant) -> f32 {
        match self.gap {
            Gap::Closed => 0.,
            Gap::Held(offset) => offset,
            Gap::Closing { offset, started } => {
                let elapsed = now.saturating_duration_since(started);
                offset * (1.0 - spring_progress(elapsed, RESPONSE))
            }
        }
    }

    /// The gap's closing offset, `None` while it only holds.
    pub(super) fn sample_closing(&mut self, now: Instant) -> Option<f32> {
        let Gap::Closing { offset, started } = self.gap else {
            return None;
        };
        let elapsed = now.saturating_duration_since(started);
        let progress = spring_progress(elapsed, RESPONSE);
        if spring_settled(elapsed, RISE, progress) {
            self.gap = Gap::Closed;
            return None;
        }
        Some(offset * (1.0 - progress))
    }

    pub(super) fn sample_rise(&mut self, painted: &Painted, now: Instant) -> Option<RiseSample> {
        let rise = self.rise.as_ref()?;
        let (title, old) = (rise.title.clone(), rise.old.clone());
        match rise.flight {
            Flight::Flying { origin, started } => {
                let elapsed = now.saturating_duration_since(started);
                let progress = spring_progress(elapsed, RESPONSE);
                if spring_settled(elapsed, RISE, progress) {
                    self.rise = None;
                    return None;
                }
                // Without a painted slot there is nowhere to land; the flight
                // resumes on the render that paints one, and the settle window
                // above still ends it if none ever does.
                let bounds = painted.slot.get().map(|slot| match origin {
                    Origin::Row(from) => flown(from, slot, progress),
                    Origin::Slot => slidden(slot, progress),
                })?;
                Some(RiseSample {
                    title,
                    old,
                    look: RiseLook::Flight {
                        bounds,
                        old_opacity: 1.0 - progress,
                    },
                })
            }
            Flight::Fading { bounds, started } => {
                let Some(progress) = Pulse { started }.progress(now, MENU_FADE) else {
                    self.rise = None;
                    return None;
                };
                Some(RiseSample {
                    title,
                    old: None,
                    look: RiseLook::Fade {
                        bounds,
                        opacity: 1.0 - ease_out_cubic(progress),
                    },
                })
            }
        }
    }

    /// A flight is waiting: running, or suspended until a slot paints.
    pub(super) fn flight_pending(&self) -> bool {
        self.rise.is_some()
    }

    /// Reduced motion keeps a plain crossfade in the slot; nothing flies.
    pub(super) fn sample_crossfade(&mut self, now: Instant) -> Option<RiseSample> {
        let rise = self.rise.as_ref()?;
        let started = match rise.flight {
            Flight::Flying { started, .. } | Flight::Fading { started, .. } => started,
        };
        let Some(progress) = Pulse { started }.progress(now, MENU_FADE) else {
            self.rise = None;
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

    /// Reduced motion closes the gap at once; the list never animates.
    pub(super) fn rest_gap(&mut self) {
        self.gap = Gap::Closed;
    }
}

/// The bounds of a title travelling `progress` of the way from the row into the slot.
fn flown(from: Bounds<Pixels>, slot: Bounds<Pixels>, progress: f32) -> Bounds<Pixels> {
    let lerp = |from: Pixels, to: Pixels| from + (to - from) * progress;
    Bounds::new(
        Point::new(lerp(from.left(), slot.left()), lerp(from.top(), slot.top())),
        Size::new(
            lerp(from.size.width, slot.size.width),
            lerp(from.size.height, slot.size.height),
        ),
    )
}

/// The bounds of a title sliding up from just below the slot.
fn slidden(slot: Bounds<Pixels>, progress: f32) -> Bounds<Pixels> {
    Bounds::new(
        Point::new(slot.left(), slot.top() + px(SLIDE * (1.0 - progress))),
        slot.size,
    )
}

/// The Next row's height at the window's scale.
fn gap_height(compact: bool) -> f32 {
    f32::from(if compact { NEXT_ROW_COMPACT } else { NEXT_ROW })
}
