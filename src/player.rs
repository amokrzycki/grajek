mod controller;
mod media;
mod state;

use anyhow::Result;
use songbird::tracks::{TrackResult, TrackState};
use std::{future::Future, sync::Arc, time::Duration};
use tokio::sync::{mpsc, oneshot, watch};

pub use crate::preferences::RepeatMode;
pub use crate::queue::Placement;

/// Consecutive queued-track failures before automatic recovery stops.
pub(crate) const FAILURE_LIMIT: u8 = 3;

use crate::{config::Config, discord::Health, discord::live::Live, media::Resolved, store};
use controller::Controller;
pub use media::{MediaCommand, Status};
pub use state::{
    Command, EnqueueResult, Phase, SeekStatus, State, VolumeRequest, percent_from, seek_target,
    volume_factor,
};

/// Whether a playback failure belongs to the network path or the media itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailureKind {
    Failed,
    Interrupted,
}

impl FailureKind {
    pub(crate) fn from_play_error(error: &songbird::tracks::PlayError) -> Self {
        use songbird::input::AudioStreamError;
        use symphonia::core::errors::Error as SymphoniaError;

        let interrupted = match error {
            songbird::tracks::PlayError::Decode(error)
            | songbird::tracks::PlayError::Parse(error) => {
                matches!(error.as_ref(), SymphoniaError::IoError(_))
            }
            songbird::tracks::PlayError::Create(error) => matches!(
                error.as_ref(),
                AudioStreamError::Fail(cause)
                    if cause.downcast_ref::<std::io::Error>().is_some()
            ),
            _ => false,
        };
        if interrupted {
            Self::Interrupted
        } else {
            Self::Failed
        }
    }
}

/// How a track ended, as reported by its own event mailbox.
#[derive(Clone, Debug)]
pub enum Outcome {
    End,
    Error { kind: FailureKind, message: String },
}

/// What the controller needs from a playing track.
pub trait Handle: Clone + Send + Sync + 'static {
    fn set_volume(&self, volume: f32) -> TrackResult<()>;
    fn pause(&self) -> TrackResult<()>;
    fn resume(&self) -> TrackResult<()>;
    fn stop(&self) -> TrackResult<()>;
    fn info(&self) -> impl Future<Output = TrackResult<TrackState>> + Send;
    fn seek(&self, position: Duration) -> impl Future<Output = TrackResult<Duration>> + Send;
}

/// The Discord and yt-dlp side of the controller, replaceable in tests.
pub trait Backend: Send + Sync + 'static {
    type Handle: Handle;
    fn setup(
        &self,
        request: crate::discord::setup::Request,
    ) -> impl Future<Output = Result<()>> + Send;
    fn ready(&self) -> bool;
    fn health(&self) -> watch::Receiver<Health>;
    fn clear_error(&self);
    fn check_tools(&self) -> impl Future<Output = Result<()>> + Send;
    /// Joins voice, then extracts the audio. `connected` fires once voice is ready.
    fn prepare(
        &self,
        url: String,
        connected: oneshot::Sender<()>,
    ) -> impl Future<Output = Result<Resolved>> + Send;
    /// Starts the track at `volume` and returns its handle and its own event mailbox.
    fn play(
        &self,
        resolved: Resolved,
        volume: f32,
    ) -> impl Future<Output = Result<(Self::Handle, watch::Receiver<Option<Outcome>>)>> + Send;
    /// Metadata only; must never join voice or open an audio stream.
    fn title(&self, url: String) -> impl Future<Output = Result<Option<String>>> + Send;
    fn playlist(
        &self,
        url: String,
    ) -> impl Future<Output = Result<crate::playlist::Playlist>> + Send;
    fn search(
        &self,
        query: String,
        cancel: watch::Receiver<bool>,
    ) -> impl Future<Output = std::result::Result<crate::search::Results, crate::search::Error>> + Send;
    fn connect(&self) -> impl Future<Output = Result<()>> + Send;
    fn disconnect(&self) -> impl Future<Output = Result<()>> + Send;
    fn recover(&self) -> impl Future<Output = ()> + Send;
    fn shutdown(&self) -> impl Future<Output = ()> + Send;
}

pub async fn run(
    config: Config,
    commands: mpsc::Receiver<Command>,
    volume: watch::Receiver<VolumeRequest>,
    states: watch::Sender<State>,
    shutdown: watch::Receiver<bool>,
) {
    let loaded = store::open();
    if let Some(warning) = &loaded.warning {
        tracing::warn!(%warning, "Saved state");
    }
    let http = match crate::media::components::download::http_builder().build() {
        Ok(http) => http,
        Err(error) => {
            tracing::error!(%error, "Could not build the HTTP client");
            return;
        }
    };
    let external = config.token.is_some();
    let backend = Arc::new(Live::new(http, external));
    let (persist, snapshots) = watch::channel(loaded.saved.clone());
    let saver = loaded.path.map(|path| store::spawn_saver(path, snapshots));
    let destination = loaded.saved.destination.clone();
    let notice = config.warning.clone().or(loaded.warning);
    let saver_status = saver.as_ref().map(|saver| saver.status.clone());
    let mut controller =
        Controller::new(backend, loaded.saved, notice, states, persist, saver_status);
    controller
        .configure(crate::discord::setup::Request::Restore {
            config,
            saved: destination,
        })
        .await;
    controller.run(commands, volume, shutdown).await;
    // The controller (and its snapshot sender) is gone; wait for the final write.
    if let Some(saver) = saver {
        let _ = saver.task.await;
    }
}
