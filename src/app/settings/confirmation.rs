//! The destination-switch confirmation shown while playback is running.
use gpui_kit::component::{ActiveTheme, button::ButtonVariants};
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, TestSupportExt, div, px,
};

use crate::player::Command;
use crate::style::{self, space};

use super::PlayerApp;

/// The one consequence sentence, naming both channels when both are known.
fn switch_consequence(current: Option<&str>, chosen: Option<&str>) -> String {
    match (current, chosen) {
        (Some(current), Some(chosen)) => {
            format!("Music stops in {current}. The queue stays and you can start it in {chosen}.")
        }
        (Some(current), None) => format!("Music stops in {current}. The queue stays."),
        _ => "The current track stops. The queue stays.".into(),
    }
}

impl PlayerApp {
    fn consequence(&self, cx: &Context<Self>) -> String {
        let setup = &self.state.setup;
        let current = setup
            .destination
            .as_ref()
            .map(|destination| destination.channel_name.as_str());
        let chosen = self
            .channel_select
            .read(cx)
            .selected_value()
            .and_then(|id| {
                setup
                    .channels
                    .iter()
                    .find(|channel| channel.id.get() == *id)
            })
            .map(|channel| channel.name.as_str());
        switch_consequence(current, chosen)
    }

    pub(super) fn confirmation(&self, cx: &Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .id("setup-confirmation")
            .test_support()
            .role(gpui_kit::Role::Alert)
            .flex()
            .flex_col()
            .gap_2()
            .bg(style::danger_surface())
            .rounded(theme.radius_lg)
            .p(space::DETAIL)
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Stop playback and switch?"),
            )
            .child(self.consequence(cx))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        gpui_kit::base::Button::new("confirm-setup")
                            .track_focus(&self.confirm_setup_focus)
                            .accessibility_label("Stop and switch")
                            .h(px(32.))
                            .px_3()
                            .rounded(theme.radius)
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(theme.button_danger)
                            .text_color(theme.button_danger_foreground)
                            .border_1()
                            .border_color(theme.button_danger)
                            .hover(|button| button.bg(theme.button_danger_hover))
                            .active(|button| button.bg(theme.button_danger_active))
                            .focus_visible(|button| button.border_2().border_color(theme.primary))
                            .child("Stop and switch")
                            .on_click(cx.listener(|this, _, _, _| {
                                this.send(Command::ConfirmSetup(true));
                            })),
                    )
                    .child(
                        self.focus
                            .button("cancel-setup")
                            .secondary()
                            .label("Keep playing")
                            .on_click(cx.listener(|this, _, _, _| {
                                this.send(Command::ConfirmSetup(false));
                            })),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::switch_consequence;

    #[test]
    fn the_consequence_names_both_channels_when_both_are_known() {
        assert_eq!(
            switch_consequence(Some("Music room"), Some("Lounge")),
            "Music stops in Music room. The queue stays and you can start it in Lounge."
        );
    }

    #[test]
    fn an_unknown_new_channel_keeps_the_shortened_consequence() {
        assert_eq!(
            switch_consequence(Some("Music room"), None),
            "Music stops in Music room. The queue stays."
        );
    }

    #[test]
    fn an_unknown_current_channel_falls_back_to_one_truthful_sentence() {
        assert_eq!(
            switch_consequence(None, Some("Lounge")),
            "The current track stops. The queue stays."
        );
        assert_eq!(
            switch_consequence(None, None),
            "The current track stops. The queue stays."
        );
    }
}
