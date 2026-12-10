//! The fixed 32 px row under the composer field: labelled capsules, or one status
//! capsule that appears only after the controller confirms or refuses an action.

use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, Icon};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, TestSupportExt, div, px,
};

use super::super::PlayerApp;
use super::super::ui::help::HelpExt;
use super::{Landing, LinkKind, REPEAT_TRACK_NOTE};
use crate::player::RepeatMode;
use crate::playlist::ImportStatus;
use crate::search::SearchPhase;

/// What the row holds. The height is reserved in every state, so typing, confirming,
/// importing and erroring never move the list.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum ComposerRow {
    Empty,
    Status(StatusKind),
    Actions(ActionSet),
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum StatusKind {
    /// The controller confirmed an insert or move: a check icon, a lead, then the title.
    Placed { lead: String, title: String },
    /// One quiet line: import progress, import result, local guidance, search states.
    Note(String),
    /// The search hint that waits for a selection; tertiary, never a capsule.
    Hint(String),
    /// Refused or failed: danger surface, alert icon, the controller's text.
    Alert(String),
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum ActionSet {
    /// Play now, Add to queue, Queue next and Import playlist for the field's link.
    Link(LinkKind),
    /// Play now, Add to queue, Queue next and Save or Remove for the selected result.
    Search,
}

/// What restarts the entrance: a newly confirmed action or a new status kind, never
/// a text change inside the same one. The placed lead moves as the queue advances
/// and import progress ticks, so only the entry and the kind are the trigger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum StatusKey {
    /// The confirmed entry, not its current position text.
    Placed(u64),
    Note,
    Hint,
    Alert,
}

const ROW: gpui_kit::Pixels = px(32.);
pub(super) const CAPSULE: gpui_kit::Pixels = px(28.);
pub(super) const CAPSULE_TEXT: gpui_kit::Pixels = px(13.);
pub(super) const GAP: gpui_kit::Pixels = px(6.);

impl StatusKind {
    fn text(&self, repeat_track: bool) -> String {
        match self {
            Self::Placed { lead, title } => {
                if repeat_track {
                    format!("{lead}, {title}. {REPEAT_TRACK_NOTE}")
                } else {
                    format!("{lead}, {title}")
                }
            }
            Self::Note(text) | Self::Hint(text) | Self::Alert(text) => text.clone(),
        }
    }

    fn alert(&self) -> bool {
        matches!(self, Self::Alert(_))
    }
}

impl PlayerApp {
    /// Row resolution. A status outranks the capsules: import feedback, a confirmed
    /// insertion and local guidance must stay readable; otherwise the field's text
    /// decides what the capsules offer.
    pub(super) fn composer_row(&self, cx: &Context<Self>) -> ComposerRow {
        if self.searching() {
            return self.search_row_kind();
        }
        let kind = LinkKind::of(&self.input_text(cx));
        let import = &self.state.import;
        let retired = self.retired_import.as_ref() == Some(import);
        if *import == ImportStatus::Importing && !retired {
            // Cancel import stays reachable while the link is still in the field.
            return if kind == LinkKind::Empty {
                ComposerRow::Status(StatusKind::Note(import.message()))
            } else {
                ComposerRow::Actions(ActionSet::Link(kind))
            };
        }
        if *import != ImportStatus::Ready && !retired {
            return ComposerRow::Status(if matches!(import, ImportStatus::Failed(_)) {
                StatusKind::Alert(import.message())
            } else {
                StatusKind::Note(import.message())
            });
        }
        if let Some(kind) = self.placed_status() {
            return ComposerRow::Status(kind);
        }
        if let Some(hint) = &self.local_hint {
            return ComposerRow::Status(StatusKind::Note(hint.clone()));
        }
        match kind {
            LinkKind::Empty => ComposerRow::Empty,
            other => ComposerRow::Actions(ActionSet::Link(other)),
        }
    }

    /// Identifies the status the entrance belongs to. `None` whenever capsules or
    /// nothing show.
    pub(in crate::app) fn composer_status_key(&self, cx: &Context<Self>) -> Option<StatusKey> {
        match self.composer_row(cx) {
            ComposerRow::Empty | ComposerRow::Actions(_) => None,
            ComposerRow::Status(StatusKind::Placed { .. }) => {
                Some(StatusKey::Placed(self.added?.0))
            }
            ComposerRow::Status(StatusKind::Note(_)) => Some(StatusKey::Note),
            ComposerRow::Status(StatusKind::Hint(_)) => Some(StatusKey::Hint),
            ComposerRow::Status(StatusKind::Alert(_)) => Some(StatusKey::Alert),
        }
    }

    fn repeat_track(&self) -> bool {
        self.state.preferences.repeat == RepeatMode::Track
    }

    /// The confirmed insert or move, only while the entry still sits where it landed.
    fn placed_status(&self) -> Option<StatusKind> {
        let (id, landing) = self.added?;
        let position = self.state.queue.iter().position(|item| item.id == id)?;
        let title = self.state.queue[position].label().to_owned();
        let lead = match landing {
            Landing::End => format!("Added as #{}", position + 1),
            Landing::Next if position == 0 => "Queued next".into(),
            Landing::Moved if position == 0 => "Moved to next".into(),
            Landing::Next | Landing::Moved => return None,
        };
        Some(StatusKind::Placed { lead, title })
    }

    fn search_row_kind(&self) -> ComposerRow {
        // Guidance wins only while no result is selected; with a selection the
        // capsules stay clickable and the status line beside them carries it.
        if self.selected_search_item().is_none()
            && let Some(hint) = &self.local_hint
        {
            return ComposerRow::Status(StatusKind::Note(hint.clone()));
        }
        // The controller has not echoed the session yet: the search is still loading.
        let Some(phase) = self.search_phase() else {
            return ComposerRow::Status(StatusKind::Note("Searching YouTube…".into()));
        };
        match phase {
            SearchPhase::Loading => {
                ComposerRow::Status(StatusKind::Note("Searching YouTube…".into()))
            }
            SearchPhase::Results(_) => {
                if self.selected_search_item().is_some() {
                    ComposerRow::Actions(ActionSet::Search)
                } else {
                    ComposerRow::Status(StatusKind::Hint(
                        "Choose a result to play or queue it.".into(),
                    ))
                }
            }
            SearchPhase::Empty { .. } => {
                ComposerRow::Status(StatusKind::Note("No results. Try other words.".into()))
            }
            SearchPhase::Failed(error) => ComposerRow::Status(StatusKind::Alert(error.to_string())),
            SearchPhase::Idle => ComposerRow::Empty,
        }
    }

    /// The fixed row itself.
    pub(super) fn composer_row_view(&self, cx: &Context<Self>) -> impl IntoElement {
        let row = self.composer_row(cx);
        let row_view = div()
            .id("link-status")
            .test_support()
            .flex()
            .flex_none()
            .items_center()
            .gap(GAP)
            .min_w_0()
            .overflow_hidden()
            .h(ROW);
        match &row {
            ComposerRow::Empty => row_view.into_any_element(),
            ComposerRow::Status(kind) => {
                let text = kind.text(self.repeat_track());
                row_view
                    .role(if kind.alert() {
                        gpui_kit::Role::Alert
                    } else {
                        gpui_kit::Role::Status
                    })
                    .aria_label(text)
                    .when(matches!(kind, StatusKind::Hint(_)), |row| {
                        row.pl(px(12.)).text_color(crate::style::tertiary())
                    })
                    .child(match kind {
                        StatusKind::Hint(text) => div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(CAPSULE_TEXT)
                            .child(text.clone())
                            .into_any_element(),
                        StatusKind::Note(_) | StatusKind::Alert(_) | StatusKind::Placed { .. } => {
                            self.status_capsule(kind, cx)
                        }
                    })
                    .when(self.searching(), |row| {
                        row.child(self.search_action_status(cx))
                    })
                    .into_any_element()
            }
            ComposerRow::Actions(set) => match set {
                ActionSet::Link(_) => row_view.child(self.link_capsules(cx)).into_any_element(),
                ActionSet::Search => row_view
                    .child(self.search_capsules(cx))
                    .child(self.search_action_status(cx))
                    .into_any_element(),
            },
        }
    }

    /// One status capsule: card colour and a check for confirmations, danger surface
    /// and an alert icon for refusals. It enters with the confirmed-status motion.
    fn status_capsule(&self, kind: &StatusKind, cx: &Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let failed = kind.alert();
        let icon = match kind {
            StatusKind::Placed { .. } => Some((IconName::Check, theme.primary)),
            StatusKind::Alert(_) => Some((IconName::CircleAlert, theme.danger)),
            StatusKind::Note(_) | StatusKind::Hint(_) => None,
        };
        let text = kind.text(false);
        let capsule = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .h(CAPSULE)
            .pl(px(10.))
            .pr(px(14.))
            .rounded_full()
            .max_w_full()
            .overflow_hidden()
            .text_size(CAPSULE_TEXT)
            .bg(if failed {
                crate::style::danger_surface()
            } else {
                theme.muted
            })
            .when_some(icon, |capsule, (name, color)| {
                capsule.child(Icon::new(name).size(px(16.)).flex_none().text_color(color))
            })
            .when_some(self.frame.status_enter(), |capsule, enter| {
                capsule.opacity(enter.opacity).top(px(enter.offset))
            })
            .child(match kind {
                StatusKind::Placed { lead, title } => div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap(px(8.))
                    .overflow_hidden()
                    .child(
                        div()
                            .flex_none()
                            .text_color(if failed {
                                theme.danger
                            } else {
                                theme.foreground
                            })
                            .child(lead.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_color(if failed {
                                theme.danger
                            } else {
                                theme.muted_foreground
                            })
                            .child(title.clone()),
                    )
                    .into_any_element(),
                StatusKind::Note(_) | StatusKind::Alert(_) | StatusKind::Hint(_) => div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .when(failed, |text| text.text_color(theme.danger))
                    .child(text)
                    .into_any_element(),
            })
            .help(kind.text(self.repeat_track()), &self.help);
        capsule
            .when(
                matches!(
                    self.search_phase(),
                    Some(SearchPhase::Failed(crate::search::Error::MissingComponents))
                ),
                |capsule| {
                    capsule.child(
                        self.capsule("search-components", "Open components")
                            .on_click(cx.listener(|this, _, _, cx| this.open_components(cx))),
                    )
                },
            )
            .into_any_element()
    }
}
