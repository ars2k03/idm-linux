use std::path::{Path, PathBuf};
use std::sync::Arc;

use tauri::{AppHandle, Emitter};

use crate::error::{AppError, AppResult};
use crate::model::{
    DownloadErrorEvent, DownloadFinishedEvent, DownloadProgressEvent, DownloadStatus,
    DownloadStatusEvent, SegmentState, SegmentStatus, format_now_timestamp,
};
use crate::state::app_state::CancelReason;
use crate::state::{ActiveTask, AppState};

use super::assemble::finalize_download;
use super::probe::probe_remote;
use super::resume::{
    ResumeMeta, cleanup_sidecars, load_meta, part_path_for, save_meta, validators_match,
};
use super::runner::run_segments_with_progress;
use super::segment::plan_segments;
use super::writer::OffsetWriter;
use super::ytdlp::{is_youtube_url, run_youtube_download};

pub async fn spawn_download_task(app: AppHandle, state: Arc<AppState>, id: String) {
    let task = ActiveTask::new();
    {
        let mut active = state.active_tasks.lock().await;
        if active.contains_key(&id) {
            return;
        }
        active.insert(id.clone(), task.clone());
    }

    let done_tx = Arc::clone(&task.done_tx);
    tokio::spawn(async move {
        let outcome = execute_download(&app, &state, &id, &task).await;

        {
            let mut active = state.active_tasks.lock().await;
            active.remove(&id);
        }

        if let Err(err) = outcome {
            let reason = *task.reason.lock().await;
            match reason {
                Some(CancelReason::Pause) => {
                    update_terminal_status(&app, &state, &id, DownloadStatus::Paused, None).await;
                }
                Some(CancelReason::Stop) => {
                    update_terminal_status(&app, &state, &id, DownloadStatus::Stopped, None).await;
                }
                Some(CancelReason::Remove) => {}
                None => {
                    let msg = err.to_string();
                    update_terminal_status(
                        &app,
                        &state,
                        &id,
                        DownloadStatus::Failed,
                        Some(msg.clone()),
                    )
                    .await;
                    let _ = app.emit(
                        "download://error",
                        DownloadErrorEvent {
                            id: id.clone(),
                            message: msg,
                        },
                    );
                }
            }
        }

        let _ = done_tx.send(());
    });
}

async fn execute_download(
    app: &AppHandle,
    state: &Arc<AppState>,
    id: &str,
    task: &ActiveTask,
) -> AppResult<()> {
    let (url, save_path_str, auth) = {
        let mut reg = state.registry.write().await;
        let rec = reg
            .get_mut(id)
            .ok_or_else(|| AppError::NotFound(id.to_string()))?;
        rec.item.status = DownloadStatus::Probing;
        rec.item.error_message = None;
        rec.item.speed_bps = 0;
        rec.item.eta_seconds = None;
        rec.item.last_try_date = format_now_timestamp();
        (rec.item.url.clone(), rec.item.save_path.clone(), rec.auth.clone())
    };
    let _ = state.persist().await;
    emit_status(app, state, id).await;

    let save_path = PathBuf::from(&save_path_str);
    if is_youtube_url(&url) {
        return run_youtube_download(app, state, id, &url, &save_path, task).await;
    }

    let mut allow_restart = true;

    loop {
        if task.token.is_cancelled() {
            return Err(AppError::Cancelled);
        }

        let probe = tokio::select! {
            _ = task.token.cancelled() => return Err(AppError::Cancelled),
            res = probe_remote(&state.client, &url, auth.as_ref()) => res?,
        };

        let existing_meta = load_meta(&save_path).await.unwrap_or(None);
        let part_exists = part_path_for(&save_path).exists();
        let can_resume = existing_meta
            .as_ref()
            .is_some_and(|m| part_exists && validators_match(m, &probe));

        let (segments, truncate_part) = if can_resume {
            let mut segs = existing_meta
                .expect("checked above")
                .segments;
            for seg in &mut segs {
                if !seg.is_complete() {
                    seg.status = SegmentStatus::Pending;
                    seg.info = "Resuming...".to_string();
                } else {
                    seg.status = SegmentStatus::Completed;
                    seg.info = "Completed".to_string();
                }
            }
            (segs, false)
        } else {
            cleanup_sidecars(&save_path).await;
            (plan_segments(probe.total_bytes, probe.resumable), true)
        };

        let meta = ResumeMeta {
            url: url.clone(),
            final_url: probe.final_url.clone(),
            total_bytes: probe.total_bytes,
            resumable: probe.resumable,
            etag: probe.etag.clone(),
            last_modified: probe.last_modified.clone(),
            segments: segments.clone(),
        };

        let writer = OffsetWriter::open(&part_path_for(&save_path), probe.total_bytes, truncate_part)?;
        save_meta(&save_path, &meta).await?;

        let downloaded_initial: u64 = segments.iter().map(|s| s.downloaded).sum();
        {
            let mut reg = state.registry.write().await;
            if let Some(rec) = reg.get_mut(id) {
                rec.final_url = probe.final_url.clone();
                rec.item.total_bytes = probe.total_bytes;
                rec.item.resumable = probe.resumable;
                rec.item.etag = probe.etag.clone();
                rec.item.last_modified = probe.last_modified.clone();
                rec.item.downloaded_bytes = downloaded_initial;
                rec.item.segments = segments.clone();
                rec.item.status = DownloadStatus::Downloading;
            }
        }
        let _ = state.persist().await;
        emit_status(app, state, id).await;

        if probe.total_bytes == Some(0) {
            writer.sync().await?;
            drop(writer);
            finish_and_notify(app, state, id, &save_path, Some(0), 0, segments).await?;
            return Ok(());
        }

        match run_segments_with_progress(
            app,
            state,
            id,
            &save_path,
            &probe,
            auth.clone(),
            writer,
            segments,
            &task.token,
        )
        .await
        {
            Ok(final_segments) => {
                let downloaded_total: u64 = final_segments.iter().map(|s| s.downloaded).sum();
                finish_and_notify(
                    app,
                    state,
                    id,
                    &save_path,
                    probe.total_bytes,
                    downloaded_total,
                    final_segments,
                )
                .await?;
                return Ok(());
            }
            Err(AppError::RemoteChanged) if allow_restart => {
                allow_restart = false;
                cleanup_sidecars(&save_path).await;
                continue;
            }
            Err(err) => return Err(err),
        }
    }
}

async fn finish_and_notify(
    app: &AppHandle,
    state: &Arc<AppState>,
    id: &str,
    save_path: &Path,
    expected_size: Option<u64>,
    downloaded_bytes: u64,
    mut segments: Vec<SegmentState>,
) -> AppResult<()> {
    {
        let mut reg = state.registry.write().await;
        if let Some(rec) = reg.get_mut(id) {
            rec.item.status = DownloadStatus::Assembling;
            rec.item.speed_bps = 0;
            rec.item.eta_seconds = Some(0);
        }
    }
    emit_status(app, state, id).await;

    let final_size = finalize_download(save_path, expected_size, downloaded_bytes).await?;
    for seg in &mut segments {
        seg.status = SegmentStatus::Completed;
        seg.info = "Completed".to_string();
    }

    let (file_name, url) = {
        let mut reg = state.registry.write().await;
        let rec = reg
            .get_mut(id)
            .ok_or_else(|| AppError::NotFound(id.to_string()))?;
        rec.item.status = DownloadStatus::Completed;
        rec.item.total_bytes = Some(final_size);
        rec.item.downloaded_bytes = final_size;
        rec.item.speed_bps = 0;
        rec.item.eta_seconds = Some(0);
        rec.item.error_message = None;
        rec.item.segments = segments.clone();
        (rec.item.file_name.clone(), rec.item.url.clone())
    };
    let _ = state.persist().await;

    let _ = app.emit(
        "download://progress",
        DownloadProgressEvent {
            id: id.to_string(),
            downloaded_bytes: final_size,
            total_bytes: Some(final_size),
            speed_bps: 0,
            eta_seconds: Some(0),
            resumable: false,
            status: DownloadStatus::Completed,
            segments,
        },
    );
    emit_status(app, state, id).await;

    let _ = app.emit(
        "download://finished",
        DownloadFinishedEvent {
            id: id.to_string(),
            file_name,
            save_path: save_path.to_string_lossy().to_string(),
            total_bytes: final_size,
            url,
        },
    );
    Ok(())
}

async fn update_terminal_status(
    app: &AppHandle,
    state: &Arc<AppState>,
    id: &str,
    status: DownloadStatus,
    error: Option<String>,
) {
    {
        let mut reg = state.registry.write().await;
        if let Some(rec) = reg.get_mut(id) {
            rec.item.status = status;
            rec.item.speed_bps = 0;
            rec.item.eta_seconds = None;
            rec.item.error_message = error;
        }
    }
    let _ = state.persist().await;
    emit_status(app, state, id).await;
}

pub async fn emit_status(app: &AppHandle, state: &Arc<AppState>, id: &str) {
    let event = {
        let reg = state.registry.read().await;
        reg.get(id).map(|rec| DownloadStatusEvent {
            id: rec.item.id.clone(),
            status: rec.item.status,
            error: rec.item.error_message.clone(),
            last_try_date: rec.item.last_try_date.clone(),
            total_bytes: rec.item.total_bytes,
            downloaded_bytes: rec.item.downloaded_bytes,
            resumable: rec.item.resumable,
        })
    };
    if let Some(ev) = event {
        let _ = app.emit("download://status", ev);
    }
}
