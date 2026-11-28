use std::path::{Component, Path, PathBuf};

use url::Url;

use crate::error::{AppError, AppResult};

pub fn validate_http_url(raw: &str) -> AppResult<Url> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidUrl("URL cannot be empty".to_string()));
    }
    let parsed = Url::parse(trimmed).map_err(|e| AppError::InvalidUrl(e.to_string()))?;
    match parsed.scheme() {
        "http" | "https" => {}
        other => {
            return Err(AppError::InvalidUrl(format!(
                "Unsupported URL scheme: {other}"
            )));
        }
    }
    if parsed.host_str().is_none() {
        return Err(AppError::InvalidUrl("URL must include a host".to_string()));
    }
    Ok(parsed)
}

pub fn validate_save_path(raw: &str) -> AppResult<PathBuf> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidPath(
            "Save path cannot be empty".to_string(),
        ));
    }
    let path = PathBuf::from(trimmed);
    if !path.is_absolute() {
        return Err(AppError::InvalidPath(
            "Save path must be an absolute path".to_string(),
        ));
    }
    for component in path.components() {
        if matches!(component, Component::ParentDir) {
            return Err(AppError::InvalidPath(
                "Save path cannot contain parent directory traversal".to_string(),
            ));
        }
    }
    if path.file_name().is_none() {
        return Err(AppError::InvalidPath(
            "Save path must include a file name".to_string(),
        ));
    }
    Ok(path)
}

pub fn sanitize_filename(raw: &str) -> String {
    let base = raw
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("")
        .trim()
        .trim_matches('\0');
    let cleaned: String = base
        .chars()
        .filter(|c| !c.is_control() && *c != '/' && *c != '\\')
        .collect();
    let trimmed = cleaned.trim().trim_start_matches('.');
    if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
        "download".to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn unique_target_path(candidate: &Path) -> PathBuf {
    if !candidate.exists() {
        return candidate.to_path_buf();
    }
    let parent = candidate.parent().unwrap_or_else(|| Path::new("/"));
    let stem = candidate
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("download");
    let ext = candidate.extension().and_then(|e| e.to_str());
    for idx in 1..1000 {
        let next_name = match ext {
            Some(e) => format!("{stem}_{idx}.{e}"),
            None => format!("{stem}_{idx}"),
        };
        let next = parent.join(next_name);
        if !next.exists() {
            return next;
        }
    }
    candidate.to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_http_and_https_only() {
        assert!(validate_http_url("https://example.com/a.zip").is_ok());
        assert!(validate_http_url("http://127.0.0.1:8080/f.bin").is_ok());
        assert!(validate_http_url("ftp://example.com/a.zip").is_err());
        assert!(validate_http_url("file:///etc/passwd").is_err());
        assert!(validate_http_url("javascript:alert(1)").is_err());
    }

    #[test]
    fn rejects_relative_and_traversal_save_paths() {
        assert!(validate_save_path("/tmp/downloads/file.zip").is_ok());
        assert!(validate_save_path("relative/file.zip").is_err());
        assert!(validate_save_path("/tmp/../etc/passwd").is_err());
    }
}
