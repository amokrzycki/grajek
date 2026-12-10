//! The settings surface header: the back control and the screen title.
use gpui_kit::assets::IconName as AudioIcon;
use gpui_kit::component::{Sizable, button::ButtonVariants};
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled, TestSupportExt,
    div, px,
};

use crate::app::ui::help::HelpExt;

use super::PlayerApp;

impl PlayerApp {
    pub(super) fn settings_header(&self, cx: &Context<Self>) -> impl IntoElement {
        div()
            .id("settings-header")
            .test_support()
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .child(
                self.focus
                    .button("settings")
                    .icon(AudioIcon::ArrowLeft)
                    .ghost()
                    .with_size(px(28.))
                    .rounded(px(6.))
                    .accessibility_label("Back to player")
                    .help("Back to player", &self.help)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.leave_settings(window, cx);
                        this.help.dismiss(cx);
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .text_size(px(17.))
                    .line_height(px(22.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Discord settings"),
            )
    }
}
