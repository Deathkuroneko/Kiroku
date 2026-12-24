use tauri::{AppHandle, State};

use crate::application::tech_service;
use crate::domain::common::PageResponse;
use crate::domain::tech::{
    TechCategory, TechCategoryInput, TechGalleryItem, TechLinkedSubtitleRef, TechListQuery,
    TechSnippetDto, TechSnippetInput, TechSubtitle, TechSubtitleInput, TechTitle, TechTitleInput,
    TechTitleNode,
};
use crate::infrastructure::db::DbState;
use crate::infrastructure::paths::app_data_root;

#[tauri::command]
pub async fn tech_get_tree(db: State<'_, DbState>) -> Result<Vec<TechTitleNode>, String> {
    tech_service::get_tree(&db.pool).await
}

#[tauri::command]
pub async fn tech_save_title(
    db: State<'_, DbState>,
    id: Option<String>,
    input: TechTitleInput,
) -> Result<TechTitle, String> {
    tech_service::save_title(&db.pool, id.as_deref(), &input).await
}

#[tauri::command]
pub async fn tech_delete_title(db: State<'_, DbState>, id: String) -> Result<u64, String> {
    tech_service::delete_title(&db.pool, &id).await
}

#[tauri::command]
pub async fn tech_reorder_titles(
    db: State<'_, DbState>,
    ordered_ids: Vec<String>,
) -> Result<(), String> {
    tech_service::reorder_titles(&db.pool, &ordered_ids).await
}

#[tauri::command]
pub async fn tech_save_category(
    db: State<'_, DbState>,
    id: Option<String>,
    input: TechCategoryInput,
) -> Result<TechCategory, String> {
    tech_service::save_category(&db.pool, id.as_deref(), &input).await
}

#[tauri::command]
pub async fn tech_delete_category(db: State<'_, DbState>, id: String) -> Result<u64, String> {
    tech_service::delete_category(&db.pool, &id).await
}

#[tauri::command]
pub async fn tech_reorder_categories(
    db: State<'_, DbState>,
    title_id: String,
    ordered_ids: Vec<String>,
) -> Result<(), String> {
    tech_service::reorder_categories(&db.pool, &title_id, &ordered_ids).await
}

#[tauri::command]
pub async fn tech_save_subtitle(
    db: State<'_, DbState>,
    id: Option<String>,
    input: TechSubtitleInput,
) -> Result<TechSubtitle, String> {
    tech_service::save_subtitle(&db.pool, id.as_deref(), &input).await
}

#[tauri::command]
pub async fn tech_delete_subtitle(db: State<'_, DbState>, id: String) -> Result<u64, String> {
    tech_service::delete_subtitle(&db.pool, &id).await
}

#[tauri::command]
pub async fn tech_reorder_subtitles(
    db: State<'_, DbState>,
    category_id: String,
    ordered_ids: Vec<String>,
) -> Result<(), String> {
    tech_service::reorder_subtitles(&db.pool, &category_id, &ordered_ids).await
}

#[tauri::command]
pub async fn tech_list_primary_subtitles(
    db: State<'_, DbState>,
) -> Result<Vec<TechLinkedSubtitleRef>, String> {
    tech_service::list_primary_subtitles(&db.pool).await
}

#[tauri::command]
pub async fn tech_get_subtitle_associations(
    db: State<'_, DbState>,
    subtitle_id: String,
) -> Result<Vec<TechLinkedSubtitleRef>, String> {
    tech_service::get_subtitle_associations(&db.pool, &subtitle_id).await
}

#[tauri::command]
pub async fn tech_list_snippets(
    db: State<'_, DbState>,
    query: TechListQuery,
) -> Result<PageResponse<TechSnippetDto>, String> {
    tech_service::list_snippets(&db.pool, &query).await
}

#[tauri::command]
pub async fn tech_get_snippet(
    db: State<'_, DbState>,
    id: String,
) -> Result<Option<TechSnippetDto>, String> {
    tech_service::get_snippet(&db.pool, &id).await
}

#[tauri::command]
pub async fn tech_save_snippet(
    app: AppHandle,
    db: State<'_, DbState>,
    id: Option<String>,
    input: TechSnippetInput,
) -> Result<TechSnippetDto, String> {
    let data_dir = app_data_root(&app)?;
    tech_service::save_snippet_with_data_dir(&db.pool, Some(&data_dir), id.as_deref(), &input).await
}

#[tauri::command]
pub async fn tech_toggle_favorite(db: State<'_, DbState>, id: String) -> Result<bool, String> {
    tech_service::toggle_favorite(&db.pool, &id).await
}

#[tauri::command]
pub async fn tech_toggle_block_collapsed(
    db: State<'_, DbState>,
    block_id: String,
) -> Result<bool, String> {
    tech_service::toggle_block_collapsed(&db.pool, &block_id).await
}

#[tauri::command]
pub async fn tech_soft_delete_snippet(db: State<'_, DbState>, id: String) -> Result<bool, String> {
    tech_service::soft_delete_snippet(&db.pool, &id).await
}

#[tauri::command]
pub async fn tech_list_trash(db: State<'_, DbState>) -> Result<Vec<TechSnippetDto>, String> {
    tech_service::list_trash(&db.pool).await
}

#[tauri::command]
pub async fn tech_restore_snippet(
    db: State<'_, DbState>,
    id: String,
) -> Result<Option<TechSnippetDto>, String> {
    tech_service::restore_snippet(&db.pool, &id).await
}

#[tauri::command]
pub async fn tech_hard_delete_snippet(
    app: AppHandle,
    db: State<'_, DbState>,
    id: String,
) -> Result<bool, String> {
    let data_dir = app_data_root(&app)?;
    tech_service::hard_delete_snippet_with_data_dir(&db.pool, Some(&data_dir), &id).await
}

#[tauri::command]
pub async fn tech_empty_trash(app: AppHandle, db: State<'_, DbState>) -> Result<u64, String> {
    tech_service::empty_trash(&db.pool, &app).await
}

#[tauri::command]
pub async fn tech_list_gallery(db: State<'_, DbState>) -> Result<Vec<TechGalleryItem>, String> {
    tech_service::list_gallery(&db.pool).await
}
