//! The playback options popover: repeat, saved-queue and error preferences.

use gpui_kit::component::{
    ActiveTheme, Disableable, Sizable, button::ButtonVariants, popover::Popover,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    TestSupportExt, div, px,
};

use crate::player::{Command, FAILURE_LIMIT, RepeatMode};
use crate::playlist::ImportStatus;

use super::super::PlayerApp;
use super::super::Popup;
use super::super::ui::menu::{Activate, menu_enter};

impl PlayerApp {
    #[expect(
        clippy::too_many_lines,
        reason = "One popover keeps playback options, queue actions and their explanations together"
    )]
    pub(in crate::app) fn queue_options(&self, cx: &Context<Self>) -> impl IntoElement {
        let repeat = self.state.preferences.repeat;
        Popover::new("queue-options-popover")
            .open(matches!(self.popup, Some(Popup::QueueOptions)))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.popup = open.then_some(Popup::QueueOptions);
                this.help.dismiss(cx);
                cx.notify();
            }))
            .anchor(gpui_kit::Anchor::BottomLeft)
            .trigger(
                self.focus
                    .button("queue-options")
                    .label("Playback")
                    .ghost()
                    .small()
                    .dropdown_caret(true)
                    .when(repeat != RepeatMode::Off, |button| {
                        button.text_color(cx.theme().primary)
                    })
                    .accessibility_label(format!(
                        "Queue options. {}. Remember queue, continue on error, clear queue",
                        repeat.label()
                    )),
            )
            .child(menu_enter(
                div()
                    .id("queue-options-menu")
                    .on_key_down(Self::menu_key)
                    .flex()
                    .flex_col()
                    .w(crate::style::size::MENU)
                    .max_h(px(392.))
                    .overflow_y_scroll()
                    .gap_1()
                    .child(self.repeat_button(cx))
                    .child(menu_detail(
                        "After a track finishes. Next and Stop never repeat.",
                        cx,
                    ))
                    .child(self.remember_button(cx))
                    .child(menu_detail(
                        "Restore pending tracks on launch. Turning off erases only the saved queue.",
                        cx,
                    ))
                    .child(
                        self.focus
                            .button("continue-on-error")
                            .key_context("PlayerMenuControl")
                            .on_action(cx.listener(|this, _: &Activate, _, _| {
                                if this.state.available {
                                    this.send(Command::ContinueOnError(
                                        !this.state.preferences.continue_on_error,
                                    ));
                                }
                            }))
                            .label(if self.state.preferences.continue_on_error {
                                "Continue on error: On"
                            } else {
                                "Continue on error: Off"
                            })
                            .child(div().flex_1())
                            .ghost()
                            .small()
                            .w_full()
                            .disabled(!self.state.available)
                            .on_click(cx.listener(|this, _, _, _| {
                                this.send(Command::ContinueOnError(
                                    !this.state.preferences.continue_on_error,
                                ));
                            })),
                    )
                    .child(menu_detail(
                        format!(
                            "Skip unplayable queued tracks. Stop after {FAILURE_LIMIT} in a row."
                        ),
                        cx,
                    ))
                    .child(
                        div()
                            .mt_2()
                            .pt_2()
                            .border_t_1()
                            .border_color(crate::style::separator())
                            .child(
                                self.focus
                                    .button("queue-clear")
                                    .key_context("PlayerMenuControl")
                                    .on_action(cx.listener(|this, _: &Activate, _, _| {
                                        if this.state.controller_ready
                                            && (!this.state.queue.is_empty()
                                                || this.state.import == ImportStatus::Importing)
                                        {
                                            this.send(Command::ClearQueue);
                                        }
                                    }))
                                    .label("Clear queue")
                                    .child(div().flex_1())
                                    .ghost()
                                    .small()
                                    .w_full()
                                    .disabled(
                                        !self.state.controller_ready
                                            || (self.state.queue.is_empty()
                                                && self.state.import != ImportStatus::Importing),
                                    )
                                    .on_click(cx.listener(|this, _, _, _| {
                                        this.send(Command::ClearQueue);
                                    })),
                            ),
                    )
                    .child(menu_detail(
                        "Keeps the current track; cancels playlist imports.",
                        cx,
                    ))
                    .child(
                        div()
                            .pt_2()
                            .px_2()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child("Preferences save automatically."),
                    )
                    .test_support(),
                "queue-options-menu-enter",
                cx,
            ))
    }

    pub(super) fn repeat_button(&self, cx: &Context<Self>) -> impl IntoElement {
        self.focus
            .button("repeat")
            .key_context("PlayerMenuControl")
            .on_action(cx.listener(|this, _: &Activate, _, _| {
                if this.state.available {
                    this.send(Command::Repeat(this.state.preferences.repeat.next()));
                }
            }))
            .label(self.state.preferences.repeat.label())
            .child(div().flex_1())
            .accessibility_label(self.state.preferences.repeat.label())
            .ghost()
            .small()
            .w_full()
            .disabled(!self.state.available)
            .on_click(cx.listener(|this, _, _, _| {
                this.send(Command::Repeat(this.state.preferences.repeat.next()));
            }))
    }

    pub(super) fn remember_button(&self, cx: &Context<Self>) -> impl IntoElement {
        self.focus
            .button("remember-queue")
            .key_context("PlayerMenuControl")
            .on_action(cx.listener(|this, _: &Activate, _, _| {
                if this.state.available {
                    this.send(Command::RememberQueue(
                        !this.state.preferences.remember_queue,
                    ));
                }
            }))
            .label(if self.state.preferences.remember_queue {
                "Remember queue: On"
            } else {
                "Remember queue: Off"
            })
            .child(div().flex_1())
            .ghost()
            .small()
            .w_full()
            .disabled(!self.state.available)
            .on_click(cx.listener(|this, _, _, _| {
                this.send(Command::RememberQueue(
                    !this.state.preferences.remember_queue,
                ));
            }))
    }
}

fn menu_detail(text: impl IntoElement, cx: &Context<PlayerApp>) -> impl IntoElement {
    div()
        .px_2()
        .pb_1()
        .text_xs()
        .line_height(px(16.))
        .text_color(cx.theme().muted_foreground)
        .child(text)
}
