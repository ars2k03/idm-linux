use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Invalid URL: {0}")]
    InvalidUrl(String),
    #[error("Invalid path: {0}")]
    InvalidPath(String),
    #[error("Download not found: {0}")]
    NotFound(String),
    #[error("Invalid state transition: {0}")]
    InvalidState(String),
    #[error("Network error: {0}")]
    Network(String),
    #[error("HTTP error {0}: {1}")]
    HttpStatus(u16, String),
    #[error("Remote file changed on server; restarting download")]
    RemoteChanged,
    #[error("Download cancelled")]
    Cancelled,
    #[error("File verification failed: {0}")]
    Verification(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Internal error: {0}")]
    Internal(String),
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
