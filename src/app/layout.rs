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
        // The queue list and its first row record their bounds while this
        // frame paints; unpainted entries never become flight origins or slots.
        self.motion.painted.next_title.set(None);
        self.motion.painted.queue_list.set(None);
        self.focus = ui::FocusPresentation::from_window(window);
        self.frame = self.motion_frame(window, cx);
        self.motion.painted.slot.set(None);
        if self.components.check_pending {
            self.check_components(cx);
        }
        if self.components.open {
            return self.components_surface(window, cx);
        }
        self.help
            .enable(!self.settings_open && self.popup.is_none(), cx);
        let help = self.help.clone();
        let theme = cx.theme();
        if self.settings_open {
            return self.settings_surface(window, cx);
        }
        // The three jobs (stage, adding music, up next) are separated by larger,
        // unequal gaps so they read as regions without borders.
        let compact = fmt::compact(window);
        let (after_header, before_composer, before_queue) = if compact {
            (px(8.), px(10.), px(14.))
        } else {
            (px(10.), px(12.), px(14.))
        };
        let listening = self.listening_surface(window, cx);
        let has_listening = listening.is_some();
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
            // Ctrl+1/2/3 switch sections from anywhere, including outside the lists.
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
            .child(self.header(window, cx))
            .children(self.notice(cx))
            .when_some(listening, |root, listening| {
                root.child(div().mt(after_header).child(listening))
            })
            .child(
                div()
                    .mt(if has_listening {
                        before_composer
                    } else {
                        after_header
                    })
                    .when_some(self.dimmed(), Styled::opacity)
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
            .children(self.rise_overlay(window, cx))
            .child(self.help.overlay.clone())
            .into_any_element()
    }
}
