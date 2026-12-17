use gpui_kit::component::{ActiveTheme, Disableable, button::ButtonVariants};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, Role, StatefulInteractiveElement,
    Styled, TestSupportExt, div, px,
};

use crate::media::components::{system_override, tools};

use super::reveal::RevealExt;
use super::{PlayerApp, detail, group, heading};
use crate::app::components::{ComponentsAction, RemoteCheck, update_check_visible};

impl PlayerApp {
    pub(super) fn playback_components_settings(&self, cx: &Context<Self>) -> impl IntoElement {
        let tools = tools();
        let update_visible = update_check_visible(tools.mode, tools.need(), system_override());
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
                                self.components_busy()
                                    || matches!(
                                        self.components.remote,
                                        RemoteCheck::Checking { .. }
                                    ),
                            )
                            .on_click(
                                cx.listener(|this, _, _, cx| this.check_component_updates(cx)),
                            )
                            .reveal("reveal-check-component-updates", &self.settings_scroll),
                    )
                }),
        );
        if update_visible {
            if let Some(status) = self.components.remote.status() {
                components = components.child(
                    div()
                        .id("component-update-status")
                        .test_support()
                        .role(Role::Status)
                        .aria_label(status.clone())
                        .text_xs()
                        .line_height(px(16.))
                        .text_color(
                            if matches!(self.components.remote, RemoteCheck::Failed(_)) {
                                cx.theme().danger
                            } else {
                                cx.theme().muted_foreground
                            },
                        )
                        .child(status),
                );
            }
        } else {
            components = components.child(detail("System tools are updated outside Grajek.", cx));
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
