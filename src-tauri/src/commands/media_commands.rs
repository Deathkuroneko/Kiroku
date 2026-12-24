use tauri::{AppHandle, State};

use crate::application::attachment_cleanup::{self, OrphanCleanupReport};
use crate::domain::core::{Attachment, AttachmentUpsertInput};
use crate::infrastructure::db::DbState;
use crate::infrastructure::image_engine;
use crate::infrastructure::paths::AttachmentCategory;
use crate::infrastructure::repositories::attachments_repo;

#[tauri::command]
pub async fn process_image_file(
    app: AppHandle,
    db: State<'_, DbState>,
    source_path: String,
    category: String,
    job_id: Option<String>,
) -> Result<Attachment, String> {
    let parsed_category = AttachmentCategory::parse(&category)?;
    let processed =
        image_engine::process_image_file(app, source_path, parsed_category, job_id).await?;

    attachments_repo::upsert_by_hash(
        &db.pool,
        &AttachmentUpsertInput {
            sha256_hash: processed.sha256_hash,
            category: parsed_category.as_str().to_string(),
            relative_path: processed.relative_path,
            thumb_path: processed.thumb_path,
            width: Some(processed.width as i64),
            height: Some(processed.height as i64),
            size_bytes: Some(processed.size_bytes as i64),
        },
    )
    .await
}

#[tauri::command]
pub async fn process_image_bytes(
    app: AppHandle,
    db: State<'_, DbState>,
    bytes: Vec<u8>,
    category: String,
    job_id: Option<String>,
) -> Result<Attachment, String> {
    let parsed_category = AttachmentCategory::parse(&category)?;
    let processed = image_engine::process_image_bytes(app, bytes, parsed_category, job_id).await?;

    attachments_repo::upsert_by_hash(
        &db.pool,
        &AttachmentUpsertInput {
            sha256_hash: processed.sha256_hash,
            category: parsed_category.as_str().to_string(),
            relative_path: processed.relative_path,
            thumb_path: processed.thumb_path,
            width: Some(processed.width as i64),
            height: Some(processed.height as i64),
            size_bytes: Some(processed.size_bytes as i64),
        },
    )
    .await
}

#[tauri::command]
pub async fn cleanup_attachment_if_orphan(
    app: AppHandle,
    db: State<'_, DbState>,
    attachment_id: String,
) -> Result<bool, String> {
    attachment_cleanup::delete_attachment_if_orphan(&db.pool, &app, &attachment_id).await
}

#[tauri::command]
pub async fn sweep_orphan_attachments(
    app: AppHandle,
    db: State<'_, DbState>,
) -> Result<OrphanCleanupReport, String> {
    attachment_cleanup::sweep_all_orphan_attachments(&db.pool, &app).await
}

#[tauri::command]
pub async fn attach_cover_to_entity(
    app: AppHandle,
    db: State<'_, DbState>,
    module: String,
    entity_id: String,
    attachment_id: String,
) -> Result<(), String> {
    attachment_cleanup::attach_cover_to_entity(&db.pool, &app, &module, &entity_id, &attachment_id)
        .await
}
