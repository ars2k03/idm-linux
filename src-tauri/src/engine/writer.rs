use std::fs::{File, OpenOptions};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use bytes::Bytes;
use tokio::sync::{mpsc, oneshot};

use crate::error::{AppError, AppResult};

const WRITE_QUEUE_CAPACITY: usize = 64;

enum WriteCmd {
    Write {
        offset: u64,
        data: Bytes,
        done: oneshot::Sender<std::io::Result<()>>,
    },
    Sync {
        done: oneshot::Sender<std::io::Result<()>>,
    },
    Shutdown,
}

struct WriterInner {
    tx: mpsc::Sender<WriteCmd>,
    failed: Arc<AtomicBool>,
}

#[derive(Clone)]
pub struct OffsetWriter {
    inner: Arc<WriterInner>,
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

        let (tx, rx) = mpsc::channel(WRITE_QUEUE_CAPACITY);
        let failed = Arc::new(AtomicBool::new(false));
        let failed_thread = Arc::clone(&failed);

        thread::Builder::new()
            .name("idm-disk-writer".into())
            .spawn(move || writer_loop(file, rx, failed_thread))
            .map_err(|e| AppError::Internal(e.to_string()))?;

        Ok(Self {
            inner: Arc::new(WriterInner { tx, failed }),
        })
    }

    pub async fn write_at(&self, offset: u64, data: Bytes) -> AppResult<()> {
        if data.is_empty() {
            return Ok(());
        }
        if self.inner.failed.load(Ordering::Acquire) {
            return Err(AppError::Io(std::io::Error::other(
                "disk writer previously failed",
            )));
        }

        let (done_tx, done_rx) = oneshot::channel();
        self.inner
            .tx
            .send(WriteCmd::Write {
                offset,
                data,
                done: done_tx,
            })
            .await
            .map_err(|_| {
                self.inner.failed.store(true, Ordering::Release);
                AppError::Internal("disk writer stopped".to_string())
            })?;

        done_rx
            .await
            .map_err(|_| {
                self.inner.failed.store(true, Ordering::Release);
                AppError::Internal("disk writer dropped write ack".to_string())
            })?
            .map_err(|e| {
                self.inner.failed.store(true, Ordering::Release);
                AppError::Io(e)
            })?;
        Ok(())
    }

    pub async fn sync(&self) -> AppResult<()> {
        if self.inner.failed.load(Ordering::Acquire) {
            return Err(AppError::Io(std::io::Error::other(
                "disk writer previously failed",
            )));
        }

        let (done_tx, done_rx) = oneshot::channel();
        self.inner
            .tx
            .send(WriteCmd::Sync { done: done_tx })
            .await
            .map_err(|_| {
                self.inner.failed.store(true, Ordering::Release);
                AppError::Internal("disk writer stopped".to_string())
            })?;

        done_rx
            .await
            .map_err(|_| {
                self.inner.failed.store(true, Ordering::Release);
                AppError::Internal("disk writer dropped sync ack".to_string())
            })?
            .map_err(|e| {
                self.inner.failed.store(true, Ordering::Release);
                AppError::Io(e)
            })?;
        Ok(())
    }
}

impl Drop for WriterInner {
    fn drop(&mut self) {
        let _ = self.tx.try_send(WriteCmd::Shutdown);
    }
}

fn writer_loop(file: File, mut rx: mpsc::Receiver<WriteCmd>, failed: Arc<AtomicBool>) {
    while let Some(cmd) = rx.blocking_recv() {
        match cmd {
            WriteCmd::Write { offset, data, done } => {
                let result = write_all_at_platform(&file, &data, offset);
                if result.is_err() {
                    failed.store(true, Ordering::Release);
                }
                let _ = done.send(result);
            }
            WriteCmd::Sync { done } => {
                let result = file.sync_data();
                if result.is_err() {
                    failed.store(true, Ordering::Release);
                }
                let _ = done.send(result);
            }
            WriteCmd::Shutdown => break,
        }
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
