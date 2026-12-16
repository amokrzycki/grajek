use super::*;

fn network_down(fake: &Fake) {
    fake.health.send_modify(|health| {
        health.gateway = false;
        health.gateway_error = Some("Discord gateway reconnecting. Check the network.".into());
        health.voice = false;
        health.voice_retry = true;
        health.voice_error = Some("Discord voice disconnected. Check the network.".into());
    });
}

fn network_up(fake: &Fake) {
    fake.health.send_modify(|health| {
        health.gateway = true;
        health.gateway_error = None;
        health.voice = false;
        health.voice_retry = true;
        health.voice_error = None;
    });
}

async fn playing_at(rig: &mut Rig, seconds: u64) -> Result<()> {
    rig.play(A).await?;
    rig.started(1).await?;
    rig.fake.track(0)?.advance(seconds);
    rig.until(|state| {
        state.phase == Phase::Playing && state.position >= Duration::from_secs(seconds)
    })
    .await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn outage_mid_track_resumes_same_track_at_saved_position_with_queue_intact() -> Result<()> {
    let mut rig = Rig::new().await?;
    rig.enqueue(B).await?;
    rig.enqueue(C).await?;
    rig.until(|state| state.queue.len() == 2).await?;
    playing_at(&mut rig, 17).await?;
    let first = rig.fake.track(0)?;
    network_down(&rig.fake);
    let waiting = rig.until(|state| state.phase == Phase::Connecting).await?;
    assert!(
        !waiting
            .error
            .as_deref()
            .unwrap_or_default()
            .contains("will not restart")
    );
    assert_eq!(waiting.current_url.as_deref(), Some(A));
    assert_eq!(rig.queued(), [B, C]);
    assert!(first.stopped.load(SeqCst));
    tokio::time::advance(Duration::from_secs(60)).await;
    rig.settle().await;
    assert_eq!(rig.fake.connects.load(SeqCst), 0);
    network_up(&rig.fake);
    let resumed = rig
        .until(|state| state.phase == Phase::Playing && state.track.is_some())
        .await?;
    assert!(resumed.error.is_none());
    assert_eq!(resumed.position, Duration::from_secs(17));
    assert_eq!(rig.fake.connects.load(SeqCst), 1);
    assert_eq!(rig.fake.requests(), [A, A]);
    assert_eq!(rig.fake.started(), 2);
    assert_eq!(rig.fake.track(1)?.title, A);
    assert_eq!(
        *rig.fake
            .track(1)?
            .seeks
            .lock()
            .unwrap_or_else(PoisonError::into_inner),
        [Duration::from_secs(17)]
    );
    assert_eq!(rig.queued(), [B, C]);
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn outage_longer_than_the_rejoin_backoff_recovers_when_the_gateway_returns() -> Result<()> {
    let mut rig = Rig::new().await?;
    rig.enqueue(B).await?;
    playing_at(&mut rig, 12).await?;
    lose_voice(&rig.fake, true);
    rig.until(|state| state.phase == Phase::Connecting).await?;
    rig.fake.health.send_modify(|health| {
        health.gateway = false;
        health.voice_error = None;
    });
    tokio::time::advance(Duration::from_secs(60)).await;
    rig.settle().await;
    assert_eq!(
        rig.fake.connects.load(SeqCst),
        0,
        "a gateway outage must not spend rejoin attempts"
    );
    network_up(&rig.fake);
    let resumed = rig
        .until(|state| state.phase == Phase::Playing && state.track.is_some())
        .await?;
    assert_eq!(resumed.position, Duration::from_secs(12));
    assert_eq!(rig.fake.connects.load(SeqCst), 1);
    assert_eq!(rig.fake.requests(), [A, A]);
    assert_eq!(rig.fake.started(), 2);
    assert_eq!(rig.queued(), [B]);
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn leave_voice_during_an_outage_prevents_resume_after_recovery() -> Result<()> {
    let mut rig = Rig::new().await?;
    rig.enqueue(B).await?;
    playing_at(&mut rig, 9).await?;
    network_down(&rig.fake);
    rig.until(|state| state.phase == Phase::Connecting).await?;
    rig.send(Command::LeaveVoice).await?;
    rig.until(|state| !state.voice_connected).await?;
    network_up(&rig.fake);
    rig.until(|state| state.phase == Phase::Ready).await?;
    lose_voice(&rig.fake, true);
    tokio::time::advance(Duration::from_secs(120)).await;
    rig.settle().await;
    assert_eq!(rig.fake.requests(), [A]);
    assert_eq!(rig.fake.started(), 1);
    assert_eq!(rig.fake.connects.load(SeqCst), 0);
    assert_eq!(rig.queued(), [B]);
    assert!(rig.state().error.is_none());
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn exhausted_rejoin_leaves_voice_cleanly_with_queue_and_error() -> Result<()> {
    let mut rig = Rig::new().await?;
    rig.enqueue(B).await?;
    rig.enqueue(C).await?;
    rig.until(|state| state.queue.len() == 2).await?;
    playing_at(&mut rig, 6).await?;
    rig.fake.connect_mode.store(1, SeqCst);
    lose_voice(&rig.fake, true);
    let failed = rig
        .until(|state| {
            state.phase == Phase::Error
                && state
                    .error
                    .as_deref()
                    .is_some_and(|error| error.contains("2 attempts"))
        })
        .await?;
    assert!(failed.track.is_none());
    eventually(|| rig.fake.disconnects.load(SeqCst) == 1).await?;
    assert_eq!(rig.fake.connects.load(SeqCst), 2);
    assert_eq!(rig.queued(), [B, C]);
    tokio::time::advance(Duration::from_secs(60)).await;
    rig.settle().await;
    assert_eq!(rig.fake.connects.load(SeqCst), 2);
    assert_eq!(rig.fake.disconnects.load(SeqCst), 1);
    assert_eq!(rig.state().phase, Phase::Error);
    assert_eq!(rig.queued(), [B, C]);
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn transient_reconnect_does_not_leave_and_resumes_when_destination_returns() -> Result<()> {
    let mut rig = Rig::new().await?;
    rig.enqueue(B).await?;
    playing_at(&mut rig, 8).await?;
    network_down(&rig.fake);
    rig.until(|state| state.phase == Phase::Connecting).await?;
    rig.fake.ready.store(false, SeqCst);
    rig.fake.health.send_modify(|health| {
        health.setup.destination = Some(destination(2));
        health.gateway = true;
        health.gateway_error = None;
        health.voice = true;
        health.voice_retry = false;
        health.voice_error =
            Some("Selected server is temporarily unavailable. Wait for Discord or refresh.".into());
    });
    rig.settle().await;
    assert_eq!(
        rig.fake.disconnects.load(SeqCst),
        0,
        "a transient reconnect must not leave voice"
    );
    assert_eq!(rig.fake.connects.load(SeqCst), 0);
    rig.fake.ready.store(true, SeqCst);
    rig.fake.health.send_modify(|health| {
        health.gateway = true;
        health.voice_error = None;
    });
    let resumed = rig
        .until(|state| state.phase == Phase::Playing && state.track.is_some())
        .await?;
    assert_eq!(resumed.position, Duration::from_secs(8));
    assert_eq!(rig.fake.disconnects.load(SeqCst), 0);
    assert_eq!(rig.fake.connects.load(SeqCst), 1);
    assert_eq!(rig.fake.requests(), [A, A]);
    assert_eq!(rig.queued(), [B]);
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn removed_destination_still_leaves_voice_cleanly() -> Result<()> {
    let mut rig = Rig::new().await?;
    rig.enqueue(B).await?;
    playing_at(&mut rig, 5).await?;
    rig.fake.ready.store(false, SeqCst);
    rig.fake.health.send_modify(|health| {
        health.setup.destination = None;
        health.gateway = true;
        health.voice = true;
        health.voice_retry = false;
        health.voice_error =
            Some("Selected voice channel was removed. Choose another in Settings.".into());
    });
    rig.until(|state| !state.voice_connected).await?;
    eventually(|| rig.fake.disconnects.load(SeqCst) == 1).await?;
    tokio::time::advance(Duration::from_secs(60)).await;
    rig.settle().await;
    assert_eq!(rig.fake.requests(), [A]);
    assert_eq!(rig.fake.started(), 1);
    assert_eq!(rig.fake.connects.load(SeqCst), 0);
    assert_eq!(rig.queued(), [B]);
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn seek_failure_and_timeout_on_resume_play_from_zero_with_a_notice() -> Result<()> {
    for timeout_mode in [false, true] {
        let mut rig = Rig::new().await?;
        rig.enqueue(B).await?;
        playing_at(&mut rig, 20).await?;
        if timeout_mode {
            rig.fake.seek_hanging.store(true, SeqCst);
        } else {
            rig.fake.seek_failing.store(true, SeqCst);
        }
        network_down(&rig.fake);
        rig.until(|state| state.phase == Phase::Connecting).await?;
        network_up(&rig.fake);
        rig.started(2).await?;
        if timeout_mode {
            rig.until(|state| matches!(state.seek, SeekStatus::Pending(_)))
                .await?;
            eventually(|| {
                rig.fake.track(1).is_ok_and(|track| {
                    !track
                        .seeks
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .is_empty()
                })
            })
            .await?;
            tokio::time::advance(SEEK_TIMEOUT + Duration::from_millis(1)).await;
        }
        let state = rig
            .until(|state| {
                state
                    .error
                    .as_deref()
                    .is_some_and(|error| error.contains("beginning"))
            })
            .await?;
        assert_ne!(state.phase, Phase::Error);
        rig.fake.track(1)?.advance(1);
        rig.until(|state| state.phase == Phase::Playing).await?;
        assert_eq!(rig.fake.started(), 2);
        assert_eq!(rig.queued(), [B]);
    }
    Ok(())
}
