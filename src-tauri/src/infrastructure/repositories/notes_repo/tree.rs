use std::collections::HashMap;

use sqlx::{SqliteConnection, SqlitePool};

use crate::domain::common::{new_id, now_iso};
use crate::domain::notes::{
    NoteSubtopicDto, NoteTopicTreeDto, NotesTreeResponseDto, SaveNoteSubtopicInput,
    SaveNoteTopicInput, SYSTEM_DIRECT_SUBTOPIC_NAME,
};

#[derive(sqlx::FromRow)]
struct TopicRow {
    id: String,
    name: String,
    color: Option<String>,
    sort_order: i64,
}

#[derive(sqlx::FromRow)]
struct SubtopicRow {
    id: String,
    topic_id: String,
    name: String,
    is_system_default: i64,
    sort_order: i64,
    active_count: i64,
}

pub async fn ensure_default_subtopic_tx(
    conn: &mut SqliteConnection,
    topic_id: &str,
) -> Result<String, String> {
    let existing: Option<(String, Option<String>)> = sqlx::query_as(
        "SELECT id, deleted_at FROM note_subtopics WHERE topic_id = ?1 AND is_system_default = 1 LIMIT 1",
    )
    .bind(topic_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|e| format!("Error buscando subtema directo de tema '{}': {}", topic_id, e))?;

    if let Some((sub_id, deleted_at)) = existing {
        if deleted_at.is_some() {
            sqlx::query("UPDATE note_subtopics SET deleted_at = NULL, updated_at = ?1 WHERE id = ?2")
                .bind(now_iso())
                .bind(&sub_id)
                .execute(&mut *conn)
                .await
                .map_err(|e| format!("Error reactivando subtema directo: {}", e))?;
        }
        return Ok(sub_id);
    }

    let id = new_id();
    let now = now_iso();
    sqlx::query(
        r#"
        INSERT INTO note_subtopics (
            id, topic_id, name, is_system_default, sort_order, created_at, updated_at, deleted_at
        )
        VALUES (?1, ?2, ?3, 1, -1, ?4, ?5, NULL)
        "#,
    )
    .bind(&id)
    .bind(topic_id)
    .bind(SYSTEM_DIRECT_SUBTOPIC_NAME)
    .bind(&now)
    .bind(&now)
    .execute(&mut *conn)
    .await
    .map_err(|e| format!("Error creando subtema directo para tema '{}': {}", topic_id, e))?;

    Ok(id)
}

pub async fn get_tree(pool: &SqlitePool) -> Result<NotesTreeResponseDto, String> {
    let topic_rows = sqlx::query_as::<_, TopicRow>(
        r#"
        SELECT id, name, color, sort_order
        FROM note_topics
        WHERE deleted_at IS NULL
        ORDER BY sort_order ASC, name COLLATE NOCASE ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error listando temas de notas: {}", e))?;

    let sub_rows = sqlx::query_as::<_, SubtopicRow>(
        r#"
        SELECT s.id, s.topic_id, s.name, s.is_system_default, s.sort_order,
               COUNT(n.id) AS active_count
        FROM note_subtopics s
        LEFT JOIN notes n ON n.subtopic_id = s.id AND n.deleted_at IS NULL
        WHERE s.deleted_at IS NULL
        GROUP BY s.id
        ORDER BY s.sort_order ASC, s.name COLLATE NOCASE ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error listando subtemas de notas: {}", e))?;

    let mut default_sub_by_topic: HashMap<String, (String, i64)> = HashMap::new();
    let mut visible_subs_by_topic: HashMap<String, Vec<NoteSubtopicDto>> = HashMap::new();

    for s in sub_rows {
        if s.is_system_default != 0 {
            default_sub_by_topic.insert(s.topic_id, (s.id, s.active_count));
        } else {
            visible_subs_by_topic
                .entry(s.topic_id.clone())
                .or_default()
                .push(NoteSubtopicDto {
                    id: s.id,
                    topic_id: s.topic_id,
                    name: s.name,
                    is_system_default: false,
                    sort_order: s.sort_order,
                    active_count: s.active_count,
                });
        }
    }

    let mut topics = Vec::with_capacity(topic_rows.len());
    for t in topic_rows {
        let (default_subtopic_id, direct_count) = default_sub_by_topic
            .remove(&t.id)
            .map(|(id, cnt)| (Some(id), cnt))
            .unwrap_or((None, 0));
        let subtopics = visible_subs_by_topic.remove(&t.id).unwrap_or_default();
        let sub_sum: i64 = subtopics.iter().map(|s| s.active_count).sum();
        topics.push(NoteTopicTreeDto {
            id: t.id,
            name: t.name,
            color: t.color,
            sort_order: t.sort_order,
            default_subtopic_id,
            direct_count,
            total_count: direct_count + sub_sum,
            subtopics,
        });
    }

    let (total_active, uncategorized_count, trash_count): (i64, i64, i64) = sqlx::query_as(
        r#"
        SELECT
            COALESCE(SUM(CASE WHEN deleted_at IS NULL THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN deleted_at IS NULL AND subtopic_id IS NULL THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN deleted_at IS NOT NULL THEN 1 ELSE 0 END), 0)
        FROM notes
        "#,
    )
    .fetch_one(pool)
    .await
    .map_err(|e| format!("Error contando notas globales: {}", e))?;

    Ok(NotesTreeResponseDto {
        topics,
        total_active,
        uncategorized_count,
        trash_count,
    })
}

pub async fn save_topic(
    pool: &SqlitePool,
    input: &SaveNoteTopicInput,
) -> Result<NoteTopicTreeDto, String> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err("El nombre del tema no puede estar vacío.".into());
    }
    let color = input
        .color
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    let now = now_iso();

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Error iniciando transacción de tema: {}", e))?;

    let topic_id = match input.id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(existing_id) => {
            let res = sqlx::query(
                "UPDATE note_topics SET name = ?1, color = ?2, updated_at = ?3 WHERE id = ?4 AND deleted_at IS NULL",
            )
            .bind(name)
            .bind(&color)
            .bind(&now)
            .bind(existing_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Error actualizando tema '{}': {}", existing_id, e))?;
            if res.rows_affected() == 0 {
                return Err(format!("Tema '{}' no encontrado.", existing_id));
            }
            existing_id.to_string()
        }
        None => {
            let id = new_id();
            let (next_order,): (i64,) = sqlx::query_as(
                "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM note_topics WHERE deleted_at IS NULL",
            )
            .fetch_one(&mut *tx)
            .await
            .map_err(|e| format!("Error calculando orden de tema: {}", e))?;

            sqlx::query(
                r#"
                INSERT INTO note_topics (id, name, color, sort_order, created_at, updated_at, deleted_at)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL)
                "#,
            )
            .bind(&id)
            .bind(name)
            .bind(&color)
            .bind(next_order)
            .bind(&now)
            .bind(&now)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Error creando tema '{}': {}", name, e))?;

            let _ = ensure_default_subtopic_tx(&mut tx, &id).await?;
            id
        }
    };

    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando guardado de tema: {}", e))?;

    let tree = get_tree(pool).await?;
    tree.topics
        .into_iter()
        .find(|t| t.id == topic_id)
        .ok_or_else(|| "Error recuperando tema guardado.".into())
}

pub async fn save_subtopic(
    pool: &SqlitePool,
    input: &SaveNoteSubtopicInput,
) -> Result<NoteSubtopicDto, String> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err("El nombre del subtema no puede estar vacío.".into());
    }
    let topic_id = input.topic_id.trim();
    if topic_id.is_empty() {
        return Err("Debes seleccionar un tema padre para el subtema.".into());
    }

    let topic_exists: Option<(i64,)> =
        sqlx::query_as("SELECT 1 FROM note_topics WHERE id = ?1 AND deleted_at IS NULL")
            .bind(topic_id)
            .fetch_optional(pool)
            .await
            .map_err(|e| e.to_string())?;
    if topic_exists.is_none() {
        return Err(format!("Tema padre '{}' no encontrado.", topic_id));
    }

    let now = now_iso();
    let sub_id = match input.id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(existing_id) => {
            let res = sqlx::query(
                r#"
                UPDATE note_subtopics
                SET topic_id = ?1, name = ?2, updated_at = ?3
                WHERE id = ?4 AND deleted_at IS NULL AND is_system_default = 0
                "#,
            )
            .bind(topic_id)
            .bind(name)
            .bind(&now)
            .bind(existing_id)
            .execute(pool)
            .await
            .map_err(|e| format!("Error actualizando subtema '{}': {}", existing_id, e))?;
            if res.rows_affected() == 0 {
                return Err(format!("Subtema '{}' no encontrado.", existing_id));
            }
            existing_id.to_string()
        }
        None => {
            let id = new_id();
            let (next_order,): (i64,) = sqlx::query_as(
                "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM note_subtopics WHERE topic_id = ?1 AND is_system_default = 0 AND deleted_at IS NULL",
            )
            .bind(topic_id)
            .fetch_one(pool)
            .await
            .map_err(|e| format!("Error calculando orden de subtema: {}", e))?;

            sqlx::query(
                r#"
                INSERT INTO note_subtopics (
                    id, topic_id, name, is_system_default, sort_order, created_at, updated_at, deleted_at
                )
                VALUES (?1, ?2, ?3, 0, ?4, ?5, ?6, NULL)
                "#,
            )
            .bind(&id)
            .bind(topic_id)
            .bind(name)
            .bind(next_order)
            .bind(&now)
            .bind(&now)
            .execute(pool)
            .await
            .map_err(|e| format!("Error creando subtema '{}': {}", name, e))?;
            id
        }
    };

    let row = sqlx::query_as::<_, SubtopicRow>(
        r#"
        SELECT s.id, s.topic_id, s.name, s.is_system_default, s.sort_order,
               COUNT(n.id) AS active_count
        FROM note_subtopics s
        LEFT JOIN notes n ON n.subtopic_id = s.id AND n.deleted_at IS NULL
        WHERE s.id = ?1
        GROUP BY s.id
        "#,
    )
    .bind(&sub_id)
    .fetch_one(pool)
    .await
    .map_err(|e| format!("Error recuperando subtema guardado: {}", e))?;

    Ok(NoteSubtopicDto {
        id: row.id,
        topic_id: row.topic_id,
        name: row.name,
        is_system_default: row.is_system_default != 0,
        sort_order: row.sort_order,
        active_count: row.active_count,
    })
}

pub async fn list_active_note_ids_for_topic(
    pool: &SqlitePool,
    topic_id: &str,
) -> Result<Vec<String>, String> {
    let rows: Vec<(String,)> = sqlx::query_as(
        r#"
        SELECT n.id
        FROM notes n
        INNER JOIN note_subtopics s ON s.id = n.subtopic_id
        WHERE s.topic_id = ?1 AND n.deleted_at IS NULL
        "#,
    )
    .bind(topic_id)
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error consultando notas del tema '{}': {}", topic_id, e))?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}

pub async fn list_active_note_ids_for_subtopic(
    pool: &SqlitePool,
    subtopic_id: &str,
) -> Result<Vec<String>, String> {
    let rows: Vec<(String,)> =
        sqlx::query_as("SELECT id FROM notes WHERE subtopic_id = ?1 AND deleted_at IS NULL")
            .bind(subtopic_id)
            .fetch_all(pool)
            .await
            .map_err(|e| format!("Error consultando notas del subtema '{}': {}", subtopic_id, e))?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}

/// Soft-deletes a topic, all its subtopics, and cascades soft-delete to all its active notes.
pub async fn soft_delete_topic(pool: &SqlitePool, topic_id: &str) -> Result<Vec<String>, String> {
    let note_ids = list_active_note_ids_for_topic(pool, topic_id).await?;
    let now = now_iso();

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Error iniciando borrado de tema: {}", e))?;

    sqlx::query(
        r#"
        UPDATE notes
        SET deleted_at = ?1, updated_at = ?1
        WHERE subtopic_id IN (SELECT id FROM note_subtopics WHERE topic_id = ?2)
          AND deleted_at IS NULL
        "#,
    )
    .bind(&now)
    .bind(topic_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error enviando notas del tema a papelera: {}", e))?;

    sqlx::query(
        "UPDATE note_subtopics SET deleted_at = ?1, updated_at = ?1 WHERE topic_id = ?2 AND deleted_at IS NULL",
    )
    .bind(&now)
    .bind(topic_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error enviando subtemas a papelera: {}", e))?;

    sqlx::query(
        "UPDATE note_topics SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
    )
    .bind(&now)
    .bind(topic_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error enviando tema a papelera: {}", e))?;

    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando borrado de tema: {}", e))?;

    Ok(note_ids)
}

/// Soft-deletes a non-system subtopic and cascades soft-delete to all its active notes.
pub async fn soft_delete_subtopic(
    pool: &SqlitePool,
    subtopic_id: &str,
) -> Result<Vec<String>, String> {
    let check: Option<(i64,)> =
        sqlx::query_as("SELECT is_system_default FROM note_subtopics WHERE id = ?1")
            .bind(subtopic_id)
            .fetch_optional(pool)
            .await
            .map_err(|e| e.to_string())?;
    let Some((is_default,)) = check else {
        return Ok(Vec::new());
    };
    if is_default != 0 {
        return Err("No se puede eliminar directamente el subtema interno del tema.".into());
    }

    let note_ids = list_active_note_ids_for_subtopic(pool, subtopic_id).await?;
    let now = now_iso();

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Error iniciando borrado de subtema: {}", e))?;

    sqlx::query(
        "UPDATE notes SET deleted_at = ?1, updated_at = ?1 WHERE subtopic_id = ?2 AND deleted_at IS NULL",
    )
    .bind(&now)
    .bind(subtopic_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error enviando notas del subtema a papelera: {}", e))?;

    sqlx::query(
        "UPDATE note_subtopics SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
    )
    .bind(&now)
    .bind(subtopic_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error enviando subtema a papelera: {}", e))?;

    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando borrado de subtema: {}", e))?;

    Ok(note_ids)
}
