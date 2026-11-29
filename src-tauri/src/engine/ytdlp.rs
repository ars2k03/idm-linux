use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use url::Url;

use crate::error::{AppError, AppResult};
use crate::model::{
    DownloadFinishedEvent, DownloadProgressEvent, DownloadStatus, SegmentState, SegmentStatus,
};
use crate::state::{ActiveTask, AppState};

use super::probe::ProbeOutcome;
use super::task::emit_status;
use super::validation::{sanitize_filename, validate_http_url};

pub fn is_youtube_url(raw_url: &str) -> bool {
    let Ok(parsed) = Url::parse(raw_url.trim()) else {
        return false;
    };
    if !matches!(parsed.scheme(), "http" | "https") {
        return false;
    }
    let Some(host) = parsed.host_str() else {
        return false;
    };
    let host = host.to_ascii_lowercase();
    host == "youtube.com"
        || host.ends_with(".youtube.com")
        || host == "youtu.be"
        || host == "youtube-nocookie.com"
        || host.ends_with(".youtube-nocookie.com")
}

fn find_ytdlp_bin() -> AppResult<PathBuf> {
    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join("yt-dlp");
            if candidate.is_file() {
                return Ok(candidate);
            }
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        let local_bin = PathBuf::from(home).join(".local/bin/yt-dlp");
        if local_bin.is_file() {
            return Ok(local_bin);
        }
    }
    for sys_path in ["/usr/local/bin/yt-dlp", "/usr/bin/yt-dlp"] {
        let candidate = PathBuf::from(sys_path);
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err(AppError::Internal(
        "yt-dlp is not installed. Install yt-dlp and ffmpeg to download YouTube videos."
            .to_string(),
    ))
}

fn extract_total_bytes(val: &serde_json::Value) -> Option<u64> {
    if let Some(size) = val.get("filesize").and_then(|v| v.as_u64()) {
        return Some(size);
    }
    if let Some(approx) = val.get("filesize_approx").and_then(|v| v.as_u64()) {
        return Some(approx);
    }
    let formats = val.get("requested_formats").and_then(|v| v.as_array())?;
    let mut sum = 0u64;
    let mut found = false;
    for fmt in formats {
        if let Some(sz) = fmt
            .get("filesize")
            .and_then(|v| v.as_u64())
            .or_else(|| fmt.get("filesize_approx").and_then(|v| v.as_u64()))
        {
            sum = sum.saturating_add(sz);
            found = true;
        }
    }
    if found { Some(sum) } else { None }
}

pub async fn probe_youtube(raw_url: &str) -> AppResult<ProbeOutcome> {
    let parsed_url = validate_http_url(raw_url)?;
    let bin = find_ytdlp_bin()?;
    let started = Instant::now();

    let output = Command::new(bin)
        .args([
            "--dump-single-json",
            "--no-playlist",
            "--no-warnings",
            "-f",
            "bv*+ba/b",
            parsed_url.as_str(),
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| AppError::Internal(format!("Failed to run yt-dlp: {e}")))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let msg = if stderr.is_empty() {
            format!("yt-dlp exited with status {}", output.status)
        } else {
            stderr
        };
        return Err(AppError::Network(msg));
    }

    let val: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    let raw_title = val
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("youtube_video");
    let clean_title = sanitize_filename(raw_title);
    let file_name = if clean_title == "download" {
        "youtube_video.mp4".to_string()
    } else {
        format!("{clean_title}.mp4")
    };
    let final_url = val
        .get("webpage_url")
        .and_then(|v| v.as_str())
        .unwrap_or(parsed_url.as_str())
        .to_string();
    let total_bytes = extract_total_bytes(&val);

    Ok(ProbeOutcome {
        url: parsed_url.to_string(),
        final_url,
        file_name,
        total_bytes,
        resumable: true,
        etag: None,
        last_modified: None,
        server_host: "youtube.com".to_string(),
        latency_ms: started.elapsed().as_millis() as u64,
        content_type: Some("video/mp4".to_string()),
    })
}

struct ParsedProgress {
    downloaded_bytes: u64,
    total_bytes: Option<u64>,
    speed_bps: u64,
    eta_seconds: Option<u64>,
}

fn parse_opt_u64(raw: &str) -> Option<u64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "NA" || trimmed == "None" {
        return None;
    }
    trimmed
        .parse::<u64>()
        .ok()
        .or_else(|| trimmed.parse::<f64>().ok().map(|v| v.max(0.0).round() as u64))
}

fn parse_progress_line(line: &str) -> Option<ParsedProgress> {
    let rest = line.strip_prefix("PROG|")?;
    let parts: Vec<&str> = rest.split('|').collect();
    if parts.len() < 5 {
        return None;
    }
    let downloaded_bytes = parse_opt_u64(parts[0]).unwrap_or(0);
    let total_bytes = parse_opt_u64(parts[1]).or_else(|| parse_opt_u64(parts[2]));
    let speed_bps = parse_opt_u64(parts[3]).unwrap_or(0);
    let eta_seconds = parse_opt_u64(parts[4]);
    Some(ParsedProgress {
        downloaded_bytes,
        total_bytes,
        speed_bps,
        eta_seconds,
    })
}

pub async fn run_youtube_download(
    app: &AppHandle,
    state: &Arc<AppState>,
    id: &str,
    url: &str,
    save_path: &Path,
    task: &ActiveTask,
) -> AppResult<()> {
    let bin = find_ytdlp_bin()?;
    if let Some(parent) = save_path.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }

    {
        let mut reg = state.registry.write().await;
        if let Some(rec) = reg.get_mut(id) {
            rec.item.status = DownloadStatus::Downloading;
            rec.item.resumable = true;
            rec.item.segments = vec![SegmentState {
                index: 1,
                start: 0,
                end: rec.item.total_bytes.unwrap_or(0).saturating_sub(1),
                downloaded: rec.item.downloaded_bytes,
                status: SegmentStatus::Downloading,
                info: "Connecting to YouTube...".to_string(),
            }];
        }
    }
    let _ = state.persist().await;
    emit_status(app, state, id).await;

    let mut child = Command::new(bin)
        .arg("--newline")
        .arg("--no-playlist")
        .arg("--continue")
        .arg("--concurrent-fragments")
        .arg("16")
        .arg("--http-chunk-size")
        .arg("10M")
        .arg("-f")
        .arg("bv*+ba/b")
        .arg("--merge-output-format")
        .arg("mp4")
        .arg("--progress")
        .arg("--progress-template")
        .arg("download:PROG|%(progress.downloaded_bytes)s|%(progress.total_bytes)s|%(progress.total_bytes_estimate)s|%(progress.speed)s|%(progress.eta)s")
        .arg("-o")
        .arg(save_path)
        .arg(url)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| AppError::Internal(format!("Failed to start yt-dlp: {e}")))?;

    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| AppError::Internal("Failed to capture yt-dlp stdout".to_string()))?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| AppError::Internal("Failed to capture yt-dlp stderr".to_string()))?;

    let stderr_task = tokio::spawn(async move {
        let mut reader = BufReader::new(stderr).lines();
        let mut last_err = String::new();
        while let Ok(Some(line)) = reader.next_line().await {
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                last_err = trimmed.to_string();
            }
        }
        last_err
    });

    let mut stdout_lines = BufReader::new(stdout).lines();
    let mut last_emit = Instant::now() - Duration::from_secs(1);

    loop {
        tokio::select! {
            _ = task.token.cancelled() => {
                let _ = child.kill().await;
                let _ = child.wait().await;
                return Err(AppError::Cancelled);
            }
            next = stdout_lines.next_line() => {
                match next {
                    Ok(Some(line)) => {
                        if let Some(prog) = parse_progress_line(&line) {
                            if last_emit.elapsed() >= Duration::from_millis(150) {
                                last_emit = Instant::now();
                                let seg = SegmentState {
                                    index: 1,
                                    start: 0,
                                    end: prog.total_bytes.unwrap_or(0).saturating_sub(1),
                                    downloaded: prog.downloaded_bytes,
                                    status: SegmentStatus::Downloading,
                                    info: "Downloading YouTube stream...".to_string(),
                                };
                                let segments = vec![seg];
                                {
                                    let mut reg = state.registry.write().await;
                                    if let Some(rec) = reg.get_mut(id) {
                                        if prog.total_bytes.is_some() {
                                            rec.item.total_bytes = prog.total_bytes;
                                        }
                                        rec.item.downloaded_bytes = prog.downloaded_bytes;
                                        rec.item.speed_bps = prog.speed_bps;
                                        rec.item.eta_seconds = prog.eta_seconds;
                                        rec.item.segments = segments.clone();
                                    }
                                }
                                let _ = app.emit(
                                    "download://progress",
                                    DownloadProgressEvent {
                                        id: id.to_string(),
                                        downloaded_bytes: prog.downloaded_bytes,
                                        total_bytes: prog.total_bytes,
                                        speed_bps: prog.speed_bps,
                                        eta_seconds: prog.eta_seconds,
                                        resumable: true,
                                        status: DownloadStatus::Downloading,
                                        segments,
                                    },
                                );
                            }
                        } else if line.contains("[Merger]") || line.contains("[ffmpeg]") {
                            {
                                let mut reg = state.registry.write().await;
                                if let Some(rec) = reg.get_mut(id) {
                                    rec.item.status = DownloadStatus::Assembling;
                                    rec.item.speed_bps = 0;
                                    rec.item.eta_seconds = Some(0);
                                }
                            }
                            emit_status(app, state, id).await;
                        }
                    }
                    Ok(None) => break,
                    Err(e) => {
                        let _ = child.kill().await;
                        let _ = child.wait().await;
                        return Err(AppError::Io(e));
                    }
                }
            }
        }
    }

    let status = child.wait().await?;
    let last_stderr = stderr_task.await.unwrap_or_default();

    if !status.success() {
        let msg = if last_stderr.is_empty() {
            format!("yt-dlp failed with status {status}")
        } else {
            last_stderr
        };
        return Err(AppError::Network(msg));
    }

    let final_size = tokio::fs::metadata(save_path).await?.len();
    let final_segments = vec![SegmentState {
        index: 1,
        start: 0,
        end: final_size.saturating_sub(1),
        downloaded: final_size,
        status: SegmentStatus::Completed,
        info: "Completed".to_string(),
    }];

    let (file_name, final_url) = {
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
        rec.item.segments = final_segments.clone();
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
            segments: final_segments,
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
            url: final_url,
        },
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_youtube_hosts() {
        assert!(is_youtube_url("https://www.youtube.com/watch?v=dQw4w9WgXcQ"));
        assert!(is_youtube_url("https://youtu.be/dQw4w9WgXcQ"));
        assert!(is_youtube_url("https://m.youtube.com/shorts/abc123"));
        assert!(is_youtube_url("https://music.youtube.com/watch?v=abc123"));
        assert!(!is_youtube_url("https://example.com/file.mp4"));
        assert!(!is_youtube_url("not-a-url"));
    }

    #[test]
    fn parses_ytdlp_progress_line() {
        let parsed = parse_progress_line("PROG|1048576|10485760|NA|524288.0|18").unwrap();
        assert_eq!(parsed.downloaded_bytes, 1048576);
        assert_eq!(parsed.total_bytes, Some(10485760));
        assert_eq!(parsed.speed_bps, 524288);
        assert_eq!(parsed.eta_seconds, Some(18));
    }
}
