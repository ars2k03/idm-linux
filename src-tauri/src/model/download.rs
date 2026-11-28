use serde::{Deserialize, Serialize};

use super::progress::SegmentState;
use super::status::DownloadStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DownloadCategory {
    Compressed,
    Documents,
    Music,
    Programs,
    Video,
    General,
}

impl DownloadCategory {
    pub fn from_filename(name: &str) -> Self {
        let ext = name
            .rsplit('.')
            .next()
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();

        match ext.as_str() {
            "zip" | "tar" | "gz" | "tgz" | "bz2" | "xz" | "zst" | "7z" | "rar" => {
                Self::Compressed
            }
            "pdf" | "doc" | "docx" | "txt" | "md" | "rtf" | "odt" | "csv" | "xls" | "xlsx"
            | "ppt" | "pptx" | "epub" => Self::Documents,
            "mp3" | "flac" | "wav" | "ogg" | "opus" | "aac" | "m4a" | "wma" => Self::Music,
            "exe" | "msi" | "deb" | "rpm" | "appimage" | "dmg" | "pkg" | "sh" | "bin"
            | "iso" | "apk" => Self::Programs,
            "mp4" | "mkv" | "avi" | "mov" | "wmv" | "flv" | "webm" | "m4v" => Self::Video,
            _ => Self::General,
        }
    }

    pub fn subfolder_name(self) -> &'static str {
        match self {
            Self::Compressed => "Compressed",
            Self::Documents => "Documents",
            Self::Music => "Music",
            Self::Programs => "Programs",
            Self::Video => "Video",
            Self::General => "General",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthCredentials {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProbeInfo {
    pub url: String,
    pub final_url: String,
    pub file_name: String,
    pub suggested_category: DownloadCategory,
    pub suggested_save_path: String,
    pub total_bytes: Option<u64>,
    pub resumable: bool,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
    pub server_host: String,
    pub latency_ms: u64,
    pub content_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadItem {
    pub id: String,
    pub url: String,
    pub file_name: String,
    pub save_path: String,
    pub category: DownloadCategory,
    pub description: String,
    pub total_bytes: Option<u64>,
    pub downloaded_bytes: u64,
    pub speed_bps: u64,
    pub eta_seconds: Option<u64>,
    pub status: DownloadStatus,
    pub resumable: bool,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
    pub last_try_date: String,
    pub error_message: Option<String>,
    pub segments: Vec<SegmentState>,
    pub has_auth: bool,
}

pub fn format_now_timestamp() -> String {
    let now = time::OffsetDateTime::now_local()
        .unwrap_or_else(|_| time::OffsetDateTime::now_utc());
    let fmt = time::format_description::parse_borrowed::<2>("[month repr:short] [day] [hour]:[minute]")
        .unwrap_or_default();
    now.format(&fmt).unwrap_or_else(|_| "Now".to_string())
}
