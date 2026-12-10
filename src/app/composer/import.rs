//! Playlist import: the composer action and its controller request.

use gpui_kit::component::Disableable;
use gpui_kit::component::button::Button;
use gpui_kit::{Context, Focusable, InteractiveElement, Window};

use crate::player::Command;
use crate::playlist::ImportStatus;

use super::super::PlayerApp;
use super::super::ui::help::HelpExt;
use super::super::ui::menu::Activate;
use super::LinkKind;

impl PlayerApp {
    fn import_playlist(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.import_pending {
            return;
        }
        let running = self.state.import == ImportStatus::Importing;
        if !running && !self.state.can_import() {
            return;
        }
        let command = if running {
            Command::CancelImport
        } else {
            Command::ImportPlaylist(self.input_text(cx))
        };
        if self.send(command) {
            self.retired_import = None;
            self.import_pending = true;
            window.focus(&self.input.read(cx).focus_handle(cx), cx);
            cx.notify();
        }
    }

    /// The row's fourth capsule: Import playlist, or Cancel import while one runs.
    pub(super) fn import_capsule(&self, cx: &Context<Self>) -> Button {
        let running = self.state.import == ImportStatus::Importing;
        let playlist = LinkKind::of(&self.input_text(cx)).is_playlist();
        let label = if running {
            "Cancel import"
        } else {
            "Import playlist"
        };
        self.capsule("import-playlist", label)
            .key_context("PlayerMenuControl")
            .on_action(cx.listener(|this, _: &Activate, window, cx| {
                this.import_playlist(window, cx);
            }))
            .help(
                if running {
                    "Stop the playlist import; tracks already found stay queued.".to_owned()
                } else {
                    format!(
                        "Add the playlist in the link to the queue, up to {} tracks. Never interrupts playback.",
                        crate::playlist::ENTRY_LIMIT
                    )
                },
                &self.help,
            )
            .disabled(self.import_pending || (!running && (!playlist || !self.state.can_import())))
            .on_click(cx.listener(|this, _, window, cx| this.import_playlist(window, cx)))
    }
}
