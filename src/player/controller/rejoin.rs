use super::jobs::{Job, Origin};
use super::recovery::Recovery;
use super::{Controller, Scheduled};
use crate::discord::Health;
use crate::player::{Backend, FAILURE_LIMIT, FailureKind, Phase};
use anyhow::Context;
use std::time::Duration;
use tokio::time::{Instant, timeout};

const SKIP_DELAY: Duration = Duration::from_secs(1);

impl<B: Backend> Controller<B> {
    pub(super) fn spawn_disconnect(&mut self, previous: Option<Job>, manual: bool) {
        let backend = self.backend.clone();
        self.job = Some(Job::Disconnect {
            task: tokio::spawn(async move {
                if let Some(job) = previous {
                    job.cancel().await;
                }
                timeout(Duration::from_secs(5), backend.disconnect())
                    .await
                    .context("Leaving voice timed out.")??;
                Ok(())
            }),
            manual,
        });
    }

    pub(super) fn leave_voice(&mut self, manual: bool) {
        if self.manual_disconnect() {
            return self.sync();
        }
        self.recovery = Recovery::LeftVoice;
        self.scheduled = None;
        self.failure_notice = None;
        self.stop_track();
        // Automatic idle leave remains interruptible by explicit Play/Next.
        if manual {
            self.publish(Phase::Disconnecting, None);
        }
        let previous = self.job.take();
        self.spawn_disconnect(previous, manual);
    }

    pub(super) fn leave_voice_command(&mut self) {
        if self.setup_job.is_none() {
            self.leave_voice(true);
        } else {
            self.sync();
        }
    }

    pub(super) fn media_failure(&mut self, message: &str, kind: FailureKind) {
        let queued = self
            .track
            .as_ref()
            .is_some_and(|track| track.request.origin == Origin::Queue);
        self.media_failure_for(message, kind, queued);
    }

    pub(super) fn media_failure_for(&mut self, message: &str, kind: FailureKind, queued: bool) {
        let healthy = self.session_healthy();
        let kind = if healthy {
            kind
        } else {
            FailureKind::Interrupted
        };
        let recoverable = self.track.as_ref().is_some_and(|track| {
            self.recovery.has_playback() || (track.confirmed && kind == FailureKind::Interrupted)
        });
        if recoverable {
            self.remember_interrupted();
            self.stop_track();
            self.failure_notice = None;
            self.schedule_rejoin();
            return;
        }
        self.fail(message);
        if !self.saved.continue_on_error || !queued || !healthy {
            return;
        }
        self.failures = self.failures.saturating_add(1);
        let explanation = if self.failures >= FAILURE_LIMIT {
            format!(
                "Recovery stopped after {FAILURE_LIMIT} consecutive failures. Press Next or Play URL."
            )
        } else if self.queue.is_empty() {
            "No queued tracks remain. Press Play URL or add tracks and press Next.".into()
        } else {
            self.scheduled = Some((Instant::now() + SKIP_DELAY, Scheduled::Advance));
            "Skipped failed queued track; continuing in 1 second.".into()
        };
        self.failure_notice = Some(format!("{message} {explanation}"));
        self.publish(Phase::Error, self.failure_notice.clone());
    }

    pub(super) async fn health_changed(&mut self, current: Health) {
        if !self.backend.ready()
            && current.voice
            && self.setup_job.is_none()
            && current.setup.destination.is_none()
        {
            self.leave_voice(true);
            return;
        }
        if matches!(self.recovery, Recovery::LeftVoice) {
            self.sync_left_voice(&current);
            return;
        }
        if let Some(error) = current.error() {
            self.health_error(&current, error).await;
        } else {
            self.health_clear(&current);
        }
    }

    fn sync_left_voice(&self, current: &Health) {
        // Explicit leave owns teardown; late voice callbacks cannot cancel it or rejoin.
        if current.gateway_error.is_some() && self.states.borrow().phase != Phase::Disconnecting {
            self.publish(Phase::Error, current.gateway_error.clone());
        } else if current.error().is_none()
            && !current.voice
            && self.job.is_none()
            && self.states.borrow().phase == Phase::Error
        {
            self.publish(Phase::Ready, None);
        } else {
            self.sync();
        }
    }

    async fn health_error(&mut self, current: &Health, error: String) {
        // Voice callbacks from a rejoin belong to that job; its result owns the retry budget.
        if current.gateway
            && current.voice_retry
            && (matches!(self.job.as_ref(), Some(Job::Rejoin { .. }))
                || matches!(self.scheduled, Some((_, Scheduled::Rejoin(_)))))
        {
            return;
        }
        if self.track.is_some() || self.recovery.has_playback() {
            self.interrupt_active(current).await;
        } else {
            self.voice_error_only(current, error).await;
        }
    }

    async fn interrupt_active(&mut self, current: &Health) {
        if self.track.is_some() {
            self.remember_interrupted();
        }
        let in_flight_rejoin = match self.job.as_ref() {
            Some(Job::Rejoin { attempt, .. }) => Some(*attempt),
            _ => None,
        };
        self.scheduled = None;
        self.cancel_job().await;
        if !current.gateway
            && let Some(attempt) = in_flight_rejoin
            && attempt == self.recovery.attempts()
        {
            self.recovery.set_attempts(attempt.saturating_sub(1));
        }
        self.stop_track();
        self.failure_notice = None;
        self.schedule_rejoin();
    }

    async fn voice_error_only(&mut self, current: &Health, error: String) {
        self.scheduled = None;
        self.cancel_job().await;
        self.stop_track();
        self.failure_notice = None;
        if current.gateway && !current.voice && current.voice_retry {
            self.schedule_rejoin();
        } else {
            self.publish(Phase::Error, Some(error));
        }
    }

    fn health_clear(&mut self, current: &Health) {
        if self.recovery.has_playback() {
            if self.track.is_some() || self.job.is_some() {
                self.sync();
                return;
            }
            if self.gateway() {
                if self.scheduled.is_none() {
                    self.schedule_rejoin();
                } else {
                    self.sync();
                }
            } else {
                self.publish_waiting_recovery();
            }
            return;
        }
        if current.gateway
            && current.voice_retry
            && !current.voice
            && self.job.is_none()
            && self.scheduled.is_none()
            && self.setup_job.is_none()
            && self.gateway()
        {
            self.schedule_rejoin();
            return;
        }
        self.sync();
    }

    /// Cancels pending work and the active track. The queue is kept and nothing advances.
    pub(super) async fn stop(&mut self) {
        self.recovery.reset();
        self.scheduled = None;
        self.failure_notice = None;
        self.publish(Phase::Stopping, None);
        self.cancel_job().await;
        self.stop_track();
        self.backend.recover().await;
        let error = self.health.borrow().error();
        let phase = if error.is_some() {
            Phase::Error
        } else {
            Phase::Ready
        };
        self.publish(phase, error);
    }

    pub(super) async fn stop_command(&mut self) {
        if self.setup_interrupting() {
            return self.sync();
        }
        if !self.manual_disconnect() {
            self.stop().await;
        }
    }
}
