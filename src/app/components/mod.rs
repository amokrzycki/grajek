mod update;
mod view;

pub(in crate::app) use update::{RemoteCheck, update_check_visible};

use crate::media::components::{
    self, Need, Pins,
    download::{self, Download, Progress},
    status::{ComponentReport, ComponentState},
    system_override,
};
use gpui_kit::{Context, FocusHandle, Focusable, ScrollHandle, Task, Window};

use super::PlayerApp;

#[expect(
    clippy::struct_excessive_bools,
    reason = "Open, disclosure and pending focus/check are independent UI concerns"
)]
pub(super) struct Panel {
    pub open: bool,
    pub check_pending: bool,
    pub reports: Vec<ComponentReport>,
    pub pins: Option<Pins>,
    pub need: Option<Need>,
    pub progress: Progress,
    pub remote: RemoteCheck,
    pub details: bool,
    focus_pending: bool,
    focus: FocusHandle,
    scroll: ScrollHandle,
    runtime: Option<tokio::runtime::Handle>,
    job: Option<Download>,
    updates: Option<Task<()>>,
    check: Option<Task<()>>,
    check_abort: Option<tokio::task::AbortHandle>,
    generation: u64,
    remote_generation: u64,
}

impl Panel {
    pub fn new(cx: &Context<PlayerApp>) -> Self {
        let tools = components::tools();
        let pins = components::effective_pins().ok();
        let need = tools.need_with(pins.as_ref());
        Self {
            open: false,
            check_pending: false,
            reports: tools.inspect(),
            pins,
            need,
            progress: Progress::Ready,
            remote: RemoteCheck::Idle,
            details: false,
            focus_pending: false,
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            runtime: None,
            job: None,
            updates: None,
            check: None,
            check_abort: None,
            generation: 0,
            remote_generation: 0,
        }
    }

    fn refresh_components(&mut self) {
        let pins = components::effective_pins().ok();
        self.need = components::tools().need_with(pins.as_ref());
        self.pins = pins;
    }

    fn invalidate_check(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        if let Some(abort) = self.check_abort.take() {
            abort.abort();
        }
        self.check = None;
    }

    fn ready(&self) -> bool {
        self.reports.len() == 2
            && self
                .reports
                .iter()
                .all(|report| report.state == ComponentState::Ready)
    }

    fn busy(&self) -> bool {
        self.job.is_some()
            || matches!(
                self.progress,
                Progress::Downloading { .. } | Progress::Extracting | Progress::Checking
            )
    }
}

impl Drop for Panel {
    fn drop(&mut self) {
        self.invalidate_check();
    }
}

/// The single action the Playback components group offers, derived once from the
/// panel state and mapped to labels by each surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ComponentsAction {
    /// A download or check is running; settings shows progress without the accent.
    Busy,
    /// A component exists but failed, so repairing is the screen's accent action.
    Repair,
    /// A component is absent, so downloading is the screen's accent action.
    Download,
    Update,
    /// Nothing needs work; settings shows no components action.
    UpToDate,
}

impl ComponentsAction {
    fn derive(
        busy: bool,
        reports: &[ComponentReport],
        need: Option<Need>,
        remote: &RemoteCheck,
    ) -> Self {
        if busy {
            return Self::Busy;
        }
        if reports
            .iter()
            .any(|r| matches!(r.state, ComponentState::NeedsRepair(_)))
            || need == Some(Need::Repair)
        {
            Self::Repair
        } else if reports.iter().any(|r| r.state == ComponentState::Missing)
            || need == Some(Need::Missing)
        {
            Self::Download
        } else {
            let update = match remote {
                RemoteCheck::Idle
                | RemoteCheck::Checking { .. }
                | RemoteCheck::UpToDate
                | RemoteCheck::Available
                | RemoteCheck::Failed(_) => need == Some(Need::Update),
            };
            if update { Self::Update } else { Self::UpToDate }
        }
    }

    /// Whether this action owns the settings screen's one accent button.
    pub(super) fn takes_accent(self) -> bool {
        matches!(self, Self::Repair | Self::Download | Self::Update)
    }

    /// The long labels the components surface keeps.
    pub(super) fn surface_label(self) -> &'static str {
        match self {
            Self::Busy => "Download progress",
            Self::Repair | Self::UpToDate => "Repair components",
            Self::Download => "Download missing components",
            Self::Update => "Update components",
        }
    }

    /// The short settings labels; no button while both components are up to date.
    pub(super) fn settings_label(self) -> Option<&'static str> {
        match self {
            Self::Busy => Some("Download progress"),
            Self::Repair => Some("Repair"),
            Self::Download => Some("Download"),
            Self::Update => Some("Update"),
            Self::UpToDate => None,
        }
    }
}

impl PlayerApp {
    pub(super) fn components_busy(&self) -> bool {
        self.components.busy()
            || self
                .components
                .reports
                .iter()
                .any(|r| r.state == ComponentState::Checking)
    }
    pub fn with_components(mut self, runtime: tokio::runtime::Handle) -> Self {
        self.components.runtime = Some(runtime);
        self.components.open = self.components.need.is_some();
        self.components.focus_pending = self.components.open;
        self.components.check_pending = true;
        self
    }

    pub(super) fn components_action(&self) -> ComponentsAction {
        ComponentsAction::derive(
            self.components.busy(),
            &self.components.reports,
            self.components.need,
            &self.components.remote,
        )
    }

    pub(super) fn check_components(&mut self, cx: &mut Context<Self>) {
        let startup = std::mem::take(&mut self.components.check_pending);
        if self.components.busy() {
            return;
        }
        let Some(runtime) = self.components.runtime.clone() else {
            return;
        };
        self.components.invalidate_check();
        let generation = self.components.generation;
        for report in &mut self.components.reports {
            report.state = ComponentState::Checking;
        }
        let job = runtime.spawn(async { components::tools().check().await });
        self.components.check_abort = Some(job.abort_handle());
        self.components.check = Some(cx.spawn(async move |entity, cx| {
            let result = job.await;
            let _ = entity.update(cx, |this, cx| {
                if generation != this.components.generation {
                    return;
                }
                this.components.check_abort = None;
                match result {
                    Ok(reports) => this.components.reports = reports,
                    Err(_) => {
                        for report in &mut this.components.reports {
                            report.state = ComponentState::NeedsRepair(
                                "The component check was interrupted. Try checking again.".into(),
                            );
                        }
                    }
                }
                this.components.refresh_components();
                // Presence checks cannot detect an executable that fails to run.
                if this.components.reports.iter().any(|r| {
                    matches!(
                        r.state,
                        ComponentState::Missing | ComponentState::NeedsRepair(_)
                    )
                }) && startup
                {
                    this.components.open = true;
                    this.components.focus_pending = true;
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    pub(super) fn open_components(&mut self, cx: &mut Context<Self>) {
        self.retire_search(cx);
        self.components.open = true;
        self.components.focus_pending = true;
        self.help.dismiss(cx);
        self.close_popups();
        if !self.components.busy() {
            self.check_components(cx);
        }
        cx.notify();
    }

    fn close_components(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.components.open = false;
        if self.components.check_abort.is_some() {
            self.components.invalidate_check();
            self.components.reports = components::tools().inspect();
            self.components.refresh_components();
        }
        if self.settings_open {
            self.focus_settings(window, cx);
        } else {
            window.focus(&self.input.read(cx).focus_handle(cx), cx);
        }
        cx.notify();
    }

    fn download_components(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.components.job.is_some() {
            return;
        }
        if system_override() {
            self.components.progress = Progress::Failed("GRAJEK_TOOLS=system prevents Grajek from using downloaded components. Remove it and restart Grajek, or repair your system tools.".into());
            cx.notify();
            return;
        }
        self.components.invalidate_check();
        let result = (|| {
            let runtime = self.components.runtime.as_ref().ok_or_else(|| {
                anyhow::anyhow!("Download runtime is unavailable. Restart Grajek.")
            })?;
            let directory = crate::paths::tools_dir().ok_or_else(|| {
                anyhow::anyhow!("No writable application data directory is available.")
            })?;
            let pins = components::effective_pins()?;
            download::start(runtime, directory, pins)
        })();
        let job = match result {
            Ok(job) => job,
            Err(error) => {
                self.components.progress = Progress::Failed(error.to_string());
                cx.notify();
                return;
            }
        };
        let mut updates = job.progress.clone();
        self.components.remote = RemoteCheck::Idle;
        self.components.job = Some(job);
        self.components.progress = Progress::Ready;
        self.components.updates = Some(cx.spawn_in(window, async move |entity, cx| {
            while updates.changed().await.is_ok() {
                let progress = updates.borrow_and_update().clone();
                let complete = progress == Progress::Complete;
                let done = matches!(
                    progress,
                    Progress::Complete | Progress::Cancelled | Progress::Failed(_)
                );
                if entity
                    .update_in(cx, |this, _, cx| {
                        if done {
                            this.components.job = None;
                        }
                        this.components.progress = progress;
                        if complete {
                            this.check_components(cx);
                        }
                        cx.notify();
                    })
                    .is_err()
                    || done
                {
                    break;
                }
            }
        }));
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media::Tool;

    fn report(state: ComponentState) -> ComponentReport {
        ComponentReport {
            tool: Tool::YtDlp,
            state,
            version: None,
        }
    }

    #[test]
    fn the_action_follows_the_worst_component_state() {
        let idle = RemoteCheck::Idle;
        let available = RemoteCheck::Available;
        assert_eq!(
            ComponentsAction::derive(true, &[report(ComponentState::Missing)], None, &idle),
            ComponentsAction::Busy
        );
        assert_eq!(
            ComponentsAction::derive(
                false,
                &[
                    report(ComponentState::Ready),
                    report(ComponentState::NeedsRepair("interrupted".into()))
                ],
                None,
                &idle
            ),
            ComponentsAction::Repair
        );
        assert_eq!(
            ComponentsAction::derive(
                false,
                &[
                    report(ComponentState::NeedsRepair("interrupted".into())),
                    report(ComponentState::Missing)
                ],
                None,
                &idle
            ),
            ComponentsAction::Repair
        );
        assert_eq!(
            ComponentsAction::derive(false, &[report(ComponentState::Missing)], None, &idle),
            ComponentsAction::Download
        );
        assert_eq!(
            ComponentsAction::derive(
                false,
                &[
                    report(ComponentState::Ready),
                    report(ComponentState::Checking),
                    report(ComponentState::NotChecked)
                ],
                None,
                &idle
            ),
            ComponentsAction::UpToDate
        );
        assert_eq!(
            ComponentsAction::derive(
                false,
                &[report(ComponentState::Ready)],
                Some(Need::Update),
                &idle
            ),
            ComponentsAction::Update
        );
        assert_eq!(
            ComponentsAction::derive(
                false,
                &[report(ComponentState::Missing)],
                Some(Need::Missing),
                &available
            ),
            ComponentsAction::Download
        );
        assert_eq!(
            ComponentsAction::derive(
                false,
                &[report(ComponentState::Ready)],
                Some(Need::Repair),
                &available
            ),
            ComponentsAction::Repair
        );
        assert_eq!(
            ComponentsAction::derive(false, &[report(ComponentState::Ready)], None, &available),
            ComponentsAction::UpToDate
        );
        assert_eq!(
            ComponentsAction::derive(
                true,
                &[report(ComponentState::Ready)],
                Some(Need::Update),
                &idle
            ),
            ComponentsAction::Busy
        );
    }

    #[test]
    fn the_components_surface_keeps_its_long_labels() {
        assert_eq!(ComponentsAction::Busy.surface_label(), "Download progress");
        assert_eq!(
            ComponentsAction::Repair.surface_label(),
            "Repair components"
        );
        assert_eq!(
            ComponentsAction::Download.surface_label(),
            "Download missing components"
        );
        assert_eq!(
            ComponentsAction::UpToDate.surface_label(),
            "Repair components"
        );
        assert_eq!(
            ComponentsAction::Update.surface_label(),
            "Update components"
        );
    }

    #[test]
    fn settings_labels_stay_short_and_take_the_accent_only_for_work() {
        assert_eq!(ComponentsAction::Repair.settings_label(), Some("Repair"));
        assert_eq!(
            ComponentsAction::Download.settings_label(),
            Some("Download")
        );
        assert_eq!(
            ComponentsAction::Busy.settings_label(),
            Some("Download progress")
        );
        assert_eq!(ComponentsAction::Update.settings_label(), Some("Update"));
        assert_eq!(ComponentsAction::UpToDate.settings_label(), None);
        assert!(ComponentsAction::Repair.takes_accent());
        assert!(ComponentsAction::Download.takes_accent());
        assert!(ComponentsAction::Update.takes_accent());
        assert!(!ComponentsAction::Busy.takes_accent());
        assert!(!ComponentsAction::UpToDate.takes_accent());
    }
}
