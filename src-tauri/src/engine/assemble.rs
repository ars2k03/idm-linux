use std::path::Path;

use tokio::fs;

use crate::error::{AppError, AppResult};

use super::resume::{meta_path_for, part_path_for};

pub async fn finalize_download(
    save_path: &Path,
    expected_size: Option<u64>,
    downloaded_bytes: u64,
) -> AppResult<u64> {
    let part_path = part_path_for(save_path);
    let meta = fs::metadata(&part_path).await?;
    let actual_size = meta.len();

    if let Some(expected) = expected_size {
        if actual_size != expected {
            return Err(AppError::Verification(format!(
                "Expected {expected} bytes, found {actual_size} bytes"
            )));
        }
    } else if actual_size != downloaded_bytes {
        return Err(AppError::Verification(format!(
            "Downloaded {downloaded_bytes} bytes, file has {actual_size} bytes"
        )));
    }

    if let Some(parent) = save_path.parent() {
        fs::create_dir_all(parent).await?;
    }

    fs::rename(&part_path, save_path).await?;
    let _ = fs::remove_file(meta_path_for(save_path)).await;
    Ok(actual_size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn rejects_size_mismatch_and_keeps_part_file() {
        let dir = std::env::temp_dir().join(format!("idm_asm_{}", uuid::Uuid::new_v4()));
        tokio::fs::create_dir_all(&dir).await.expect("mkdir");
        let target = dir.join("out.bin");
        let part = part_path_for(&target);
        tokio::fs::write(&part, b"hello").await.expect("write");

        let res = finalize_download(&target, Some(100), 5).await;
        assert!(res.is_err());
        assert!(!target.exists());
        assert!(part.exists());

        let ok = finalize_download(&target, Some(5), 5).await.expect("finalize");
        assert_eq!(ok, 5);
        assert!(target.exists());
        assert!(!part.exists());

        let _ = tokio::fs::remove_dir_all(&dir).await;
    }
}
