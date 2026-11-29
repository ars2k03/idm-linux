use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use serde::Deserialize;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;
use uuid::Uuid;

use crate::engine::probe::{build_probe_info, probe_remote};
use crate::engine::resume::cleanup_sidecars;
use crate::engine::validation::{sanitize_filename, validate_http_url, validate_save_path};
use crate::engine::ytdlp::{is_youtube_url, probe_youtube};
use crate::engine::{emit_status, spawn_download_task};
use crate::error::{AppError, AppResult};
use crate::model::{
    AuthCredentials, DownloadCategory, DownloadItem, DownloadStatus, ProbeInfo,
    format_now_timestamp,
};
use crate::state::app_state::CancelReason;
use crate::state::{AppState, DownloadRecord};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddDownloadInput {
    pub url: String,
    pub save_path: String,
    pub category: DownloadCategory,
    pub description: String,
    pub auth: Option<AuthCredentials>,
    pub start_immediately: bool,
    pub remember_category_path: bool,
    pub total_bytes: Option<u64>,
    pub resumable: Option<bool>,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
    pub final_url: Option<String>,
}

#[tauri::command]
pub async fn probe_url(
    url: String,
    auth: Option<AuthCredentials>,
    state: State<'_, Arc<AppState>>,
) -> AppResult<ProbeInfo> {
    let outcome = if is_youtube_url(&url) {
        probe_youtube(&url).await?
    } else {
        probe_remote(&state.client, &url, auth.as_ref()).await?
    };
    let category = DownloadCategory::from_filename(&outcome.file_name);
    let remembered_dir = {
        let reg = state.registry.read().await;
        reg.get_category_path(category).map(str::to_string)
    };
    Ok(build_probe_info(
        outcome,
        &state.default_download_dir,
        remembered_dir.as_deref(),
    ))
}

#[tauri::command]
pub async fn add_download(
    input: AddDownloadInput,
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> AppResult<DownloadItem> {
    let parsed_url = validate_http_url(&input.url)?;
    let save_path = validate_save_path(&input.save_path)?;
    let raw_name = save_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("download");
    let file_name = sanitize_filename(raw_name);
    let final_save_path = save_path
        .parent()
        .map(|p| p.join(&file_name))
        .unwrap_or_else(|| save_path.clone());

    let id = Uuid::new_v4().to_string();
    let has_auth = input.auth.is_some();
    let final_url = input
        .final_url
        .as_deref()
        .and_then(|u| validate_http_url(u).ok())
        .map(|u| u.to_string())
        .unwrap_or_else(|| parsed_url.to_string());

    let item = DownloadItem {
        id: id.clone(),
        url: parsed_url.to_string(),
        file_name,
        save_path: final_save_path.to_string_lossy().to_string(),
        category: input.category,
        description: input.description.trim().to_string(),
        total_bytes: input.total_bytes,
        downloaded_bytes: 0,
        speed_bps: 0,
        eta_seconds: None,
        status: DownloadStatus::Queued,
        resumable: input.resumable.unwrap_or(false),
        etag: input.etag,
        last_modified: input.last_modified,
        last_try_date: format_now_timestamp(),
        error_message: None,
        segments: Vec::new(),
        has_auth,
    };

    {
        let mut reg = state.registry.write().await;
        if input.remember_category_path {
            if let Some(parent) = final_save_path.parent() {
                reg.set_category_path(
                    input.category,
                    parent.to_string_lossy().to_string(),
                );
            }
        }
        reg.insert(DownloadRecord {
            item: item.clone(),
            final_url,
            auth: input.auth,
        });
    }
    state.persist().await?;
    emit_status(&app, state.inner(), &id).await;

    if input.start_immediately {
        spawn_download_task(app, Arc::clone(state.inner()), id).await;
    }

    Ok(item)
}

#[tauri::command]
pub async fn start_download(
    id: String,
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> AppResult<DownloadItem> {
    let item = {
        let reg = state.registry.read().await;
        let rec = reg.get(&id).ok_or_else(|| AppError::NotFound(id.clone()))?;
        if rec.item.status.is_active() {
            return Ok(rec.item.clone());
        }
        if !rec.item.status.can_start_or_resume() {
            return Err(AppError::InvalidState(
                "Download is already completed".to_string(),
            ));
        }
        rec.item.clone()
    };

    spawn_download_task(app, Arc::clone(state.inner()), id).await;
    Ok(item)
}

#[tauri::command]
pub async fn resume_download(
    id: String,
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> AppResult<DownloadItem> {
    start_download(id, app, state).await
}

#[tauri::command]
pub async fn pause_download(
    id: String,
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> AppResult<DownloadItem> {
    let maybe_task = {
        let active = state.active_tasks.lock().await;
        active.get(&id).cloned()
    };

    if let Some(task) = maybe_task {
        task.cancel_with(CancelReason::Pause).await;
    } else {
        let mut reg = state.registry.write().await;
        let rec = reg.get_mut(&id).ok_or_else(|| AppError::NotFound(id.clone()))?;
        if rec.item.status != DownloadStatus::Completed {
            rec.item.status = DownloadStatus::Paused;
            rec.item.speed_bps = 0;
            rec.item.eta_seconds = None;
        }
        drop(reg);
        state.persist().await?;
        emit_status(&app, state.inner(), &id).await;
    }

    get_download(id, state).await
}

#[tauri::command]
pub async fn stop_download(
    id: String,
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> AppResult<DownloadItem> {
    let maybe_task = {
        let active = state.active_tasks.lock().await;
        active.get(&id).cloned()
    };

    if let Some(task) = maybe_task {
        task.cancel_with(CancelReason::Stop).await;
    } else {
        let mut reg = state.registry.write().await;
        let rec = reg.get_mut(&id).ok_or_else(|| AppError::NotFound(id.clone()))?;
        if rec.item.status != DownloadStatus::Completed {
            rec.item.status = DownloadStatus::Stopped;
            rec.item.speed_bps = 0;
            rec.item.eta_seconds = None;
        }
        drop(reg);
        state.persist().await?;
        emit_status(&app, state.inner(), &id).await;
    }

    get_download(id, state).await
}

#[tauri::command]
pub async fn stop_all_downloads(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> AppResult<()> {
    let tasks: Vec<(String, _)> = {
        let active = state.active_tasks.lock().await;
        active.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
    };
    for (_, task) in tasks {
        task.cancel_with(CancelReason::Stop).await;
    }

    let queued_ids: Vec<String> = {
        let mut reg = state.registry.write().await;
        let mut changed = Vec::new();
        let ids: Vec<String> = reg
            .list_items()
            .into_iter()
            .filter(|i| i.status == DownloadStatus::Queued)
            .map(|i| i.id)
            .collect();
        for id in ids {
            if let Some(rec) = reg.get_mut(&id) {
                rec.item.status = DownloadStatus::Stopped;
                changed.push(id);
            }
        }
        changed
    };

    if !queued_ids.is_empty() {
        state.persist().await?;
        for id in queued_ids {
            emit_status(&app, state.inner(), &id).await;
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn remove_download(
    id: String,
    delete_file: bool,
    state: State<'_, Arc<AppState>>,
) -> AppResult<()> {
    let maybe_task = {
        let active = state.active_tasks.lock().await;
        active.get(&id).cloned()
    };
    if let Some(task) = maybe_task {
        task.cancel_with(CancelReason::Remove).await;
        let mut done = task.done.clone();
        let _ = done.changed().await;
    }

    let removed = {
        let mut reg = state.registry.write().await;
        reg.remove(&id)
    }
    .ok_or_else(|| AppError::NotFound(id.clone()))?;

    state.persist().await?;

    let save_path = PathBuf::from(&removed.item.save_path);
    cleanup_sidecars(&save_path).await;
    if delete_file && save_path.exists() {
        let _ = tokio::fs::remove_file(&save_path).await;
    }
    Ok(())
}

#[tauri::command]
pub async fn remove_completed_downloads(
    state: State<'_, Arc<AppState>>,
) -> AppResult<Vec<String>> {
    let completed_ids: Vec<String> = {
        let mut reg = state.registry.write().await;
        let ids: Vec<String> = reg
            .list_items()
            .into_iter()
            .filter(|i| i.status == DownloadStatus::Completed)
            .map(|i| i.id)
            .collect();
        for id in &ids {
            reg.remove(id);
        }
        ids
    };

    if !completed_ids.is_empty() {
        state.persist().await?;
    }
    Ok(completed_ids)
}

#[tauri::command]
pub async fn list_downloads(state: State<'_, Arc<AppState>>) -> AppResult<Vec<DownloadItem>> {
    let reg = state.registry.read().await;
    Ok(reg.list_items())
}

#[tauri::command]
pub async fn get_download(
    id: String,
    state: State<'_, Arc<AppState>>,
) -> AppResult<DownloadItem> {
    let reg = state.registry.read().await;
    reg.get(&id)
        .map(|r| r.item.clone())
        .ok_or(AppError::NotFound(id))
}

#[tauri::command]
pub async fn get_category_paths(
    state: State<'_, Arc<AppState>>,
) -> AppResult<HashMap<DownloadCategory, String>> {
    let reg = state.registry.read().await;
    let mut paths = reg.category_paths().clone();
    let all_categories = [
        DownloadCategory::Compressed,
        DownloadCategory::Documents,
        DownloadCategory::Music,
        DownloadCategory::Programs,
        DownloadCategory::Video,
        DownloadCategory::General,
    ];
    for cat in all_categories {
        paths.entry(cat).or_insert_with(|| {
            state
                .default_download_dir
                .join(cat.subfolder_name())
                .to_string_lossy()
                .to_string()
        });
    }
    Ok(paths)
}

#[tauri::command]
pub async fn pick_save_path(
    default_path: Option<String>,
    app: AppHandle,
) -> AppResult<Option<String>> {
    let parsed_default = default_path
        .as_deref()
        .and_then(|raw| validate_save_path(raw).ok());

    let selected = tokio::task::spawn_blocking(move || {
        let mut builder = app.dialog().file();
        if let Some(ref path) = parsed_default {
            if let Some(parent) = path.parent() {
                if parent.exists() {
                    builder = builder.set_directory(parent);
                }
            }
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                builder = builder.set_file_name(name);
            }
        }
        builder.blocking_save_file()
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(selected.map(|fp| fp.to_string()))
}
