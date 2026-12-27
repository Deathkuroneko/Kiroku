use std::collections::HashMap;

use sqlx::{QueryBuilder, Sqlite, SqliteConnection, SqlitePool};

use crate::domain::common::{PageRequest, PageResponse};
use crate::domain::search::{
    PaginatedSearchRequest, QuickSearchRequest, SearchHit, SearchIndexEntry,
};
use crate::infrastructure::db::text_normalizer::normalize_for_search;

const VALID_MODULES: [&str; 5] = ["tech", "media", "vault", "links", "notes"];

fn validate_module_filter(module_filter: Option<&str>) -> Result<Option<String>, String> {
    match module_filter.map(str::trim).filter(|s| !s.is_empty()) {
        None => Ok(None),
        Some(m) => {
            let lower = m.to_ascii_lowercase();
            if VALID_MODULES.contains(&lower.as_str()) {
                Ok(Some(lower))
            } else {
                Err(format!(
                    "Filtro de módulo inválido '{}'. Permitidos: tech, media, vault, links, notes.",
                    m
                ))
            }
        }
    }
}

async fn enrich_links_context_labels(
    pool: &SqlitePool,
    hits: &mut [SearchHit],
) -> Result<(), String> {
    let link_ids: Vec<&str> = hits
        .iter()
        .filter(|h| h.module == "links")
        .map(|h| h.entity_id.as_str())
        .collect();
    if !link_ids.is_empty() {
        let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
            r#"
            SELECT l.id, f.name, l.kind
            FROM links l
            LEFT JOIN link_folders f ON f.id = l.folder_id
            WHERE l.id IN (
            "#,
        );
        let mut sep = qb.separated(", ");
        for id in &link_ids {
            sep.push_bind(*id);
        }
        sep.push_unseparated(")");

        let rows: Vec<(String, Option<String>, String)> = qb
            .build_query_as()
            .fetch_all(pool)
            .await
            .map_err(|e| format!("Error resolviendo contexto de recursos en búsqueda: {}", e))?;

        let mut labels: HashMap<String, String> = HashMap::new();
        for (id, folder_name, kind) in rows {
            let label = match folder_name.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                Some(fname) => format!("{} › {}", fname, kind),
                None => kind,
            };
            labels.insert(id, label);
        }

        for hit in hits.iter_mut() {
            if hit.module == "links" {
                hit.context_label = labels.get(&hit.entity_id).cloned();
            }
        }
    }

    let note_ids: Vec<&str> = hits
        .iter()
        .filter(|h| h.module == "notes")
        .map(|h| h.entity_id.as_str())
        .collect();
    if !note_ids.is_empty() {
        let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
            r#"
            SELECT n.id, t.name,
                   CASE WHEN s.is_system_default = 1 THEN NULL ELSE s.name END
            FROM notes n
            LEFT JOIN note_subtopics s ON s.id = n.subtopic_id
            LEFT JOIN note_topics t ON t.id = s.topic_id
            WHERE n.id IN (
            "#,
        );
        let mut sep = qb.separated(", ");
        for id in &note_ids {
            sep.push_bind(*id);
        }
        sep.push_unseparated(")");

        let rows: Vec<(String, Option<String>, Option<String>)> = qb
            .build_query_as()
            .fetch_all(pool)
            .await
            .map_err(|e| format!("Error resolviendo contexto de notas en búsqueda: {}", e))?;

        let mut labels: HashMap<String, String> = HashMap::new();
        for (id, topic_name, sub_name) in rows {
            let label = match (
                topic_name.as_deref().map(str::trim).filter(|s| !s.is_empty()),
                sub_name.as_deref().map(str::trim).filter(|s| !s.is_empty()),
            ) {
                (Some(t), Some(s)) => format!("{} › {}", t, s),
                (Some(t), None) => t.to_string(),
                _ => "Sin tema".to_string(),
            };
            labels.insert(id, label);
        }

        for hit in hits.iter_mut() {
            if hit.module == "notes" {
                hit.context_label = labels.get(&hit.entity_id).cloned();
            }
        }
    }

    Ok(())
}

fn escape_fts5_term(term: &str) -> String {
    format!("\"{}\"", term.replace('"', "\"\""))
}

pub(crate) fn escape_like_pattern(term: &str) -> String {
    let escaped = term
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{}%", escaped)
}

/// Returns `Some(fts5_match_expr)` when the normalized query is suitable for FTS5 trigram
/// (all terms >= 3 Unicode characters), or `None` to trigger the `LIKE` fallback.
pub(crate) fn build_fts5_expression(normalized_query: &str) -> Option<String> {
    let tokens: Vec<&str> = normalized_query.split_whitespace().collect();
    if tokens.is_empty() {
        return None;
    }

    if normalized_query.chars().count() < 3 || tokens.iter().any(|t| t.chars().count() < 3) {
        return None;
    }

    let expr = tokens
        .into_iter()
        .map(escape_fts5_term)
        .collect::<Vec<String>>()
        .join(" ");

    Some(expr)
}

pub async fn upsert_index_entry(
    pool: &SqlitePool,
    entry: &SearchIndexEntry,
) -> Result<(), String> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Error abriendo transacción de índice: {}", e))?;
    upsert_index_entry_conn(&mut tx, entry).await?;
    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando transacción de índice: {}", e))?;
    Ok(())
}

pub async fn upsert_index_entry_conn(
    conn: &mut SqliteConnection,
    entry: &SearchIndexEntry,
) -> Result<(), String> {
    let normalized_text = normalize_for_search(&entry.searchable_text);

    sqlx::query("DELETE FROM search_index WHERE entity_id = ?1")
        .bind(&entry.entity_id)
        .execute(&mut *conn)
        .await
        .map_err(|e| format!("Error limpiando entrada previa en search_index: {}", e))?;

    sqlx::query(
        r#"
        INSERT INTO search_index (
            entity_type, entity_id, module, title_display,
            thumb_path, tags_preview, searchable_text
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
        "#,
    )
    .bind(&entry.entity_type)
    .bind(&entry.entity_id)
    .bind(&entry.module)
    .bind(&entry.title_display)
    .bind(&entry.thumb_path)
    .bind(&entry.tags_preview)
    .bind(&normalized_text)
    .execute(&mut *conn)
    .await
    .map_err(|e| format!("Error insertando en search_index: {}", e))?;

    Ok(())
}

pub async fn delete_index_entry(pool: &SqlitePool, entity_id: &str) -> Result<bool, String> {
    let result = sqlx::query("DELETE FROM search_index WHERE entity_id = ?1")
        .bind(entity_id)
        .execute(pool)
        .await
        .map_err(|e| format!("Error eliminando entrada en search_index: {}", e))?;

    Ok(result.rows_affected() > 0)
}

fn push_where_clauses<'a>(
    qb: &mut QueryBuilder<'a, Sqlite>,
    normalized_query: &'a str,
    fts_expr: Option<String>,
    module_filter: Option<String>,
    include_vault: bool,
) -> bool {
    let mut use_bm25 = false;
    qb.push(" WHERE ");

    if let Some(expr) = fts_expr {
        qb.push("search_index MATCH ");
        qb.push_bind(expr);
        use_bm25 = true;
    } else {
        let tokens: Vec<String> = normalized_query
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

    if !include_vault {
        qb.push(" AND module != 'vault'");
    }

    if let Some(module) = module_filter {
        qb.push(" AND module = ");
        qb.push_bind(module);
    }

    use_bm25
}

pub async fn quick_search_top5(
    pool: &SqlitePool,
    req: &QuickSearchRequest,
) -> Result<Vec<SearchHit>, String> {
    let normalized = normalize_for_search(&req.query);
    if normalized.is_empty() {
        return Ok(Vec::new());
    }

    let module_filter = validate_module_filter(req.module_filter.as_deref())?;
    if !req.include_vault && module_filter.as_deref() == Some("vault") {
        return Ok(Vec::new());
    }

    let fts_expr = build_fts5_expression(&normalized);
    let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        "SELECT entity_type, entity_id, module, title_display, thumb_path, tags_preview FROM search_index",
    );

    let use_bm25 = push_where_clauses(&mut qb, &normalized, fts_expr, module_filter, req.include_vault);
    if use_bm25 {
        qb.push(" ORDER BY bm25(search_index) ASC LIMIT 5");
    } else {
        qb.push(" ORDER BY title_display COLLATE NOCASE ASC LIMIT 5");
    }

    let mut hits = qb
        .build_query_as::<SearchHit>()
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error ejecutando búsqueda rápida: {}", e))?;
    enrich_links_context_labels(pool, &mut hits).await?;
    Ok(hits)
}

pub async fn search_paginated(
    pool: &SqlitePool,
    req: &PaginatedSearchRequest,
) -> Result<PageResponse<SearchHit>, String> {
    let page_req = PageRequest {
        page: req.page,
        page_size: req.page_size,
    };
    let (page, page_size, offset) = page_req.normalized();

    let normalized = normalize_for_search(&req.query);
    if normalized.is_empty() {
        return Ok(PageResponse::new(Vec::new(), 0, page, page_size));
    }

    let module_filter = validate_module_filter(req.module_filter.as_deref())?;
    if !req.include_vault && module_filter.as_deref() == Some("vault") {
        return Ok(PageResponse::new(Vec::new(), 0, page, page_size));
    }

    let fts_expr = build_fts5_expression(&normalized);

    let mut count_qb: QueryBuilder<Sqlite> =
        QueryBuilder::new("SELECT COUNT(*) FROM search_index");
    push_where_clauses(
        &mut count_qb,
        &normalized,
        fts_expr.clone(),
        module_filter.clone(),
        req.include_vault,
    );
    let (total_i64,): (i64,) = count_qb
        .build_query_as()
        .fetch_one(pool)
        .await
        .map_err(|e| format!("Error contando resultados de búsqueda: {}", e))?;

    let total = total_i64.max(0) as u64;
    if total == 0 {
        return Ok(PageResponse::new(Vec::new(), 0, page, page_size));
    }

    let mut data_qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        "SELECT entity_type, entity_id, module, title_display, thumb_path, tags_preview FROM search_index",
    );
    let use_bm25 = push_where_clauses(
        &mut data_qb,
        &normalized,
        fts_expr,
        module_filter,
        req.include_vault,
    );
    if use_bm25 {
        data_qb.push(" ORDER BY bm25(search_index) ASC LIMIT ");
    } else {
        data_qb.push(" ORDER BY title_display COLLATE NOCASE ASC LIMIT ");
    }
    data_qb.push_bind(page_size as i64);
    data_qb.push(" OFFSET ");
    data_qb.push_bind(offset as i64);

    let mut items = data_qb
        .build_query_as::<SearchHit>()
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error obteniendo página de búsqueda: {}", e))?;
    enrich_links_context_labels(pool, &mut items).await?;

    Ok(PageResponse::new(items, total, page, page_size))
}
