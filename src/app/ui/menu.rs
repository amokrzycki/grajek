//! Popover activation keys, the shared layer-2 menu look and the menu enter transitions.

use gpui_kit::base::animation::EffectTransition;
use gpui_kit::component::{
    ActiveTheme, Disableable, Sizable, button::Button, button::ButtonVariants, popover::Popover,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    AnyElement, App, Context, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels,
    Styled, Window, div, px,
};

use crate::style;

use super::super::PlayerApp;
use super::super::Popup;
use super::super::motion::POPOVER_SPRING;
use super::focus::FocusPresentation;

gpui_kit::actions!(player_menu, [Activate]);

pub(in crate::app) fn init(cx: &mut gpui_kit::App) {
    // Popover's Enter binding otherwise shadows the native button activation.
    cx.bind_keys([
        gpui_kit::KeyBinding::new("enter", Activate, Some("PlayerMenuControl")),
        gpui_kit::KeyBinding::new("space", Activate, Some("PlayerMenuControl")),
    ]);
}

/// The layer-2 surface every popover shares: raised background, 1 px top edge,
/// radius 12, the S1 shadow and 6 px padding.
pub(in crate::app) fn layer2(popover: Popover, cx: &App) -> Popover {
    popover
        .bg(cx.theme().popover)
        .rounded(cx.theme().radius_lg)
        .border_t_1()
        .border_color(style::edge())
        .p(px(6.))
        .shadow(vec![
            gpui_kit::base::box_shadow(px(0.), px(10.), px(28.), px(0.), style::shadow_drop()),
            gpui_kit::base::box_shadow(px(0.), px(2.), px(6.), px(0.), style::shadow_edge()),
        ])
}

/// One menu item: 28 px tall, radius 6, 14 px text, quiet at rest, hover
/// background on hover, the keyboard focus line via the window policy and
/// 0.4 opacity while disabled. `activate` runs on both keyboard activation
/// and click; a disabled item never reaches it.
pub(in crate::app) fn menu_item(
    focus: FocusPresentation,
    id: impl Into<ElementId>,
    label: impl Into<gpui_kit::SharedString>,
    disabled: bool,
    cx: &Context<PlayerApp>,
    activate: impl Fn(&mut PlayerApp, &mut Window, &mut Context<PlayerApp>) + Clone + 'static,
) -> Button {
    focus
        .button(id)
        .label(label)
        .child(div().flex_1())
        .ghost()
        .small()
        .w_full()
        .h(px(28.))
        .rounded(style::radius::XS)
        .disabled(disabled)
        .when(disabled, |item| item.opacity(0.4))
        .key_context("PlayerMenuControl")
        .on_action({
            let activate = activate.clone();
            cx.listener(move |this, _: &Activate, window, cx| activate(this, window, cx))
        })
        .on_click(cx.listener(move |this, _, window, cx| activate(this, window, cx)))
}

/// Menus mount only while open, so element state replays on every open.
/// Content enters on the shared `POPOVER_SPRING`, sliding `slide` up into its
/// resting place while fading in. Reduced motion passes the window clock's
/// `fade` instead: the kit's animation skips under reduced motion, so an
/// instant transition there would never fade at all.
pub(in crate::app) fn menu_enter(
    element: impl IntoElement + Styled + 'static,
    id: impl Into<ElementId>,
    slide: Pixels,
    fade: Option<f32>,
) -> AnyElement {
    if let Some(fade) = fade {
        return div().opacity(fade).child(element).into_any_element();
    }
    let (settle, spring) = gpui_kit::sampled_easing(POPOVER_SPRING, 0.001);
    EffectTransition::new(settle)
        .ease(spring)
        .slide_y(slide, px(0.))
        .fade(0., 1.)
        .apply(element, id)
        .into_any_element()
}

impl PlayerApp {
    /// Opens or closes one shared layer-2 popover: only one popup owns the
    /// window, tooltips dismiss, and a keyboard open focuses the first
    /// enabled item once the content has mounted.
    pub(in crate::app) fn set_popup(
        &mut self,
        open: bool,
        popup: Popup,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.popup = open.then_some(popup.clone());
        self.help.dismiss(cx);
        if open && window.last_input_was_keyboard() {
            cx.on_next_frame(window, move |this, window, cx| {
                if this.popup.as_ref() == Some(&popup) {
                    window.focus_next(cx);
                }
            });
        }
        cx.notify();
    }
}
