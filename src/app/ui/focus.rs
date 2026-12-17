//! Adapt Kit's raw-focus styling to GPUI's existing per-window input modality.
//! Real focus and all native event/activation semantics remain with the controls.
use gpui_kit::component::{ActiveTheme, FocusableExt, button::Button};
use gpui_kit::{ElementId, Window};

#[derive(Clone, Copy, Default)]
pub(in crate::app) struct FocusPresentation {
    pub keyboard: bool,
}

/// The explicit tab indices that put the keyboard cycle in the spec's order:
/// settings, route pill, heart, seek, Stop, play or pause, Next, the field and
/// its trailing action, the composer row's actions, the collections (with the
/// search Back control), the list rows (including search results), Playback,
/// volume. The route pill, the heart, the seek and the setup button keep the
/// default index and rely on their paint order.
pub(in crate::app) mod order {
    pub const SETTINGS: isize = -1;
    pub const STOP: isize = 1;
    pub const TOGGLE: isize = 2;
    pub const NEXT: isize = 3;
    pub const FIELD: isize = 4;
    pub const FIELD_ACTION: isize = 5;
    pub const ROW_ACTIONS: isize = 6;
    pub const COLLECTIONS: isize = 7;
    pub const ROWS: isize = 8;
    pub const PLAYBACK: isize = 9;
    pub const VOLUME: isize = 10;
}

impl FocusPresentation {
    pub fn from_window(window: &Window) -> Self {
        Self {
            keyboard: window.last_input_was_keyboard(),
        }
    }

    pub fn editing_border(self, focused: bool, cx: &gpui_kit::App) -> gpui_kit::Hsla {
        if !focused {
            cx.theme().input
        } else if self.keyboard {
            cx.theme().ring
        } else {
            cx.theme().muted_foreground
        }
    }

    pub fn button(self, id: impl Into<ElementId>) -> Button {
        Button::new(id).focus_ring(self.keyboard)
    }

    /// A button whose focus line the app paints itself, so the kit ring stays off.
    pub fn plain_button(id: impl Into<ElementId>) -> Button {
        Button::new(id).focus_ring(false)
    }
}
