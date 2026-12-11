mod components;
pub(super) mod composer;
mod favorites;
pub(super) mod fmt;
mod history;
mod layout;
mod motion;
mod progress;
mod queue;
mod search;
mod sections;
mod settings;
mod transport;
mod ui;
mod volume;

use gpui_kit::component::{
    input::{InputEvent, InputState},
    slider::{SliderEvent, SliderState},
};
use gpui_kit::{AppContext, Context, Entity, FocusHandle, Focusable, Subscription, Task, Window};
use std::time::Duration;
use tokio::sync::{mpsc, watch};

use crate::player::{Command, State, VolumeRequest};

use components::Panel;
use composer::{Landing, PendingEnqueue, Resolution, StatusKey};
use history::ClearStep;
use motion::{Frame, Motion};
use sections::Section;
use sections::TrackTarget;
use sections::lists::ListNavigation;
use settings::DestinationSelect;
use transport::Pending;
use ui::stage::remembered_track;
use ui::{FocusPresentation, Help};

/// The one transient popup that may own the window at a time.
#[derive(Clone, PartialEq)]
enum Popup {
    Row(TrackTarget),
    Route,
    QueueOptions,
    HistoryActions(ClearStep),
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "Independent UI focus, pending-operation and panel flags are not a single state machine"
)]
pub struct PlayerApp {
    components: Panel,
    help: Help,
    focus: FocusPresentation,
    popup: Option<Popup>,
    token_error: bool,
    token_storage: settings::TokenStorage,
    token: Entity<InputState>,
    settings_open: bool,
    credentials_open: bool,
    preferences_open: bool,
    server_select: DestinationSelect,
    channel_select: DestinationSelect,
    settings_focus: FocusHandle,
    settings_scroll: gpui_kit::ScrollHandle,
    confirm_setup_focus: FocusHandle,
    setup_starting: bool,
    setup_help: bool,
    input: Entity<InputState>,
    search_ui: search::SearchUi,
    enqueue_pending: Option<PendingEnqueue>,
    enqueue_seq: u64,
    /// The entry the controller last placed for this window, and how it got there.
    added: Option<(u64, Landing)>,
    /// The controller's refusal text of the last failed enqueue, shown until the
    /// next request or edit.
    refused: Option<String>,
    local_hint: Option<String>,
    retired_import: Option<crate::playlist::ImportStatus>,
    volume: Entity<SliderState>,
    volume_focus: FocusHandle,
    progress: Entity<SliderState>,
    progress_focus: FocusHandle,
    progress_gesture: Option<u64>,
    progress_preview: Option<Duration>,
    /// Tracks the Pause/Next/Stop row, to rescue keyboard focus from a control that turns off.
    controls_focus: FocusHandle,
    /// One handle per transport button, so keyboard focus can paint its own line.
    transport_focus: [FocusHandle; 3],
    import_focus: FocusHandle,
    commands: mpsc::Sender<Command>,
    volume_requests: watch::Sender<VolumeRequest>,
    state: State,
    /// The last track the snapshot confirmed playing; Error, Stopping and Leaving still name it.
    last_track: Option<crate::media::TrackInfo>,
    motion: Motion,
    frame: Frame,
    height_reveals: motion::HeightReveals,
    reveal: motion::RevealFrame,
    /// Only a change of these messages starts a fade.
    shown_error: Option<String>,
    shown_notice: Option<String>,
    /// Only a new confirmed action or status kind restarts the row entrance.
    shown_status: Option<composer::StatusKey>,
    shown_view: Option<bool>,
    /// The popup the last render showed, so an open or close starts its motion.
    shown_popup: Option<Popup>,
    /// Prevent duplicate input while keeping the authoritative playback snapshot visible.
    pending: Option<Pending>,
    transport_seq: u64,
    queue_scroll: ListNavigation,
    history_scroll: ListNavigation,
    favorites_scroll: ListNavigation,
    import_pending: bool,
    favorite_pending: Option<u64>,
    favorite_seq: u64,
    now_playing_favorite_focus: FocusHandle,
    /// The slider is being dragged; controller snapshots must not fight the pointer.
    dragging: bool,
    volume_seq: u64,
    /// The newest volume request the controller has not yet answered.
    volume_pending: Option<u64>,
    section: Section,
    /// One focus handle per tab segment, so Left/Right/Home/End can move focus.
    section_focus: [FocusHandle; 3],
    /// The History actions menu content, so Cancel can focus its item explicitly.
    history_menu_focus: FocusHandle,
    subscriptions: Vec<Subscription>,
    _updates: Task<()>,
    #[cfg(target_os = "windows")]
    media: Option<crate::platform::media::windows::MediaSession>,
}

impl PlayerApp {
    #[cfg(target_os = "windows")]
    pub fn with_media(
        mut self,
        media: Option<crate::platform::media::windows::MediaSession>,
    ) -> Self {
        self.media = media;
        self
    }

    #[expect(
        clippy::too_many_lines,
        reason = "The window owns its controls, subscriptions and focus handles in one constructor"
    )]
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        commands: mpsc::Sender<Command>,
        volume_requests: watch::Sender<VolumeRequest>,
        mut states: watch::Receiver<State>,
    ) -> Self {
        sections::lists::init(cx);
        ui::menu::init(cx);
        let help = Help::new(cx);
        let token = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder("Bot token")
        });
        let input =
            cx.new(|cx| InputState::new(window, cx).placeholder(Self::link_placeholder(window)));
        // The kit's Input stores a tab index without applying it; the editor's
        // own handle carries the field's place in the cycle.
        input
            .read(cx)
            .focus_handle(cx)
            .tab_index(ui::focus::order::FIELD);
        window.focus(&token.read(cx).focus_handle(cx), cx);
        let volume = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(f32::from(crate::preferences::VOLUME_MAX))
                .step(1.0)
                .default_value(f32::from(volume_requests.borrow().percent))
        });
        let progress = cx.new(|_| {
            SliderState::new()
                .min(0.)
                .max(progress::SLIDER_MAX)
                .step(1.)
                .default_value(0.)
        });
        let subscriptions = vec![
            cx.observe_window_activation(window, |this, _, cx| this.help.dismiss(cx)),
            cx.observe_window_bounds(window, |this, window, cx| {
                this.sync_placeholder(window, cx);
            }),
            cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
                InputEvent::PressEnter { secondary, .. } => {
                    this.enter(*secondary, window, cx);
                }
                InputEvent::Change => {
                    // Typing starts a new entry; programmatic clearing keeps the confirmation.
                    this.local_hint = None;
                    this.retire_search(cx);
                    if this.state.import != crate::playlist::ImportStatus::Importing {
                        this.retired_import = Some(this.state.import.clone());
                    }
                    if !this.input_text(cx).is_empty() {
                        this.added = None;
                        this.refused = None;
                        if this
                            .enqueue_pending
                            .as_ref()
                            .is_some_and(|pending| pending.text.is_some())
                        {
                            this.enqueue_pending = None;
                        }
                    }
                    cx.notify();
                }
                _ => {}
            }),
            cx.subscribe_in(&volume, window, |this, _, event, _, cx| match event {
                SliderEvent::Change(value) => {
                    this.dragging = true;
                    this.request_volume(value.end(), false, cx);
                }
                SliderEvent::Release(value) => {
                    this.dragging = false;
                    this.request_volume(value.end(), true, cx);
                }
            }),
            cx.subscribe_in(&progress, window, |this, _, event, window, cx| {
                this.progress_event(event, window, cx);
            }),
        ];
        let (server_select, channel_select) = settings::selectors(window, cx);
        let state = states.borrow_and_update().clone();
        let updates = cx.spawn_in(window, async move |entity, cx| {
            while states.changed().await.is_ok() {
                let state = states.borrow_and_update().clone();
                if entity
                    .update_in(cx, |this, window, cx| {
                        this.accept_state(state, window, cx);
                    })
                    .is_err()
                {
                    break;
                }
            }
        });
        let transport_seq = state.transport_ack;
        let favorite_seq = state.favorite_result.as_ref().map_or(0, |r| r.request_id);
        let last_track = state.visible_track().cloned();
        let shown_error = motion::displayed_error(&state);
        let shown_notice = state.notice.clone();
        let mut app = Self {
            components: Panel::new(cx),
            help,
            focus: FocusPresentation::from_window(window),
            popup: None,
            token_error: false,
            token_storage: settings::TokenStorage::default(),
            token,
            settings_open: true,
            credentials_open: false,
            preferences_open: false,
            server_select,
            channel_select,
            settings_focus: cx.focus_handle(),
            settings_scroll: gpui_kit::ScrollHandle::default(),
            confirm_setup_focus: cx.focus_handle(),
            setup_starting: true,
            setup_help: false,
            input,
            search_ui: search::SearchUi::default(),
            enqueue_pending: None,
            enqueue_seq: 0,
            added: None,
            refused: None,
            local_hint: None,
            retired_import: None,
            volume,
            volume_focus: cx.focus_handle().tab_index(ui::focus::order::VOLUME),
            progress,
            progress_focus: cx.focus_handle(),
            progress_gesture: None,
            progress_preview: None,
            controls_focus: cx.focus_handle(),
            transport_focus: std::array::from_fn(|_| cx.focus_handle()),
            import_focus: cx.focus_handle(),
            commands,
            volume_requests,
            state,
            last_track,
            motion: Motion::default(),
            frame: Frame::default(),
            height_reveals: motion::HeightReveals::default(),
            reveal: motion::RevealFrame::default(),
            shown_error,
            shown_notice,
            shown_status: Option::<StatusKey>::None,
            shown_view: None,
            shown_popup: None,
            pending: None,
            transport_seq,
            queue_scroll: ListNavigation::new(),
            history_scroll: ListNavigation::new(),
            favorites_scroll: ListNavigation::new(),
            import_pending: false,
            favorite_pending: None,
            favorite_seq,
            now_playing_favorite_focus: cx.focus_handle(),
            dragging: false,
            volume_seq: 0,
            volume_pending: None,
            section: Section::Queue,
            section_focus: std::array::from_fn(|_| cx.focus_handle()),
            history_menu_focus: cx.focus_handle(),
            subscriptions,
            _updates: updates,
            #[cfg(target_os = "windows")]
            media: None,
        };
        app.subscribe_selectors(window, cx);
        app.sync_lists(cx);
        app.sync_progress(window, cx);
        app
    }

    fn accept_state(&mut self, state: State, window: &mut Window, cx: &mut Context<Self>) {
        self.observe_search(&state, window, cx);
        self.observe_favorite(&state, window, cx);
        if state.components_request != self.state.components_request {
            self.open_components(cx);
        }
        if self.setup_starting && state.controller_ready && !state.setup_busy {
            if state.setup.destination.is_some() {
                self.leave_settings(window, cx);
            }
            self.setup_starting = false;
        }
        let setup_changed = self.state.setup != state.setup;
        let confirmation_changed = self.state.confirm_setup != state.confirm_setup;
        let authenticated = self.state.setup.bot.is_none() && state.setup.bot.is_some();
        let credentials_removed = self.state.setup.bot.is_some() && state.setup.bot.is_none();
        let before = self.controls_enabled();
        let lost_gateway = self.state.available && !state.available;
        let lost_voice_control =
            self.state.can_leave_voice() && !state.can_leave_voice() && self.route_menu_open();
        let import_finished = self.state.import == crate::playlist::ImportStatus::Importing
            && state.import != crate::playlist::ImportStatus::Importing
            && self.import_focus.contains_focused(window, cx);
        let lost_progress = self.state.can_seek()
            && (!state.can_seek() || self.state.track_id != state.track_id)
            && self.progress_focus.is_focused(window);
        if self.state.track_id != state.track_id || !state.can_seek() {
            self.progress_preview = None;
        }
        if lost_gateway || lost_voice_control {
            self.close_popups();
        }
        let list_focus = self.list_focus(&state, window, cx);
        let resolution = self.resolve_enqueue(&state);
        let moved_focus = matches!(
            resolution,
            Some(Resolution::Placed(id, Landing::Moved)) if self.queue_row_focused(id, window, cx)
        );
        if self.state.import != state.import {
            self.retired_import = None;
        }
        let now = cx.background_executor().now();
        let remembered = remembered_track(self.last_track.as_ref(), &self.state, &state);
        self.motion.observe(
            &self.state,
            &state,
            now,
            fmt::compact(window),
            remembered.as_ref(),
        );
        self.observe_callouts(&state, now);
        self.last_track = remembered;
        self.state = state;
        if let Some(resolution) = &resolution {
            self.finish_enqueue(resolution, window, cx);
        }
        if authenticated {
            self.credentials_open = false;
        }
        if setup_changed {
            self.sync_selectors(window, cx);
        }
        // A destination change while playback runs confirms through Settings,
        // wherever the change was made: the confirmation group lives there.
        if confirmation_changed && self.state.confirm_setup {
            self.close_popups();
            self.settings_open = true;
        }
        if self.settings_open && (confirmation_changed || authenticated || credentials_removed) {
            self.focus_settings(window, cx);
        }
        self.import_pending = false;
        if self.state.transport_ack >= self.transport_seq {
            self.pending = None;
        }
        self.sync_lists(cx);
        self.forget_history_menu(window, cx);
        if lost_gateway || lost_voice_control || import_finished || lost_progress {
            window.focus(&self.input.read(cx).focus_handle(cx), cx);
        } else if moved_focus {
            self.focus_row_action(Section::Queue, 0, 1, window, cx);
        } else if !self.restore_list_focus(list_focus, window, cx) {
            self.rescue_focus(before, window, cx);
        }
        self.sync_volume(window, cx);
        self.sync_progress(window, cx);
        cx.notify();
    }

    /// Closes every transient menu so only one popup can own the window at a time.
    fn close_popups(&mut self) {
        self.popup = None;
    }

    /// The route menu is the open popup.
    fn route_menu_open(&self) -> bool {
        matches!(self.popup, Some(Popup::Route))
    }

    /// Closes the track row menu, leaving any other popup open.
    fn close_row_menu(&mut self) {
        if matches!(self.popup, Some(Popup::Row(_))) {
            self.popup = None;
        }
    }

    /// Fire-and-forget: the controller answers every command with a new snapshot, and the
    /// window only ever renders snapshots.
    fn send(&self, command: Command) -> bool {
        self.commands.try_send(command).is_ok()
    }

    fn input_text(&self, cx: &Context<Self>) -> String {
        self.input.read(cx).value().to_string()
    }
}

#[cfg(test)]
mod tests;
