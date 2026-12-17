use super::*;

impl Fixture<'_> {
    #[expect(clippy::future_not_send, reason = "native foreground script")]
    pub(super) async fn deep_focus(&mut self, name: &str, state: &mut State, cx: &mut AsyncApp) {
        self.section(cx, Section::Favorites);
        self.tab_to(cx, format!("favorite-more:{}", state.favorites[0].url));
        self.press(cx, "end");
        self.settle().await;
        let url = state.favorites[19].url.clone();
        assert!(self.focused(cx, format!("favorite-more:{url}")));
        self.visible(cx, &format!("favorite-row:{url}"), "favorites-list");
        state.favorites.insert(
            0,
            entry(
                "https://www.youtube.com/watch?v=zzzzzzzzzzz",
                Some("Inserted"),
            ),
        );
        self.publish(state).await;
        assert!(self.focused(cx, format!("favorite-more:{url}")));
        self.visible(cx, &format!("favorite-row:{url}"), "favorites-list");
        self.checkpoint(&format!("{name}-inserted"), cx).await;
        state.favorites.remove(0);
        self.publish(state).await;
        assert!(self.focused(cx, format!("favorite-more:{url}")));
        self.visible(cx, &format!("favorite-row:{url}"), "favorites-list");
        self.no_commands();
        self.record(name, "At the scrolled end, insertion/removal before the focused canonical URL retains its More focus and reveals the full row; no commands.");
    }

    #[expect(clippy::future_not_send, reason = "native foreground script")]
    pub(super) async fn resize(&mut self, name: &str, cx: &mut AsyncApp) {
        self.section(cx, Section::Favorites);
        self.tab_to(cx, ("section-tab", 2_usize));
        for window_size in [MIN_WINDOW, DEFAULT_WINDOW] {
            self.ui(cx, |window, _| window.resize(window_size));
            self.settle().await;
            self.checkpoint(&format!("{name}-{}", window_size.width), cx)
                .await;
            self.ui(cx, |window, cx| {
                let app = self.view.read(cx);
                assert_eq!(app.section, Section::Favorites);
                assert!(
                    app.section_focus[2].is_focused(window),
                    "the focused segment survives the resize"
                );
                assert!(
                    window.try_find("collection-selector").is_none(),
                    "no chooser exists at any width"
                );
            });
        }
        self.ui(cx, |window, _| {
            window.resize(if self.width > MIN_WINDOW.width.as_f32() {
                DEFAULT_WINDOW
            } else {
                MIN_WINDOW
            });
        });
        self.settle().await;
        self.no_commands();
        self.record(name, "Both window sizes keep Favorites, the same segment keeps focus, the tabs never become a chooser; 100/50/500 counts; no command emitted.");
    }

    /// The tabs row works at every supported width with the History actions
    /// menu open on its confirmation step at maximum counts.
    #[expect(clippy::future_not_send, reason = "native foreground script")]
    pub(super) async fn widths(&mut self, name: &str, cx: &mut AsyncApp) {
        self.section(cx, Section::History);
        self.click(cx, "history-actions");
        self.click(cx, "history-clear");
        for width in [420., 460., 520.] {
            self.ui(cx, |window, _| {
                window.resize(size(px(width), MIN_WINDOW.height));
            });
            self.settle().await;
            self.checkpoint(&format!("{name}-{width:.0}"), cx).await;
            self.bounds(&format!("{name}-{width:.0}"), cx, true);
            self.ui(cx, |window, _| {
                assert!(window.try_find(("section-tab", 0_usize)).is_some());
                assert!(window.try_find("collection-selector").is_none());
                assert!(window.try_find("history-clear-question").is_some());
                assert!(window.try_find("history-clear-cancel").is_some());
            });
        }
        self.click(cx, "history-clear-cancel");
        self.ui(cx, |window, _| {
            window.resize(if self.width > MIN_WINDOW.width.as_f32() {
                DEFAULT_WINDOW
            } else {
                MIN_WINDOW
            });
        });
        self.settle().await;
        self.no_commands();
        self.record(name, "Width sweep at 420/460/520px with 100/50/500 counts and the History confirmation open: the segmented tabs, both confirmation actions, the Next row, two full rows and the footer fit at every width.");
    }
}
