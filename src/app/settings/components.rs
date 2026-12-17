use gpui_kit::component::{ActiveTheme, Disableable, button::ButtonVariants};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, Role, StatefulInteractiveElement,
    Styled, TestSupportExt, div, px,
};

use crate::media::components::{system_override, tools};

use super::reveal::RevealExt;
use super::{PlayerApp, detail, group, heading};
use crate::app::components::{ComponentsAction, update_check_visible};

impl PlayerApp {
    pub(super) fn playback_components_settings(&self, cx: &Context<Self>) -> impl IntoElement {
        let tools = tools();
        let update_visible =
            update_check_visible(tools.mode, self.components.need, system_override());
        let action = self.components_action();
        let mut components = group(cx).flex_col().child(self.component_rows(cx)).child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .mt_2()
                .children(action.settings_label().map(|label| {
                    self.focus
                        .button("manage-components")
                        .when(action.takes_accent(), ButtonVariants::primary)
                        .when(
                            matches!(action, ComponentsAction::Busy),
                            ButtonVariants::secondary,
                        )
                        .label(label)
                        .on_click(cx.listener(|this, _, _, cx| this.open_components(cx)))
                        .reveal("reveal-manage-components", &self.settings_scroll)
                }))
                .child(
                    self.focus
                        .button("check-components")
                        .ghost()
                        .label("Check components")
                        .disabled(self.components_busy())
                        .on_click(cx.listener(|this, _, _, cx| this.check_components(cx)))
                        .reveal("reveal-check-components", &self.settings_scroll),
                )
                .when(update_visible, |row| {
                    row.child(
                        self.focus
                            .button("check-component-updates")
                            .ghost()
                            .label("Check for component updates")
                            .disabled(
                                self.components_busy() || self.components.remote.is_checking(),
                            )
                            .on_click(
                                cx.listener(|this, _, _, cx| this.check_component_updates(cx)),
                            )
                            .reveal("reveal-check-component-updates", &self.settings_scroll),
                    )
                }),
        );
        if update_visible {
            if let Some(status) = self.components.remote.status(self.components.pins.as_ref()) {
                components = components.child(
                    div()
                        .id("component-update-status")
                        .test_support()
                        .role(Role::Status)
                        .aria_label(status.clone())
                        .text_xs()
                        .line_height(px(16.))
                        .text_color(if self.components.remote.is_failed() {
                            cx.theme().danger
                        } else {
                            cx.theme().muted_foreground
                        })
                        .child(status),
                );
            }
        } else {
            components = components.child(
                div()
                    .id("component-update-detail")
                    .test_support()
                    .aria_label("System tools are updated outside Grajek.")
                    .child(detail("System tools are updated outside Grajek.", cx)),
            );
        }
        div()
            .id("playback-components")
            .test_support()
            .flex()
            .flex_col()
            .flex_none()
            .child(heading("Playback components"))
            .child(components)
    }
}

#[cfg(test)]
mod tests {
    use super::update_check_visible;
    use crate::media::components::{Mode, Need};

    #[test]
    fn system_tools_only_offer_updates_when_components_are_missing() {
        assert!(!update_check_visible(Mode::System, None, false));
        assert!(update_check_visible(
            Mode::System,
            Some(Need::Missing),
            false
        ));
        assert!(!update_check_visible(
            Mode::System,
            Some(Need::Repair),
            false
        ));
        assert!(!update_check_visible(
            Mode::System,
            Some(Need::Update),
            false
        ));
        assert!(update_check_visible(
            Mode::Managed,
            Some(Need::Update),
            false
        ));
        assert!(!update_check_visible(
            Mode::Managed,
            Some(Need::Update),
            true
        ));
    }
}
