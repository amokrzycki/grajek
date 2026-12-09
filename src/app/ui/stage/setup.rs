//! First-run guidance and the idle queue panel while nothing is confirmed.
use gpui_kit::component::{ActiveTheme, button::ButtonVariants};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled,
    TestSupportExt, Window, div, px,
};

use crate::style::space;

use crate::app::PlayerApp;
use crate::app::fmt::{heading_scale, label};

impl PlayerApp {
    pub(in crate::app) fn idle_player(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let error = self.error(cx);
        let panel = div()
            .id("idle-player")
            .track_focus(&self.controls_focus)
            .tab_stop(false)
            .flex()
            .flex_none()
            .flex_col();
        if self.state.available {
            panel
                .gap(space::GROUP)
                .when(!self.state.queue.is_empty(), |panel| {
                    panel.child(div().flex().child(self.play_queue_button(cx)))
                })
                .children(error)
                .test_support()
                .into_any_element()
        } else {
            let (title, guidance, action) = if self.state.setup.bot.is_none() {
                (
                    "Connect your Discord bot",
                    "Set up a bot to play YouTube in your Discord voice channel.",
                    "Connect a bot",
                )
            } else {
                (
                    "Choose where to play",
                    "Select a server and voice channel in Discord settings.",
                    "Choose destination",
                )
            };
            panel
                .gap(space::DETAIL)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(space::TIGHT)
                        .child({
                            let (title_size, title_line) = heading_scale(window);
                            div()
                                .text_size(title_size)
                                .line_height(title_line)
                                .font_weight(FontWeight::SEMIBOLD)
                                .when_some(crate::style::display_font_family(), Styled::font_family)
                                .child(label("title", title.into(), &self.help))
                        })
                        .child(
                            div()
                                .text_sm()
                                .line_height(px(20.))
                                .text_color(cx.theme().muted_foreground)
                                .child(guidance),
                        ),
                )
                .child(
                    div().flex().child(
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
                )
                .children(error)
                .test_support()
                .into_any_element()
        }
    }
}
