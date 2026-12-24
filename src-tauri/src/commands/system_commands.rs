use tauri::AppHandle;

use crate::infrastructure::os_utils::{self, FileMetadataDto};
use crate::infrastructure::paths::app_data_root;

#[tauri::command]
pub fn reveal_in_file_manager(path: String) -> Result<(), String> {
    os_utils::reveal_in_file_manager(&path)
}

#[tauri::command]
pub fn open_app_data_dir(app: AppHandle) -> Result<(), String> {
    let dir = app_data_root(&app)?;
    os_utils::open_directory_in_file_manager(&dir)
}

#[tauri::command]
pub fn open_external_url(url: String) -> Result<(), String> {
    os_utils::open_external_url(&url)
}

#[tauri::command]
pub fn inspect_file_metadata(path: String) -> Result<FileMetadataDto, String> {
    os_utils::inspect_file_metadata(&path)
}
