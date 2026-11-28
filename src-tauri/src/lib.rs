pub mod commands;
pub mod engine;
pub mod error;
pub mod model;
pub mod state;

use std::path::PathBuf;
use std::sync::Arc;

use tauri::Manager;

use crate::commands::downloads::{
    add_download, get_category_paths, get_download, list_downloads, pause_download, pick_save_path,
    probe_url, remove_completed_downloads, remove_download, resume_download, start_download,
    stop_all_downloads, stop_download,
};
use crate::commands::shell::{open_file, open_folder};
use crate::state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| PathBuf::from("/tmp/idm-linux"));
            let download_dir = app
                .path()
                .download_dir()
                .or_else(|_| app.path().home_dir().map(|h| h.join("Downloads")))
                .unwrap_or_else(|_| PathBuf::from("/tmp"));

            let state = tauri::async_runtime::block_on(AppState::initialize(
                app_data_dir,
                download_dir,
            ))?;
            app.manage(Arc::new(state));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            probe_url,
            add_download,
            start_download,
            pause_download,
            resume_download,
            stop_download,
            stop_all_downloads,
            remove_download,
            remove_completed_downloads,
            list_downloads,
            get_download,
            get_category_paths,
            pick_save_path,
            open_file,
            open_folder,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
