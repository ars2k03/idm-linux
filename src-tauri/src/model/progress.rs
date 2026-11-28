use serde::{Deserialize, Serialize};

use super::status::DownloadStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SegmentStatus {
    Pending,
    Downloading,
    Paused,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SegmentState {
    pub index: usize,
    pub start: u64,
    pub end: u64,
    pub downloaded: u64,
    pub status: SegmentStatus,
    pub info: String,
}

impl SegmentState {
    pub fn total_len(&self) -> Option<u64> {
        if self.end == u64::MAX {
            None
        } else {
            self.end.checked_sub(self.start).map(|d| d.saturating_add(1))
        }
    }

    pub fn is_complete(&self) -> bool {
        match self.total_len() {
            Some(len) => self.downloaded >= len,
            None => self.status == SegmentStatus::Completed,
        }
    }

    pub fn next_offset(&self) -> u64 {
        self.start.saturating_add(self.downloaded)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgressEvent {
    pub id: String,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub speed_bps: u64,
    pub eta_seconds: Option<u64>,
    pub resumable: bool,
    pub status: DownloadStatus,
    pub segments: Vec<SegmentState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadStatusEvent {
    pub id: String,
    pub status: DownloadStatus,
    pub error: Option<String>,
    pub last_try_date: String,
    pub total_bytes: Option<u64>,
    pub downloaded_bytes: u64,
    pub resumable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadFinishedEvent {
    pub id: String,
    pub file_name: String,
    pub save_path: String,
    pub total_bytes: u64,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadErrorEvent {
    pub id: String,
    pub message: String,
}
