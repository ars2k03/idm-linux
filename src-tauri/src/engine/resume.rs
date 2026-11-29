use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tokio::fs;
use tokio::io::AsyncWriteExt;

use crate::error::AppResult;
use crate::model::SegmentState;

use super::probe::ProbeOutcome;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumeMeta {
    pub url: String,
    pub final_url: String,
    pub total_bytes: Option<u64>,
    pub resumable: bool,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
    pub segments: Vec<SegmentState>,
}

pub fn part_path_for(save_path: &Path) -> PathBuf {
    append_suffix(save_path, ".idm.part")
}

pub fn meta_path_for(save_path: &Path) -> PathBuf {
    append_suffix(save_path, ".idm.meta")
}

fn append_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut os = OsString::from(path.as_os_str());
    os.push(suffix);
    PathBuf::from(os)
}

pub async fn save_meta(save_path: &Path, meta: &ResumeMeta) -> AppResult<()> {
    save_meta_with_sync(save_path, meta, true).await
}

pub async fn save_meta_checkpoint(save_path: &Path, meta: &ResumeMeta) -> AppResult<()> {
    save_meta_with_sync(save_path, meta, false).await
}

async fn save_meta_with_sync(save_path: &Path, meta: &ResumeMeta, sync: bool) -> AppResult<()> {
    let meta_path = meta_path_for(save_path);
    if let Some(parent) = meta_path.parent() {
        fs::create_dir_all(parent).await?;
    }
    let tmp_path = append_suffix(&meta_path, ".tmp");
    let bytes = serde_json::to_vec(meta)?;
    let mut file = fs::File::create(&tmp_path).await?;
    file.write_all(&bytes).await?;
    if sync {
        file.sync_all().await?;
    }
    drop(file);
    fs::rename(&tmp_path, &meta_path).await?;
    Ok(())
}

pub async fn load_meta(save_path: &Path) -> AppResult<Option<ResumeMeta>> {
    let meta_path = meta_path_for(save_path);
    if !fs::try_exists(&meta_path).await.unwrap_or(false) {
        return Ok(None);
    }
    let bytes = fs::read(&meta_path).await?;
    if bytes.is_empty() {
        return Ok(None);
    }
    match serde_json::from_slice::<ResumeMeta>(&bytes) {
        Ok(meta) => Ok(Some(meta)),
        Err(_) => Ok(None),
    }
}

pub fn read_meta_sync(save_path: &Path) -> AppResult<ResumeMeta> {
    let meta_path = meta_path_for(save_path);
    let bytes = std::fs::read(meta_path)?;
    Ok(serde_json::from_slice(&bytes)?)
}

pub async fn cleanup_sidecars(save_path: &Path) {
    let _ = fs::remove_file(part_path_for(save_path)).await;
    let _ = fs::remove_file(meta_path_for(save_path)).await;
}

pub fn validators_match(saved: &ResumeMeta, probe: &ProbeOutcome) -> bool {
    if !saved.resumable || !probe.resumable {
        return false;
    }
    if saved.total_bytes != probe.total_bytes {
        return false;
    }
    match (&saved.etag, &probe.etag) {
        (Some(a), Some(b)) if a != b => return false,
        (Some(_), None) | (None, Some(_)) => return false,
        _ => {}
    }
    match (&saved.last_modified, &probe.last_modified) {
        (Some(a), Some(b)) if a != b => return false,
        (Some(_), None) | (None, Some(_)) => return false,
        _ => {}
    }
    true
}
