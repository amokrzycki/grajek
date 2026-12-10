//! Unit tests for the composer row resolution and the trailing button's table.
use super::link::LinkKind;
use super::status::{ActionSet, ComposerRow, RowInputs, StatusKind, resolve_row};
use super::{Phase, Trailing};
use crate::playlist::ImportStatus;
use crate::search::{Error as SearchError, Results, SearchPhase};

#[expect(
    clippy::too_many_arguments,
    reason = "One constructor keeps the resolution table flat"
)]
fn row<'a>(
    searching: bool,
    search: Option<&'a SearchPhase>,
    selected: bool,
    hint: Option<&'a str>,
    kind: LinkKind,
    import: &'a ImportStatus,
    placed: Option<StatusKind>,
    refused: Option<&'a str>,
) -> RowInputs<'a> {
    RowInputs {
        searching,
        search,
        selected,
        hint,
        kind,
        import,
        import_retired: false,
        placed,
        refused,
    }
}

fn placed() -> StatusKind {
    StatusKind::Placed {
        lead: "Added as #1".into(),
        title: "Aqua".into(),
    }
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "One flat table pins the row's priority order"
)]
fn the_row_resolves_its_states_in_priority_order() {
    let ready = ImportStatus::Ready;
    let hint = "Paste a link first.";
    assert_eq!(
        resolve_row(&row(
            false,
            None,
            false,
            None,
            LinkKind::Empty,
            &ready,
            None,
            None
        )),
        ComposerRow::Empty
    );
    for kind in [
        LinkKind::Video,
        LinkKind::VideoInPlaylist,
        LinkKind::Playlist,
        LinkKind::Other,
        LinkKind::Query,
    ] {
        assert_eq!(
            resolve_row(&row(false, None, false, None, kind, &ready, None, None)),
            ComposerRow::Actions(ActionSet::Link(kind)),
            "{kind:?} offers its capsules"
        );
    }
    assert_eq!(
        resolve_row(&row(
            false,
            None,
            false,
            Some(hint),
            LinkKind::Empty,
            &ready,
            None,
            None
        )),
        ComposerRow::Status(StatusKind::Note(hint.into()))
    );
    assert_eq!(
        resolve_row(&row(
            false,
            None,
            false,
            None,
            LinkKind::Empty,
            &ready,
            Some(placed()),
            None
        )),
        ComposerRow::Status(placed())
    );
    let importing = ImportStatus::Importing;
    assert_eq!(
        resolve_row(&row(
            false,
            None,
            false,
            None,
            LinkKind::Empty,
            &importing,
            None,
            None
        )),
        ComposerRow::Status(StatusKind::Note("Importing playlist…".into()))
    );
    assert_eq!(
        resolve_row(&row(
            false,
            None,
            false,
            None,
            LinkKind::Video,
            &importing,
            None,
            None
        )),
        ComposerRow::Actions(ActionSet::Link(LinkKind::Video))
    );
    let failed = ImportStatus::Failed("Playlist import failed.".into());
    assert_eq!(
        resolve_row(&row(
            false,
            None,
            false,
            None,
            LinkKind::Empty,
            &failed,
            None,
            None
        )),
        ComposerRow::Status(StatusKind::Alert("Playlist import failed.".into()))
    );
    let cancelled = ImportStatus::Cancelled;
    let retired = RowInputs {
        import_retired: true,
        ..row(
            false,
            None,
            false,
            None,
            LinkKind::Empty,
            &cancelled,
            Some(placed()),
            None,
        )
    };
    assert_eq!(
        resolve_row(&retired),
        ComposerRow::Status(placed()),
        "a retired import falls through to the confirmed insertion"
    );
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "One flat table pins the search row's states"
)]
fn the_search_row_resolves_its_states() {
    let ready = ImportStatus::Ready;
    let results = SearchPhase::Results(Results {
        items: Vec::new(),
        rejected: 0,
    });
    let searching = "Searching YouTube…";
    assert_eq!(
        resolve_row(&row(
            true,
            None,
            false,
            None,
            LinkKind::Empty,
            &ready,
            None,
            None
        )),
        ComposerRow::Status(StatusKind::Note(searching.into())),
        "a session the controller has not echoed yet is still loading"
    );
    assert_eq!(
        resolve_row(&row(
            true,
            Some(&SearchPhase::Loading),
            false,
            None,
            LinkKind::Empty,
            &ready,
            None,
            None
        )),
        ComposerRow::Status(StatusKind::Note(searching.into()))
    );
    let hint = "Search, then select a result to add or queue next.";
    assert_eq!(
        resolve_row(&row(
            true,
            Some(&results),
            false,
            Some(hint),
            LinkKind::Query,
            &ready,
            None,
            None
        )),
        ComposerRow::Status(StatusKind::Note(hint.into()))
    );
    assert_eq!(
        resolve_row(&row(
            true,
            Some(&results),
            false,
            None,
            LinkKind::Query,
            &ready,
            None,
            None
        )),
        ComposerRow::Status(StatusKind::Hint(
            "Choose a result to play or queue it.".into()
        ))
    );
    assert_eq!(
        resolve_row(&row(
            true,
            Some(&results),
            true,
            Some(hint),
            LinkKind::Query,
            &ready,
            None,
            None
        )),
        ComposerRow::Actions(ActionSet::Search),
        "a selection keeps the capsules clickable and drops the hint capsule"
    );
    let empty = SearchPhase::Empty { rejected: 0 };
    assert_eq!(
        resolve_row(&row(
            true,
            Some(&empty),
            false,
            None,
            LinkKind::Query,
            &ready,
            None,
            None
        )),
        ComposerRow::Status(StatusKind::Note("No results. Try other words.".into()))
    );
    let missing = SearchPhase::Failed(SearchError::MissingComponents);
    assert_eq!(
        resolve_row(&row(
            true,
            Some(&missing),
            false,
            None,
            LinkKind::Query,
            &ready,
            None,
            None
        )),
        ComposerRow::Status(StatusKind::Components(
            SearchError::MissingComponents.to_string()
        ))
    );
    let unavailable = SearchPhase::Failed(SearchError::Unavailable);
    assert_eq!(
        resolve_row(&row(
            true,
            Some(&unavailable),
            false,
            None,
            LinkKind::Query,
            &ready,
            None,
            None
        )),
        ComposerRow::Status(StatusKind::Alert(SearchError::Unavailable.to_string()))
    );
    assert_eq!(
        resolve_row(&row(
            true,
            Some(&SearchPhase::Idle),
            false,
            None,
            LinkKind::Query,
            &ready,
            None,
            None
        )),
        ComposerRow::Empty
    );
}

#[test]
fn the_trailing_button_follows_the_phase_table() {
    let phases = [
        Phase::Initializing,
        Phase::Ready,
        Phase::Connecting,
        Phase::Resolving,
        Phase::Stopping,
        Phase::Disconnecting,
        Phase::Error,
        Phase::Playing,
        Phase::Paused,
    ];
    for phase in phases {
        assert_eq!(
            Trailing::pick(LinkKind::Query, phase),
            Trailing::Search,
            "{phase:?}: a query always searches"
        );
        let quiet = match phase {
            Phase::Playing | Phase::Paused => Trailing::Enqueue,
            _ => Trailing::Play,
        };
        for kind in [
            LinkKind::Empty,
            LinkKind::Video,
            LinkKind::VideoInPlaylist,
            LinkKind::Playlist,
            LinkKind::Other,
        ] {
            assert_eq!(Trailing::pick(kind, phase), quiet, "{phase:?}: {kind:?}");
        }
    }
}

#[test]
fn each_trailing_variant_carries_its_own_labels() {
    assert_eq!(Trailing::Search.label(), "Search YouTube");
    assert_eq!(Trailing::Enqueue.label(), "Add to queue");
    assert_eq!(Trailing::Play.label(), "Play now");
    assert!(Trailing::Play.accent());
    assert!(!Trailing::Search.accent() && !Trailing::Enqueue.accent());
}
