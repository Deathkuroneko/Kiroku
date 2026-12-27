use std::path::Path;

use tauri::{AppHandle, State};

use crate::application::{note_export, note_service};
use crate::domain::notes::{
    NoteAttachmentDto, NoteDetailDto, NoteFilterQuery, NoteSubtopicDto, NoteSummaryDto,
    NoteTopicTreeDto, NotesTreeResponseDto, PaginatedNotesDto, SaveNoteInput,
    SaveNoteSubtopicInput, SaveNoteTopicInput,
};
use crate::infrastructure::db::DbState;

#[tauri::command]
pub async fn notes_get_tree(db: State<'_, DbState>) -> Result<NotesTreeResponseDto, String> {
    note_service::get_tree(&db.pool).await
}

#[tauri::command]
pub async fn notes_save_topic(
    db: State<'_, DbState>,
    input: SaveNoteTopicInput,
) -> Result<NoteTopicTreeDto, String> {
    note_service::save_topic(&db.pool, &input).await
}

#[tauri::command]
pub async fn notes_soft_delete_topic(
    db: State<'_, DbState>,
    topic_id: String,
) -> Result<u64, String> {
    note_service::soft_delete_topic(&db.pool, &topic_id).await
}

#[tauri::command]
pub async fn notes_save_subtopic(
    db: State<'_, DbState>,
    input: SaveNoteSubtopicInput,
) -> Result<NoteSubtopicDto, String> {
    note_service::save_subtopic(&db.pool, &input).await
}

#[tauri::command]
pub async fn notes_soft_delete_subtopic(
    db: State<'_, DbState>,
    subtopic_id: String,
) -> Result<u64, String> {
    note_service::soft_delete_subtopic(&db.pool, &subtopic_id).await
}

#[tauri::command]
pub async fn notes_list(
    db: State<'_, DbState>,
    query: NoteFilterQuery,
) -> Result<PaginatedNotesDto, String> {
    note_service::list_notes(&db.pool, &query).await
}

#[tauri::command]
pub async fn notes_get_by_id(
    db: State<'_, DbState>,
    id: String,
) -> Result<Option<NoteDetailDto>, String> {
    note_service::get_by_id(&db.pool, &id).await
}

#[tauri::command]
pub async fn notes_save(
    app: AppHandle,
    db: State<'_, DbState>,
    input: SaveNoteInput,
) -> Result<NoteDetailDto, String> {
    note_service::save_note(&db.pool, &app, &input).await
}

#[tauri::command]
pub async fn notes_toggle_favorite(
    db: State<'_, DbState>,
    id: String,
) -> Result<Option<NoteDetailDto>, String> {
    note_service::toggle_favorite(&db.pool, &id).await
}

#[tauri::command]
pub async fn notes_upload_image_bytes(
    app: AppHandle,
    db: State<'_, DbState>,
    bytes: Vec<u8>,
    note_id: Option<String>,
    job_id: Option<String>,
) -> Result<NoteAttachmentDto, String> {
    note_service::upload_image_bytes(&db.pool, app, bytes, note_id.as_deref(), job_id).await
}

#[tauri::command]
pub async fn notes_upload_image_path(
    app: AppHandle,
    db: State<'_, DbState>,
    source_path: String,
    note_id: Option<String>,
    job_id: Option<String>,
) -> Result<NoteAttachmentDto, String> {
    note_service::upload_image_path(&db.pool, app, source_path, note_id.as_deref(), job_id).await
}

#[tauri::command]
pub async fn notes_soft_delete(db: State<'_, DbState>, id: String) -> Result<bool, String> {
    note_service::soft_delete(&db.pool, &id).await
}

#[tauri::command]
pub async fn notes_restore(
    db: State<'_, DbState>,
    id: String,
) -> Result<Option<NoteDetailDto>, String> {
    note_service::restore(&db.pool, &id).await
}

#[tauri::command]
pub async fn notes_hard_delete(
    app: AppHandle,
    db: State<'_, DbState>,
    id: String,
) -> Result<bool, String> {
    note_service::hard_delete(&db.pool, &app, &id).await
}

#[tauri::command]
pub async fn notes_list_trash(db: State<'_, DbState>) -> Result<Vec<NoteSummaryDto>, String> {
    note_service::list_trash(&db.pool).await
}

#[tauri::command]
pub async fn notes_empty_trash(app: AppHandle, db: State<'_, DbState>) -> Result<u64, String> {
    note_service::empty_trash(&db.pool, &app).await
}

#[tauri::command]
pub async fn notes_export_text(
    db: State<'_, DbState>,
    note_id: String,
    target_path: String,
    format: String,
) -> Result<(), String> {
    note_export::export_note_text(&db.pool, &note_id, Path::new(target_path.trim()), &format).await
}

#[tauri::command]
pub async fn notes_export_zip(
    app: AppHandle,
    db: State<'_, DbState>,
    note_id: String,
    target_path: String,
) -> Result<u64, String> {
    note_export::export_note_zip(&db.pool, &app, &note_id, Path::new(target_path.trim())).await
}
