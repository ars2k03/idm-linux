use std::fs::{File, OpenOptions};
use std::path::Path;
use std::sync::Arc;

use bytes::Bytes;

use crate::error::{AppError, AppResult};

#[derive(Clone)]
pub struct OffsetWriter {
    file: Arc<File>,
}

impl OffsetWriter {
    pub fn open(part_path: &Path, total_bytes: Option<u64>, truncate: bool) -> AppResult<Self> {
        if let Some(parent) = part_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(truncate)
            .open(part_path)?;

        if let Some(size) = total_bytes {
            let current_len = file.metadata()?.len();
            if truncate || current_len != size {
                file.set_len(size)?;
            }
        }

        Ok(Self {
            file: Arc::new(file),
        })
    }

    pub async fn write_at(&self, offset: u64, data: Bytes) -> AppResult<()> {
        if data.is_empty() {
            return Ok(());
        }
        let file = Arc::clone(&self.file);
        tokio::task::spawn_blocking(move || write_all_at_platform(&file, &data, offset))
            .await
            .map_err(|e| AppError::Internal(e.to_string()))??;
        Ok(())
    }

    pub async fn sync(&self) -> AppResult<()> {
        let file = Arc::clone(&self.file);
        tokio::task::spawn_blocking(move || file.sync_all())
            .await
            .map_err(|e| AppError::Internal(e.to_string()))??;
        Ok(())
    }
}

#[cfg(unix)]
fn write_all_at_platform(file: &File, data: &[u8], offset: u64) -> std::io::Result<()> {
    use std::os::unix::fs::FileExt;
    file.write_all_at(data, offset)
}

#[cfg(not(unix))]
fn write_all_at_platform(file: &File, data: &[u8], offset: u64) -> std::io::Result<()> {
    use std::io::{Seek, SeekFrom, Write};
    let mut handle = file;
    handle.seek(SeekFrom::Start(offset))?;
    handle.write_all(data)
}
