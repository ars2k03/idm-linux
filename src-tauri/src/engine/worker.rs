use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use bytes::Bytes;
use reqwest::header::{IF_RANGE, RANGE};
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;

use crate::error::{AppError, AppResult};
use crate::model::{AuthCredentials, SegmentState, SegmentStatus};

use super::writer::OffsetWriter;

const MAX_RETRIES: usize = 5;
const WRITE_BATCH_BYTES: usize = 128 * 1024;

pub struct SegmentTracker {
    pub index: usize,
    pub start: u64,
    pub end: u64,
    pub downloaded: AtomicU64,
    pub received: AtomicU64,
    status: Mutex<(SegmentStatus, String)>,
}

impl SegmentTracker {
    pub fn from_state(state: &SegmentState) -> Self {
        Self {
            index: state.index,
            start: state.start,
            end: state.end,
            downloaded: AtomicU64::new(state.downloaded),
            received: AtomicU64::new(state.downloaded),
            status: Mutex::new((state.status, state.info.clone())),
        }
    }

    pub async fn set_status(&self, status: SegmentStatus, info: impl Into<String>) {
        let mut guard = self.status.lock().await;
        *guard = (status, info.into());
    }

    pub async fn snapshot(&self) -> SegmentState {
        let guard = self.status.lock().await;
        SegmentState {
            index: self.index,
            start: self.start,
            end: self.end,
            downloaded: self.received.load(Ordering::Relaxed),
            status: guard.0,
            info: guard.1.clone(),
        }
    }

    pub async fn flushed_snapshot(&self) -> SegmentState {
        let mut state = self.snapshot().await;
        state.downloaded = self.downloaded.load(Ordering::Relaxed);
        state
    }

    pub fn expected_len(&self) -> Option<u64> {
        if self.end == u64::MAX {
            None
        } else {
            self.end.checked_sub(self.start).map(|d| d + 1)
        }
    }
}

pub struct SegmentTaskConfig {
    pub url: String,
    pub auth: Option<AuthCredentials>,
    pub resumable: bool,
    pub if_range: Option<String>,
    pub total_segments: usize,
}

pub async fn run_segment(
    client: reqwest::Client,
    writer: OffsetWriter,
    tracker: Arc<SegmentTracker>,
    cfg: SegmentTaskConfig,
    token: CancellationToken,
) -> AppResult<()> {
    if let Some(expected) = tracker.expected_len() {
        if tracker.downloaded.load(Ordering::Relaxed) >= expected {
            tracker.set_status(SegmentStatus::Completed, "Completed").await;
            return Ok(());
        }
    }

    let mut attempt = 0usize;
    loop {
        if token.is_cancelled() {
            tracker.set_status(SegmentStatus::Paused, "Paused").await;
            return Err(AppError::Cancelled);
        }

        match execute_attempt(&client, &writer, &tracker, &cfg, &token).await {
            Ok(()) => {
                tracker.set_status(SegmentStatus::Completed, "Completed").await;
                return Ok(());
            }
            Err(AppError::Cancelled) => {
                tracker.set_status(SegmentStatus::Paused, "Paused").await;
                return Err(AppError::Cancelled);
            }
            Err(AppError::RemoteChanged) => {
                return Err(AppError::RemoteChanged);
            }
            Err(err) if is_retryable(&err) && attempt < MAX_RETRIES => {
                attempt += 1;
                let delay_ms = 500u64.saturating_mul(1u64 << (attempt - 1)).min(8_000);
                tracker
                    .set_status(
                        SegmentStatus::Downloading,
                        format!("Retrying ({attempt}/{MAX_RETRIES})..."),
                    )
                    .await;
                tokio::select! {
                    _ = token.cancelled() => {
                        tracker.set_status(SegmentStatus::Paused, "Paused").await;
                        return Err(AppError::Cancelled);
                    }
                    _ = tokio::time::sleep(Duration::from_millis(delay_ms)) => {}
                }
            }
            Err(err) => {
                tracker
                    .set_status(SegmentStatus::Failed, err.to_string())
                    .await;
                return Err(err);
            }
        }
    }
}

async fn execute_attempt(
    client: &reqwest::Client,
    writer: &OffsetWriter,
    tracker: &Arc<SegmentTracker>,
    cfg: &SegmentTaskConfig,
    token: &CancellationToken,
) -> AppResult<()> {
    if !cfg.resumable {
        tracker.downloaded.store(0, Ordering::Relaxed);
        tracker.received.store(0, Ordering::Relaxed);
    }

    let done = tracker.downloaded.load(Ordering::Relaxed);
    tracker.received.store(done, Ordering::Relaxed);
    if let Some(expected) = tracker.expected_len() {
        if done >= expected {
            return Ok(());
        }
    }

    let start_offset = tracker.start.saturating_add(done);
    tracker
        .set_status(SegmentStatus::Downloading, "Receiving data...")
        .await;

    let mut req = client.get(&cfg.url);
    if let Some(creds) = &cfg.auth {
        req = req.basic_auth(&creds.username, Some(&creds.password));
    }

    let sent_range = cfg.resumable && tracker.end != u64::MAX;
    if sent_range {
        req = req.header(RANGE, format!("bytes={start_offset}-{}", tracker.end));
        if let Some(validator) = &cfg.if_range {
            req = req.header(IF_RANGE, validator);
        }
    }

    let mut response = tokio::select! {
        _ = token.cancelled() => return Err(AppError::Cancelled),
        res = req.send() => res.map_err(|e| AppError::Network(e.to_string()))?,
    };

    let status = response.status();
    if sent_range {
        if status == reqwest::StatusCode::OK {
            if cfg.total_segments > 1 || start_offset > 0 {
                return Err(AppError::RemoteChanged);
            }
            tracker.downloaded.store(0, Ordering::Relaxed);
            tracker.received.store(0, Ordering::Relaxed);
        } else if status == reqwest::StatusCode::RANGE_NOT_SATISFIABLE {
            if let Some(expected) = tracker.expected_len() {
                if tracker.downloaded.load(Ordering::Relaxed) >= expected {
                    return Ok(());
                }
            }
            return Err(AppError::RemoteChanged);
        } else if status != reqwest::StatusCode::PARTIAL_CONTENT {
            let code = status.as_u16();
            let reason = status.canonical_reason().unwrap_or("HTTP error");
            return Err(AppError::HttpStatus(code, reason.to_string()));
        }
    } else if !status.is_success() {
        let code = status.as_u16();
        let reason = status.canonical_reason().unwrap_or("HTTP error");
        return Err(AppError::HttpStatus(code, reason.to_string()));
    }

    let mut write_offset = tracker.start.saturating_add(tracker.downloaded.load(Ordering::Relaxed));
    let mut buffer = Vec::with_capacity(WRITE_BATCH_BYTES);

    loop {
        if let Some(expected) = tracker.expected_len() {
            if tracker.downloaded.load(Ordering::Relaxed).saturating_add(buffer.len() as u64) >= expected {
                if !buffer.is_empty() {
                    let len = buffer.len() as u64;
                    let data = Bytes::from(std::mem::take(&mut buffer));
                    writer.write_at(write_offset, data).await?;
                    tracker.downloaded.fetch_add(len, Ordering::Relaxed);
                }
                return Ok(());
            }
        }

        let next_chunk = tokio::select! {
            _ = token.cancelled() => {
                if !buffer.is_empty() {
                    let len = buffer.len() as u64;
                    let data = Bytes::from(std::mem::take(&mut buffer));
                    if writer.write_at(write_offset, data).await.is_ok() {
                        tracker.downloaded.fetch_add(len, Ordering::Relaxed);
                    }
                }
                return Err(AppError::Cancelled);
            }
            chunk = response.chunk() => chunk.map_err(|e| AppError::Network(e.to_string()))?,
        };

        let Some(bytes) = next_chunk else {
            break;
        };

        if bytes.is_empty() {
            continue;
        }

        let chunk: Bytes = if tracker.end != u64::MAX {
            let buffered_end = write_offset.saturating_add(buffer.len() as u64);
            let remaining = tracker.end.saturating_sub(buffered_end).saturating_add(1);
            let take = (bytes.len() as u64).min(remaining) as usize;
            bytes.slice(..take)
        } else {
            bytes
        };

        if !chunk.is_empty() {
            tracker
                .received
                .fetch_add(chunk.len() as u64, Ordering::Relaxed);
            buffer.extend_from_slice(&chunk);
            if buffer.len() >= WRITE_BATCH_BYTES {
                let len = buffer.len() as u64;
                let data = Bytes::from(std::mem::replace(
                    &mut buffer,
                    Vec::with_capacity(WRITE_BATCH_BYTES),
                ));
                writer.write_at(write_offset, data).await?;
                write_offset = write_offset.saturating_add(len);
                tracker.downloaded.fetch_add(len, Ordering::Relaxed);
            }
        }
    }

    if !buffer.is_empty() {
        let len = buffer.len() as u64;
        let data = Bytes::from(std::mem::take(&mut buffer));
        writer.write_at(write_offset, data).await?;
        tracker.downloaded.fetch_add(len, Ordering::Relaxed);
    }

    if let Some(expected) = tracker.expected_len() {
        let final_done = tracker.downloaded.load(Ordering::Relaxed);
        if final_done < expected {
            return Err(AppError::Network(format!(
                "Segment {} closed early ({final_done}/{expected} bytes)",
                tracker.index
            )));
        }
    }

    Ok(())
}

fn is_retryable(err: &AppError) -> bool {
    match err {
        AppError::Network(_) => true,
        AppError::HttpStatus(code, _) => *code == 408 || *code == 429 || *code >= 500,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::assemble::finalize_download;
    use crate::engine::resume::{part_path_for, validators_match, ResumeMeta};
    use crate::engine::segment::plan_segments;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn downloads_multi_segment_and_resumes_partial() {
        let total_size = 600 * 1024usize;
        let payload: Vec<u8> = (0..total_size).map(|i| (i % 251) as u8).collect();
        let payload_clone = payload.clone();

        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");

        let server = tokio::spawn(async move {
            loop {
                let Ok((mut sock, _)) = listener.accept().await else {
                    break;
                };
                let data = payload_clone.clone();
                tokio::spawn(async move {
                    let mut buf = [0u8; 4096];
                    let n = sock.read(&mut buf).await.unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]);
                    if let Some(range_line) = req
                        .lines()
                        .find(|l| l.to_ascii_lowercase().starts_with("range:"))
                    {
                        let spec = range_line
                            .split_once(':')
                            .map(|(_, v)| v.trim().trim_start_matches("bytes="))
                            .unwrap_or("0-0");
                        let (s, e) = spec.split_once('-').unwrap_or(("0", "0"));
                        let start: usize = s.parse().unwrap_or(0);
                        let end: usize = e
                            .parse::<usize>()
                            .unwrap_or(data.len() - 1)
                            .min(data.len() - 1);
                        let slice = &data[start..=end];
                        let header = format!(
                            "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{end}/{}\r\nContent-Length: {}\r\nETag: \"v2\"\r\nConnection: close\r\n\r\n",
                            data.len(),
                            slice.len()
                        );
                        let _ = sock.write_all(header.as_bytes()).await;
                        let _ = sock.write_all(slice).await;
                    }
                });
            }
        });

        let client = reqwest::Client::new();
        let url = format!("http://{addr}/archive.zip");
        let probed = crate::engine::probe::probe_remote(&client, &url, None)
            .await
            .expect("probe");
        assert!(probed.resumable);
        assert_eq!(probed.total_bytes, Some(total_size as u64));

        let mut segments = plan_segments(probed.total_bytes, true);
        assert!(segments.len() >= 2);

        let dir = std::env::temp_dir().join(format!("idm_multi_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("mkdir");
        let save_path = dir.join("archive.zip");
        let part_path = part_path_for(&save_path);

        let writer = OffsetWriter::open(&part_path, Some(total_size as u64), true).expect("writer");
        let seg0_half = (segments[0].end - segments[0].start + 1) / 2;
        writer
            .write_at(0, Bytes::copy_from_slice(&payload[0..seg0_half as usize]))
            .await
            .expect("seed partial");
        segments[0].downloaded = seg0_half;

        let saved_meta = ResumeMeta {
            url: url.clone(),
            final_url: probed.final_url.clone(),
            total_bytes: probed.total_bytes,
            resumable: true,
            etag: probed.etag.clone(),
            last_modified: probed.last_modified.clone(),
            segments: segments.clone(),
        };
        assert!(validators_match(&saved_meta, &probed));

        let token = CancellationToken::new();
        let mut handles = Vec::new();
        let total_segments = segments.len();
        for seg in &segments {
            let tracker = Arc::new(SegmentTracker::from_state(seg));
            let cfg = SegmentTaskConfig {
                url: probed.final_url.clone(),
                auth: None,
                resumable: true,
                if_range: probed.etag.clone(),
                total_segments,
            };
            handles.push(tokio::spawn(run_segment(
                client.clone(),
                writer.clone(),
                tracker,
                cfg,
                token.clone(),
            )));
        }

        for h in handles {
            h.await.expect("join").expect("segment ok");
        }
        writer.sync().await.expect("sync");
        drop(writer);

        let final_len = finalize_download(&save_path, Some(total_size as u64), total_size as u64)
            .await
            .expect("finalize");
        assert_eq!(final_len, total_size as u64);
        assert_eq!(std::fs::read(&save_path).expect("read"), payload);

        let _ = std::fs::remove_dir_all(&dir);
        server.abort();
    }
}
