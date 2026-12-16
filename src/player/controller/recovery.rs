use super::jobs::{Job, Request};
use super::{Controller, Scheduled};
use crate::player::{Backend, Phase};
use anyhow::Context;
use std::time::Duration;
use tokio::time::{Instant, timeout};

pub(super) const REJOIN_LIMIT: u8 = 2;
const SUSTAINED_PLAYBACK: Duration = Duration::from_secs(3);

#[derive(Clone)]
pub(super) struct InterruptedPlayback {
    pub(super) request: Request,
    pub(super) position: Duration,
}

#[derive(Default)]
pub(super) enum Recovery {
    #[default]
    Idle,
    LeftVoice,
    Active {
        playback: Option<InterruptedPlayback>,
        attempts: u8,
    },
}

impl Recovery {
    pub(super) fn playback(&self) -> Option<&InterruptedPlayback> {
        match self {
            Self::Active { playback, .. } => playback.as_ref(),
            _ => None,
        }
    }

    pub(super) fn has_playback(&self) -> bool {
        self.playback().is_some()
    }

    pub(super) fn attempts(&self) -> u8 {
        match self {
            Self::Active { attempts, .. } => *attempts,
            _ => 0,
        }
    }

    pub(super) fn set_attempts(&mut self, attempt: u8) {
        match self {
            Self::Active { attempts, .. } => *attempts = attempt,
            Self::Idle => {
                *self = Self::Active {
                    playback: None,
                    attempts: attempt,
                };
            }
            Self::LeftVoice => {}
        }
    }

    pub(super) fn reset_attempts(&mut self) {
        if let Self::Active { attempts, .. } = self {
            *attempts = 0;
        }
    }

    pub(super) fn rollback_attempt(&mut self, attempt: u8) {
        if self.attempts() == attempt {
            self.set_attempts(attempt.saturating_sub(1));
        }
    }

    fn remember(&mut self, request: Request, position: Duration) {
        match self {
            Self::Active { playback, .. } => {
                let saved = playback
                    .as_ref()
                    .map_or(Duration::ZERO, |playback| playback.position);
                *playback = Some(InterruptedPlayback {
                    request,
                    position: position.max(saved),
                });
            }
            _ => {
                *self = Self::Active {
                    playback: Some(InterruptedPlayback { request, position }),
                    attempts: 0,
                };
            }
        }
    }

    pub(super) fn clear_unless_left_voice(&mut self) {
        if !matches!(self, Self::LeftVoice) {
            *self = Self::Idle;
        }
    }

    pub(super) fn clear(&mut self) {
        *self = Self::Idle;
    }
}

impl<B: Backend> Controller<B> {
    pub(super) fn session_healthy(&self) -> bool {
        let health = self.health.borrow();
        health.gateway && health.voice && health.error().is_none()
    }

    pub(super) fn remember_interrupted(&mut self) {
        let Some(current) = self.track.as_ref() else {
            return;
        };
        let request = current.request.clone();
        let position = current.position;
        self.recovery.remember(request, position);
    }

    pub(super) fn publish_waiting_recovery(&self) {
        let message = if self.recovery.has_playback() {
            "Playback interrupted. Waiting for the network to return before resuming."
        } else {
            "Discord voice interrupted. Waiting for the network to return."
        };
        self.publish(Phase::Connecting, Some(message.into()));
    }

    pub(super) fn schedule_rejoin(&mut self) {
        if !self.gateway() {
            self.publish_waiting_recovery();
            return;
        }
        if matches!(self.recovery, Recovery::Idle) {
            self.recovery = Recovery::Active {
                playback: None,
                attempts: 0,
            };
        }
        let next = self.recovery.attempts().saturating_add(1);
        if next > REJOIN_LIMIT {
            let message = if self.recovery.has_playback() {
                format!(
                    "Playback recovery stopped after {REJOIN_LIMIT} attempts. Left Discord voice; the queue is kept. Check the network and permissions, then press Next or Play URL."
                )
            } else {
                format!(
                    "Discord voice recovery stopped after {REJOIN_LIMIT} attempts. Left Discord voice; check the network and permissions, then press Next or Play URL."
                )
            };
            self.abandon_recovery(message);
            return;
        }
        if self.recovery.has_playback() && self.session_healthy() {
            let request = self
                .recovery
                .playback()
                .map(|playback| playback.request.clone());
            self.recovery.set_attempts(next);
            if let Some(request) = request {
                self.prepare(request);
                self.publish(Phase::Resolving, None);
            }
            return;
        }
        self.scheduled = Some((
            Instant::now() + Duration::from_secs(u64::from(next) * 2 - 1),
            Scheduled::Rejoin(next),
        ));
        let message = if self.recovery.has_playback() {
            "Playback interrupted; reconnecting and resuming automatically."
        } else {
            "Discord voice interrupted; reconnecting."
        };
        self.publish(Phase::Connecting, Some(message.into()));
    }

    pub(super) fn scheduled_rejoin(&mut self, attempt: u8) {
        if !self.gateway() {
            self.publish_waiting_recovery();
            return;
        }
        self.recovery.set_attempts(attempt);
        self.backend.clear_error();
        let backend = self.backend.clone();
        self.job = Some(Job::Rejoin {
            task: tokio::spawn(async move {
                timeout(Duration::from_secs(40), backend.connect())
                    .await
                    .context("Voice recovery timed out.")??;
                Ok(())
            }),
            attempt,
        });
    }

    pub(super) fn abandon_recovery(&mut self, message: String) {
        self.recovery = Recovery::LeftVoice;
        self.scheduled = None;
        self.failure_notice = Some(message.clone());
        self.stop_track();
        let previous = self.job.take();
        self.spawn_disconnect(previous, false);
        self.publish(Phase::Error, Some(message));
    }

    pub(super) async fn recovery_attempt_failed(&mut self) {
        if !self.recovery.has_playback() {
            return;
        }
        self.backend.recover().await;
        self.schedule_rejoin();
    }

    pub(super) fn maybe_finish_recovery(&mut self, position: Duration) {
        let Some(saved) = self.recovery.playback().map(|playback| playback.position) else {
            return;
        };
        if position >= saved.saturating_add(SUSTAINED_PLAYBACK) {
            self.recovery = Recovery::Idle;
        }
    }

    pub(super) fn playback_completed(&mut self) {
        if self.recovery.has_playback() {
            self.recovery = Recovery::Idle;
        }
    }
}
