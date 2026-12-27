use std::path::Path;

use serde_json::Value;
use tauri::{AppHandle, State};

use crate::application::importer_v1::{self, ImportV1Summary};
use crate::application::{
    link_service, media_service, note_service, privacy_service, reset_service, vault_service,
};
use crate::domain::core::{StorageRoot, StorageRootInput, Tag, TagInput};
use crate::infrastructure::db::DbState;
use crate::infrastructure::repositories::{settings_repo, storage_roots_repo, tags_repo};

#[tauri::command]
pub async fn list_storage_roots(db: State<'_, DbState>) -> Result<Vec<StorageRoot>, String> {
    storage_roots_repo::list_all(&db.pool).await
}

#[tauri::command]
pub async fn create_storage_root(
    db: State<'_, DbState>,
    input: StorageRootInput,
) -> Result<StorageRoot, String> {
    storage_roots_repo::create(&db.pool, &input).await
}

#[tauri::command]
pub async fn update_storage_root(
    db: State<'_, DbState>,
    id: String,
    input: StorageRootInput,
) -> Result<StorageRoot, String> {
    storage_roots_repo::update(&db.pool, &id, &input).await
}

#[tauri::command]
pub async fn delete_storage_root(db: State<'_, DbState>, id: String) -> Result<bool, String> {
    storage_roots_repo::delete_by_id(&db.pool, &id).await
}

#[tauri::command]
pub async fn list_tags(db: State<'_, DbState>) -> Result<Vec<Tag>, String> {
    tags_repo::list_active(&db.pool).await
}

#[tauri::command]
pub async fn create_tag(db: State<'_, DbState>, input: TagInput) -> Result<Tag, String> {
    tags_repo::create(&db.pool, &input).await
}

#[tauri::command]
pub async fn update_tag(
    db: State<'_, DbState>,
    id: String,
    input: TagInput,
) -> Result<Tag, String> {
    let updated = tags_repo::update(&db.pool, &id, &input).await?;
    let _ = vault_service::reindex_vault_items_for_tag(&db.pool, &id).await;
    let _ = media_service::reindex_media_items_for_tag(&db.pool, &id).await;
    let _ = link_service::reindex_links_for_tag(&db.pool, &id).await;
    let _ = note_service::reindex_notes_for_tag(&db.pool, &id).await;
    Ok(updated)
}

#[tauri::command]
pub async fn delete_tag(db: State<'_, DbState>, id: String) -> Result<bool, String> {
    let removed = tags_repo::soft_delete(&db.pool, &id).await?;
    if removed {
        let _ = vault_service::reindex_vault_items_for_tag(&db.pool, &id).await;
        let _ = media_service::reindex_media_items_for_tag(&db.pool, &id).await;
        let _ = link_service::reindex_links_for_tag(&db.pool, &id).await;
        let _ = note_service::reindex_notes_for_tag(&db.pool, &id).await;
    }
    Ok(removed)
}

#[tauri::command]
pub async fn get_setting(db: State<'_, DbState>, key: String) -> Result<Option<Value>, String> {
    settings_repo::get_setting(&db.pool, &key).await
}

#[tauri::command]
pub async fn set_setting(
    db: State<'_, DbState>,
    key: String,
    value: Value,
) -> Result<(), String> {
    settings_repo::set_setting(&db.pool, &key, &value).await
}

#[tauri::command]
pub async fn import_legacy_v1(
    db: State<'_, DbState>,
    app: AppHandle,
    json_path: String,
    attachments_dir: Option<String>,
    replace_existing_legacy: Option<bool>,
) -> Result<ImportV1Summary, String> {
    let attachments_path = attachments_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(Path::new);

    importer_v1::import_legacy_v1_json(
        &db.pool,
        Some(&app),
        Path::new(&json_path),
        attachments_path,
        replace_existing_legacy.unwrap_or(true),
    )
    .await
}

#[tauri::command]
pub async fn privacy_get_pin_status(db: State<'_, DbState>) -> Result<bool, String> {
    privacy_service::get_pin_status(&db.pool).await
}

#[tauri::command]
pub async fn privacy_set_pin(
    db: State<'_, DbState>,
    current_pin: Option<String>,
    new_pin: String,
) -> Result<(), String> {
    privacy_service::set_pin(&db.pool, current_pin.as_deref(), &new_pin).await
}

#[tauri::command]
pub async fn privacy_verify_pin(db: State<'_, DbState>, pin: String) -> Result<bool, String> {
    privacy_service::verify_pin(&db.pool, &pin).await
}

#[tauri::command]
pub async fn privacy_remove_pin(
    db: State<'_, DbState>,
    current_pin: String,
) -> Result<(), String> {
    privacy_service::remove_pin(&db.pool, &current_pin).await
}

#[tauri::command]
pub async fn reset_all_library_data(
    app: AppHandle,
    db: State<'_, DbState>,
    confirmation_phrase: String,
) -> Result<u64, String> {
    reset_service::reset_all_library_data(&db.pool, &app, &confirmation_phrase).await
}
