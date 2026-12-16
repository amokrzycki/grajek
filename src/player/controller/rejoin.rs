use super::jobs::{Job, Origin, Request};
use super::{Controller, Scheduled};
use crate::discord::Health;
use crate::player::{Backend, FAILURE_LIMIT, Phase};
use anyhow::Context;
use std::time::Duration;
use tokio::time::{Instant, timeout};

const REJOIN_LIMIT: u8 = 2;
const SKIP_DELAY: Duration = Duration::from_secs(1);

/// A track whose playback was interrupted by a network fault and awaits recovery.
#[derive(Clone)]
pub(super) struct InterruptedPlayback {
    pub(super) request: Request,
    pub(super) position: Duration,
}

impl<B: Backend> Controller<B> {
    pub(super) async fn leave_voice(&mut self, manual: bool) {
        if self.manual_disconnect() {
            return self.sync();
        }
        self.left_voice = true;
        self.recovery = None;
        self.scheduled = None;
        self.failure_notice = None;
        self.rejoin_attempts = 0;
        self.cancel_job().await;
        self.stop_track();
        // Automatic idle leave remains interruptible by explicit Play/Next.
        if manual {
            self.publish(Phase::Disconnecting, None);
        }
        let backend = self.backend.clone();
        self.job = Some(Job::Disconnect {
            task: tokio::spawn(async move {
                timeout(Duration::from_secs(5), backend.disconnect())
                    .await
                    .context("Leaving voice timed out.")??;
                Ok(())
            }),
            manual,
        });
    }

    pub(super) async fn leave_voice_command(&mut self) {
        if self.setup_job.is_none() {
            self.leave_voice(true).await;
        } else {
            self.sync();
        }
    }

    pub(super) fn media_failure(&mut self, message: &str) {
        let queued = self
            .track
            .as_ref()
            .is_some_and(|track| track.request.origin == Origin::Queue);
        self.media_failure_for(message, queued);
    }

    pub(super) fn media_failure_for(&mut self, message: &str, queued: bool) {
        let recoverable = self.track.as_ref().is_some_and(|track| {
            self.recovery.is_some() || (track.confirmed && self.transient_failure(message))
        });
        if recoverable {
            self.remember_interrupted();
            self.stop_track();
            self.failure_notice = None;
            self.schedule_rejoin();
            return;
        }
        self.fail(message);
        let healthy = {
            let health = self.health.borrow();
            health.gateway && health.voice && health.error().is_none()
        };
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

    fn transient_failure(&self, message: &str) -> bool {
        let unhealthy = {
            let health = self.health.borrow();
            !health.gateway || !health.voice || health.error().is_some()
        };
        let message = message.to_ascii_lowercase();
        unhealthy
            || message.contains("stream read")
            || message.contains("network")
            || message.contains("playback failed")
    }

    fn remember_interrupted(&mut self) {
        let Some(current) = self.track.as_ref() else {
            return;
        };
        let saved = self
            .recovery
            .as_ref()
            .map_or(Duration::ZERO, |recovery| recovery.position);
        self.recovery = Some(InterruptedPlayback {
            request: current.request.clone(),
            position: current.position.max(saved),
        });
    }

    fn publish_waiting_recovery(&self) {
        let message = if self.recovery.is_some() {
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
        let next = self.rejoin_attempts.saturating_add(1);
        if next > REJOIN_LIMIT {
            let message = if self.recovery.is_some() {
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
        self.scheduled = Some((
            Instant::now() + Duration::from_secs(u64::from(next) * 2 - 1),
            Scheduled::Rejoin(next),
        ));
        let message = if self.recovery.is_some() {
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
        self.rejoin_attempts = attempt;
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
        self.recovery = None;
        self.left_voice = true;
        self.scheduled = None;
        self.failure_notice = Some(message.clone());
        self.rejoin_attempts = 0;
        self.stop_track();
        let backend = self.backend.clone();
        let previous = self.job.take();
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
            manual: false,
        });
        self.publish(Phase::Error, Some(message));
    }

    pub(super) async fn recovery_attempt_failed(&mut self) {
        if self.recovery.is_none() {
            return;
        }
        self.backend.recover().await;
        self.schedule_rejoin();
    }

    pub(super) async fn health_changed(&mut self, current: Health) {
        if !self.backend.ready()
            && current.voice
            && self.setup_job.is_none()
            && current.setup.destination.is_none()
        {
            self.leave_voice(true).await;
            return;
        }
        // Explicit leave owns teardown; late voice callbacks cannot cancel it or rejoin.
        if self.left_voice {
            if current.gateway_error.is_some() && self.states.borrow().phase != Phase::Disconnecting
            {
                self.publish(Phase::Error, current.gateway_error);
            } else if current.error().is_none()
                && !current.voice
                && self.job.is_none()
                && self.states.borrow().phase == Phase::Error
            {
                self.publish(Phase::Ready, None);
            } else {
                self.sync();
            }
            return;
        }
        if let Some(error) = current.error() {
            // Voice callbacks from a rejoin belong to that job; its result owns the retry budget.
            if current.gateway
                && current.voice_retry
                && (matches!(self.job.as_ref(), Some(Job::Rejoin { .. }))
                    || matches!(self.scheduled, Some((_, Scheduled::Rejoin(_)))))
            {
                return;
            }
            let has_track = self.track.is_some();
            if has_track || self.recovery.is_some() {
                if has_track {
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
                    && attempt == self.rejoin_attempts
                {
                    self.rejoin_attempts = attempt.saturating_sub(1);
                }
                self.stop_track();
                self.failure_notice = None;
                self.schedule_rejoin();
                return;
            }
            self.scheduled = None;
            self.cancel_job().await;
            self.stop_track();
            self.failure_notice = None;
            if current.gateway && !current.voice && current.voice_retry {
                self.schedule_rejoin();
            } else {
                self.publish(Phase::Error, Some(error));
            }
            return;
        }
        if self.recovery.is_some() {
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
        self.recovery = None;
        self.scheduled = None;
        self.rejoin_attempts = 0;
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
