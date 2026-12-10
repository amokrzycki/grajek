mod actions;

pub(in crate::app) use actions::ClearStep;

use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::{Context, IntoElement, ParentElement, Styled, TestSupportExt, Window, div};

use super::fmt::title_or_url_id;
use super::sections::lists::ROW_HEIGHT;
use super::sections::rows::LEADING_SLOT;
use super::{PlayerApp, Section};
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
        self.track_row(
            Section::History,
            index,
            index as u64,
            ("history-row", index).into(),
            ROW_HEIGHT,
            None,
            |_, _, _, _| {},
            window,
            cx,
        )
        .child(div().w(LEADING_SLOT).flex_none().child(self.leading_action(
            ("history-play", index).into(),
            IconName::Play,
            format!("Replay {title}. Replaces what is playing"),
            "Replay. Replaces what is playing.",
            &entry.url,
            Section::History,
            index,
            cx,
        )))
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
