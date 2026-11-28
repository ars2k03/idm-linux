use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DownloadStatus {
    Queued,
    Probing,
    Downloading,
    Paused,
    Stopped,
    Assembling,
    Completed,
    Failed,
}

impl DownloadStatus {
    pub fn is_active(self) -> bool {
        matches!(self, Self::Probing | Self::Downloading | Self::Assembling)
    }

    pub fn can_start_or_resume(self) -> bool {
        matches!(self, Self::Queued | Self::Paused | Self::Stopped | Self::Failed)
    }
}
