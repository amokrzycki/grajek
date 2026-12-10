use super::super::PlayerApp;
use super::super::fmt::{clock, label};
use super::super::ui::help::HelpExt;
use crate::search::{ResultItem, SearchPhase};
use gpui_kit::component::{
    ActiveTheme, Sizable, button::ButtonVariants, scroll::ScrollableElement,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, TestSupportExt, div, px,
};

/// One search result row: title, channel, duration or Live.
const ROW_HEIGHT: gpui_kit::Pixels = px(52.);

impl PlayerApp {
    fn search_row(&self, index: usize, item: &ResultItem, cx: &Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let Some(session) = &self.search_ui.current else {
            return div().into_any_element();
        };
        let selected = session.selected.as_deref() == Some(item.id());
        let title = item.title.as_deref().unwrap_or("Title unavailable");
        let channel = item.channel.as_deref().unwrap_or("Channel unavailable");
        let duration = if item.live {
            "Live".to_string()
        } else {
            item.duration
                .map_or_else(|| "Duration unavailable".to_string(), clock)
        };
        let full = format!("{title}, {channel}, {duration}");
        let video_id = item.id().to_owned();
        div()
            .id(format!("search-row-{index}"))
            .role(gpui_kit::Role::ListBoxOption)
            .aria_label(full.clone())
            .aria_selected(selected)
            .test_support()
            .track_focus(&session.rows[index])
            .tab_stop(true)
            .cursor_pointer()
            .flex_none()
            .h(ROW_HEIGHT)
            .w_full()
            .min_w_0()
            .relative()
            .px(px(10.))
            .mx(px(2.))
            .rounded(theme.radius)
            .border_1()
            .border_color(if selected {
                theme.primary
            } else {
                theme.transparent
            })
            .when(selected, |row| row.bg(theme.accent))
            .hover(|row| row.bg(theme.muted))
            .focus_visible(|row| row.border_color(theme.ring))
            .help(full, &self.help)
            // A quiet rule separates neighbours inside the group; it paints inside
            // the row so the scroll's child indices stay one per result.
            .when(index > 0, |row| {
                row.child(
                    div()
                        .absolute()
                        .top_0()
                        .left(px(12.))
                        .right(px(2.))
                        .h(px(1.))
                        .bg(crate::style::separator()),
                )
            })
            .child(
                div()
                    .flex()
                    .min_w_0()
                    .text_sm()
                    .line_height(px(20.))
                    .child(label(
                        format!("search-title-{index}"),
                        title.into(),
                        &self.help,
                    )),
            )
            .child(
                div()
                    .flex()
                    .min_w_0()
                    .gap_2()
                    .text_xs()
                    .line_height(px(16.))
                    .text_color(theme.muted_foreground)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(channel.to_owned()),
                    )
                    .child(
                        div()
                            .flex_none()
                            .font_features(crate::style::tnum())
                            .text_color(crate::style::tertiary())
                            .child(duration),
                    ),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                if let Some(session) = &this.search_ui.current {
                    window.focus(&session.rows[index], cx);
                }
                this.select_search(video_id.clone(), cx);
            }))
            .on_key_down(cx.listener(move |this, event, window, cx| {
                this.search_row_key(index, event, window, cx);
            }))
            .into_any_element()
    }

    pub(in crate::app) fn search_queue_next_help(&self, title: &str) -> String {
        let mut help =
            format!("Queue next: {title}. Plays after the current track; does not interrupt it.");
        if self.state.preferences.repeat == crate::player::RepeatMode::Track {
            help.push(' ');
            help.push_str(super::super::composer::REPEAT_TRACK_NOTE);
        }
        help
    }

    /// The results list in its grouped container; the non-result states keep the
    /// scroll surface without the group colour, because the composer's row
    /// carries their message.
    fn search_body(
        &self,
        phase: Option<&SearchPhase>,
        cx: &Context<Self>,
    ) -> gpui_kit::Stateful<gpui_kit::Div> {
        let results = matches!(phase, Some(SearchPhase::Results(_)));
        let mut body = div()
            .id("search-list")
            .role(if results {
                gpui_kit::Role::ListBox
            } else {
                gpui_kit::Role::Group
            })
            .aria_label("YouTube search results")
            .flex_1()
            .min_h_0()
            .mt(px(8.))
            .overflow_y_scroll()
            .track_scroll(&self.search_ui.scroll)
            .pr_3();
        if let Some(SearchPhase::Results(results)) = phase {
            body = body
                .bg(crate::style::group())
                .rounded(cx.theme().radius_lg)
                .py(px(2.))
                .children(
                    results
                        .items
                        .iter()
                        .enumerate()
                        .map(|(index, item)| self.search_row(index, item, cx)),
                );
        }
        body
    }

    /// "{n} results" on the left, Back on the right.
    fn search_header(&self, phase: Option<&SearchPhase>, cx: &Context<Self>) -> impl IntoElement {
        let heading = match phase {
            Some(SearchPhase::Results(results)) => match results.items.len() {
                1 => "1 result".into(),
                count => format!("{count} results"),
            },
            _ => "YouTube search".into(),
        };
        div()
            .flex_none()
            .h(px(28.))
            .flex()
            .items_center()
            .justify_between()
            .min_w_0()
            .child(
                div()
                    .id("search-heading")
                    .text_size(px(15.))
                    .line_height(px(20.))
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .min_w_0()
                    .truncate()
                    .aria_label(heading.clone())
                    .child(heading)
                    .test_support(),
            )
            .child(
                self.focus
                    .button("search-cancel")
                    .label("Back")
                    .accessibility_label("Back")
                    .help(
                        "Close the search and keep the text in the link field.",
                        &self.help,
                    )
                    .ghost()
                    .small()
                    .on_click(cx.listener(|this, _, window, cx| this.close_search(window, cx))),
            )
    }

    pub(in crate::app) fn search_collection(&self, cx: &Context<Self>) -> AnyElement {
        let phase = self.search_phase();
        let body = self.search_body(phase, cx);
        div()
            .id("search-region")
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(self.search_header(phase, cx))
            .child(
                body.vertical_scrollbar(&self.search_ui.scroll)
                    .test_support(),
            )
            .test_support()
            .into_any_element()
    }
}
