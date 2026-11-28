use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

use crate::engine::validation::validate_save_path;
use crate::error::{AppError, AppResult};

#[tauri::command]
pub async fn open_file(path: String, app: AppHandle) -> AppResult<()> {
    let validated = validate_save_path(&path)?;
    if !validated.is_file() {
        return Err(AppError::NotFound(format!(
            "File does not exist: {}",
            validated.display()
        )));
    }
    app.opener()
        .open_path(validated.to_string_lossy().as_ref(), None::<&str>)
        .map_err(|e| AppError::Internal(e.to_string()))
}

#[tauri::command]
pub async fn open_folder(path: String, app: AppHandle) -> AppResult<()> {
    let validated = validate_save_path(&path)?;
    if validated.exists() {
        app.opener()
            .reveal_item_in_dir(&validated)
            .map_err(|e| AppError::Internal(e.to_string()))
    } else if let Some(parent) = validated.parent().filter(|p| p.is_dir()) {
        app.opener()
            .open_path(parent.to_string_lossy().as_ref(), None::<&str>)
            .map_err(|e| AppError::Internal(e.to_string()))
    } else {
        Err(AppError::NotFound(format!(
            "Folder does not exist: {}",
            validated.display()
        )))
    }
}
