use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use sqlx::SqlitePool;
use tauri::AppHandle;

use crate::application::attachment_cleanup;
use crate::domain::common::now_iso;
use crate::domain::notes::{
    NoteAttachmentDto, NoteDetailDto, NoteFilterQuery, NoteSubtopicDto, NoteSummaryDto,
    NoteTopicTreeDto, NotesTreeResponseDto, PaginatedNotesDto, SaveNoteInput,
    SaveNoteSubtopicInput, SaveNoteTopicInput, DEFAULT_NOTE_TITLE,
};
use crate::domain::search::SearchIndexEntry;
use crate::infrastructure::db::text_normalizer::build_searchable_text;
use crate::infrastructure::image_engine;
use crate::infrastructure::paths::{app_data_root, AttachmentCategory};
use crate::infrastructure::repositories::{notes_repo, search_repo, tombstones_repo};

pub async fn get_tree(pool: &SqlitePool) -> Result<NotesTreeResponseDto, String> {
    notes_repo::get_tree(pool).await
}

pub async fn save_topic(
    pool: &SqlitePool,
    input: &SaveNoteTopicInput,
) -> Result<NoteTopicTreeDto, String> {
    let is_update = input
        .id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .is_some();
    let saved = notes_repo::save_topic(pool, input).await?;
    if is_update {
        let affected_ids = notes_repo::list_active_note_ids_for_topic(pool, &saved.id).await?;
        for note_id in affected_ids {
            if let Some(note) = notes_repo::get_by_id(pool, &note_id).await? {
                reindex_note(pool, &note).await?;
            }
        }
    }
    Ok(saved)
}

pub async fn soft_delete_topic(pool: &SqlitePool, topic_id: &str) -> Result<u64, String> {
    let note_ids = notes_repo::soft_delete_topic(pool, topic_id).await?;
    let now = now_iso();
    tombstones_repo::record_tombstones_batch(pool, "notes", &note_ids, &now).await?;
    for id in &note_ids {
        let _ = search_repo::delete_index_entry(pool, id).await?;
    }
    Ok(note_ids.len() as u64)
}

pub async fn save_subtopic(
    pool: &SqlitePool,
    input: &SaveNoteSubtopicInput,
) -> Result<NoteSubtopicDto, String> {
    let is_update = input
        .id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .is_some();
    let saved = notes_repo::save_subtopic(pool, input).await?;
    if is_update {
        let affected_ids = notes_repo::list_active_note_ids_for_subtopic(pool, &saved.id).await?;
        for note_id in affected_ids {
            if let Some(note) = notes_repo::get_by_id(pool, &note_id).await? {
                reindex_note(pool, &note).await?;
            }
        }
    }
    Ok(saved)
}

pub async fn soft_delete_subtopic(pool: &SqlitePool, subtopic_id: &str) -> Result<u64, String> {
    let note_ids = notes_repo::soft_delete_subtopic(pool, subtopic_id).await?;
    let now = now_iso();
    tombstones_repo::record_tombstones_batch(pool, "notes", &note_ids, &now).await?;
    for id in &note_ids {
        let _ = search_repo::delete_index_entry(pool, id).await?;
    }
    Ok(note_ids.len() as u64)
}

pub async fn list_notes(
    pool: &SqlitePool,
    query: &NoteFilterQuery,
) -> Result<PaginatedNotesDto, String> {
    notes_repo::list_paginated(pool, query).await
}

pub async fn get_by_id(pool: &SqlitePool, id: &str) -> Result<Option<NoteDetailDto>, String> {
    notes_repo::get_by_id(pool, id).await
}

pub async fn save_note_in_dir(
    pool: &SqlitePool,
    data_dir: Option<&Path>,
    input: &SaveNoteInput,
) -> Result<NoteDetailDto, String> {
    let trimmed_title = input.title.trim();
    let resolved_title = if !trimmed_title.is_empty() {
        trimmed_title
    } else if !input.content.trim().is_empty() || !input.attachment_ids.is_empty() {
        DEFAULT_NOTE_TITLE
    } else {
        return Err("La nota debe tener al menos un título o contenido.".into());
    };

    let (saved, detached_paths) = notes_repo::save_note(pool, input, resolved_title).await?;
    tombstones_repo::clear_tombstone(pool, "notes", &saved.id).await?;
    reindex_note(pool, &saved).await?;
    attachment_cleanup::cleanup_note_attachment_paths_if_orphan(pool, data_dir, &detached_paths)
        .await?;
    Ok(saved)
}

pub async fn save_note(
    pool: &SqlitePool,
    app: &AppHandle,
    input: &SaveNoteInput,
) -> Result<NoteDetailDto, String> {
    let dir = app_data_root(app)?;
    save_note_in_dir(pool, Some(&dir), input).await
}

pub async fn toggle_favorite(pool: &SqlitePool, id: &str) -> Result<Option<NoteDetailDto>, String> {
    notes_repo::toggle_favorite(pool, id).await
}

pub async fn upload_image_bytes_in_dir(
    pool: &SqlitePool,
    app: Option<AppHandle>,
    data_dir: PathBuf,
    bytes: Vec<u8>,
    note_id: Option<&str>,
    job_id: Option<String>,
) -> Result<NoteAttachmentDto, String> {
    let processed = image_engine::process_image_bytes_into_dir(
        app,
        data_dir,
        bytes,
        AttachmentCategory::Notes,
        job_id,
    )
    .await?;

    notes_repo::create_staged_attachment(
        pool,
        note_id,
        &processed.relative_path,
        &processed.thumb_path,
        &processed.sha256_hash,
    )
    .await
}

pub async fn upload_image_bytes(
    pool: &SqlitePool,
    app: AppHandle,
    bytes: Vec<u8>,
    note_id: Option<&str>,
    job_id: Option<String>,
) -> Result<NoteAttachmentDto, String> {
    let data_dir = app_data_root(&app)?;
    upload_image_bytes_in_dir(pool, Some(app), data_dir, bytes, note_id, job_id).await
}

pub async fn upload_image_path_in_dir(
    pool: &SqlitePool,
    app: Option<AppHandle>,
    data_dir: PathBuf,
    source_path: PathBuf,
    note_id: Option<&str>,
    job_id: Option<String>,
) -> Result<NoteAttachmentDto, String> {
    let processed = image_engine::process_image_file_into_dir(
        app,
        data_dir,
        source_path,
        None,
        AttachmentCategory::Notes,
        job_id,
    )
    .await?;

    notes_repo::create_staged_attachment(
        pool,
        note_id,
        &processed.relative_path,
        &processed.thumb_path,
        &processed.sha256_hash,
    )
    .await
}

pub async fn upload_image_path(
    pool: &SqlitePool,
    app: AppHandle,
    source_path: String,
    note_id: Option<&str>,
    job_id: Option<String>,
) -> Result<NoteAttachmentDto, String> {
    let data_dir = app_data_root(&app)?;
    upload_image_path_in_dir(
        pool,
        Some(app),
        data_dir,
        PathBuf::from(source_path),
        note_id,
        job_id,
    )
    .await
}

pub async fn soft_delete(pool: &SqlitePool, id: &str) -> Result<bool, String> {
    let deleted = notes_repo::soft_delete(pool, id).await?;
    if deleted {
        let _ = search_repo::delete_index_entry(pool, id).await?;
        tombstones_repo::record_tombstone(pool, "notes", id, &now_iso()).await?;
    }
    Ok(deleted)
}

pub async fn restore(pool: &SqlitePool, id: &str) -> Result<Option<NoteDetailDto>, String> {
    let restored = notes_repo::restore(pool, id).await?;
    if let Some(note) = &restored {
        tombstones_repo::clear_tombstone(pool, "notes", &note.id).await?;
        reindex_note(pool, note).await?;
    }
    Ok(restored)
}

pub async fn hard_delete_in_dir(
    pool: &SqlitePool,
    data_dir: Option<&Path>,
    id: &str,
) -> Result<bool, String> {
    let (deleted, paths) = notes_repo::hard_delete(pool, id).await?;
    if deleted {
        let _ = search_repo::delete_index_entry(pool, id).await?;
        tombstones_repo::record_tombstone(pool, "notes", id, &now_iso()).await?;
        attachment_cleanup::cleanup_note_attachment_paths_if_orphan(pool, data_dir, &paths).await?;
    }
    Ok(deleted)
}

pub async fn hard_delete(pool: &SqlitePool, app: &AppHandle, id: &str) -> Result<bool, String> {
    let dir = app_data_root(app)?;
    hard_delete_in_dir(pool, Some(&dir), id).await
}

pub async fn list_trash(pool: &SqlitePool) -> Result<Vec<NoteSummaryDto>, String> {
    notes_repo::list_trash(pool).await
}

pub async fn empty_trash_in_dir(
    pool: &SqlitePool,
    data_dir: Option<&Path>,
) -> Result<u64, String> {
    let (removed_ids, paths) = notes_repo::empty_trash(pool).await?;
    let now = now_iso();
    for id in &removed_ids {
        let _ = search_repo::delete_index_entry(pool, id).await?;
    }
    tombstones_repo::record_tombstones_batch(pool, "notes", &removed_ids, &now).await?;
    attachment_cleanup::cleanup_note_attachment_paths_if_orphan(pool, data_dir, &paths).await?;
    Ok(removed_ids.len() as u64)
}

pub async fn empty_trash(pool: &SqlitePool, app: &AppHandle) -> Result<u64, String> {
    let dir = app_data_root(app)?;
    empty_trash_in_dir(pool, Some(&dir)).await
}

pub async fn reindex_note(pool: &SqlitePool, note: &NoteDetailDto) -> Result<(), String> {
    if note.deleted_at.is_some() {
        let _ = search_repo::delete_index_entry(pool, &note.id).await?;
        return Ok(());
    }

    let mut tag_parts = Vec::new();
    let mut previews = Vec::new();
    for (idx, tag) in note.tags.iter().enumerate() {
        tag_parts.push(tag.name_es.clone());
        if let Some(en) = &tag.name_en {
            tag_parts.push(en.clone());
        }
        if let Some(jp) = &tag.name_jp {
            tag_parts.push(jp.clone());
        }
        if let Some(romaji) = &tag.name_romaji {
            tag_parts.push(romaji.clone());
        }
        if let Some(aliases) = &tag.aliases_text {
            tag_parts.push(aliases.clone());
        }
        if idx < 4 {
            previews.push(json!({
                "id": tag.id,
                "name": tag.name_es,
                "color": tag.color
            }));
        }
    }

    let joined_tags = tag_parts.join(" ");
    let searchable = build_searchable_text(&[
        Some(note.title.as_str()),
        Some(note.content.as_str()),
        note.topic_name.as_deref(),
        note.subtopic_name.as_deref(),
        Some(joined_tags.as_str()),
    ]);

    let first_thumb = note
        .attachments
        .first()
        .map(|a| a.thumb_path.clone())
        .unwrap_or_default();

    search_repo::upsert_index_entry(
        pool,
        &SearchIndexEntry {
            entity_type: "note".into(),
            entity_id: note.id.clone(),
            module: "notes".into(),
            title_display: note.title.clone(),
            thumb_path: first_thumb,
            tags_preview: Value::Array(previews).to_string(),
            searchable_text: searchable,
        },
    )
    .await
}

pub async fn reindex_notes_for_tag(pool: &SqlitePool, tag_id: &str) -> Result<(), String> {
    let ids: Vec<(String,)> = sqlx::query_as(
        r#"
        SELECT n.id
        FROM notes n
        INNER JOIN note_tags nt ON nt.note_id = n.id
        WHERE nt.tag_id = ?1 AND n.deleted_at IS NULL
        "#,
    )
    .bind(tag_id)
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error buscando notas para tag '{}': {}", tag_id, e))?;

    for (note_id,) in ids {
        if let Some(note) = notes_repo::get_by_id(pool, &note_id).await? {
            reindex_note(pool, &note).await?;
        }
    }
    Ok(())
}
