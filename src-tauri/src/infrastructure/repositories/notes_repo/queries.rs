use std::collections::HashMap;

use sqlx::{QueryBuilder, Sqlite, SqlitePool};

use crate::domain::common::PageRequest;
use crate::domain::core::Tag;
use crate::domain::notes::{
    build_note_excerpt, NoteAttachmentDto, NoteDetailDto, NoteFilterQuery, NoteSummaryDto,
    PaginatedNotesDto,
};
use crate::infrastructure::db::text_normalizer::normalize_for_search;
use crate::infrastructure::repositories::search_repo::{
    build_fts5_expression, escape_like_pattern,
};

#[derive(sqlx::FromRow)]
struct NoteRow {
    id: String,
    topic_id: Option<String>,
    topic_name: Option<String>,
    topic_color: Option<String>,
    subtopic_id: Option<String>,
    subtopic_name: Option<String>,
    subtopic_is_default: Option<i64>,
    title: String,
    content: String,
    is_favorite: i64,
    attachments_count: i64,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

#[derive(sqlx::FromRow)]
struct NoteTagRow {
    note_id: String,
    id: String,
    color: String,
    name_es: String,
    name_en: Option<String>,
    name_jp: Option<String>,
    name_romaji: Option<String>,
    aliases_text: Option<String>,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

#[derive(sqlx::FromRow)]
struct AttachmentRow {
    id: String,
    note_id: Option<String>,
    file_path: String,
    thumb_path: String,
    created_at: String,
}

async fn load_tags_for_notes(
    pool: &SqlitePool,
    note_ids: &[String],
) -> Result<HashMap<String, Vec<Tag>>, String> {
    if note_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        r#"
        SELECT nt.note_id, t.id, t.color, t.name_es, t.name_en, t.name_jp,
               t.name_romaji, t.aliases_text, t.created_at, t.updated_at, t.deleted_at
        FROM note_tags nt
        INNER JOIN tags t ON t.id = nt.tag_id AND t.deleted_at IS NULL
        WHERE nt.note_id IN (
        "#,
    );
    let mut sep = qb.separated(", ");
    for id in note_ids {
        sep.push_bind(id);
    }
    sep.push_unseparated(") ORDER BY t.name_es COLLATE NOCASE ASC");

    let rows = qb
        .build_query_as::<NoteTagRow>()
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error cargando tags de notas: {}", e))?;

    let mut map: HashMap<String, Vec<Tag>> = HashMap::new();
    for r in rows {
        map.entry(r.note_id).or_default().push(Tag {
            id: r.id,
            color: r.color,
            name_es: r.name_es,
            name_en: r.name_en,
            name_jp: r.name_jp,
            name_romaji: r.name_romaji,
            aliases_text: r.aliases_text,
            created_at: r.created_at,
            updated_at: r.updated_at,
            deleted_at: r.deleted_at,
        });
    }
    Ok(map)
}

async fn load_attachments_for_note(
    pool: &SqlitePool,
    note_id: &str,
) -> Result<Vec<NoteAttachmentDto>, String> {
    let rows = sqlx::query_as::<_, AttachmentRow>(
        r#"
        SELECT id, note_id, file_path, thumb_path, created_at
        FROM note_attachments
        WHERE note_id = ?1
        ORDER BY created_at ASC
        "#,
    )
    .bind(note_id)
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error cargando adjuntos de la nota '{}': {}", note_id, e))?;

    Ok(rows
        .into_iter()
        .map(|r| NoteAttachmentDto {
            id: r.id,
            note_id: r.note_id,
            file_path: r.file_path,
            thumb_path: r.thumb_path,
            created_at: r.created_at,
        })
        .collect())
}

fn map_summary(r: NoteRow, tags: Vec<Tag>) -> NoteSummaryDto {
    let is_direct = r.subtopic_is_default.unwrap_or(0) != 0;
    let subtopic_name = if is_direct { None } else { r.subtopic_name };
    NoteSummaryDto {
        id: r.id,
        topic_id: r.topic_id,
        topic_name: r.topic_name,
        topic_color: r.topic_color,
        subtopic_id: r.subtopic_id,
        subtopic_name,
        is_direct_in_topic: is_direct,
        title: r.title,
        excerpt: build_note_excerpt(&r.content, 180),
        is_favorite: r.is_favorite != 0,
        attachments_count: r.attachments_count,
        tags,
        created_at: r.created_at,
        updated_at: r.updated_at,
        deleted_at: r.deleted_at,
    }
}

pub async fn get_by_id(pool: &SqlitePool, id: &str) -> Result<Option<NoteDetailDto>, String> {
    let row = sqlx::query_as::<_, NoteRow>(
        r#"
        SELECT n.id,
               t.id AS topic_id, t.name AS topic_name, t.color AS topic_color,
               n.subtopic_id, s.name AS subtopic_name, s.is_system_default AS subtopic_is_default,
               n.title, n.content, n.is_favorite,
               (SELECT COUNT(*) FROM note_attachments na WHERE na.note_id = n.id) AS attachments_count,
               n.created_at, n.updated_at, n.deleted_at
        FROM notes n
        LEFT JOIN note_subtopics s ON s.id = n.subtopic_id
        LEFT JOIN note_topics t ON t.id = s.topic_id
        WHERE n.id = ?1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .map_err(|e| format!("Error consultando nota '{}': {}", id, e))?;

    let Some(r) = row else {
        return Ok(None);
    };

    let mut tags_map = load_tags_for_notes(pool, std::slice::from_ref(&r.id)).await?;
    let tags = tags_map.remove(&r.id).unwrap_or_default();
    let attachments = load_attachments_for_note(pool, &r.id).await?;
    let is_direct = r.subtopic_is_default.unwrap_or(0) != 0;
    let subtopic_name = if is_direct { None } else { r.subtopic_name };

    Ok(Some(NoteDetailDto {
        id: r.id,
        topic_id: r.topic_id,
        topic_name: r.topic_name,
        topic_color: r.topic_color,
        subtopic_id: r.subtopic_id,
        subtopic_name,
        is_direct_in_topic: is_direct,
        title: r.title,
        content: r.content,
        is_favorite: r.is_favorite != 0,
        attachments,
        tags,
        created_at: r.created_at,
        updated_at: r.updated_at,
        deleted_at: r.deleted_at,
    }))
}

fn push_filters<'a>(qb: &mut QueryBuilder<'a, Sqlite>, query: &'a NoteFilterQuery) {
    qb.push(" WHERE n.deleted_at IS NULL");

    if query.uncategorized_only {
        qb.push(" AND n.subtopic_id IS NULL");
    } else if let Some(sid) = query
        .subtopic_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        qb.push(" AND n.subtopic_id = ");
        qb.push_bind(sid.to_string());
    } else if let Some(tid) = query
        .topic_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        qb.push(" AND s.topic_id = ");
        qb.push_bind(tid.to_string());
        if query.direct_only {
            qb.push(" AND s.is_system_default = 1");
        }
    }

    if let Some(tag_id) = query
        .tag_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        qb.push(
            " AND EXISTS (SELECT 1 FROM note_tags nt INNER JOIN tags tg ON tg.id = nt.tag_id AND tg.deleted_at IS NULL WHERE nt.note_id = n.id AND nt.tag_id = ",
        );
        qb.push_bind(tag_id.to_string());
        qb.push(")");
    }

    if query.favorites_only {
        qb.push(" AND n.is_favorite = 1");
    }

    if let Some(raw_search) = query
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let normalized = normalize_for_search(raw_search);
        if !normalized.is_empty() {
            qb.push(" AND n.id IN (SELECT entity_id FROM search_index WHERE module = 'notes' AND ");
            if let Some(fts_expr) = build_fts5_expression(&normalized) {
                qb.push("search_index MATCH ");
                qb.push_bind(fts_expr);
            } else {
                let tokens: Vec<String> = normalized
                    .split_whitespace()
                    .map(escape_like_pattern)
                    .collect();
                for (idx, pattern) in tokens.into_iter().enumerate() {
                    if idx > 0 {
                        qb.push(" AND ");
                    }
                    qb.push("searchable_text LIKE ");
                    qb.push_bind(pattern);
                    qb.push(r" ESCAPE '\'");
                }
            }
            qb.push(")");
        }
    }
}

pub async fn list_paginated(
    pool: &SqlitePool,
    query: &NoteFilterQuery,
) -> Result<PaginatedNotesDto, String> {
    let (page, page_size, offset) = PageRequest {
        page: query.page,
        page_size: query.page_size,
    }
    .normalized();

    let mut count_qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        "SELECT COUNT(*) FROM notes n LEFT JOIN note_subtopics s ON s.id = n.subtopic_id",
    );
    push_filters(&mut count_qb, query);
    let (total,): (i64,) = count_qb
        .build_query_as()
        .fetch_one(pool)
        .await
        .map_err(|e| format!("Error contando notas: {}", e))?;

    if total <= 0 {
        return Ok(PaginatedNotesDto::new(Vec::new(), 0, page, page_size));
    }

    let mut data_qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        r#"
        SELECT n.id,
               t.id AS topic_id, t.name AS topic_name, t.color AS topic_color,
               n.subtopic_id, s.name AS subtopic_name, s.is_system_default AS subtopic_is_default,
               n.title, n.content, n.is_favorite,
               (SELECT COUNT(*) FROM note_attachments na WHERE na.note_id = n.id) AS attachments_count,
               n.created_at, n.updated_at, n.deleted_at
        FROM notes n
        LEFT JOIN note_subtopics s ON s.id = n.subtopic_id
        LEFT JOIN note_topics t ON t.id = s.topic_id
        "#,
    );
    push_filters(&mut data_qb, query);

    match query.sort_by.as_deref().map(str::trim) {
        Some("title_asc") => data_qb.push(" ORDER BY n.title COLLATE NOCASE ASC, n.updated_at DESC"),
        Some("favorites_first") => {
            data_qb.push(" ORDER BY n.is_favorite DESC, n.updated_at DESC")
        }
        _ => data_qb.push(" ORDER BY n.updated_at DESC, n.title COLLATE NOCASE ASC"),
    };

    data_qb.push(" LIMIT ");
    data_qb.push_bind(page_size as i64);
    data_qb.push(" OFFSET ");
    data_qb.push_bind(offset as i64);

    let rows = data_qb
        .build_query_as::<NoteRow>()
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error listando notas: {}", e))?;

    let ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
    let mut tags_map = load_tags_for_notes(pool, &ids).await?;
    let items = rows
        .into_iter()
        .map(|r| {
            let tags = tags_map.remove(&r.id).unwrap_or_default();
            map_summary(r, tags)
        })
        .collect();

    Ok(PaginatedNotesDto::new(items, total, page, page_size))
}

pub async fn list_trash(pool: &SqlitePool) -> Result<Vec<NoteSummaryDto>, String> {
    let rows = sqlx::query_as::<_, NoteRow>(
        r#"
        SELECT n.id,
               t.id AS topic_id, t.name AS topic_name, t.color AS topic_color,
               n.subtopic_id, s.name AS subtopic_name, s.is_system_default AS subtopic_is_default,
               n.title, n.content, n.is_favorite,
               (SELECT COUNT(*) FROM note_attachments na WHERE na.note_id = n.id) AS attachments_count,
               n.created_at, n.updated_at, n.deleted_at
        FROM notes n
        LEFT JOIN note_subtopics s ON s.id = n.subtopic_id
        LEFT JOIN note_topics t ON t.id = s.topic_id
        WHERE n.deleted_at IS NOT NULL
        ORDER BY n.deleted_at DESC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error listando papelera de notas: {}", e))?;

    let ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
    let mut tags_map = load_tags_for_notes(pool, &ids).await?;
    Ok(rows
        .into_iter()
        .map(|r| {
            let tags = tags_map.remove(&r.id).unwrap_or_default();
            map_summary(r, tags)
        })
        .collect())
}
