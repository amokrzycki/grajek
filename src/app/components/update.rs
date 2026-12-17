use crate::{
    media::components::{
        Mode, Need, Pins,
        channel::{Accepted, CheckError, fetch},
    },
    paths,
};
use gpui_kit::Context;

use super::{ComponentsAction, PlayerApp};

use crate::media::components::download::Progress;

const UNAVAILABLE: &str = "Couldn't check for updates. Try again later.";
const REJECTED: &str = "The update didn't pass verification and was ignored.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::app) enum RemoteCheck {
    Idle,
    Checking { generation: u64 },
    UpToDate,
    Available,
    Failed(&'static str),
}

impl RemoteCheck {
    pub(in crate::app) fn status(&self, pins: Option<&Pins>) -> Option<String> {
        match self {
            Self::Idle => None,
            Self::Checking { .. } => Some("Checking…".into()),
            Self::UpToDate => Some("Up to date".into()),
            Self::Available => {
                pins.map(|pins| format!("yt-dlp {} is available.", pins.ytdlp.version))
            }
            Self::Failed(error) => Some((*error).into()),
        }
    }

    pub(in crate::app) fn is_checking(&self) -> bool {
        matches!(self, Self::Checking { .. })
    }

    pub(in crate::app) fn is_failed(&self) -> bool {
        matches!(self, Self::Failed(_))
    }
}

pub(in crate::app) fn update_check_visible(
    mode: Mode,
    need: Option<Need>,
    system_override: bool,
) -> bool {
    !system_override && (mode == Mode::Managed || need == Some(Need::Missing))
}

fn outcome(result: Result<Accepted, CheckError>, need: Option<Need>) -> RemoteCheck {
    match result {
        Err(CheckError::Unavailable) => RemoteCheck::Failed(UNAVAILABLE),
        Err(CheckError::Rejected(_)) => RemoteCheck::Failed(REJECTED),
        Ok(Accepted::Stored | Accepted::Current) => {
            if need == Some(Need::Update) {
                RemoteCheck::Available
            } else {
                RemoteCheck::UpToDate
            }
        }
    }
}

impl PlayerApp {
    pub(in crate::app) fn check_component_updates(&mut self, cx: &mut Context<Self>) {
        if self.components.busy() || self.components.remote.is_checking() {
            return;
        }
        let Some(runtime) = self.components.runtime.clone() else {
            return;
        };
        let Some(directory) = paths::app_data_dir() else {
            self.components.remote = RemoteCheck::Failed(UNAVAILABLE);
            cx.notify();
            return;
        };
        self.components.remote_generation = self.components.remote_generation.wrapping_add(1);
        let generation = self.components.remote_generation;
        self.components.remote = RemoteCheck::Checking { generation };
        let job = runtime.spawn(async move {
            let client = fetch::client().map_err(|_| CheckError::Unavailable)?;
            fetch::check(&client, fetch::MANIFEST_BASE, &directory).await
        });
        cx.spawn(async move |entity, cx| {
            let result = job.await.unwrap_or(Err(CheckError::Unavailable));
            let _ = entity.update(cx, |this, cx| {
                this.finish_component_update_check(generation, result);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(in crate::app) fn finish_component_update_check(
        &mut self,
        generation: u64,
        result: Result<Accepted, CheckError>,
    ) {
        if self.components.remote != (RemoteCheck::Checking { generation }) {
            return;
        }
        if matches!(result, Ok(Accepted::Stored)) {
            self.components.refresh_components();
        }
        self.components.remote = outcome(result, self.components.need);
        if self.components_action() == ComponentsAction::Update {
            self.components.progress = Progress::Ready;
        }
    }
}

#[cfg(test)]
mod tests;
