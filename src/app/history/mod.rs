mod actions;

pub(in crate::app) use actions::ClearStep;

use gpui_kit::component::{
    ActiveTheme, Disableable, IconName, Sizable, button::ButtonRounded, button::ButtonVariants,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, Styled, TestSupportExt, Window, div,
    px,
};

use super::fmt::title_or_url_id;
use super::sections::TrackTarget;
use super::sections::lists::ROW_HEIGHT;
use super::sections::lists::{Tab, TabPrev};
use super::sections::rows::LEADING_SLOT;
use super::ui::help::HelpExt;
use super::{PlayerApp, Popup, Section};
use crate::history::HistoryEntry;

impl PlayerApp {
    pub(super) fn history_row(
        &self,
        index: usize,
        entry: &HistoryEntry,
        window: &Window,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        #[cfg(test)]
        let _row_timer = crate::app::ui::row_probe::RowTimer::start();
        let title = title_or_url_id(entry.title.as_deref(), &entry.url);
        let play_url = entry.url.clone();
        let menu_open =
            matches!(&self.popup, Some(Popup::Row(TrackTarget::History(key))) if key == &entry.url);
        self.track_row(
            ("history-row", index).into(),
            &self.history_scroll.rows[index].1,
            ROW_HEIGHT,
            menu_open,
            window,
            cx,
        )
        .when(index + 1 < self.state.history.len(), |row| {
            row.child(Section::separator())
        })
        .on_key_down(cx.listener(move |this, event, window, cx| {
            if !matches!(this.popup, Some(Popup::Row(_))) {
                this.list_key(Section::History, index, event, window, cx);
            }
        }))
        .child(
            div().w(LEADING_SLOT).flex_none().child(
                self.focus
                    .button(("history-play", index))
                    .key_context("PlayerList")
                    .on_action(cx.listener(move |this, _: &Tab, window, cx| {
                        this.list_tab(Section::History, index, 0, false, window, cx);
                    }))
                    .on_action(cx.listener(move |this, _: &TabPrev, window, cx| {
                        this.list_tab(Section::History, index, 0, true, window, cx);
                    }))
                    .icon(IconName::Play)
                    .ghost()
                    .with_size(px(24.))
                    .rounded(ButtonRounded::Size(px(12.)))
                    .accessibility_label(format!("Replay {title}. Replaces what is playing"))
                    .help("Replay. Replaces what is playing.", &self.help)
                    .disabled(!self.play_enabled())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.play_url(play_url.clone(), window, cx);
                    })),
            ),
        )
        .child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .text_color(cx.theme().foreground)
                .child(super::fmt::label(
                    ("history-title", index),
                    title,
                    &self.help,
                )),
        )
        .children(entry.duration().map(Self::duration_cell))
        .child(self.row_menu(Section::History, index, index as u64, cx))
        .test_support()
    }
}
