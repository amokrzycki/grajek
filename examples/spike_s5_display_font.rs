//! Throwaway spike for issue #34: how GPUI sees "Inter Display" on Linux.
//!
//! Run with `cargo run --example spike_s5_display_font`.

use gpui_kit::{App, Font, FontWeight, px};

fn main() {
    gpui_kit::platform::headless().run(|cx: &mut App| {
        let text_system = cx.text_system();
        let names = text_system.all_font_names();

        println!("font families reported by all_font_names: {}", names.len());
        for name in names
            .iter()
            .filter(|name| {
                let lower = name.to_ascii_lowercase();
                lower.contains("inter") || lower.contains("segoe")
            })
        {
            println!("  family: {name}");
        }

        for weight in [
            FontWeight::NORMAL,
            FontWeight::MEDIUM,
            FontWeight::SEMIBOLD,
            FontWeight::BOLD,
        ] {
            let font = Font {
                weight,
                ..gpui_kit::font("Inter Display")
            };
            let id = text_system.resolve_font(&font);
            let advance = text_system
                .advance(id, px(16.), 'M')
                .map(|size| f32::from(size.width))
                .unwrap_or(-1.0);
            let width = text_system
                .em_width(id, px(16.))
                .map(f32::from)
                .unwrap_or(-1.0);
            println!(
                "  weight {} -> FontId({}) advance('M')={advance:.3} em={width:.3}",
                weight.0,
                id.0
            );
        }

        // src/style.rs picks the first installed family from this chain for body text.
        let text_chain = ["Noto Sans", "Inter", "DejaVu Sans"];
        let text_family = text_chain
            .iter()
            .find(|name| names.iter().any(|installed| installed == *name));
        println!("style.rs Linux text family: {text_family:?}");

        // What a missing display family falls back to inside GPUI.
        let missing = text_system.resolve_font(&gpui_kit::font("Inter Display Missing"));
        println!("missing Inter Display resolves to FontId({})", missing.0);
        for name in ["Noto Sans", "Inter", "DejaVu Sans", "Segoe UI"] {
            let id = text_system.resolve_font(&gpui_kit::font(name));
            println!("  {name} -> FontId({}) fallback_match={}", id.0, id == missing);
        }
        cx.quit();
    });
}
