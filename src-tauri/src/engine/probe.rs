use std::path::{Path, PathBuf};
use std::time::Instant;

use reqwest::header::{CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE, ETAG, LAST_MODIFIED, RANGE};
use url::Url;

use crate::error::{AppError, AppResult};
use crate::model::{AuthCredentials, DownloadCategory, ProbeInfo};

use super::headers::{
    filename_from_url, parse_content_disposition_filename, parse_content_range_total,
};
use super::validation::{unique_target_path, validate_http_url};

#[derive(Debug, Clone)]
pub struct ProbeOutcome {
    pub url: String,
    pub final_url: String,
    pub file_name: String,
    pub total_bytes: Option<u64>,
    pub resumable: bool,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
    pub server_host: String,
    pub latency_ms: u64,
    pub content_type: Option<String>,
}

pub async fn probe_remote(
    client: &reqwest::Client,
    raw_url: &str,
    auth: Option<&AuthCredentials>,
) -> AppResult<ProbeOutcome> {
    let parsed_url = validate_http_url(raw_url)?;
    let started = Instant::now();

    let mut req = client.get(parsed_url.clone()).header(RANGE, "bytes=0-0");
    if let Some(creds) = auth {
        req = req.basic_auth(&creds.username, Some(&creds.password));
    }

    let response = req
        .send()
        .await
        .map_err(|e| AppError::Network(e.to_string()))?;

    let status = response.status();
    if status == reqwest::StatusCode::RANGE_NOT_SATISFIABLE
        || status == reqwest::StatusCode::METHOD_NOT_ALLOWED
        || status == reqwest::StatusCode::NOT_IMPLEMENTED
    {
        drop(response);
        return probe_via_head(client, parsed_url, auth, started).await;
    }

    if !status.is_success() {
        let code = status.as_u16();
        let reason = status.canonical_reason().unwrap_or("Request failed");
        return Err(AppError::HttpStatus(code, reason.to_string()));
    }

    let latency_ms = started.elapsed().as_millis() as u64;
    let final_url_parsed = response.url().clone();
    let final_url = final_url_parsed.to_string();
    let server_host = final_url_parsed
        .host_str()
        .unwrap_or("unknown")
        .to_string();
    let headers = response.headers();

    let etag = headers
        .get(ETAG)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    let last_modified = headers
        .get(LAST_MODIFIED)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    let content_type = headers
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);

    let cd_name = headers
        .get(CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .and_then(parse_content_disposition_filename);

    let (resumable, total_bytes) = if status == reqwest::StatusCode::PARTIAL_CONTENT {
        let parsed_total = headers
            .get(CONTENT_RANGE)
            .and_then(|v| v.to_str().ok())
            .and_then(parse_content_range_total);
        match parsed_total {
            Some(total) => (true, Some(total)),
            None => (false, None),
        }
    } else {
        let len = headers
            .get(CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.trim().parse::<u64>().ok());
        (false, len)
    };

    drop(response);

    let file_name = cd_name
        .or_else(|| filename_from_url(&final_url_parsed))
        .or_else(|| filename_from_url(&parsed_url))
        .unwrap_or_else(|| "download".to_string());

    Ok(ProbeOutcome {
        url: parsed_url.to_string(),
        final_url,
        file_name,
        total_bytes,
        resumable,
        etag,
        last_modified,
        server_host,
        latency_ms,
        content_type,
    })
}

async fn probe_via_head(
    client: &reqwest::Client,
    parsed_url: Url,
    auth: Option<&AuthCredentials>,
    started: Instant,
) -> AppResult<ProbeOutcome> {
    let mut req = client.head(parsed_url.clone());
    if let Some(creds) = auth {
        req = req.basic_auth(&creds.username, Some(&creds.password));
    }

    let response = req
        .send()
        .await
        .map_err(|e| AppError::Network(e.to_string()))?;

    let status = response.status();
    if !status.is_success() {
        let code = status.as_u16();
        let reason = status.canonical_reason().unwrap_or("Request failed");
        return Err(AppError::HttpStatus(code, reason.to_string()));
    }

    let latency_ms = started.elapsed().as_millis() as u64;
    let final_url_parsed = response.url().clone();
    let final_url = final_url_parsed.to_string();
    let server_host = final_url_parsed
        .host_str()
        .unwrap_or("unknown")
        .to_string();
    let headers = response.headers();

    let etag = headers
        .get(ETAG)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    let last_modified = headers
        .get(LAST_MODIFIED)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    let content_type = headers
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    let total_bytes = headers
        .get(CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<u64>().ok());
    let cd_name = headers
        .get(CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .and_then(parse_content_disposition_filename);

    let file_name = cd_name
        .or_else(|| filename_from_url(&final_url_parsed))
        .or_else(|| filename_from_url(&parsed_url))
        .unwrap_or_else(|| "download".to_string());

    Ok(ProbeOutcome {
        url: parsed_url.to_string(),
        final_url,
        file_name,
        total_bytes,
        resumable: false,
        etag,
        last_modified,
        server_host,
        latency_ms,
        content_type,
    })
}

pub fn build_probe_info(
    outcome: ProbeOutcome,
    default_download_dir: &Path,
    remembered_dir: Option<&str>,
) -> ProbeInfo {
    let category = DownloadCategory::from_filename(&outcome.file_name);
    let base_dir = match remembered_dir {
        Some(dir) if !dir.trim().is_empty() => PathBuf::from(dir),
        _ => default_download_dir.join(category.subfolder_name()),
    };
    let suggested_save_path = unique_target_path(&base_dir.join(&outcome.file_name))
        .to_string_lossy()
        .to_string();

    ProbeInfo {
        url: outcome.url,
        final_url: outcome.final_url,
        file_name: outcome.file_name,
        suggested_category: category,
        suggested_save_path,
        total_bytes: outcome.total_bytes,
        resumable: outcome.resumable,
        etag: outcome.etag,
        last_modified: outcome.last_modified,
        server_host: outcome.server_host,
        latency_ms: outcome.latency_ms,
        content_type: outcome.content_type,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn probes_and_downloads_ranged_and_single_stream_servers() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let payload: Vec<u8> = (0..1024u32).map(|i| (i % 251) as u8).collect();
        let payload_clone = payload.clone();

        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");

        let server = tokio::spawn(async move {
            for _ in 0..4 {
                let (mut sock, _) = listener.accept().await.expect("accept");
                let data = payload_clone.clone();
                tokio::spawn(async move {
                    let mut buf = [0u8; 2048];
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
                            "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{end}/{}\r\nContent-Length: {}\r\nETag: \"v1\"\r\nContent-Disposition: attachment; filename=\"test.bin\"\r\nConnection: close\r\n\r\n",
                            data.len(),
                            slice.len()
                        );
                        let _ = sock.write_all(header.as_bytes()).await;
                        let _ = sock.write_all(slice).await;
                    } else {
                        let header = format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            data.len()
                        );
                        let _ = sock.write_all(header.as_bytes()).await;
                        let _ = sock.write_all(&data).await;
                    }
                });
            }
        });

        let client = reqwest::Client::new();
        let url = format!("http://{addr}/ignored.dat");
        let probed = probe_remote(&client, &url, None).await.expect("probe");
        assert!(probed.resumable);
        assert_eq!(probed.total_bytes, Some(1024));
        assert_eq!(probed.file_name, "test.bin");
        assert_eq!(probed.etag.as_deref(), Some("\"v1\""));

        let tmp_dir = std::env::temp_dir().join(format!("idm_test_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&tmp_dir).expect("mkdir");
        let save_path = tmp_dir.join("test.bin");
        let part_path = crate::engine::resume::part_path_for(&save_path);

        let segments = crate::engine::segment::plan_segments(probed.total_bytes, probed.resumable);
        let writer = crate::engine::writer::OffsetWriter::open(&part_path, probed.total_bytes, true)
            .expect("open writer");
        let token = tokio_util::sync::CancellationToken::new();

        for seg in segments {
            let tracker = std::sync::Arc::new(crate::engine::worker::SegmentTracker::from_state(&seg));
            let cfg = crate::engine::worker::SegmentTaskConfig {
                url: probed.final_url.clone(),
                auth: None,
                resumable: true,
                if_range: probed.etag.clone(),
                total_segments: 1,
            };
            crate::engine::worker::run_segment(
                client.clone(),
                writer.clone(),
                tracker,
                cfg,
                token.clone(),
            )
            .await
            .expect("segment download");
        }
        writer.sync().await.expect("sync");
        drop(writer);

        let final_len = crate::engine::assemble::finalize_download(&save_path, Some(1024), 1024)
            .await
            .expect("assemble");
        assert_eq!(final_len, 1024);
        let written = std::fs::read(&save_path).expect("read final");
        assert_eq!(written, payload);

        let _ = std::fs::remove_dir_all(&tmp_dir);
        server.abort();
    }
}
