use std::collections::{HashMap, HashSet};

use sqlx::{QueryBuilder, Sqlite, SqlitePool};

use crate::domain::common::{PageRequest, PageResponse};
use crate::domain::core::Tag;
use crate::domain::links::{
    LinkDuplicateMatchDto, LinkFilterQuery, LinkItemDto, PaginatedLinksDto, BASE_LINK_KINDS,
};
use crate::infrastructure::db::text_normalizer::normalize_for_search;
use crate::infrastructure::repositories::search_repo::{
    build_fts5_expression, escape_like_pattern,
};

#[derive(sqlx::FromRow)]
struct LinkRow {
    id: String,
    folder_id: Option<String>,
    folder_name: Option<String>,
    folder_color: Option<String>,
    title: String,
    url: String,
    notes: String,
    kind: String,
    is_favorite: i64,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

#[derive(sqlx::FromRow)]
struct LinkTagRow {
    link_id: String,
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
struct DuplicateRow {
    id: String,
    title: String,
    url: String,
    kind: String,
    folder_id: Option<String>,
    folder_name: Option<String>,
    deleted_at: Option<String>,
}

async fn load_tags_for_links(
    pool: &SqlitePool,
    link_ids: &[String],
) -> Result<HashMap<String, Vec<Tag>>, String> {
    if link_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        r#"
        SELECT lt.link_id, t.id, t.color, t.name_es, t.name_en, t.name_jp,
               t.name_romaji, t.aliases_text, t.created_at, t.updated_at, t.deleted_at
        FROM link_tags lt
        INNER JOIN tags t ON t.id = lt.tag_id AND t.deleted_at IS NULL
        WHERE lt.link_id IN (
        "#,
    );
    let mut sep = qb.separated(", ");
    for id in link_ids {
        sep.push_bind(id);
    }
    sep.push_unseparated(") ORDER BY t.name_es COLLATE NOCASE ASC");

    let rows = qb
        .build_query_as::<LinkTagRow>()
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error cargando tags de recursos: {}", e))?;

    let mut map: HashMap<String, Vec<Tag>> = HashMap::new();
    for r in rows {
        map.entry(r.link_id).or_default().push(Tag {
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

async fn hydrate_rows(pool: &SqlitePool, rows: Vec<LinkRow>) -> Result<Vec<LinkItemDto>, String> {
    let ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
    let mut tags_map = load_tags_for_links(pool, &ids).await?;

    Ok(rows
        .into_iter()
        .map(|r| {
            let tags = tags_map.remove(&r.id).unwrap_or_default();
            LinkItemDto {
                id: r.id,
                folder_id: r.folder_id,
                folder_name: r.folder_name,
                folder_color: r.folder_color,
                title: r.title,
                url: r.url,
                notes: r.notes,
                kind: r.kind,
                is_favorite: r.is_favorite != 0,
                tags,
                created_at: r.created_at,
                updated_at: r.updated_at,
                deleted_at: r.deleted_at,
            }
        })
        .collect())
}

pub async fn get_by_id(pool: &SqlitePool, id: &str) -> Result<Option<LinkItemDto>, String> {
    let row = sqlx::query_as::<_, LinkRow>(
        r#"
        SELECT l.id, l.folder_id, f.name AS folder_name, f.color AS folder_color,
               l.title, l.url, l.notes, l.kind, l.is_favorite,
               l.created_at, l.updated_at, l.deleted_at
        FROM links l
        LEFT JOIN link_folders f ON f.id = l.folder_id
        WHERE l.id = ?1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .map_err(|e| format!("Error consultando recurso '{}': {}", id, e))?;

    match row {
        Some(r) => Ok(hydrate_rows(pool, vec![r]).await?.into_iter().next()),
        None => Ok(None),
    }
}

fn push_filters<'a>(qb: &mut QueryBuilder<'a, Sqlite>, query: &'a LinkFilterQuery) {
    qb.push(" WHERE l.deleted_at IS NULL");

    if query.uncategorized_only {
        qb.push(" AND l.folder_id IS NULL");
    } else if let Some(fid) = query.folder_id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND l.folder_id = ");
        qb.push_bind(fid.to_string());
    }

    if let Some(kind) = query.kind.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND l.kind = ");
        qb.push_bind(kind.to_string());
    }

    if let Some(tag_id) = query.tag_id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(
            " AND EXISTS (SELECT 1 FROM link_tags lt INNER JOIN tags t ON t.id = lt.tag_id AND t.deleted_at IS NULL WHERE lt.link_id = l.id AND lt.tag_id = ",
        );
        qb.push_bind(tag_id.to_string());
        qb.push(")");
    }

    if query.favorites_only {
        qb.push(" AND l.is_favorite = 1");
    }

    if let Some(raw_search) = query.search.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let normalized = normalize_for_search(raw_search);
        if !normalized.is_empty() {
            qb.push(" AND l.id IN (SELECT entity_id FROM search_index WHERE module = 'links' AND ");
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
    query: &LinkFilterQuery,
) -> Result<PaginatedLinksDto, String> {
    let (page, page_size, offset) = PageRequest {
        page: query.page,
        page_size: query.page_size,
    }
    .normalized();

    let mut count_qb: QueryBuilder<Sqlite> =
        QueryBuilder::new("SELECT COUNT(*) FROM links l");
    push_filters(&mut count_qb, query);
    let (total_i64,): (i64,) = count_qb
        .build_query_as()
        .fetch_one(pool)
        .await
        .map_err(|e| format!("Error contando recursos: {}", e))?;

    let total = total_i64.max(0) as u64;
    if total == 0 {
        return Ok(PageResponse::new(Vec::new(), 0, page, page_size));
    }

    let mut data_qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        r#"
        SELECT l.id, l.folder_id, f.name AS folder_name, f.color AS folder_color,
               l.title, l.url, l.notes, l.kind, l.is_favorite,
               l.created_at, l.updated_at, l.deleted_at
        FROM links l
        LEFT JOIN link_folders f ON f.id = l.folder_id
        "#,
    );
    push_filters(&mut data_qb, query);

    match query.sort_by.as_deref().map(str::trim) {
        Some("title_asc") => data_qb.push(" ORDER BY l.title COLLATE NOCASE ASC, l.updated_at DESC"),
        Some("favorites_first") => data_qb.push(" ORDER BY l.is_favorite DESC, l.updated_at DESC"),
        _ => data_qb.push(" ORDER BY l.updated_at DESC, l.title COLLATE NOCASE ASC"),
    };

    data_qb.push(" LIMIT ");
    data_qb.push_bind(page_size as i64);
    data_qb.push(" OFFSET ");
    data_qb.push_bind(offset as i64);

    let rows = data_qb
        .build_query_as::<LinkRow>()
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error listando recursos: {}", e))?;

    let items = hydrate_rows(pool, rows).await?;
    Ok(PageResponse::new(items, total, page, page_size))
}

pub async fn list_distinct_kinds(pool: &SqlitePool) -> Result<Vec<String>, String> {
    let mut kinds: Vec<String> = BASE_LINK_KINDS.iter().map(|s| (*s).to_string()).collect();
    let mut seen: HashSet<String> = kinds.iter().map(|k| k.to_lowercase()).collect();

    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT DISTINCT kind FROM links WHERE deleted_at IS NULL ORDER BY kind COLLATE NOCASE ASC",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error listando tipos de recursos: {}", e))?;

    for (raw_kind,) in rows {
        let trimmed = raw_kind.trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("Otro") {
            continue;
        }
        if seen.insert(trimmed.to_lowercase()) {
            kinds.push(trimmed.to_string());
        }
    }

    Ok(kinds)
}

pub async fn find_duplicates_by_url(
    pool: &SqlitePool,
    url_normalized: &str,
    exclude_id: Option<&str>,
) -> Result<Vec<LinkDuplicateMatchDto>, String> {
    let norm = url_normalized.trim();
    if norm.is_empty() {
        return Ok(Vec::new());
    }

    let exclude = exclude_id.map(str::trim).filter(|s| !s.is_empty());
    let rows = if let Some(ex_id) = exclude {
        sqlx::query_as::<_, DuplicateRow>(
            r#"
            SELECT l.id, l.title, l.url, l.kind, l.folder_id, f.name AS folder_name, l.deleted_at
            FROM links l
            LEFT JOIN link_folders f ON f.id = l.folder_id
            WHERE l.url_normalized = ?1 AND l.id != ?2
            ORDER BY CASE WHEN l.deleted_at IS NULL THEN 0 ELSE 1 END ASC, l.updated_at DESC
            "#,
        )
        .bind(norm)
        .bind(ex_id)
        .fetch_all(pool)
        .await
    } else {
        sqlx::query_as::<_, DuplicateRow>(
            r#"
            SELECT l.id, l.title, l.url, l.kind, l.folder_id, f.name AS folder_name, l.deleted_at
            FROM links l
            LEFT JOIN link_folders f ON f.id = l.folder_id
            WHERE l.url_normalized = ?1
            ORDER BY CASE WHEN l.deleted_at IS NULL THEN 0 ELSE 1 END ASC, l.updated_at DESC
            "#,
        )
        .bind(norm)
        .fetch_all(pool)
        .await
    }
    .map_err(|e| format!("Error buscando URLs duplicadas: {}", e))?;

    Ok(rows
        .into_iter()
        .map(|r| LinkDuplicateMatchDto {
            id: r.id,
            title: r.title,
            url: r.url,
            kind: r.kind,
            folder_id: r.folder_id,
            folder_name: r.folder_name,
            is_in_trash: r.deleted_at.is_some(),
        })
        .collect())
}

pub async fn list_trash(pool: &SqlitePool) -> Result<Vec<LinkItemDto>, String> {
    let rows = sqlx::query_as::<_, LinkRow>(
        r#"
        SELECT l.id, l.folder_id, f.name AS folder_name, f.color AS folder_color,
               l.title, l.url, l.notes, l.kind, l.is_favorite,
               l.created_at, l.updated_at, l.deleted_at
        FROM links l
        LEFT JOIN link_folders f ON f.id = l.folder_id
        WHERE l.deleted_at IS NOT NULL
        ORDER BY l.deleted_at DESC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error listando papelera de recursos: {}", e))?;

    hydrate_rows(pool, rows).await
}
