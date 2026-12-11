//! Palette, spacing and radius tokens. Keep the kit's native components and synchronized theme.
use std::sync::{Arc, OnceLock};

use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::{App, Hsla, Pixels, SharedString, px, rgb};

/// Pixel rhythm shared by the player; kit rem utilities use the same 16px base.
pub mod space {
    use super::{Pixels, px};

    pub const TIGHT: Pixels = px(4.);
    pub const GROUP: Pixels = px(8.);
    pub const DETAIL: Pixels = px(12.);
    #[expect(
        dead_code,
        reason = "Spacing for the Grajek 2.0 composer and collection screens"
    )]
    pub const SECTION: Pixels = px(16.);
    pub const INSET: Pixels = px(16.);
    pub const LOOSE: Pixels = px(20.);
    pub const WIDE: Pixels = px(24.);
}

/// Fixed sizes the theme slots do not cover.
pub mod size {
    use super::{Pixels, px};

    /// The route pill's one-line text cap.
    pub const PILL_TEXT: Pixels = px(160.);
    /// The route and Playback menus' width.
    pub const MENU: Pixels = px(300.);
    /// The route capsule's height.
    pub const ROUTE_CAPSULE: Pixels = px(18.);
    /// The route capsule's users icon.
    pub const ROUTE_CAPSULE_ICON: Pixels = px(13.);
    /// The Save heart button's edge.
    pub const HEART: Pixels = px(24.);
    /// The Save heart icons inside the button.
    pub const HEART_ICON: Pixels = px(18.);
    /// The pill-shaped field.
    pub const FIELD: Pixels = px(36.);
    /// The fixed row and the trailing button's hit area.
    pub const ROW: Pixels = px(32.);
    /// The trailing button's visual circle.
    pub const TRAILING: Pixels = px(26.);
    /// The leading recognition and status capsule icons.
    pub const ICON: Pixels = px(16.);
    /// The trailing button's icon.
    pub const TRAILING_ICON: Pixels = px(14.);
    /// The row's action and status capsules.
    pub const CAPSULE: Pixels = px(28.);
    pub const CAPSULE_TEXT: Pixels = px(13.);
    pub const CAPSULE_GAP: Pixels = px(6.);
    /// One search result row.
    pub const RESULT_ROW: Pixels = px(52.);
}

/// Text sizes the theme slots do not cover.
pub mod text {
    use super::{Pixels, px};

    /// The route menu's channel line.
    pub const CHANNEL: Pixels = px(15.);
    /// The channel line's height.
    pub const CHANNEL_LINE: Pixels = px(20.);
}

/// Radii the theme slots do not cover.
pub mod radius {
    use super::{Pixels, px};

    pub const XS: Pixels = px(6.);
    /// The stage card.
    pub const LG: Pixels = px(14.);
}

/// Opacity of the surfaces a popup dims while it owns the window.
pub const DIM: f32 = 0.55;

static DISPLAY_FAMILY: OnceLock<Option<SharedString>> = OnceLock::new();

fn env_reduces_motion(value: Option<&str>) -> bool {
    value.is_some_and(|value| !value.is_empty() && value != "0")
}

fn first_installed<'a>(
    installed: &[String],
    preferred: &[&'a str],
    fallback: Option<&'a str>,
) -> Option<&'a str> {
    preferred
        .iter()
        .find(|name| installed.iter().any(|installed| installed == *name))
        .copied()
        .or(fallback)
}

pub fn init(cx: &mut App) {
    // Takes permanent ownership from the platform preference the kit follows by default.
    if env_reduces_motion(std::env::var("GRAJEK_REDUCE_MOTION").ok().as_deref()) {
        cx.set_reduce_motion(true);
    }
    Theme::change(ThemeMode::Dark, None, cx);
    let installed = cx.text_system().all_font_names();
    #[cfg(target_os = "windows")]
    let text_preferred = ["Segoe UI Variable Text", "Segoe UI", "Arial"];
    #[cfg(not(target_os = "windows"))]
    let text_preferred = ["Inter", "Noto Sans", "DejaVu Sans"];
    #[cfg(target_os = "windows")]
    let display_preferred = ["Segoe UI Variable Display"];
    #[cfg(not(target_os = "windows"))]
    let display_preferred = ["Inter Display"];
    let text = first_installed(&installed, &text_preferred, None);
    let display = first_installed(&installed, &display_preferred, text);
    let _ = DISPLAY_FAMILY.set(display.map(SharedString::from));
    Theme::update(cx, |theme| {
        if let Some(family) = text {
            theme.font_family = family.into();
        }
        // GPUI uses this as its rem, including spacing and kit control geometry.
        // Body text uses text_sm (14px), metadata text_xs (12px).
        theme.font_size = px(16.);
        theme.radius = px(8.);
        theme.radius_lg = px(12.);
        theme.shadow = false;
        // Kit keeps a single tinted boundary (or inset line on filled buttons).
        theme.focus_ring = false;

        let canvas = rgb(0x0014_1612).into();
        let card = rgb(0x001e_211b).into();
        let raised = rgb(0x0028_2c24).into();
        let hover = rgb(0x0031_362c).into();
        let pressed = rgb(0x003c_4235).into();
        let text = rgb(0x00f2_f0e8).into();
        let text_secondary = rgb(0x00b6_b7ab).into();
        let border = rgb(0x007a_8070).into();
        let accent = rgb(0x00e4_c78d).into();
        let on_accent = rgb(0x001e_231a).into();
        let danger = rgb(0x00f0_aa9a).into();
        let colors = &mut theme.colors;
        colors.background = canvas;
        colors.foreground = text;
        colors.muted = card;
        colors.muted_foreground = text_secondary;
        colors.border = border;
        colors.accent = hover;
        colors.accent_foreground = text;
        colors.primary = accent;
        colors.primary_foreground = on_accent;
        colors.primary_hover = rgb(0x00ef_d6a6).into();
        colors.primary_active = rgb(0x00c9_ab70).into();
        colors.secondary = raised;
        colors.secondary_foreground = text;
        colors.secondary_hover = hover;
        colors.secondary_active = pressed;
        colors.button = raised;
        colors.button_foreground = text;
        colors.button_hover = hover;
        colors.button_active = pressed;
        colors.button_primary = accent;
        colors.button_primary_foreground = on_accent;
        colors.button_primary_hover = colors.primary_hover;
        colors.button_primary_active = colors.primary_active;
        colors.button_secondary = raised;
        colors.button_secondary_foreground = text;
        colors.button_secondary_hover = hover;
        colors.button_secondary_active = pressed;
        colors.danger = danger;
        colors.danger_foreground = text;
        colors.button_danger = rgb(0x0059_2f2a).into();
        colors.button_danger_foreground = danger;
        colors.button_danger_hover = rgb(0x0074_3c32).into();
        colors.button_danger_active = rgb(0x0048_2721).into();
        colors.green = rgb(0x00a9_c79a).into();
        // Kept for kit compatibility only; app code reads style helpers or text slots.
        colors.yellow = accent;
        colors.ring = accent;
        colors.caret = accent;
        colors.input = border;
        colors.selection = pressed;
        colors.list = canvas;
        colors.list_hover = hover;
        colors.list_active = pressed;
        colors.list_active_border = accent;
        colors.tab = canvas;
        colors.tab_bar = canvas;
        colors.tab_foreground = text_secondary;
        colors.tab_active = canvas;
        colors.tab_active_foreground = accent;
        colors.slider_bar = pressed;
        colors.slider_thumb = accent;
        colors.scrollbar = canvas;
        colors.scrollbar_thumb = rgb(0x004a_5042).into();
        colors.scrollbar_thumb_hover = text_secondary;
        colors.popover = raised;
        colors.popover_foreground = text;
    });
}

/// Display family for the track title and app name; resolved once at startup.
pub fn display_font_family() -> Option<SharedString> {
    DISPLAY_FAMILY.get().and_then(Clone::clone)
}

/// Tabular figures for time, counts, ordinals, durations and percentages.
pub fn tnum() -> gpui_kit::FontFeatures {
    gpui_kit::FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

/// Grouped list container.
pub fn group() -> Hsla {
    rgb(0x001a_1c17).into()
}

/// 1px top edge of layer-2 surfaces.
pub fn edge() -> Hsla {
    rgb(0x003a_3f34).into()
}

/// The wide drop shadow behind a layer-2 popover.
pub fn shadow_drop() -> Hsla {
    let black: Hsla = rgb(0x0000_0000).into();
    black.opacity(0.5)
}

/// The tight edge shadow beneath a layer-2 popover.
pub fn shadow_edge() -> Hsla {
    let black: Hsla = rgb(0x0000_0000).into();
    black.opacity(0.3)
}

/// Error callout and error capsule backing.
pub fn danger_surface() -> Hsla {
    rgb(0x003a_2420).into()
}

/// Placeholder, counts, ordinals and the Paused state dot. Only on window, group, card and danger surfaces; below 4.5:1 on raised, hover and pressed.
pub fn tertiary() -> Hsla {
    rgb(0x008f_9184).into()
}

/// Separators convey grouping; unlike control boundaries they can stay quiet.
pub fn separator() -> Hsla {
    rgb(0x0026_2a22).into()
}

/// Peak opacity of the brass queue wash; the motion fade starts from it.
#[expect(dead_code, reason = "Foundation token for the Grajek 2.0 surfaces")]
pub fn accent_wash() -> Hsla {
    let accent: Hsla = rgb(0x00e4_c78d).into();
    accent.opacity(0.16)
}

#[cfg(test)]
mod tests {
    use super::env_reduces_motion;

    #[test]
    fn an_empty_or_zero_env_value_is_as_unset() {
        assert!(!env_reduces_motion(None));
        assert!(!env_reduces_motion(Some("")));
        assert!(!env_reduces_motion(Some("0")));
        assert!(env_reduces_motion(Some("1")));
        assert!(env_reduces_motion(Some("true")));
    }
}
