use std::collections::HashMap;

use sqlx::{FromRow, QueryBuilder, Sqlite, SqlitePool};

use crate::domain::common::{PageRequest, PageResponse};
use crate::domain::tech::{
    TechGalleryItem, TechListQuery, TechSnippetBlockDto, TechSnippetDto,
};
use crate::infrastructure::db::text_normalizer::normalize_for_search;
use crate::infrastructure::repositories::search_repo::{build_fts5_expression, escape_like_pattern};

#[derive(Debug, FromRow)]
struct TechSnippetJoinedRow {
    id: String,
    subtitle_id: String,
    subtitle_name: String,
    subtitle_is_primary: bool,
    subtitle_is_default: bool,
    category_id: String,
    category_name: String,
    category_color: String,
    category_is_default: bool,
    title_id: String,
    title_name: String,
    title: String,
    description: Option<String>,
    is_favorite: bool,
    attachment_id: Option<String>,
    cover_path: Option<String>,
    cover_thumb_path: Option<String>,
    position: i64,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

const TECH_SNIPPET_SELECT_JOIN: &str = r#"
    SELECT s.id, s.subtitle_id,
           CASE WHEN sub.is_system_default = 1 THEN '' ELSE sub.name END AS subtitle_name,
           sub.is_primary AS subtitle_is_primary,
           sub.is_system_default AS subtitle_is_default,
           sub.category_id AS category_id,
           CASE WHEN c.is_system_default = 1 THEN '' ELSE c.name END AS category_name,
           c.color AS category_color,
           c.is_system_default AS category_is_default,
           c.title_id AS title_id,
           t.name AS title_name,
           s.title, s.description, s.is_favorite, s.attachment_id,
           a.relative_path AS cover_path,
           a.thumb_path AS cover_thumb_path,
           s.position, s.created_at, s.updated_at, s.deleted_at
    FROM tech_snippets s
    INNER JOIN tech_subtitles sub ON sub.id = s.subtitle_id
    INNER JOIN tech_categories c ON c.id = sub.category_id
    INNER JOIN tech_titles t ON t.id = c.title_id
    LEFT JOIN attachments a ON a.id = s.attachment_id
"#;

async fn hydrate_snippets(
    pool: &SqlitePool,
    rows: Vec<TechSnippetJoinedRow>,
) -> Result<Vec<TechSnippetDto>, String> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }

    let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        "SELECT id, snippet_id, block_type, title, language, content, is_collapsed, position FROM tech_snippet_blocks WHERE snippet_id IN (",
    );
    let mut sep = qb.separated(", ");
    for row in &rows {
        sep.push_bind(&row.id);
    }
    sep.push_unseparated(") ORDER BY position ASC, id ASC");

    let all_blocks = qb
        .build_query_as::<TechSnippetBlockDto>()
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error cargando bloques de snippets Tech: {}", e))?;

    let mut blocks_by_snippet: HashMap<String, Vec<TechSnippetBlockDto>> = HashMap::new();
    for blk in all_blocks {
        blocks_by_snippet
            .entry(blk.snippet_id.clone())
            .or_default()
            .push(blk);
    }

    Ok(rows
        .into_iter()
        .map(|row| TechSnippetDto {
            blocks: blocks_by_snippet.remove(&row.id).unwrap_or_default(),
            id: row.id,
            subtitle_id: row.subtitle_id,
            subtitle_name: row.subtitle_name,
            subtitle_is_primary: row.subtitle_is_primary,
            subtitle_is_default: row.subtitle_is_default,
            category_id: row.category_id,
            category_name: row.category_name,
            category_color: row.category_color,
            category_is_default: row.category_is_default,
            title_id: row.title_id,
            title_name: row.title_name,
            title: row.title,
            description: row.description,
            is_favorite: row.is_favorite,
            attachment_id: row.attachment_id,
            cover_path: row.cover_path,
            cover_thumb_path: row.cover_thumb_path,
            position: row.position,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
        })
        .collect())
}

pub async fn get_snippet_by_id(
    pool: &SqlitePool,
    id: &str,
) -> Result<Option<TechSnippetDto>, String> {
    let sql = format!("{} WHERE s.id = ?1", TECH_SNIPPET_SELECT_JOIN);
    let row = sqlx::query_as::<_, TechSnippetJoinedRow>(&sql)
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(|e| format!("Error obteniendo snippet Tech '{}': {}", id, e))?;

    match row {
        Some(r) => Ok(hydrate_snippets(pool, vec![r]).await?.into_iter().next()),
        None => Ok(None),
    }
}

pub async fn list_trash_snippets(pool: &SqlitePool) -> Result<Vec<TechSnippetDto>, String> {
    let sql = format!(
        "{} WHERE s.deleted_at IS NOT NULL ORDER BY s.deleted_at DESC",
        TECH_SNIPPET_SELECT_JOIN
    );
    let rows = sqlx::query_as::<_, TechSnippetJoinedRow>(&sql)
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error listando papelera Tech: {}", e))?;
    hydrate_snippets(pool, rows).await
}

pub async fn list_gallery_items(pool: &SqlitePool) -> Result<Vec<TechGalleryItem>, String> {
    sqlx::query_as::<_, TechGalleryItem>(
        r#"
        SELECT s.id AS snippet_id, s.title AS snippet_title, s.description,
               s.subtitle_id,
               CASE WHEN sub.is_system_default = 1 THEN '' ELSE sub.name END AS subtitle_name,
               CASE WHEN c.is_system_default = 1 THEN '' ELSE c.name END AS category_name,
               c.color AS category_color,
               t.name AS title_name,
               a.relative_path AS cover_path, a.thumb_path AS thumb_path
        FROM tech_snippets s
        INNER JOIN tech_subtitles sub ON sub.id = s.subtitle_id AND sub.deleted_at IS NULL
        INNER JOIN tech_categories c ON c.id = sub.category_id AND c.deleted_at IS NULL
        INNER JOIN tech_titles t ON t.id = c.title_id AND t.deleted_at IS NULL
        INNER JOIN attachments a ON a.id = s.attachment_id
        WHERE s.deleted_at IS NULL AND s.attachment_id IS NOT NULL
        ORDER BY s.updated_at DESC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error cargando Galería Tech: {}", e))
}

fn order_clause_for(sort_by: &str) -> &'static str {
    match sort_by {
        "position_asc" => " ORDER BY t.position ASC, c.position ASC, sub.position ASC, s.position ASC, s.title COLLATE NOCASE ASC",
        "title_asc" => " ORDER BY s.title COLLATE NOCASE ASC, s.updated_at DESC",
        "title_desc" => " ORDER BY s.title COLLATE NOCASE DESC, s.updated_at DESC",
        "favorites_first" => " ORDER BY s.is_favorite DESC, s.updated_at DESC",
        _ => " ORDER BY s.updated_at DESC, s.id DESC",
    }
}

fn push_tech_filters<'a>(qb: &mut QueryBuilder<'a, Sqlite>, query: &'a TechListQuery) {
    qb.push(" WHERE s.deleted_at IS NULL AND sub.deleted_at IS NULL AND c.deleted_at IS NULL AND t.deleted_at IS NULL");

    if let Some(title_id) = query.title_id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND c.title_id = ");
        qb.push_bind(title_id.to_string());
    }
    if let Some(cat_id) = query.category_id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND sub.category_id = ");
        qb.push_bind(cat_id.to_string());
    }
    if let Some(sub_id) = query.subtitle_id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND s.subtitle_id = ");
        qb.push_bind(sub_id.to_string());
    }
    if query.only_favorites {
        qb.push(" AND s.is_favorite = 1");
    }
    if let Some(raw_search) = query.search.as_deref() {
        let normalized = normalize_for_search(raw_search);
        if !normalized.is_empty() {
            qb.push(" AND s.id IN (SELECT entity_id FROM search_index WHERE module = 'tech' AND ");
            if let Some(fts_expr) = build_fts5_expression(&normalized) {
                qb.push("search_index MATCH ");
                qb.push_bind(fts_expr);
            } else {
                for (idx, token) in normalized.split_whitespace().enumerate() {
                    if idx > 0 {
                        qb.push(" AND ");
                    }
                    qb.push("searchable_text LIKE ");
                    qb.push_bind(escape_like_pattern(token));
                    qb.push(r" ESCAPE '\'");
                }
            }
            qb.push(")");
        }
    }
}

pub async fn list_snippets_paginated(
    pool: &SqlitePool,
    query: &TechListQuery,
) -> Result<PageResponse<TechSnippetDto>, String> {
    let (page, page_size, offset) = PageRequest {
        page: query.page,
        page_size: query.page_size,
    }
    .normalized();

    let mut count_qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        r#"
        SELECT COUNT(*)
        FROM tech_snippets s
        INNER JOIN tech_subtitles sub ON sub.id = s.subtitle_id
        INNER JOIN tech_categories c ON c.id = sub.category_id
        INNER JOIN tech_titles t ON t.id = c.title_id
        "#,
    );
    push_tech_filters(&mut count_qb, query);
    let (total_i64,): (i64,) = count_qb
        .build_query_as()
        .fetch_one(pool)
        .await
        .map_err(|e| format!("Error contando snippets Tech: {}", e))?;

    let total = total_i64.max(0) as u64;
    if total == 0 {
        return Ok(PageResponse::new(Vec::new(), 0, page, page_size));
    }

    let mut data_qb: QueryBuilder<Sqlite> = QueryBuilder::new(TECH_SNIPPET_SELECT_JOIN);
    push_tech_filters(&mut data_qb, query);
    data_qb.push(order_clause_for(&query.sort_by));
    data_qb.push(" LIMIT ");
    data_qb.push_bind(page_size as i64);
    data_qb.push(" OFFSET ");
    data_qb.push_bind(offset as i64);

    let rows = data_qb
        .build_query_as::<TechSnippetJoinedRow>()
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error listando snippets Tech: {}", e))?;

    Ok(PageResponse::new(hydrate_snippets(pool, rows).await?, total, page, page_size))
}
