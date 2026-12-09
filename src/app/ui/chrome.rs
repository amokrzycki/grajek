//! The window header and the playback error callout.

use gpui_kit::assets::IconName as AudioIcon;
use gpui_kit::component::{ActiveTheme, Icon, Sizable, Size, button::ButtonVariants};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Context, Focusable, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, TestSupportExt, div, px,
};

use super::super::fmt::label;
use super::super::{PlayerApp, motion};
use super::help::HelpExt;
use super::route::{connection, connection_color};
use super::stage::Listening;

impl PlayerApp {
    /// Today's connection context, kept in the header only while no stage card exists.
    fn header_connection(&self, cx: &Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let status_color = connection_color(&self.state, theme);
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .text_xs()
            .line_height(px(16.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .size(px(5.))
                            .flex_none()
                            .rounded_full()
                            .bg(status_color),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .text_color(if self.state.available {
                                theme.muted_foreground
                            } else {
                                status_color
                            })
                            .child(label(
                                "voice-status",
                                connection(&self.state).into(),
                                &self.help,
                            )),
                    ),
            )
            .children(self.state.setup.destination.as_ref().map(|destination| {
                div()
                    .flex()
                    .min_w_0()
                    .text_color(theme.muted_foreground)
                    .child(label(
                        "voice-destination",
                        format!("{} / {}", destination.guild_name, destination.channel_name),
                        &self.help,
                    ))
            }))
    }

    pub(in crate::app) fn header(&self, cx: &Context<Self>) -> impl IntoElement {
        let (settings_icon, settings_label) = if self.settings_open {
            (AudioIcon::ArrowLeft, "Back to player")
        } else {
            (AudioIcon::Settings, "Discord settings")
        };
        // With no stage card the header keeps the connection context until the
        // route pill takes the slot.
        let show_connection = matches!(self.listening(), Listening::Nothing | Listening::Setup);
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
            .when(show_connection, |header| {
                header.child(self.header_connection(cx))
            })
            .when(!show_connection, |header| {
                header.child(div().flex_1()).h(px(24.))
            })
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap_1()
                    .track_focus(&self.voice_focus)
                    .tab_stop(false)
                    .when(self.state.can_leave_voice(), |row| {
                        row.child(self.leave_button(cx))
                    })
                    .child(
                        self.focus
                            .button("settings")
                            .icon(settings_icon)
                            .accessibility_label(settings_label)
                            .help(settings_label, &self.help)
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
