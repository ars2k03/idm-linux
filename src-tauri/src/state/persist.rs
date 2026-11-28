use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use tokio::fs;
use tokio::io::AsyncWriteExt;

use crate::engine::resume::{meta_path_for, part_path_for, read_meta_sync};
use crate::error::AppResult;
use crate::model::{DownloadCategory, DownloadItem, DownloadStatus};

use super::registry::{DownloadRecord, Registry};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PersistedDownload {
    item: DownloadItem,
    final_url: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PersistedStore {
    downloads: Vec<PersistedDownload>,
    category_paths: HashMap<DownloadCategory, String>,
}

pub async fn load_registry(store_path: &Path) -> AppResult<Registry> {
    if !fs::try_exists(store_path).await.unwrap_or(false) {
        return Ok(Registry::default());
    }

    let bytes = fs::read(store_path).await?;
    if bytes.is_empty() {
        return Ok(Registry::default());
    }

    let store: PersistedStore = match serde_json::from_slice(&bytes) {
        Ok(parsed) => parsed,
        Err(_) => return Ok(Registry::default()),
    };

    let mut records = Vec::with_capacity(store.downloads.len());
    for mut entry in store.downloads {
        entry.item.speed_bps = 0;
        entry.item.eta_seconds = None;
        entry.item.has_auth = false;

        if entry.item.status.is_active() {
            let save_path = Path::new(&entry.item.save_path);
            let part_exists = part_path_for(save_path).exists();
            let meta_exists = meta_path_for(save_path).exists();
            if part_exists && meta_exists {
                if let Ok(meta) = read_meta_sync(save_path) {
                    entry.item.segments = meta.segments;
                    entry.item.downloaded_bytes =
                        entry.item.segments.iter().map(|s| s.downloaded).sum();
                    entry.item.total_bytes = meta.total_bytes;
                    entry.item.resumable = meta.resumable;
                }
                entry.item.status = DownloadStatus::Paused;
            } else {
                entry.item.status = DownloadStatus::Stopped;
            }
        }

        records.push(DownloadRecord {
            item: entry.item,
            final_url: entry.final_url,
            auth: None,
        });
    }

    Ok(Registry::from_parts(records, store.category_paths))
}

pub async fn save_registry(store_path: &Path, registry: &Registry) -> AppResult<()> {
    if let Some(parent) = store_path.parent() {
        fs::create_dir_all(parent).await?;
    }

    let downloads = registry
        .all_records()
        .into_iter()
        .map(|r| PersistedDownload {
            item: r.item.clone(),
            final_url: r.final_url.clone(),
        })
        .collect();

    let payload = PersistedStore {
        downloads,
        category_paths: registry.category_paths().clone(),
    };

    let json = serde_json::to_vec_pretty(&payload)?;
    let tmp_path = store_path.with_extension("json.tmp");
    let mut file = fs::File::create(&tmp_path).await?;
    file.write_all(&json).await?;
    file.sync_all().await?;
    drop(file);
    fs::rename(&tmp_path, store_path).await?;
    Ok(())
}
