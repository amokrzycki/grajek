//! The route pill, its capsule and the destination menu it opens.

use gpui_kit::assets::IconName as AudioIcon;
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable, button::ButtonRounded, button::ButtonVariants, popover::Popover,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, TestSupportExt, Window, div, px,
};

use crate::discord::setup::Request;
use crate::player::Command;
use crate::style;

use crate::app::settings::destination_label;
use crate::app::ui::help::HelpExt;
use crate::app::ui::menu::{Activate, route_menu_enter};

use super::super::PlayerApp;
use super::state::{
    Capsule, RouteState, capsule, pill_name, pill_text, route_color, route_state, status_line,
};
use crate::app::Popup;

impl PlayerApp {
    /// Opens or closes the route menu; no other popup may stay open beside it.
    fn set_route_menu(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.popup = open.then_some(Popup::Route);
        if open {
            self.sync_selectors(window, cx);
            self.browse_destination_channels();
        }
        self.help.dismiss(cx);
        if open && window.last_input_was_keyboard() {
            cx.on_next_frame(window, |this, window, cx| {
                if this.route_menu_open() {
                    window.focus_next(cx);
                }
            });
        }
        cx.notify();
    }

    /// After startup nothing is browsed, so the channel Select would stay disabled.
    fn browse_destination_channels(&self) {
        if self.state.setup.browsing.is_none()
            && let Some(destination) = &self.state.setup.destination
        {
            self.send(Command::Setup(Request::Channels(destination.guild)));
        }
    }

    fn open_route_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.retire_search(cx);
        self.help.dismiss(cx);
        self.setup_starting = false;
        self.settings_open = true;
        self.close_popups();
        self.focus_settings(window, cx);
        cx.notify();
    }

    pub(in crate::app) fn route_capsule(&self, cx: &Context<Self>) -> Option<impl IntoElement> {
        let theme = cx.theme();
        let capsule = capsule(&self.state, route_state(&self.state))?;
        let base = div()
            .id("route-capsule")
            .flex()
            .flex_none()
            .items_center()
            .h(crate::style::size::CAPSULE)
            .px(px(8.))
            .rounded_full()
            .bg(theme.secondary)
            .text_xs()
            .line_height(px(16.))
            .text_color(theme.muted_foreground);
        Some(match capsule {
            Capsule::Label(text) => base.child(text).test_support(),
            Capsule::Listeners(count) => base
                .relative()
                .gap(px(4.))
                .font_features(crate::style::tnum())
                .aria_label(format!("{count} listening"))
                .child(
                    Icon::new(AudioIcon::Users)
                        .size(px(13.))
                        .flex_none()
                        .text_color(theme.muted_foreground),
                )
                .child(self.listener_digits(count))
                .test_support(),
        })
    }

    /// The confirmed count, crossfading over the digits it replaced while the pulse runs.
    fn listener_digits(&self, count: u32) -> impl IntoElement {
        let digits = || div().id("route-listeners").relative().flex().test_support();
        match self.frame.listeners() {
            Some((from, progress)) => digits()
                .child(div().opacity(progress).child(count.to_string()))
                .children(from.map(|from| {
                    div()
                        .absolute()
                        .left_0()
                        .top_0()
                        .opacity(1.0 - progress)
                        .child(from.to_string())
                })),
            None => digits().child(count.to_string()),
        }
    }

    /// The pill button, wrapped in its route menu when the menu can be offered.
    pub(in crate::app) fn route_pill(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let route = route_state(&self.state);
        let theme = cx.theme();
        let text = pill_text(&self.state, route);
        let name = pill_name(&self.state, route);
        let button = self
            .focus
            .button("route-pill")
            .secondary()
            .small()
            .rounded(ButtonRounded::Size(theme.radius_lg))
            .accessibility_label(name.clone())
            .help(name, &self.help)
            .child(
                Icon::new(AudioIcon::Speaker)
                    .size(px(14.))
                    .flex_none()
                    .text_color(route_color(route, theme)),
            )
            .child(
                div()
                    .id("route-pill-text")
                    .max_w(crate::style::size::PILL_TEXT)
                    .min_w_0()
                    .truncate()
                    .text_xs()
                    .line_height(px(16.))
                    .when(route == RouteState::Unavailable, |text| {
                        text.text_color(theme.danger)
                    })
                    .child(text)
                    .test_support(),
            );
        if route == RouteState::NoBot {
            return button
                .on_click(cx.listener(|this, _, window, cx| {
                    this.open_route_settings(window, cx);
                }))
                .into_any_element();
        }
        let chevron = if self.route_menu_open() {
            AudioIcon::ChevronUp
        } else {
            AudioIcon::ChevronDown
        };
        let button = button.child(
            Icon::new(chevron)
                .size(px(14.))
                .flex_none()
                .text_color(theme.muted_foreground),
        );
        Popover::new("route-menu-popover")
            .open(self.route_menu_open())
            .on_open_change(cx.listener(|this, open: &bool, window, cx| {
                this.set_route_menu(*open, window, cx);
            }))
            .anchor(gpui_kit::Anchor::TopLeft)
            .rounded(theme.radius_lg)
            .border_t_1()
            .border_color(style::edge())
            .trigger(button)
            .child(route_menu_enter(
                self.route_menu_content(window, cx),
                "route-menu-enter",
                cx,
            ))
            .into_any_element()
    }

    fn route_menu_content(
        &self,
        window: &Window,
        cx: &Context<Self>,
    ) -> gpui_kit::base::ObservedElement<gpui_kit::Stateful<gpui_kit::Div>> {
        let theme = cx.theme();
        let destination = self.state.setup.destination.as_ref();
        let channel = destination.map_or_else(
            || "Choose a voice channel".into(),
            |destination| destination.channel_name.clone(),
        );
        let status = status_line(&self.state, route_state(&self.state));
        div()
            .id("route-menu")
            .role(gpui_kit::Role::Group)
            .aria_label("Playback destination")
            .flex()
            .flex_col()
            .gap(px(6.))
            .w(crate::style::size::MENU)
            .on_key_down(Self::menu_key)
            .child(
                div()
                    .id("route-playing-in")
                    .text_xs()
                    .line_height(px(16.))
                    .text_color(theme.muted_foreground)
                    .child("Playing in")
                    .test_support(),
            )
            .child(
                div()
                    .id("route-channel")
                    .text_size(crate::style::text::CHANNEL)
                    .line_height(crate::style::text::CHANNEL_LINE)
                    .font_weight(FontWeight::SEMIBOLD)
                    .min_w_0()
                    .child(channel)
                    .test_support(),
            )
            .children(destination.map(|destination| {
                div()
                    .id("route-server")
                    .text_xs()
                    .line_height(px(16.))
                    .text_color(theme.muted_foreground)
                    .min_w_0()
                    .child(destination.guild_name.clone())
                    .test_support()
            }))
            .child(
                div()
                    .id("route-status")
                    .role(gpui_kit::Role::Status)
                    .text_xs()
                    .line_height(px(16.))
                    .text_color(route_color(route_state(&self.state), theme))
                    .child(status),
            )
            .child(div().flex_none().h(px(1.)).bg(style::edge()))
            .child(destination_label("Server", self.server_unusable(), cx))
            .child(self.server_select(window, cx))
            .child(destination_label(
                "Voice channel",
                self.channel_unusable(),
                cx,
            ))
            .child(self.channel_select(window, cx))
            .child(div().flex_none().h(px(1.)).bg(style::edge()))
            .child(
                self.leave_button(cx)
                    .key_context("PlayerMenuControl")
                    .on_action(cx.listener(|this, _: &Activate, window, cx| {
                        this.leave_voice_from_menu(window, cx);
                    })),
            )
            .child(
                self.focus
                    .button("route-settings")
                    .icon(AudioIcon::Settings)
                    .label("Discord settings")
                    .child(div().flex_1())
                    .ghost()
                    .small()
                    .w_full()
                    .accessibility_label("Discord settings")
                    .key_context("PlayerMenuControl")
                    .on_action(cx.listener(|this, _: &Activate, window, cx| {
                        this.open_route_settings(window, cx);
                    }))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_route_settings(window, cx);
                    })),
            )
            .test_support()
    }
}
