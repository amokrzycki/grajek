//! The window header and the playback error callout.

use gpui_kit::assets::IconName as AudioIcon;
use gpui_kit::component::{ActiveTheme, Icon, Sizable, Size, button::ButtonVariants};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    AnyElement, Context, Focusable, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, TestSupportExt, Window, div, px,
};

use super::super::{PlayerApp, motion};
use super::help::HelpExt;
use super::stage::Listening;

impl PlayerApp {
    /// The route pill and its capsule lead the header while no stage card exists.
    fn header_connection(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap(px(8.))
            .child(self.route_pill(window, cx))
            .children(self.route_capsule(cx))
    }

    pub(in crate::app) fn header(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let middle: AnyElement = match self.listening() {
            Listening::Nothing | Listening::Setup => {
                self.header_connection(window, cx).into_any_element()
            }
            Listening::Stage(_) => div().flex_1().h(px(24.)).into_any_element(),
        };
        div()
            .id("player-header")
            .test_support()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.))
            .child(
                div()
                    .flex_none()
                    .text_size(px(17.))
                    .line_height(px(22.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .when_some(crate::style::display_font_family(), Styled::font_family)
                    .child("Grajek"),
            )
            .child(middle)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap_1()
                    .track_focus(&self.voice_focus)
                    .tab_stop(false)
                    .child(
                        self.focus
                            .button("settings")
                            .icon(AudioIcon::Settings)
                            .accessibility_label("Discord settings")
                            .help("Discord settings", &self.help)
                            .ghost()
                            .with_size(Size::Size(px(28.)))
                            .flex_none()
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.retire_search(cx);
                                this.help.dismiss(cx);
                                this.setup_starting = false;
                                this.settings_open = !this.settings_open;
                                this.close_popups();
                                if this.settings_open {
                                    this.focus_settings(window, cx);
                                } else {
                                    window.focus(&this.input.read(cx).focus_handle(cx), cx);
                                }
                                cx.notify();
                            })),
                    ),
            )
    }

    /// Keep failures readable without displacing the scrolling list.
    pub(in crate::app) fn error(&self, cx: &Context<Self>) -> Option<impl IntoElement> {
        let theme = cx.theme();
        let error = motion::displayed_error(&self.state)?;
        let tip = error.clone();
        Some(
            div()
                .id("error")
                .role(gpui_kit::Role::Alert)
                .flex()
                .flex_none()
                .w_full()
                .items_start()
                .gap(px(8.))
                .px(px(12.))
                .py(px(8.))
                .rounded(theme.radius_lg)
                .bg(crate::style::danger_surface())
                .text_size(px(13.))
                .line_height(px(18.))
                .text_color(theme.danger)
                .when_some(self.frame.error_fade(), Styled::opacity)
                .child(
                    Icon::new(AudioIcon::CircleAlert)
                        .size(px(16.))
                        .flex_none()
                        .mt(px(1.)),
                )
                .child(div().min_w_0().line_clamp(2).child(error))
                .help(tip, &self.help)
                .test_support(),
        )
    }
}
