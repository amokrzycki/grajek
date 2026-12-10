//! Up next: queue rows, keyboard reordering and the Next row.

mod options;

use std::time::Instant;

use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Styled,
    TestSupportExt, Window, div, px,
};

use crate::player::Command;
use crate::queue::QueueItem;

use super::fmt::label_with_tooltip;
use super::{PlayerApp, Popup, Section};

impl PlayerApp {
    /// Alt+Up / Alt+Down move the entry holding focus; Delete removes it. Handles are keyed by
    /// entry id, so focus follows a moved entry.
    fn queue_key(&mut self, id: u64, position: usize, event: &KeyDownEvent, now: Instant) {
        let modifiers = &event.keystroke.modifiers;
        if !self.state.controller_ready {
            return;
        }
        match event.keystroke.key.as_str() {
            "up" if modifiers.alt && position > 0 => {
                self.motion.asked_to_move(id, position, now);
                self.send(Command::Shift { id, up: true });
            }
            "down" if modifiers.alt && position + 1 < self.state.queue.len() => {
                self.motion.asked_to_move(id, position, now);
                self.send(Command::Shift { id, up: false });
            }
            "delete" if !modifiers.alt && !modifiers.control && !modifiers.shift => {
                self.send(Command::Dequeue(id));
            }
            _ => {}
        }
    }

    pub(in crate::app) fn row_wash(
        &self,
        position: usize,
        id: u64,
        window: &Window,
        cx: &gpui_kit::App,
    ) -> Option<gpui_kit::Hsla> {
        self.frame.wash(id, cx.theme().primary).filter(|_| {
            // The wash's bg would overwrite the keyboard-focus row background.
            !(self.focus.keyboard
                && self.queue_scroll.rows[position]
                    .1
                    .contains_focused(window, cx))
        })
    }

    pub(super) fn queue_row(
        &self,
        position: usize,
        item: &QueueItem,
        window: &Window,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        #[cfg(test)]
        let _row_timer = crate::app::ui::row_probe::RowTimer::start();
        let theme = cx.theme();
        let id = item.id;
        let next = position == 0;
        let wash = self.row_wash(position, id, window, cx);
        self.track_row(
            ("queue-row", id).into(),
            &self.queue_scroll.rows[position].1,
            window,
            cx,
        )
        .when_some(wash, Styled::bg)
        .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
            if !matches!(this.popup, Some(Popup::Row(_))) {
                this.list_key(Section::Queue, position, event, window, cx);
                this.queue_key(id, position, event, cx.background_executor().now());
            }
        }))
        .child(
            div()
                .w(px(24.))
                .flex_none()
                .text_right()
                .text_xs()
                .font_features(crate::style::tnum())
                .text_color(theme.muted_foreground)
                .child(format!("{}", position + 1)),
        )
        .child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .font_weight(if next {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .text_color(theme.foreground)
                .child(label_with_tooltip(
                    ("queue-title", id),
                    item.label().to_owned(),
                    item.tooltip(),
                    &self.help,
                )),
        )
        .when(self.is_favorite_url(&item.url), |row| {
            row.child(Self::saved_label(
                ("queue-saved", id),
                self.saved_label_color(&item.url, cx),
            ))
        })
        .child(self.row_menu(Section::Queue, position, id, cx))
        .test_support()
    }

    pub(super) fn queue_list(&self, cx: &Context<Self>) -> impl IntoElement {
        let count = self.state.queue.len();
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap_1()
            .child(if count == 0 {
                super::ui::empty("queue-empty", "Nothing up next.", cx).into_any_element()
            } else {
                self.scroll_list(Section::Queue, cx).into_any_element()
            })
    }
}
