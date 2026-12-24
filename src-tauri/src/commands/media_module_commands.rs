use tauri::{AppHandle, State};

use crate::application::media_service;
use crate::domain::common::PageResponse;
use crate::domain::media::{
    MediaCollection, MediaCollectionInput, MediaItemDto, MediaItemInput, MediaListQuery,
    MediaTitle, MediaTitleInput, MediaTitleNode,
};
use crate::infrastructure::db::DbState;
use crate::infrastructure::paths::app_data_root;

#[tauri::command]
pub async fn media_get_tree(db: State<'_, DbState>) -> Result<Vec<MediaTitleNode>, String> {
    media_service::get_tree(&db.pool).await
}

#[tauri::command]
pub async fn media_save_title(
    db: State<'_, DbState>,
    id: Option<String>,
    input: MediaTitleInput,
) -> Result<MediaTitle, String> {
    media_service::save_title(&db.pool, id.as_deref(), &input).await
}

#[tauri::command]
pub async fn media_delete_title(db: State<'_, DbState>, id: String) -> Result<u64, String> {
    media_service::delete_title(&db.pool, &id).await
}

#[tauri::command]
pub async fn media_reorder_titles(
    db: State<'_, DbState>,
    ordered_ids: Vec<String>,
) -> Result<(), String> {
    media_service::reorder_titles(&db.pool, &ordered_ids).await
}

#[tauri::command]
pub async fn media_save_collection(
    db: State<'_, DbState>,
    id: Option<String>,
    input: MediaCollectionInput,
) -> Result<MediaCollection, String> {
    media_service::save_collection(&db.pool, id.as_deref(), &input).await
}

#[tauri::command]
pub async fn media_delete_collection(db: State<'_, DbState>, id: String) -> Result<u64, String> {
    media_service::delete_collection(&db.pool, &id).await
}

#[tauri::command]
pub async fn media_reorder_collections(
    db: State<'_, DbState>,
    title_id: String,
    ordered_ids: Vec<String>,
) -> Result<(), String> {
    media_service::reorder_collections(&db.pool, &title_id, &ordered_ids).await
}

#[tauri::command]
pub async fn media_list_items(
    db: State<'_, DbState>,
    query: MediaListQuery,
) -> Result<PageResponse<MediaItemDto>, String> {
    media_service::list_items(&db.pool, &query).await
}

#[tauri::command]
pub async fn media_get_item(
    db: State<'_, DbState>,
    id: String,
) -> Result<Option<MediaItemDto>, String> {
    media_service::get_item(&db.pool, &id).await
}

#[tauri::command]
pub async fn media_save_item(
    app: AppHandle,
    db: State<'_, DbState>,
    id: Option<String>,
    input: MediaItemInput,
) -> Result<MediaItemDto, String> {
    let data_dir = app_data_root(&app)?;
    media_service::save_item_with_data_dir(&db.pool, Some(&data_dir), id.as_deref(), &input).await
}

#[tauri::command]
pub async fn media_soft_delete_item(db: State<'_, DbState>, id: String) -> Result<bool, String> {
    media_service::soft_delete_item(&db.pool, &id).await
}

#[tauri::command]
pub async fn media_list_trash(db: State<'_, DbState>) -> Result<Vec<MediaItemDto>, String> {
    media_service::list_trash(&db.pool).await
}

#[tauri::command]
pub async fn media_restore_item(
    db: State<'_, DbState>,
    id: String,
    target_collection_id: Option<String>,
) -> Result<Option<MediaItemDto>, String> {
    media_service::restore_item(&db.pool, &id, target_collection_id.as_deref()).await
}

#[tauri::command]
pub async fn media_hard_delete_item(
    app: AppHandle,
    db: State<'_, DbState>,
    id: String,
) -> Result<bool, String> {
    let data_dir = app_data_root(&app)?;
    media_service::hard_delete_item_with_data_dir(&db.pool, Some(&data_dir), &id).await
}

#[tauri::command]
pub async fn media_empty_trash(app: AppHandle, db: State<'_, DbState>) -> Result<u64, String> {
    media_service::empty_trash(&db.pool, &app).await
}
