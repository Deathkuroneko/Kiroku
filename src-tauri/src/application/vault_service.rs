use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use sqlx::{FromRow, SqlitePool};
use tauri::AppHandle;

use crate::application::attachment_cleanup;
use crate::domain::common::{now_iso, PageResponse};
use crate::domain::core::Tag;
use crate::domain::search::SearchIndexEntry;
use crate::domain::vault::{
    VaultBrokenFileReport, VaultDuplicateCandidate, VaultItemDto, VaultItemInput, VaultListQuery,
};
use crate::infrastructure::db::text_normalizer::build_searchable_text;
use crate::infrastructure::paths::app_data_root;
use crate::infrastructure::repositories::{search_repo, tombstones_repo, vault_repo};

pub async fn list_paginated(
    pool: &SqlitePool,
    query: &VaultListQuery,
) -> Result<PageResponse<VaultItemDto>, String> {
    vault_repo::list_paginated(pool, query).await
}

pub async fn get_by_id(pool: &SqlitePool, id: &str) -> Result<Option<VaultItemDto>, String> {
    vault_repo::get_by_id(pool, id).await
}

pub async fn save_item(
    pool: &SqlitePool,
    id_opt: Option<&str>,
    input: &VaultItemInput,
) -> Result<VaultItemDto, String> {
    save_item_with_data_dir(pool, None, id_opt, input).await
}

pub async fn save_item_with_data_dir(
    pool: &SqlitePool,
    data_dir: Option<&Path>,
    id_opt: Option<&str>,
    input: &VaultItemInput,
) -> Result<VaultItemDto, String> {
    let prev_attachment_id: Option<String> = if let Some(existing_id) = id_opt {
        sqlx::query_scalar("SELECT attachment_id FROM vault_items WHERE id = ?1")
            .bind(existing_id)
            .fetch_optional(pool)
            .await
            .map_err(|e| format!("Error consultando portada previa de Vault: {}", e))?
            .flatten()
    } else {
        None
    };

    let saved = vault_repo::save_item(pool, id_opt, input).await?;
    tombstones_repo::clear_tombstone(pool, "vault", &saved.id).await?;
    reindex_vault_item(pool, &saved).await?;

    if let Some(prev_id) = prev_attachment_id {
        if saved.attachment_id.as_deref() != Some(prev_id.as_str()) {
            let _ = attachment_cleanup::delete_attachment_if_orphan_in_dir(
                pool,
                data_dir,
                &prev_id,
            )
            .await?;
        }
    }

    Ok(saved)
}

pub async fn soft_delete(pool: &SqlitePool, id: &str) -> Result<bool, String> {
    let removed = vault_repo::soft_delete(pool, id).await?;
    if removed {
        tombstones_repo::record_tombstone(pool, "vault", id, &now_iso()).await?;
        let _ = search_repo::delete_index_entry(pool, id).await?;
    }
    Ok(removed)
}

pub async fn list_trash(pool: &SqlitePool) -> Result<Vec<VaultItemDto>, String> {
    vault_repo::list_trash(pool).await
}

pub async fn restore_from_trash(
    pool: &SqlitePool,
    id: &str,
) -> Result<Option<VaultItemDto>, String> {
    let restored = vault_repo::restore_from_trash(pool, id).await?;
    if let Some(ref item) = restored {
        tombstones_repo::clear_tombstone(pool, "vault", &item.id).await?;
        reindex_vault_item(pool, item).await?;
    }
    Ok(restored)
}

pub async fn hard_delete(pool: &SqlitePool, id: &str) -> Result<bool, String> {
    hard_delete_with_data_dir(pool, None, id).await
}

pub async fn hard_delete_with_data_dir(
    pool: &SqlitePool,
    data_dir: Option<&Path>,
    id: &str,
) -> Result<bool, String> {
    let prev_attachment_id: Option<String> =
        sqlx::query_scalar("SELECT attachment_id FROM vault_items WHERE id = ?1")
            .bind(id)
            .fetch_optional(pool)
            .await
            .map_err(|e| format!("Error consultando portada de Vault antes de borrar: {}", e))?
            .flatten();

    let removed = vault_repo::hard_delete(pool, id).await?;
    if removed {
        tombstones_repo::record_tombstone(pool, "vault", id, &now_iso()).await?;
        let _ = search_repo::delete_index_entry(pool, id).await?;
        if let Some(prev_id) = prev_attachment_id {
            let _ = attachment_cleanup::delete_attachment_if_orphan_in_dir(
                pool,
                data_dir,
                &prev_id,
            )
            .await?;
        }
    }
    Ok(removed)
}

pub async fn empty_trash(pool: &SqlitePool, app: &AppHandle) -> Result<u64, String> {
    let dir = app_data_root(app)?;
    empty_trash_with_data_dir(pool, Some(&dir)).await
}

pub async fn empty_trash_with_data_dir(
    pool: &SqlitePool,
    data_dir: Option<&Path>,
) -> Result<u64, String> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Error iniciando vaciado de papelera Vault: {}", e))?;

    let rows: Vec<(String, Option<String>)> =
        sqlx::query_as("SELECT id, attachment_id FROM vault_items WHERE deleted_at IS NOT NULL")
            .fetch_all(&mut *tx)
            .await
            .map_err(|e| format!("Error consultando papelera Vault: {}", e))?;

    let removed_count = rows.len() as u64;

    sqlx::query("DELETE FROM vault_items WHERE deleted_at IS NOT NULL")
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Error vaciando papelera Vault: {}", e))?;

    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando vaciado de papelera Vault: {}", e))?;

    let now = now_iso();
    let mut removed_ids = Vec::with_capacity(rows.len());
    let mut att_ids = HashSet::new();
    for (item_id, att_opt) in rows {
        let _ = search_repo::delete_index_entry(pool, &item_id).await?;
        removed_ids.push(item_id);
        if let Some(att_id) = att_opt {
            att_ids.insert(att_id);
        }
    }
    tombstones_repo::record_tombstones_batch(pool, "vault", &removed_ids, &now).await?;
    for att_id in att_ids {
        let _ = attachment_cleanup::delete_attachment_if_orphan_in_dir(pool, data_dir, &att_id)
            .await?;
    }

    Ok(removed_count)
}

pub async fn check_duplicates(
    pool: &SqlitePool,
    title_query: &str,
    exclude_id: Option<&str>,
) -> Result<Vec<VaultDuplicateCandidate>, String> {
    vault_repo::find_similar_titles(pool, title_query, exclude_id).await
}

pub async fn list_extensions(pool: &SqlitePool) -> Result<Vec<String>, String> {
    vault_repo::list_distinct_extensions(pool).await
}

/// Rebuilds the `search_index` entry for a single active Vault item, including all
/// multilingual aliases of its assigned tags.
pub async fn reindex_vault_item(pool: &SqlitePool, item: &VaultItemDto) -> Result<(), String> {
    if item.deleted_at.is_some() {
        let _ = search_repo::delete_index_entry(pool, &item.id).await?;
        return Ok(());
    }

    let tags: Vec<Tag> = sqlx::query_as::<_, Tag>(
        r#"
        SELECT t.id, t.color, t.name_es, t.name_en, t.name_jp, t.name_romaji,
               t.aliases_text, t.created_at, t.updated_at, t.deleted_at
        FROM tags t
        INNER JOIN vault_item_tags vit ON vit.tag_id = t.id
        WHERE vit.item_id = ?1 AND t.deleted_at IS NULL
        ORDER BY t.name_es COLLATE NOCASE ASC
        "#,
    )
    .bind(&item.id)
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error cargando tags para indexar Vault: {}", e))?;

    let mut tag_text_parts: Vec<String> = Vec::new();
    let mut previews: Vec<Value> = Vec::new();

    for (idx, tag) in tags.iter().enumerate() {
        tag_text_parts.push(tag.name_es.clone());
        if let Some(en) = &tag.name_en {
            tag_text_parts.push(en.clone());
        }
        if let Some(jp) = &tag.name_jp {
            tag_text_parts.push(jp.clone());
        }
        if let Some(romaji) = &tag.name_romaji {
            tag_text_parts.push(romaji.clone());
        }
        if let Some(aliases) = &tag.aliases_text {
            tag_text_parts.push(aliases.clone());
        }
        if idx < 4 {
            previews.push(json!({
                "id": tag.id,
                "name": tag.name_es,
                "color": tag.color
            }));
        }
    }

    let joined_tags = tag_text_parts.join(" ");
    let searchable = build_searchable_text(&[
        Some(item.title.as_str()),
        item.alt_title_en.as_deref(),
        item.alt_title_jp.as_deref(),
        item.alt_title_romaji.as_deref(),
        item.aliases_text.as_deref(),
        item.description.as_deref(),
        item.notes.as_deref(),
        item.file_name.as_deref(),
        item.version_label.as_deref(),
        Some(joined_tags.as_str()),
    ]);

    search_repo::upsert_index_entry(
        pool,
        &SearchIndexEntry {
            entity_type: "vault_item".into(),
            entity_id: item.id.clone(),
            module: "vault".into(),
            title_display: item.title.clone(),
            thumb_path: item.cover_thumb_path.clone().unwrap_or_default(),
            tags_preview: Value::Array(previews).to_string(),
            searchable_text: searchable,
        },
    )
    .await
}

/// Reindexes all active Vault items linked to a given tag (called after tag update or soft-delete).
pub async fn reindex_vault_items_for_tag(pool: &SqlitePool, tag_id: &str) -> Result<(), String> {
    let item_ids: Vec<(String,)> = sqlx::query_as(
        r#"
        SELECT v.id
        FROM vault_items v
        INNER JOIN vault_item_tags vit ON vit.item_id = v.id
        WHERE vit.tag_id = ?1 AND v.deleted_at IS NULL
        "#,
    )
    .bind(tag_id)
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error buscando ítems de Vault para tag '{}': {}", tag_id, e))?;

    for (item_id,) in item_ids {
        if let Some(item) = vault_repo::get_by_id(pool, &item_id).await? {
            reindex_vault_item(pool, &item).await?;
        }
    }
    Ok(())
}

#[derive(FromRow)]
struct LocalFileCheckRow {
    id: String,
    path_windows: Option<String>,
    path_linux: Option<String>,
    relative_folder: Option<String>,
    file_name: Option<String>,
}

fn resolve_os_file_path(row: &LocalFileCheckRow) -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let base_opt = row.path_windows.as_deref().or(row.path_linux.as_deref());
    #[cfg(not(target_os = "windows"))]
    let base_opt = row.path_linux.as_deref().or(row.path_windows.as_deref());

    let file_name = row.file_name.as_deref().map(str::trim).filter(|s| !s.is_empty())?;
    let rel_opt = row.relative_folder.as_deref().map(str::trim).filter(|s| !s.is_empty());

    let mut path = if let Some(base) = base_opt.map(str::trim).filter(|s| !s.is_empty()) {
        let mut p = PathBuf::from(base);
        if let Some(rel) = rel_opt {
            for seg in rel.split(['/', '\\']).filter(|s| !s.is_empty() && *s != ".") {
                p.push(seg);
            }
        }
        p
    } else if let Some(rel) = rel_opt {
        let p = PathBuf::from(rel);
        if p.is_absolute() {
            p
        } else {
            return None;
        }
    } else {
        return None;
    };

    path.push(file_name);
    Some(path)
}

/// Checks local files for active Vault items marked as stored on PC (`pc` or `both`).
pub async fn verify_local_files(pool: &SqlitePool) -> Result<VaultBrokenFileReport, String> {
    let rows: Vec<LocalFileCheckRow> = sqlx::query_as(
        r#"
        SELECT v.id, sr.path_windows, sr.path_linux, v.relative_folder, v.file_name
        FROM vault_items v
        LEFT JOIN storage_roots sr ON sr.id = v.storage_root_id
        WHERE v.deleted_at IS NULL AND v.storage_status IN ('pc', 'both')
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error consultando archivos locales de Vault: {}", e))?;

    let checked_count = rows.len() as u64;
    let mut missing_ids = Vec::new();
    for row in rows {
        match resolve_os_file_path(&row) {
            Some(path) if path.exists() => {}
            _ => missing_ids.push(row.id),
        }
    }

    Ok(VaultBrokenFileReport {
        checked_count,
        missing_ids,
    })
}
