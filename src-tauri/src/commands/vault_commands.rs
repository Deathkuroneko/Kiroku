use tauri::{AppHandle, State};

use crate::application::vault_service;
use crate::domain::common::PageResponse;
use crate::domain::vault::{
    VaultBrokenFileReport, VaultDuplicateCandidate, VaultItemDto, VaultItemInput, VaultListQuery,
};
use crate::infrastructure::db::DbState;
use crate::infrastructure::paths::app_data_root;

#[tauri::command]
pub async fn vault_list(
    db: State<'_, DbState>,
    query: VaultListQuery,
) -> Result<PageResponse<VaultItemDto>, String> {
    vault_service::list_paginated(&db.pool, &query).await
}

#[tauri::command]
pub async fn vault_get(
    db: State<'_, DbState>,
    id: String,
) -> Result<Option<VaultItemDto>, String> {
    vault_service::get_by_id(&db.pool, &id).await
}

#[tauri::command]
pub async fn vault_save(
    app: AppHandle,
    db: State<'_, DbState>,
    id: Option<String>,
    input: VaultItemInput,
) -> Result<VaultItemDto, String> {
    let data_dir = app_data_root(&app)?;
    vault_service::save_item_with_data_dir(&db.pool, Some(&data_dir), id.as_deref(), &input).await
}

#[tauri::command]
pub async fn vault_soft_delete(db: State<'_, DbState>, id: String) -> Result<bool, String> {
    vault_service::soft_delete(&db.pool, &id).await
}

#[tauri::command]
pub async fn vault_list_trash(db: State<'_, DbState>) -> Result<Vec<VaultItemDto>, String> {
    vault_service::list_trash(&db.pool).await
}

#[tauri::command]
pub async fn vault_restore(
    db: State<'_, DbState>,
    id: String,
) -> Result<Option<VaultItemDto>, String> {
    vault_service::restore_from_trash(&db.pool, &id).await
}

#[tauri::command]
pub async fn vault_hard_delete(
    app: AppHandle,
    db: State<'_, DbState>,
    id: String,
) -> Result<bool, String> {
    let data_dir = app_data_root(&app)?;
    vault_service::hard_delete_with_data_dir(&db.pool, Some(&data_dir), &id).await
}

#[tauri::command]
pub async fn vault_empty_trash(app: AppHandle, db: State<'_, DbState>) -> Result<u64, String> {
    vault_service::empty_trash(&db.pool, &app).await
}

#[tauri::command]
pub async fn vault_check_duplicates(
    db: State<'_, DbState>,
    title_query: String,
    exclude_id: Option<String>,
) -> Result<Vec<VaultDuplicateCandidate>, String> {
    vault_service::check_duplicates(&db.pool, &title_query, exclude_id.as_deref()).await
}

#[tauri::command]
pub async fn vault_list_extensions(db: State<'_, DbState>) -> Result<Vec<String>, String> {
    vault_service::list_extensions(&db.pool).await
}

#[tauri::command]
pub async fn vault_verify_local_files(
    db: State<'_, DbState>,
) -> Result<VaultBrokenFileReport, String> {
    vault_service::verify_local_files(&db.pool).await
}
