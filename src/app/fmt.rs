//! Time, label and layout vocabulary shared by every player surface.

use std::time::Duration;

use super::ui::Help;
use super::ui::help::HelpExt;
use gpui_kit::{
    ElementId, InteractiveElement, IntoElement, ParentElement, Pixels, Size,
    StatefulInteractiveElement, Styled, TestSupportExt, Window, div, px, size,
};

/// Below this window height the player drops to its compact type scale and spacing.
pub(super) const COMPACT_HEIGHT: Pixels = px(620.);
/// At or below this width the collection tabs become a chooser.
pub(super) const COLLECTION_BREAKPOINT: Pixels = px(500.);
pub(crate) const WINDOW_MIN_WIDTH: Pixels = px(420.);
pub(crate) const WINDOW_MIN_HEIGHT: Pixels = COMPACT_HEIGHT;
pub(crate) const DEFAULT_WINDOW: Size<Pixels> = size(px(520.), px(660.));
pub(crate) const MIN_WINDOW: Size<Pixels> = size(WINDOW_MIN_WIDTH, WINDOW_MIN_HEIGHT);

/// Whether the window renders at its compact type scale and spacing.
pub(super) fn compact(window: &Window) -> bool {
    window.viewport_size().height <= COMPACT_HEIGHT
}

/// Display scale (size, line height) for the track title and its idle headline.
pub(super) fn heading_scale(window: &Window) -> (Pixels, Pixels) {
    if compact(window) {
        (px(20.), px(25.))
    } else {
        (px(22.), px(27.))
    }
}

pub(super) fn title_or_url_id(title: Option<&str>, url: &str) -> String {
    title.map_or_else(|| crate::youtube::video_id(url).to_owned(), str::to_owned)
}

pub(super) fn clock(position: Duration) -> String {
    let seconds = position.as_secs();
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

/// `1:24`, the minutes-and-seconds shape the stage times row shows.
pub(super) fn stage_clock(position: Duration) -> String {
    let seconds = position.as_secs();
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// `−2:21`, the time left of a known duration.
pub(super) fn format_remaining(position: Duration, duration: Duration) -> String {
    format!("\u{2212}{}", stage_clock(duration.saturating_sub(position)))
}

/// A one-line, ellipsized label whose full text appears in a tooltip.
pub(super) fn label(id: impl Into<ElementId>, text: String, help: &Help) -> impl IntoElement {
    let tip = text.clone();
    label_with_tooltip(id, text, tip, help)
}

pub(super) fn label_with_tooltip(
    id: impl Into<ElementId>,
    text: String,
    tip: String,
    help: &Help,
) -> impl IntoElement {
    div()
        .id(id)
        .flex_1()
        .min_w_0()
        .truncate()
        .aria_label(text.clone())
        .child(text)
        .help(tip, help)
        .test_support()
}
