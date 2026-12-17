//! Window chrome and the shared presentation helpers every surface draws with.

pub(super) mod focus;
pub(super) mod help;
pub(super) mod menu;
#[cfg(test)]
pub(in crate::app) mod row_probe;

mod chrome;
pub(in crate::app) mod route;
pub(in crate::app) mod stage;

use super::PlayerApp;

pub(super) use focus::FocusPresentation;
pub(super) use help::Help;

/// Keys the help overlay itself consumes; anything else dismisses it.
pub(super) fn help_key(key: &str) -> bool {
    matches!(key, "f1" | "escape")
}

pub(super) fn escape(key: &str) -> bool {
    key == "escape"
}
