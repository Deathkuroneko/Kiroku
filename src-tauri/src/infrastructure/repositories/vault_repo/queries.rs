use std::collections::HashMap;

use sqlx::{QueryBuilder, Sqlite, SqlitePool};

use super::{VaultJoinedRow, VAULT_SELECT_JOIN};
use crate::domain::common::{PageRequest, PageResponse};
use crate::domain::media::{CustomField, ExternalLink};
use crate::domain::vault::{VaultDuplicateCandidate, VaultItemDto, VaultListQuery};
use crate::infrastructure::db::text_normalizer::normalize_for_search;
use crate::infrastructure::repositories::search_repo::{build_fts5_expression, escape_like_pattern};

async fn hydrate_rows(
    pool: &SqlitePool,
    rows: Vec<VaultJoinedRow>,
) -> Result<Vec<VaultItemDto>, String> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }

    let mut tag_map: HashMap<String, Vec<String>> = HashMap::new();
    let pairs: Vec<(String, String)> = sqlx::query_as(
        r#"
        SELECT vit.item_id, vit.tag_id
        FROM vault_item_tags vit
        INNER JOIN tags t ON t.id = vit.tag_id AND t.deleted_at IS NULL
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error cargando tags de Vault: {}", e))?;

    for (item_id, tag_id) in pairs {
        tag_map.entry(item_id).or_default().push(tag_id);
    }

    Ok(rows
        .into_iter()
        .map(|row| VaultItemDto {
            links: serde_json::from_str::<Vec<ExternalLink>>(&row.links_json).unwrap_or_default(),
            custom_fields: serde_json::from_str::<Vec<CustomField>>(&row.custom_fields_json)
                .unwrap_or_default(),
            tag_ids: tag_map.remove(&row.id).unwrap_or_default(),
            id: row.id,
            title: row.title,
            alt_title_en: row.alt_title_en,
            alt_title_jp: row.alt_title_jp,
            alt_title_romaji: row.alt_title_romaji,
            aliases_text: row.aliases_text,
            status: row.status,
            version_label: row.version_label,
            rating: row.rating,
            description: row.description,
            notes: row.notes,
            attachment_id: row.attachment_id,
            cover_path: row.cover_path,
            cover_thumb_path: row.cover_thumb_path,
            execution_type: row.execution_type,
            storage_status: row.storage_status,
            storage_root_id: row.storage_root_id,
            storage_root_name: row.storage_root_name,
            relative_folder: row.relative_folder,
            file_name: row.file_name,
            file_ext: row.file_ext,
            file_size_bytes: row.file_size_bytes,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
        })
        .collect())
}

pub async fn get_by_id(pool: &SqlitePool, id: &str) -> Result<Option<VaultItemDto>, String> {
    let sql = format!("{} WHERE v.id = ?1", VAULT_SELECT_JOIN);
    let row = sqlx::query_as::<_, VaultJoinedRow>(&sql)
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(|e| format!("Error obteniendo registro de Vault '{}': {}", id, e))?;

    match row {
        Some(r) => Ok(hydrate_rows(pool, vec![r]).await?.into_iter().next()),
        None => Ok(None),
    }
}

pub async fn list_trash(pool: &SqlitePool) -> Result<Vec<VaultItemDto>, String> {
    let sql = format!(
        "{} WHERE v.deleted_at IS NOT NULL ORDER BY v.deleted_at DESC",
        VAULT_SELECT_JOIN
    );
    let rows = sqlx::query_as::<_, VaultJoinedRow>(&sql)
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error listando papelera de Vault: {}", e))?;
    hydrate_rows(pool, rows).await
}

pub async fn list_distinct_extensions(pool: &SqlitePool) -> Result<Vec<String>, String> {
    let rows: Vec<(String,)> = sqlx::query_as(
        r#"
        SELECT DISTINCT LOWER(file_ext) AS ext
        FROM vault_items
        WHERE deleted_at IS NULL AND file_ext IS NOT NULL AND TRIM(file_ext) != ''
        ORDER BY ext ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error listando extensiones de Vault: {}", e))?;
    Ok(rows.into_iter().map(|(e,)| e).collect())
}

pub async fn find_similar_titles(
    pool: &SqlitePool,
    title_query: &str,
    exclude_id: Option<&str>,
) -> Result<Vec<VaultDuplicateCandidate>, String> {
    let normalized = normalize_for_search(title_query);
    if normalized.chars().count() < 2 {
        return Ok(Vec::new());
    }

    let mut qb = QueryBuilder::<Sqlite>::new(
        r#"
        SELECT v.id, v.title, v.alt_title_en, v.status, a.thumb_path
        FROM search_index s
        INNER JOIN vault_items v ON v.id = s.entity_id AND v.deleted_at IS NULL
        LEFT JOIN attachments a ON a.id = v.attachment_id
        WHERE s.module = 'vault' AND "#,
    );

    if let Some(expr) = build_fts5_expression(&normalized) {
        qb.push("search_index MATCH ");
        qb.push_bind(expr);
    } else {
        for (idx, token) in normalized.split_whitespace().enumerate() {
            if idx > 0 {
                qb.push(" AND ");
            }
            qb.push("s.searchable_text LIKE ");
            qb.push_bind(escape_like_pattern(token));
            qb.push(r" ESCAPE '\'");
        }
    }

    if let Some(excl) = exclude_id.map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND v.id != ");
        qb.push_bind(excl.to_string());
    }

    qb.push(" LIMIT 5");
    qb.build_query_as::<VaultDuplicateCandidate>()
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error buscando duplicados en Vault: {}", e))
}

fn order_clause_for(sort_by: &str) -> &'static str {
    match sort_by {
        "updated_asc" => " ORDER BY v.updated_at ASC, v.id ASC",
        "title_asc" => " ORDER BY v.title COLLATE NOCASE ASC, v.updated_at DESC",
        "title_desc" => " ORDER BY v.title COLLATE NOCASE DESC, v.updated_at DESC",
        "rating_desc" => " ORDER BY (v.rating IS NULL) ASC, v.rating DESC, v.updated_at DESC",
        "size_desc" => {
            " ORDER BY (v.file_size_bytes IS NULL) ASC, v.file_size_bytes DESC, v.updated_at DESC"
        }
        _ => " ORDER BY v.updated_at DESC, v.id DESC",
    }
}

fn push_vault_filters<'a>(qb: &mut QueryBuilder<'a, Sqlite>, query: &'a VaultListQuery) {
    qb.push(" WHERE v.deleted_at IS NULL");

    if let Some(status) = query.status.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND v.status = ");
        qb.push_bind(status.to_string());
    }
    if let Some(exec) = query.execution_type.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND v.execution_type = ");
        qb.push_bind(exec.to_string());
    }
    if let Some(storage) = query.storage_status.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND v.storage_status = ");
        qb.push_bind(storage.to_string());
    }
    if let Some(root_id) = query.storage_root_id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND v.storage_root_id = ");
        qb.push_bind(root_id.to_string());
    }
    if let Some(ext) = query.file_ext.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let lower = ext.to_ascii_lowercase();
        let normalized_ext = if lower.starts_with('.') { lower } else { format!(".{}", lower) };
        qb.push(" AND LOWER(v.file_ext) = ");
        qb.push_bind(normalized_ext);
    }
    for tag_id in &query.tag_ids {
        let trimmed = tag_id.trim();
        if !trimmed.is_empty() {
            qb.push(" AND EXISTS (SELECT 1 FROM vault_item_tags vit WHERE vit.item_id = v.id AND vit.tag_id = ");
            qb.push_bind(trimmed.to_string());
            qb.push(")");
        }
    }
    if let Some(raw_search) = query.search.as_deref() {
        let normalized = normalize_for_search(raw_search);
        if !normalized.is_empty() {
            qb.push(" AND v.id IN (SELECT entity_id FROM search_index WHERE module = 'vault' AND ");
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

pub async fn list_paginated(
    pool: &SqlitePool,
    query: &VaultListQuery,
) -> Result<PageResponse<VaultItemDto>, String> {
    let (page, page_size, offset) = PageRequest {
        page: query.page,
        page_size: query.page_size,
    }
    .normalized();

    let mut count_qb: QueryBuilder<Sqlite> =
        QueryBuilder::new("SELECT COUNT(*) FROM vault_items v");
    push_vault_filters(&mut count_qb, query);
    let (total_i64,): (i64,) = count_qb
        .build_query_as()
        .fetch_one(pool)
        .await
        .map_err(|e| format!("Error contando registros de Vault: {}", e))?;

    let total = total_i64.max(0) as u64;
    if total == 0 {
        return Ok(PageResponse::new(Vec::new(), 0, page, page_size));
    }

    let mut data_qb: QueryBuilder<Sqlite> = QueryBuilder::new(VAULT_SELECT_JOIN);
    push_vault_filters(&mut data_qb, query);
    data_qb.push(order_clause_for(&query.sort_by));
    data_qb.push(" LIMIT ");
    data_qb.push_bind(page_size as i64);
    data_qb.push(" OFFSET ");
    data_qb.push_bind(offset as i64);

    let rows = data_qb
        .build_query_as::<VaultJoinedRow>()
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error listando registros de Vault: {}", e))?;

    Ok(PageResponse::new(hydrate_rows(pool, rows).await?, total, page, page_size))
}
