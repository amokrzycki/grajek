//! First-run guidance while Discord is unavailable.
use gpui_kit::component::{ActiveTheme, button::ButtonVariants};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled,
    TestSupportExt, Window, div, px,
};

use crate::app::PlayerApp;
use crate::app::fmt::{compact, heading_scale, label};
use crate::style::{display_font_family, radius, space, tertiary};

impl PlayerApp {
    pub(super) fn setup_panel(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let (title, guidance, action) = if self.state.setup.bot.is_none() {
            (
                "Connect your Discord bot",
                "Grajek plays music through your own Discord bot. Paste its token to connect.",
                "Connect a bot",
            )
        } else {
            (
                "Choose where to play",
                "Pick the Discord server and voice channel where Grajek plays.",
                "Choose destination",
            )
        };
        let (title_size, title_line) = heading_scale(window);
        div()
            .id("idle-player")
            .track_focus(&self.controls_focus)
            .tab_stop(false)
            .flex()
            .flex_none()
            .flex_col()
            .gap(space::GROUP)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .bg(theme.muted)
                    .rounded(radius::LG)
                    .p(if compact(window) {
                        space::DETAIL
                    } else {
                        space::INSET
                    })
                    .child(
                        div()
                            .text_xs()
                            .line_height(px(16.))
                            .text_color(tertiary())
                            .child("Set up"),
                    )
                    .child(
                        div()
                            .text_size(title_size)
                            .line_height(title_line)
                            .font_weight(FontWeight::SEMIBOLD)
                            .when_some(display_font_family(), Styled::font_family)
                            .child(label("title", title.into(), &self.help)),
                    )
                    .child(
                        div()
                            .text_sm()
                            .line_height(px(20.))
                            .text_color(theme.muted_foreground)
                            .child(guidance),
                    )
                    .child(
                        div().flex().mt_2().child(
                            self.focus
                                .button("setup-next-step")
                                .primary()
                                .label(action)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.retire_search(cx);
                                    this.setup_starting = false;
                                    this.settings_open = true;
                                    this.help.dismiss(cx);
                                    this.focus_settings(window, cx);
                                    cx.notify();
                                })),
                        ),
                    ),
            )
            .children(self.error(cx))
            .test_support()
            .into_any_element()
    }
}
