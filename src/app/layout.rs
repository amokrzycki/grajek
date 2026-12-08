//! Region composition of the player window: notice, listening, composer and lists.

use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, Icon};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Render,
    StatefulInteractiveElement, Styled, TestSupportExt, Window, div, px,
};

use crate::style::space;

use super::PlayerApp;
use super::fmt;
use super::sections::Section;
use super::ui;
use super::ui::help::HelpExt;

impl PlayerApp {
    /// The persistent controller notice, as text on the card color.
    fn notice(&self, cx: &Context<Self>) -> Option<impl IntoElement> {
        let theme = cx.theme();
        let notice = self.state.notice.as_ref()?;
        let tip = notice.clone();
        Some(
            div()
                .id("notice")
                .role(gpui_kit::Role::Alert)
                .flex_none()
                .w_full()
                .px_2()
                .py_1()
                .rounded(theme.radius)
                .bg(theme.muted)
                .flex()
                .items_start()
                .gap_1()
                .text_xs()
                .line_height(px(16.))
                .text_color(theme.foreground)
                .when_some(self.frame.notice_fade(), Styled::opacity)
                .child(
                    Icon::new(IconName::Info)
                        .size(px(12.))
                        .flex_none()
                        .text_color(theme.muted_foreground),
                )
                .child(div().min_w_0().line_clamp(2).child(notice.clone()))
                .help(tip, &self.help)
                .test_support(),
        )
    }
}

impl Render for PlayerApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.focus = ui::FocusPresentation::from_window(window);
        self.frame = self.motion_frame(window, cx);
        if self.components.check_pending {
            self.check_components(cx);
        }
        if self.components.open {
            return self.components_surface(window, cx);
        }
        self.help.enable(
            !self.settings_open && !self.queue_options_open && self.row_menu.is_none(),
            cx,
        );
        let help = self.help.clone();
        let theme = cx.theme();
        if self.settings_open {
            return self.settings_surface(window, cx);
        }
        // Related controls sit 4–8px apart; the three jobs (listening, adding music, up next)
        // are separated by larger, unequal gaps so they read as regions without borders.
        let compact = window.viewport_size().height <= fmt::COMPACT_HEIGHT;
        let (after_header, before_composer, before_queue) = if compact {
            (px(8.), px(12.), px(8.))
        } else {
            (px(12.), px(16.), px(12.))
        };
        let has_listening = !self.idle()
            || !self.state.available
            || !self.state.queue.is_empty()
            || self.error(cx).is_some();
        let listening = if self.idle() {
            self.idle_player(window, cx)
        } else {
            self.active_player(window, cx).into_any_element()
        };
        self.entering_surface(div())
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .font_family(theme.font_family.clone())
            .p(space::INSET)
            .text_sm()
            .flex()
            .flex_col()
            .overflow_hidden()
            .capture_any_mouse_down(move |_, _, cx| help.dismiss(cx))
            .capture_key_down({
                let help = self.help.clone();
                move |event: &KeyDownEvent, _, cx| {
                    if !ui::help_key(event.keystroke.key.as_str()) {
                        help.dismiss(cx);
                    }
                }
            })
            // The kit's tabs cannot take focus, so Ctrl+1 / Ctrl+2 switch sections.
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                this.search_escape(event, window, cx);
                if event.keystroke.modifiers.control {
                    match event.keystroke.key.as_str() {
                        "1" => this.activate_section(Section::Queue, window, cx),
                        "2" => this.activate_section(Section::History, window, cx),
                        "3" => this.activate_section(Section::Favorites, window, cx),
                        _ => {}
                    }
                }
            }))
            .child(self.header(cx))
            .children(self.notice(cx))
            .when(has_listening, |root| {
                root.child(div().mt(after_header).child(listening))
            })
            .child(
                div()
                    .mt(if has_listening {
                        before_composer
                    } else {
                        after_header
                    })
                    .child(self.composer(window, cx)),
            )
            .child(
                div()
                    .mt(before_queue)
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(self.sections(window, cx)),
            )
            .child(self.audio_footer(window, cx))
            .child(self.help.overlay.clone())
            .into_any_element()
    }
}
