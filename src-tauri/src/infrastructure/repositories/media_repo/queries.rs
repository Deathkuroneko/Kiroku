use std::collections::HashMap;

use serde_json::Value;
use sqlx::{FromRow, QueryBuilder, Sqlite, SqlitePool};

use crate::domain::common::{PageRequest, PageResponse};
use crate::domain::media::{
    CustomField, ExternalLink, MediaCollectionNode, MediaItemDto, MediaListQuery, MediaTitleNode,
};
use crate::infrastructure::db::text_normalizer::normalize_for_search;
use crate::infrastructure::repositories::search_repo::{build_fts5_expression, escape_like_pattern};

#[derive(Debug, FromRow)]
struct MediaJoinedRow {
    id: String,
    collection_id: String,
    collection_name: String,
    collection_is_default: bool,
    title_id: String,
    title_name: String,
    subtype: String,
    title: String,
    alt_title_en: Option<String>,
    alt_title_jp: Option<String>,
    alt_title_romaji: Option<String>,
    status: String,
    release_year: Option<i64>,
    synopsis: Option<String>,
    notes: Option<String>,
    attachment_id: Option<String>,
    cover_path: Option<String>,
    cover_thumb_path: Option<String>,
    metadata_json: String,
    links_json: String,
    custom_fields_json: String,
    position: i64,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

const MEDIA_SELECT_JOIN: &str = r#"
    SELECT mi.id, mi.collection_id,
           CASE WHEN mc.is_system_default = 1 THEN '' ELSE mc.name END AS collection_name,
           mc.is_system_default AS collection_is_default,
           mc.title_id AS title_id,
           mt.name AS title_name,
           mi.subtype, mi.title, mi.alt_title_en, mi.alt_title_jp, mi.alt_title_romaji,
           mi.status, mi.release_year, mi.synopsis, mi.notes, mi.attachment_id,
           a.relative_path AS cover_path,
           a.thumb_path AS cover_thumb_path,
           mi.metadata_json, mi.links_json, mi.custom_fields_json,
           mi.position, mi.created_at, mi.updated_at, mi.deleted_at
    FROM media_items mi
    INNER JOIN media_collections mc ON mc.id = mi.collection_id
    INNER JOIN media_titles mt ON mt.id = mc.title_id
    LEFT JOIN attachments a ON a.id = mi.attachment_id
"#;

async fn hydrate_rows(
    pool: &SqlitePool,
    rows: Vec<MediaJoinedRow>,
) -> Result<Vec<MediaItemDto>, String> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }

    let mut tag_map: HashMap<String, Vec<String>> = HashMap::new();
    let pairs: Vec<(String, String)> = sqlx::query_as(
        r#"
        SELECT mit.item_id, mit.tag_id
        FROM media_item_tags mit
        INNER JOIN tags t ON t.id = mit.tag_id AND t.deleted_at IS NULL
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error cargando tags de Media: {}", e))?;

    for (item_id, tag_id) in pairs {
        tag_map.entry(item_id).or_default().push(tag_id);
    }

    Ok(rows
        .into_iter()
        .map(|row| MediaItemDto {
            metadata: serde_json::from_str::<Value>(&row.metadata_json)
                .unwrap_or_else(|_| Value::Object(serde_json::Map::new())),
            links: serde_json::from_str::<Vec<ExternalLink>>(&row.links_json).unwrap_or_default(),
            custom_fields: serde_json::from_str::<Vec<CustomField>>(&row.custom_fields_json)
                .unwrap_or_default(),
            tag_ids: tag_map.remove(&row.id).unwrap_or_default(),
            id: row.id,
            collection_id: row.collection_id,
            collection_name: row.collection_name,
            collection_is_default: row.collection_is_default,
            title_id: row.title_id,
            title_name: row.title_name,
            subtype: row.subtype,
            title: row.title,
            alt_title_en: row.alt_title_en,
            alt_title_jp: row.alt_title_jp,
            alt_title_romaji: row.alt_title_romaji,
            status: row.status,
            release_year: row.release_year,
            synopsis: row.synopsis,
            notes: row.notes,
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

pub async fn list_tree(pool: &SqlitePool) -> Result<Vec<MediaTitleNode>, String> {
    let titles: Vec<(String, String, i64)> = sqlx::query_as(
        r#"
        SELECT id, name, position
        FROM media_titles
        WHERE deleted_at IS NULL
        ORDER BY position ASC, name COLLATE NOCASE ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error cargando títulos Media: {}", e))?;

    let collections: Vec<(String, String, String, i64, bool, i64)> = sqlx::query_as(
        r#"
        SELECT mc.id, mc.title_id, mc.name, mc.position,
               mc.is_system_default, COUNT(mi.id) AS item_count
        FROM media_collections mc
        LEFT JOIN media_items mi ON mi.collection_id = mc.id AND mi.deleted_at IS NULL
        WHERE mc.deleted_at IS NULL
        GROUP BY mc.id
        ORDER BY mc.position ASC, mc.name COLLATE NOCASE ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error cargando colecciones Media: {}", e))?;

    let mut cols_by_title: HashMap<String, Vec<MediaCollectionNode>> = HashMap::new();
    let mut direct_counts_by_title: HashMap<String, i64> = HashMap::new();
    for (id, title_id, name, position, is_system_default, item_count) in collections {
        if is_system_default {
            *direct_counts_by_title.entry(title_id).or_default() += item_count;
            continue;
        }
        cols_by_title
            .entry(title_id.clone())
            .or_default()
            .push(MediaCollectionNode {
                id,
                title_id,
                name,
                position,
                item_count,
            });
    }

    Ok(titles
        .into_iter()
        .map(|(id, name, position)| {
            let cols = cols_by_title.remove(&id).unwrap_or_default();
            let direct_count = direct_counts_by_title.remove(&id).unwrap_or(0);
            let item_count = cols.iter().map(|c| c.item_count).sum::<i64>() + direct_count;
            MediaTitleNode {
                id,
                name,
                position,
                item_count,
                collections: cols,
            }
        })
        .collect())
}

pub async fn get_item_by_id(pool: &SqlitePool, id: &str) -> Result<Option<MediaItemDto>, String> {
    let sql = format!("{} WHERE mi.id = ?1", MEDIA_SELECT_JOIN);
    let row = sqlx::query_as::<_, MediaJoinedRow>(&sql)
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(|e| format!("Error obteniendo ficha Media '{}': {}", id, e))?;

    match row {
        Some(r) => Ok(hydrate_rows(pool, vec![r]).await?.into_iter().next()),
        None => Ok(None),
    }
}

pub async fn list_trash_items(pool: &SqlitePool) -> Result<Vec<MediaItemDto>, String> {
    let sql = format!(
        "{} WHERE mi.deleted_at IS NOT NULL ORDER BY mi.deleted_at DESC",
        MEDIA_SELECT_JOIN
    );
    let rows = sqlx::query_as::<_, MediaJoinedRow>(&sql)
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error listando papelera Media: {}", e))?;
    hydrate_rows(pool, rows).await
}

fn order_clause_for(sort_by: &str) -> &'static str {
    match sort_by {
        "position_asc" => " ORDER BY mt.position ASC, mc.position ASC, mi.position ASC, mi.title COLLATE NOCASE ASC",
        "title_asc" => " ORDER BY mi.title COLLATE NOCASE ASC, mi.updated_at DESC",
        "title_desc" => " ORDER BY mi.title COLLATE NOCASE DESC, mi.updated_at DESC",
        "year_desc" => " ORDER BY (mi.release_year IS NULL) ASC, mi.release_year DESC, mi.title COLLATE NOCASE ASC",
        _ => " ORDER BY mi.updated_at DESC, mi.id DESC",
    }
}

fn push_media_filters<'a>(qb: &mut QueryBuilder<'a, Sqlite>, query: &'a MediaListQuery) {
    qb.push(" WHERE mi.deleted_at IS NULL AND mc.deleted_at IS NULL AND mt.deleted_at IS NULL");

    if let Some(title_id) = query.title_id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND mc.title_id = ");
        qb.push_bind(title_id.to_string());
    }
    if let Some(col_id) = query.collection_id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND mi.collection_id = ");
        qb.push_bind(col_id.to_string());
    }
    if let Some(subtype) = query.subtype.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND mi.subtype = ");
        qb.push_bind(subtype.to_string());
    }
    if let Some(status) = query.status.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND mi.status = ");
        qb.push_bind(status.to_string());
    }
    for tag_id in &query.tag_ids {
        let trimmed = tag_id.trim();
        if !trimmed.is_empty() {
            qb.push(" AND EXISTS (SELECT 1 FROM media_item_tags mit WHERE mit.item_id = mi.id AND mit.tag_id = ");
            qb.push_bind(trimmed.to_string());
            qb.push(")");
        }
    }
    if let Some(raw_search) = query.search.as_deref() {
        let normalized = normalize_for_search(raw_search);
        if !normalized.is_empty() {
            qb.push(" AND mi.id IN (SELECT entity_id FROM search_index WHERE module = 'media' AND ");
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

pub async fn list_items_paginated(
    pool: &SqlitePool,
    query: &MediaListQuery,
) -> Result<PageResponse<MediaItemDto>, String> {
    let (page, page_size, offset) = PageRequest {
        page: query.page,
        page_size: query.page_size,
    }
    .normalized();

    let mut count_qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        r#"
        SELECT COUNT(*)
        FROM media_items mi
        INNER JOIN media_collections mc ON mc.id = mi.collection_id
        INNER JOIN media_titles mt ON mt.id = mc.title_id
        "#,
    );
    push_media_filters(&mut count_qb, query);
    let (total_i64,): (i64,) = count_qb
        .build_query_as()
        .fetch_one(pool)
        .await
        .map_err(|e| format!("Error contando fichas Media: {}", e))?;

    let total = total_i64.max(0) as u64;
    if total == 0 {
        return Ok(PageResponse::new(Vec::new(), 0, page, page_size));
    }

    let mut data_qb: QueryBuilder<Sqlite> = QueryBuilder::new(MEDIA_SELECT_JOIN);
    push_media_filters(&mut data_qb, query);
    data_qb.push(order_clause_for(&query.sort_by));
    data_qb.push(" LIMIT ");
    data_qb.push_bind(page_size as i64);
    data_qb.push(" OFFSET ");
    data_qb.push_bind(offset as i64);

    let rows = data_qb
        .build_query_as::<MediaJoinedRow>()
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error listando fichas Media: {}", e))?;

    Ok(PageResponse::new(hydrate_rows(pool, rows).await?, total, page, page_size))
}
