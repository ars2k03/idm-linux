use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter};
use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;

use crate::error::{AppError, AppResult};
use crate::model::{AuthCredentials, DownloadProgressEvent, DownloadStatus, SegmentState};
use crate::state::AppState;

use super::probe::ProbeOutcome;
use super::resume::{ResumeMeta, save_meta, save_meta_checkpoint};
use super::worker::{SegmentTaskConfig, SegmentTracker, run_segment};
use super::writer::OffsetWriter;

pub async fn run_segments_with_progress(
    app: &AppHandle,
    state: &Arc<AppState>,
    id: &str,
    save_path: &Path,
    probe: &ProbeOutcome,
    auth: Option<AuthCredentials>,
    writer: OffsetWriter,
    segments: Vec<SegmentState>,
    parent_token: &CancellationToken,
) -> AppResult<Vec<SegmentState>> {
    let local_token = parent_token.child_token();
    let total_segments = segments.len();
    let trackers: Vec<Arc<SegmentTracker>> = segments
        .iter()
        .map(|s| Arc::new(SegmentTracker::from_state(s)))
        .collect();

    let if_range = probe
        .etag
        .clone()
        .or_else(|| probe.last_modified.clone());

    let mut join_set = JoinSet::new();
    for tracker in &trackers {
        let cfg = SegmentTaskConfig {
            url: probe.final_url.clone(),
            auth: auth.clone(),
            resumable: probe.resumable,
            if_range: if_range.clone(),
            total_segments,
        };
        join_set.spawn(run_segment(
            state.client.clone(),
            writer.clone(),
            Arc::clone(tracker),
            cfg,
            local_token.clone(),
        ));
    }

    let mut tick = tokio::time::interval(Duration::from_millis(250));
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut last_sample_bytes: u64 = trackers
        .iter()
        .map(|t| t.received.load(Ordering::Relaxed))
        .sum();
    let mut last_sample_time = Instant::now();
    let mut ema_speed: f64 = 0.0;
    let mut tick_count: u64 = 0;

    let mut first_error: Option<AppError> = None;

    loop {
        tokio::select! {
            _ = tick.tick() => {
                tick_count += 1;
                let now = Instant::now();
                let current_bytes: u64 = trackers
                    .iter()
                    .map(|t| t.received.load(Ordering::Relaxed))
                    .sum();
                let dt = now.duration_since(last_sample_time).as_secs_f64().max(0.05);
                let delta = current_bytes.saturating_sub(last_sample_bytes) as f64;
                let instant_speed = delta / dt;
                ema_speed = if ema_speed == 0.0 {
                    instant_speed
                } else {
                    0.55 * instant_speed + 0.45 * ema_speed
                };
                last_sample_bytes = current_bytes;
                last_sample_time = now;

                let speed_bps = ema_speed.round().max(0.0) as u64;
                let eta_seconds = probe.total_bytes.and_then(|total| {
                    if speed_bps == 0 {
                        None
                    } else {
                        Some(total.saturating_sub(current_bytes) / speed_bps)
                    }
                });

                let mut seg_snapshots = Vec::with_capacity(trackers.len());
                for t in &trackers {
                    seg_snapshots.push(t.snapshot().await);
                }

                {
                    let mut reg = state.registry.write().await;
                    if let Some(rec) = reg.get_mut(id) {
                        rec.item.downloaded_bytes = current_bytes;
                        rec.item.speed_bps = speed_bps;
                        rec.item.eta_seconds = eta_seconds;
                        rec.item.segments = seg_snapshots.clone();
                    }
                }

                let _ = app.emit(
                    "download://progress",
                    DownloadProgressEvent {
                        id: id.to_string(),
                        downloaded_bytes: current_bytes,
                        total_bytes: probe.total_bytes,
                        speed_bps,
                        eta_seconds,
                        resumable: probe.resumable,
                        status: DownloadStatus::Downloading,
                        segments: seg_snapshots.clone(),
                    },
                );

                if tick_count % 20 == 0 {
                    let mut flushed_segments = seg_snapshots;
                    for seg in &mut flushed_segments {
                        if let Some(tracker) = trackers.iter().find(|t| t.index == seg.index) {
                            seg.downloaded = tracker.downloaded.load(Ordering::Relaxed);
                        }
                    }
                    let meta = ResumeMeta {
                        url: probe.url.clone(),
                        final_url: probe.final_url.clone(),
                        total_bytes: probe.total_bytes,
                        resumable: probe.resumable,
                        etag: probe.etag.clone(),
                        last_modified: probe.last_modified.clone(),
                        segments: flushed_segments,
                    };
                    let save_path_buf = save_path.to_path_buf();
                    tokio::spawn(async move {
                        let _ = save_meta_checkpoint(&save_path_buf, &meta).await;
                    });
                }
            }
            joined = join_set.join_next() => {
                match joined {
                    Some(Ok(Ok(()))) => {}
                    Some(Ok(Err(err))) => {
                        if first_error.is_none() {
                            first_error = Some(err);
                            local_token.cancel();
                        }
                    }
                    Some(Err(join_err)) => {
                        if first_error.is_none() {
                            first_error = Some(AppError::Internal(join_err.to_string()));
                            local_token.cancel();
                        }
                    }
                    None => break,
                }
            }
        }
    }

    let mut final_segments = Vec::with_capacity(trackers.len());
    for t in &trackers {
        final_segments.push(t.flushed_snapshot().await);
    }

    let total_downloaded: u64 = final_segments.iter().map(|s| s.downloaded).sum();
    {
        let mut reg = state.registry.write().await;
        if let Some(rec) = reg.get_mut(id) {
            rec.item.downloaded_bytes = total_downloaded;
            rec.item.segments = final_segments.clone();
        }
    }

    if let Some(err) = first_error {
        let meta = ResumeMeta {
            url: probe.url.clone(),
            final_url: probe.final_url.clone(),
            total_bytes: probe.total_bytes,
            resumable: probe.resumable,
            etag: probe.etag.clone(),
            last_modified: probe.last_modified.clone(),
            segments: final_segments,
        };
        let _ = save_meta(save_path, &meta).await;
        let _ = writer.sync().await;
        return Err(err);
    }

    writer.sync().await?;
    drop(writer);
    Ok(final_segments)
}
