//! The Playback menu: repeat, saved-queue and error preferences, and Clear queue.

use gpui_kit::component::{
    ActiveTheme, Disableable, FocusableExt, Icon, Selectable, Sizable, button::ButtonVariants,
    popover::Popover, switch::Switch,
};
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, TestSupportExt, div, px,
};

use gpui_kit::prelude::FluentBuilder;

use crate::player::{Command, FAILURE_LIMIT, RepeatMode};
use crate::playlist::ImportStatus;
use crate::style;

use super::super::PlayerApp;
use super::super::Popup;
use super::super::ui::help::HelpExt;
use super::super::ui::menu::{Activate, layer2, menu_enter, menu_item};

/// The repeat radio items, in menu order.
const REPEAT_ITEMS: [(RepeatMode, &str); 3] = [
    (RepeatMode::Off, "Off"),
    (RepeatMode::Track, "Repeat track"),
    (RepeatMode::Queue, "Repeat queue"),
];

impl RepeatMode {
    /// The mode in words, for the footer trigger and its accessible name.
    fn words(self) -> &'static str {
        match self {
            Self::Off => "Repeat off",
            Self::Track => "Repeat track",
            Self::Queue => "Repeat queue",
        }
    }
}

impl PlayerApp {
    /// The footer's Playback menu trigger and popover. Values render only
    /// from the snapshot; the trigger names the repeat mode in words.
    pub(in crate::app) fn playback_menu(&self, cx: &Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let repeat = self.state.preferences.repeat;
        let name = format!(
            "Playback menu. {}. Remember queue, continue on error, clear queue",
            repeat.words()
        );
        let open = matches!(self.popup, Some(Popup::QueueOptions));
        layer2(
            Popover::new("queue-options-popover")
                .open(open)
                .anchor(gpui_kit::Anchor::TopLeft)
                .on_open_change(cx.listener(|this, open: &bool, window, cx| {
                    this.popup = open.then_some(Popup::QueueOptions);
                    this.help.dismiss(cx);
                    if *open && window.last_input_was_keyboard() {
                        cx.on_next_frame(window, |this, window, cx| {
                            if matches!(this.popup, Some(Popup::QueueOptions)) {
                                window.focus_next(cx);
                            }
                        });
                    }
                    cx.notify();
                }))
                .trigger(
                    self.focus
                        .button("queue-options")
                        .ghost()
                        .small()
                        .h(px(28.))
                        .accessibility_label(name.clone())
                        .help(name, &self.help)
                        .child(
                            Icon::new(gpui_kit::assets::IconName::Repeat)
                                .size(px(14.))
                                .flex_none()
                                .text_color(if repeat == RepeatMode::Off {
                                    theme.muted_foreground
                                } else {
                                    theme.primary
                                }),
                        )
                        .child(
                            div()
                                .id("queue-options-mode")
                                .text_sm()
                                .text_color(if repeat == RepeatMode::Off {
                                    theme.muted_foreground
                                } else {
                                    theme.foreground
                                })
                                .aria_label(repeat.words())
                                .child(repeat.words())
                                .test_support(),
                        )
                        .child(
                            Icon::new(if open {
                                gpui_kit::assets::IconName::ChevronUp
                            } else {
                                gpui_kit::assets::IconName::ChevronDown
                            })
                            .size(px(14.))
                            .flex_none()
                            .text_color(theme.muted_foreground),
                        ),
                )
                .child(menu_enter(
                    self.playback_menu_content(cx),
                    "queue-options-menu-enter",
                    cx,
                )),
            cx,
        )
    }

    fn playback_menu_content(
        &self,
        cx: &Context<Self>,
    ) -> gpui_kit::base::ObservedElement<gpui_kit::Stateful<gpui_kit::Div>> {
        let theme = cx.theme();
        let content = div()
            .id("queue-options-menu")
            .on_key_down(Self::menu_key)
            .flex()
            .flex_col()
            .gap(px(8.))
            .w(style::size::MENU)
            .max_h(px(392.))
            .overflow_y_scroll()
            .child(
                div()
                    .id("repeat-heading")
                    .text_xs()
                    .line_height(px(16.))
                    .text_color(theme.muted_foreground)
                    .child("Repeat")
                    .test_support(),
            );
        content
            .children(self.repeat_items(cx))
            .child(menu_detail(
                "After a track finishes. Next and Stop never repeat.",
            ))
            .child(div().flex_none().h(px(1.)).bg(style::edge()))
            .child(self.preference_switch(
                "remember-queue",
                "Remember queue",
                "Restore pending tracks on launch. Turning off erases only the saved queue.",
                self.state.preferences.remember_queue,
                |this, enabled| {
                    this.send(Command::RememberQueue(enabled));
                },
                cx,
            ))
            .child(self.preference_switch(
                "continue-on-error",
                "Continue on error",
                format!("Skip unplayable tracks. Stop after {FAILURE_LIMIT} in a row."),
                self.state.preferences.continue_on_error,
                |this, enabled| {
                    this.send(Command::ContinueOnError(enabled));
                },
                cx,
            ))
            .child(div().flex_none().h(px(1.)).bg(style::edge()))
            .child(
                menu_item(
                    self.focus,
                    "queue-clear",
                    "Clear queue",
                    !self.state.controller_ready
                        || (self.state.queue.is_empty()
                            && self.state.import != ImportStatus::Importing),
                )
                .key_context("PlayerMenuControl")
                .on_action(cx.listener(|this, _: &Activate, _, _| {
                    this.send_clear_queue();
                }))
                .on_click(cx.listener(|this, _, _, _| {
                    this.send_clear_queue();
                })),
            )
            .child(menu_detail(
                "Keeps the current track and cancels playlist imports.",
            ))
            .test_support()
    }

    /// The three repeat radio items; the selected state renders from the snapshot.
    fn repeat_items(&self, cx: &Context<Self>) -> Vec<gpui_kit::AnyElement> {
        let theme = cx.theme();
        let disabled = !self.state.available;
        REPEAT_ITEMS
            .iter()
            .enumerate()
            .map(|(index, (mode, label))| {
                let selected = self.state.preferences.repeat == *mode;
                let target = *mode;
                menu_item(self.focus, ("repeat", index), *label, disabled)
                    .role(Role::MenuItemRadio)
                    .selected(selected)
                    .key_context("PlayerMenuControl")
                    .icon(
                        Icon::new(gpui_kit::assets::IconName::Check)
                            .size(px(14.))
                            .text_color(if selected {
                                theme.primary
                            } else {
                                theme.transparent
                            }),
                    )
                    .when(selected, |item| {
                        item.child(div().id(("repeat-mark", index)).w(px(0.)).test_support())
                    })
                    .on_action(cx.listener(move |this, _: &Activate, _, _| {
                        if this.state.available {
                            this.send(Command::Repeat(target));
                        }
                    }))
                    .on_click(cx.listener(move |this, _, _, _| {
                        if this.state.available {
                            this.send(Command::Repeat(target));
                        }
                    }))
                    .into_any_element()
            })
            .collect()
    }

    /// One labelled Switch row with its detail line; the value renders only
    /// from the snapshot.
    fn preference_switch(
        &self,
        id: &'static str,
        label: &'static str,
        detail: impl IntoElement,
        checked: bool,
        send: impl Fn(&mut Self, bool) + Clone + 'static,
        cx: &Context<Self>,
    ) -> gpui_kit::base::ObservedElement<gpui_kit::Stateful<gpui_kit::Div>> {
        let theme = cx.theme();
        let disabled = !self.state.available;
        div()
            .id(format!("{id}-row"))
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .text_sm()
                    .line_height(px(20.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.foreground)
                    .child(label)
                    .child(div().flex_1())
                    .child(
                        Switch::new(id)
                            .focus_ring(self.focus.keyboard)
                            .checked(checked)
                            .disabled(disabled)
                            .on_change(cx.listener(move |this, enabled, _, _| {
                                send(this, *enabled);
                            })),
                    ),
            )
            .child(detail)
            .test_support()
    }

    fn send_clear_queue(&self) {
        if self.state.controller_ready
            && (!self.state.queue.is_empty() || self.state.import == ImportStatus::Importing)
        {
            self.send(Command::ClearQueue);
        }
    }
}

fn menu_detail(text: impl IntoElement) -> impl IntoElement {
    div()
        .text_xs()
        .line_height(px(16.))
        .text_color(crate::style::tertiary())
        .child(text)
}
