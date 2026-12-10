//! Popover activation keys, the shared layer-2 menu look and the menu enter transitions.

use gpui_kit::base::animation::EffectTransition;
use gpui_kit::component::{
    ActiveTheme, Disableable, Sizable, button::Button, button::ButtonVariants, popover::Popover,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{AnyElement, App, ElementId, IntoElement, ParentElement, Styled, div, hsla, px};

use crate::style;

use super::super::motion::{MENU_FADE, MENU_SLIDE, POPOVER_SPRING, ROUTE_SLIDE};
use super::focus::FocusPresentation;

gpui_kit::actions!(player_menu, [Activate]);

pub(in crate::app) fn init(cx: &mut App) {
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
            gpui_kit::base::box_shadow(px(0.), px(10.), px(28.), px(0.), hsla(0., 0., 0., 0.5)),
            gpui_kit::base::box_shadow(px(0.), px(2.), px(6.), px(0.), hsla(0., 0., 0., 0.3)),
        ])
}

/// One menu item: 28 px tall, radius 6, 14 px text, quiet at rest, hover
/// background on hover, the keyboard focus line via the window policy and
/// 0.4 opacity while disabled.
pub(in crate::app) fn menu_item(
    focus: FocusPresentation,
    id: impl Into<ElementId>,
    label: impl Into<gpui_kit::SharedString>,
    disabled: bool,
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
}

/// Menus mount only while open, so element state replays on every open.
pub(in crate::app) fn menu_enter(
    element: impl IntoElement + Styled + 'static,
    id: impl Into<ElementId>,
    cx: &App,
) -> AnyElement {
    if cx.reduce_motion() {
        return EffectTransition::new(MENU_FADE)
            .fade(0., 1.)
            .apply(element, id)
            .into_any_element();
    }
    let (settle, spring) = gpui_kit::sampled_easing(POPOVER_SPRING, 0.001);
    EffectTransition::new(settle)
        .ease(spring)
        .slide_y(MENU_SLIDE, px(0.))
        .fade(0., 1.)
        .apply(element, id)
        .into_any_element()
}

/// The route menu slides down from its pill on the same critically damped spring.
pub(in crate::app) fn route_menu_enter(
    element: impl IntoElement + Styled + 'static,
    id: impl Into<ElementId>,
    cx: &App,
) -> AnyElement {
    if cx.reduce_motion() {
        return EffectTransition::new(MENU_FADE)
            .fade(0., 1.)
            .apply(element, id)
            .into_any_element();
    }
    let (settle, spring) = gpui_kit::sampled_easing(POPOVER_SPRING, 0.001);
    EffectTransition::new(settle)
        .ease(spring)
        .slide_y(ROUTE_SLIDE, px(0.))
        .fade(0., 1.)
        .apply(element, id)
        .into_any_element()
}
