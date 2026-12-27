use std::collections::HashSet;

use sqlx::SqlitePool;

use crate::domain::common::{new_id, now_iso};
use crate::domain::notes::{NoteAttachmentDto, NoteDetailDto, SaveNoteInput};
use crate::infrastructure::repositories::notes_repo::queries::get_by_id;
use crate::infrastructure::repositories::notes_repo::tree::ensure_default_subtopic_tx;

pub async fn create_staged_attachment(
    pool: &SqlitePool,
    note_id: Option<&str>,
    file_path: &str,
    thumb_path: &str,
    sha256: &str,
) -> Result<NoteAttachmentDto, String> {
    let id = new_id();
    let created_at = now_iso();
    let clean_note_id = note_id
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);

    sqlx::query(
        r#"
        INSERT INTO note_attachments (id, note_id, file_path, thumb_path, sha256, created_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6)
        "#,
    )
    .bind(&id)
    .bind(&clean_note_id)
    .bind(file_path)
    .bind(thumb_path)
    .bind(sha256)
    .bind(&created_at)
    .execute(pool)
    .await
    .map_err(|e| format!("Error registrando adjunto de nota: {}", e))?;

    Ok(NoteAttachmentDto {
        id,
        note_id: clean_note_id,
        file_path: file_path.to_string(),
        thumb_path: thumb_path.to_string(),
        created_at,
    })
}

/// Saves (inserts or updates) a note with flexible placement (`subtopic_id` -> `topic_id` default -> `NULL`),
/// syncs `note_tags` and `note_attachments`, and returns `(saved_note, detached_file_paths)` for orphan cleanup.
pub async fn save_note(
    pool: &SqlitePool,
    input: &SaveNoteInput,
    resolved_title: &str,
) -> Result<(NoteDetailDto, Vec<(String, String)>), String> {
    let now = now_iso();
    let is_fav = if input.is_favorite { 1_i64 } else { 0_i64 };

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Error iniciando transacción de nota: {}", e))?;

    // Flexible location resolution
    let resolved_subtopic_id: Option<String> = match (
        input.subtopic_id.as_deref().map(str::trim).filter(|s| !s.is_empty()),
        input.topic_id.as_deref().map(str::trim).filter(|s| !s.is_empty()),
    ) {
        (Some(sid), _) => {
            let exists: Option<(i64,)> = sqlx::query_as(
                "SELECT 1 FROM note_subtopics WHERE id = ?1 AND deleted_at IS NULL",
            )
            .bind(sid)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;
            if exists.is_none() {
                return Err(format!("Subtema '{}' no encontrado.", sid));
            }
            Some(sid.to_string())
        }
        (None, Some(tid)) => {
            let exists: Option<(i64,)> =
                sqlx::query_as("SELECT 1 FROM note_topics WHERE id = ?1 AND deleted_at IS NULL")
                    .bind(tid)
                    .fetch_optional(&mut *tx)
                    .await
                    .map_err(|e| e.to_string())?;
            if exists.is_none() {
                return Err(format!("Tema '{}' no encontrado.", tid));
            }
            Some(ensure_default_subtopic_tx(&mut tx, tid).await?)
        }
        (None, None) => None,
    };

    let note_id = match input.id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(existing_id) => {
            let res = sqlx::query(
                r#"
                UPDATE notes
                SET subtopic_id = ?1, title = ?2, content = ?3, is_favorite = ?4, updated_at = ?5
                WHERE id = ?6
                "#,
            )
            .bind(&resolved_subtopic_id)
            .bind(resolved_title)
            .bind(&input.content)
            .bind(is_fav)
            .bind(&now)
            .bind(existing_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Error actualizando nota '{}': {}", existing_id, e))?;

            if res.rows_affected() == 0 {
                return Err(format!("Nota '{}' no encontrada.", existing_id));
            }
            existing_id.to_string()
        }
        None => {
            let id = new_id();
            sqlx::query(
                r#"
                INSERT INTO notes (
                    id, subtopic_id, title, content, is_favorite, created_at, updated_at, deleted_at
                )
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL)
                "#,
            )
            .bind(&id)
            .bind(&resolved_subtopic_id)
            .bind(resolved_title)
            .bind(&input.content)
            .bind(is_fav)
            .bind(&now)
            .bind(&now)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Error creando nota '{}': {}", resolved_title, e))?;
            id
        }
    };

    // Sync tags
    sqlx::query("DELETE FROM note_tags WHERE note_id = ?1")
        .bind(&note_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Error limpiando tags de la nota: {}", e))?;

    let mut seen_tags = HashSet::new();
    for raw_tag_id in &input.tag_ids {
        let tid = raw_tag_id.trim();
        if tid.is_empty() || !seen_tags.insert(tid.to_string()) {
            continue;
        }
        sqlx::query("INSERT OR IGNORE INTO note_tags (note_id, tag_id) VALUES (?1, ?2)")
            .bind(&note_id)
            .bind(tid)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Error asociando tag '{}' a la nota: {}", tid, e))?;
    }

    // Sync attachments: keep those in `attachment_ids`, delete removed ones
    let desired_atts: HashSet<String> = input
        .attachment_ids
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    let prev_atts: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT id, file_path, thumb_path FROM note_attachments WHERE note_id = ?1",
    )
    .bind(&note_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| format!("Error leyendo adjuntos previos de nota: {}", e))?;

    let mut detached_paths = Vec::new();
    for (att_id, fp, tp) in prev_atts {
        if !desired_atts.contains(&att_id) {
            sqlx::query("DELETE FROM note_attachments WHERE id = ?1")
                .bind(&att_id)
                .execute(&mut *tx)
                .await
                .map_err(|e| format!("Error desvinculando adjunto '{}': {}", att_id, e))?;
            detached_paths.push((fp, tp));
        }
    }

    for att_id in &desired_atts {
        sqlx::query(
            "UPDATE note_attachments SET note_id = ?1 WHERE id = ?2 AND (note_id IS NULL OR note_id = ?1)",
        )
        .bind(&note_id)
        .bind(att_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Error vinculando adjunto '{}' a la nota: {}", att_id, e))?;
    }

    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando guardado de nota: {}", e))?;

    let saved = get_by_id(pool, &note_id)
        .await?
        .ok_or_else(|| "Error recuperando nota guardada.".to_string())?;
    Ok((saved, detached_paths))
}

pub async fn toggle_favorite(pool: &SqlitePool, id: &str) -> Result<Option<NoteDetailDto>, String> {
    let now = now_iso();
    let res = sqlx::query(
        r#"
        UPDATE notes
        SET is_favorite = CASE WHEN is_favorite = 1 THEN 0 ELSE 1 END,
            updated_at = ?1
        WHERE id = ?2 AND deleted_at IS NULL
        "#,
    )
    .bind(&now)
    .bind(id)
    .execute(pool)
    .await
    .map_err(|e| format!("Error cambiando favorito de nota '{}': {}", id, e))?;

    if res.rows_affected() == 0 {
        return Ok(None);
    }
    get_by_id(pool, id).await
}

pub async fn soft_delete(pool: &SqlitePool, id: &str) -> Result<bool, String> {
    let now = now_iso();
    let res = sqlx::query(
        "UPDATE notes SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
    )
    .bind(&now)
    .bind(id)
    .execute(pool)
    .await
    .map_err(|e| format!("Error enviando nota '{}' a papelera: {}", id, e))?;
    Ok(res.rows_affected() > 0)
}

/// Restores a trashed note AND automatically reactivates its parent subtopic/topic if soft-deleted.
pub async fn restore(pool: &SqlitePool, id: &str) -> Result<Option<NoteDetailDto>, String> {
    let now = now_iso();
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Error iniciando restauración de nota: {}", e))?;

    let sub_opt: Option<(Option<String>,)> =
        sqlx::query_as("SELECT subtopic_id FROM notes WHERE id = ?1 AND deleted_at IS NOT NULL")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;

    let Some((subtopic_id,)) = sub_opt else {
        return Ok(None);
    };

    if let Some(sid) = &subtopic_id {
        sqlx::query("UPDATE note_subtopics SET deleted_at = NULL, updated_at = ?1 WHERE id = ?2")
            .bind(&now)
            .bind(sid)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;
        sqlx::query(
            "UPDATE note_topics SET deleted_at = NULL, updated_at = ?1 WHERE id = (SELECT topic_id FROM note_subtopics WHERE id = ?2)",
        )
        .bind(&now)
        .bind(sid)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
    }

    sqlx::query("UPDATE notes SET deleted_at = NULL, updated_at = ?1 WHERE id = ?2")
        .bind(&now)
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Error restaurando nota '{}': {}", id, e))?;

    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando restauración de nota: {}", e))?;

    get_by_id(pool, id).await
}

/// Permanently deletes a note and returns `(deleted, attachment_paths)` for disk cleanup.
pub async fn hard_delete(
    pool: &SqlitePool,
    id: &str,
) -> Result<(bool, Vec<(String, String)>), String> {
    let paths: Vec<(String, String)> = sqlx::query_as(
        "SELECT file_path, thumb_path FROM note_attachments WHERE note_id = ?1",
    )
    .bind(id)
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error leyendo adjuntos antes de eliminar nota: {}", e))?;

    let res = sqlx::query("DELETE FROM notes WHERE id = ?1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| format!("Error eliminando definitivamente nota '{}': {}", id, e))?;

    Ok((res.rows_affected() > 0, paths))
}

/// Permanently deletes all trashed notes (and orphaned soft-deleted subtopics/topics).
/// Returns `(removed_note_ids, attachment_paths)`.
pub async fn empty_trash(
    pool: &SqlitePool,
) -> Result<(Vec<String>, Vec<(String, String)>), String> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Error iniciando vaciado de papelera de notas: {}", e))?;

    let ids: Vec<String> = sqlx::query_as::<_, (String,)>(
        "SELECT id FROM notes WHERE deleted_at IS NOT NULL",
    )
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| format!("Error consultando notas en papelera: {}", e))?
    .into_iter()
    .map(|(id,)| id)
    .collect();

    let paths: Vec<(String, String)> = sqlx::query_as(
        r#"
        SELECT na.file_path, na.thumb_path
        FROM note_attachments na
        INNER JOIN notes n ON n.id = na.note_id
        WHERE n.deleted_at IS NOT NULL
        "#,
    )
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| format!("Error consultando adjuntos en papelera de notas: {}", e))?;

    sqlx::query("DELETE FROM notes WHERE deleted_at IS NOT NULL")
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Error vaciando notas en papelera: {}", e))?;

    sqlx::query(
        "DELETE FROM note_subtopics WHERE deleted_at IS NOT NULL AND id NOT IN (SELECT subtopic_id FROM notes WHERE subtopic_id IS NOT NULL)",
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error limpiando subtemas eliminados: {}", e))?;

    sqlx::query(
        "DELETE FROM note_topics WHERE deleted_at IS NOT NULL AND id NOT IN (SELECT topic_id FROM note_subtopics)",
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error limpiando temas eliminados: {}", e))?;

    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando vaciado de papelera de notas: {}", e))?;

    Ok((ids, paths))
}
