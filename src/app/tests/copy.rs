//! Ratchet for the forbidden separator character (U+00B7) in Rust sources.
//!
//! The baseline counts every middle dot in `src/` when Grajek 2.0 issue 3 landed.
//! The count may only fall: removals (#26, #27) must never trip this test, and a
//! rise or a new carrier file fails with the offending file and count. Issue 28
//! deletes the baseline and fails on any occurrence.

use std::fs;
use std::path::{Path, PathBuf};

const DOT: char = '\u{b7}';

const BASELINE: &[(&str, usize)] = &[
    ("src/app/components/view.rs", 2),
    ("src/app/composer/link.rs", 2),
    ("src/app/composer/mod.rs", 11),
    ("src/app/favorites/mod.rs", 1),
    ("src/app/history/mod.rs", 1),
    ("src/app/search/view.rs", 4),
    ("src/app/sections/menu.rs", 3),
    ("src/app/sections/mod.rs", 5),
    ("src/app/settings/selectors.rs", 1),
    ("src/app/tests/cohesion.rs", 2),
    ("src/app/tests/components_live.rs", 1),
    ("src/app/tests/composition.rs", 4),
    ("src/app/tests/experience.rs", 6),
    ("src/app/tests/native_favorites.rs", 5),
    ("src/app/tests/native_ui.rs", 14),
    ("src/app/tests/queue_next.rs", 12),
    ("src/app/tests/queue_next_native.rs", 3),
    ("src/app/tests/search.rs", 2),
    ("src/app/tests/support.rs", 6),
    ("src/platform/tray.rs", 1),
    ("src/playlist.rs", 1),
];

fn rust_sources(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut stack = vec![root.join("src")];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

fn dot_count(path: &Path) -> usize {
    fs::read_to_string(path).map_or(0, |source| source.chars().filter(|c| *c == DOT).count())
}

fn relative(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

#[test]
fn the_middle_dot_count_never_rises() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut failures = Vec::new();
    for path in rust_sources(root) {
        let count = dot_count(&path);
        if count == 0 {
            continue;
        }
        let key = relative(&path, root);
        let baseline = BASELINE
            .iter()
            .find(|(file, _)| *file == key)
            .map(|(_, count)| *count);
        match baseline {
            Some(baseline) if count > baseline => failures.push(format!(
                "{key}: {count} middle dots, baseline was {baseline}"
            )),
            Some(_) => {}
            None => failures.push(format!(
                "{key}: {count} middle dots in a file with no baseline"
            )),
        }
    }
    assert!(
        failures.is_empty(),
        "middle dot ratchet failed:\n{}",
        failures.join("\n")
    );
}
