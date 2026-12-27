use tauri::State;

use crate::application::link_service;
use crate::domain::links::{
    LinkDuplicateMatchDto, LinkFilterQuery, LinkFolderDto, LinkItemDto, PaginatedLinksDto,
    SaveLinkFolderInput, SaveLinkInput,
};
use crate::infrastructure::db::DbState;

#[tauri::command]
pub async fn links_list_folders(db: State<'_, DbState>) -> Result<Vec<LinkFolderDto>, String> {
    link_service::list_folders(&db.pool).await
}

#[tauri::command]
pub async fn links_save_folder(
    db: State<'_, DbState>,
    input: SaveLinkFolderInput,
) -> Result<LinkFolderDto, String> {
    link_service::save_folder(&db.pool, &input).await
}

#[tauri::command]
pub async fn links_delete_folder(db: State<'_, DbState>, id: String) -> Result<u64, String> {
    link_service::delete_folder(&db.pool, &id).await
}

#[tauri::command]
pub async fn links_list(
    db: State<'_, DbState>,
    query: LinkFilterQuery,
) -> Result<PaginatedLinksDto, String> {
    link_service::list_links(&db.pool, &query).await
}

#[tauri::command]
pub async fn links_get_by_id(
    db: State<'_, DbState>,
    id: String,
) -> Result<Option<LinkItemDto>, String> {
    link_service::get_by_id(&db.pool, &id).await
}

#[tauri::command]
pub async fn links_save(
    db: State<'_, DbState>,
    input: SaveLinkInput,
) -> Result<LinkItemDto, String> {
    link_service::save_link(&db.pool, &input).await
}

#[tauri::command]
pub async fn links_toggle_favorite(
    db: State<'_, DbState>,
    id: String,
) -> Result<Option<LinkItemDto>, String> {
    link_service::toggle_favorite(&db.pool, &id).await
}

#[tauri::command]
pub async fn links_check_duplicate_url(
    db: State<'_, DbState>,
    url: String,
    exclude_id: Option<String>,
) -> Result<Vec<LinkDuplicateMatchDto>, String> {
    link_service::check_duplicate_url(&db.pool, &url, exclude_id.as_deref()).await
}

#[tauri::command]
pub async fn links_list_kinds(db: State<'_, DbState>) -> Result<Vec<String>, String> {
    link_service::list_kinds(&db.pool).await
}

#[tauri::command]
pub async fn links_soft_delete(db: State<'_, DbState>, id: String) -> Result<bool, String> {
    link_service::soft_delete(&db.pool, &id).await
}

#[tauri::command]
pub async fn links_restore(
    db: State<'_, DbState>,
    id: String,
) -> Result<Option<LinkItemDto>, String> {
    link_service::restore(&db.pool, &id).await
}

#[tauri::command]
pub async fn links_hard_delete(db: State<'_, DbState>, id: String) -> Result<bool, String> {
    link_service::hard_delete(&db.pool, &id).await
}

#[tauri::command]
pub async fn links_list_trash(db: State<'_, DbState>) -> Result<Vec<LinkItemDto>, String> {
    link_service::list_trash(&db.pool).await
}

#[tauri::command]
pub async fn links_empty_trash(db: State<'_, DbState>) -> Result<u64, String> {
    link_service::empty_trash(&db.pool).await
}
