use tauri::{AppHandle, State};

use crate::application::system_overview_service;
use crate::domain::system_overview::{BackupHealthDto, SystemOverviewDto};
use crate::infrastructure::db::DbState;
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

#[tauri::command]
pub async fn system_get_overview(
    app: AppHandle,
    db: State<'_, DbState>,
    include_vault: bool,
) -> Result<SystemOverviewDto, String> {
    let data_dir = app_data_root(&app)?;
    system_overview_service::get_system_overview(&db.pool, &data_dir, include_vault).await
}

#[tauri::command]
pub async fn system_get_backup_health(db: State<'_, DbState>) -> Result<BackupHealthDto, String> {
    system_overview_service::get_backup_health(&db.pool).await
}
