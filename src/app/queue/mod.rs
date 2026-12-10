//! Up next: queue rows, keyboard reordering and the Next row.

mod options;

use std::time::Instant;

use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Styled, TestSupportExt,
    Window, div, px,
};

use crate::player::Command;
use crate::queue::QueueItem;

use super::fmt::label_with_tooltip;
use super::sections::TrackTarget;
use super::{PlayerApp, Popup, Section};

impl PlayerApp {
    /// Alt+Up / Alt+Down move the entry holding focus; Delete removes it. Handles are keyed by
    /// entry id, so focus follows a moved entry.
    pub(super) fn queue_key(
        &mut self,
        id: u64,
        position: usize,
        event: &KeyDownEvent,
        now: Instant,
    ) {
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
    ) -> gpui_kit::AnyElement {
        #[cfg(test)]
        let _row_timer = crate::app::ui::row_probe::RowTimer::start();
        if position == 0 {
            return self.next_row(item, window, cx).into_any_element();
        }
        let theme = cx.theme();
        let id = item.id;
        let wash = self.row_wash(position, id, window, cx);
        let menu_open =
            matches!(&self.popup, Some(Popup::Row(TrackTarget::Queue(key))) if *key == id);
        self.track_row(
            ("queue-row", id).into(),
            &self.queue_scroll.rows[position].1,
            super::sections::lists::ROW_HEIGHT,
            menu_open,
            window,
            cx,
        )
        .when_some(wash, Styled::bg)
        .when(position + 1 < self.state.queue.len(), |row| {
            row.child(Section::separator())
        })
        .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
            if !matches!(this.popup, Some(Popup::Row(_))) {
                this.list_key(Section::Queue, position, event, window, cx);
                this.queue_key(id, position, event, cx.background_executor().now());
            }
        }))
        .child(
            div()
                .w(super::sections::rows::LEADING_SLOT)
                .flex_none()
                .text_right()
                .text_xs()
                .line_height(px(16.))
                .font_features(crate::style::tnum())
                .text_color(crate::style::tertiary())
                .child((position + 1).to_string()),
        )
        .child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .text_color(theme.foreground)
                .child(label_with_tooltip(
                    ("queue-title", id),
                    item.label().to_owned(),
                    item.tooltip(),
                    &self.help,
                )),
        )
        .when(self.is_favorite_url(&item.url), |row| {
            row.child(self.saved_heart(("queue-saved", id), &item.url, cx))
        })
        .child(self.row_menu(Section::Queue, position, id, cx))
        .test_support()
        .into_any_element()
    }
}
