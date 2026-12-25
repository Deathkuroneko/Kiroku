use std::collections::HashSet;
use std::path::Path;

use serde_json::{json, Value};
use sqlx::SqlitePool;
use tauri::AppHandle;

use crate::application::attachment_cleanup;
use crate::domain::common::{now_iso, PageResponse};
use crate::domain::core::Tag;
use crate::domain::media::{
    MediaCollection, MediaCollectionInput, MediaItemDto, MediaItemInput, MediaListQuery,
    MediaTitle, MediaTitleInput, MediaTitleNode,
};
use crate::domain::search::SearchIndexEntry;
use crate::infrastructure::db::text_normalizer::build_searchable_text;
use crate::infrastructure::paths::app_data_root;
use crate::infrastructure::repositories::{media_repo, search_repo, tombstones_repo};

pub async fn get_tree(pool: &SqlitePool) -> Result<Vec<MediaTitleNode>, String> {
    media_repo::list_tree(pool).await
}

pub async fn save_title(
    pool: &SqlitePool,
    id_opt: Option<&str>,
    input: &MediaTitleInput,
) -> Result<MediaTitle, String> {
    let saved = media_repo::save_title(pool, id_opt, input).await?;
    if id_opt.is_some() {
        reindex_items_for_title(pool, &saved.id).await?;
    }
    Ok(saved)
}

pub async fn delete_title(pool: &SqlitePool, id: &str) -> Result<u64, String> {
    let item_ids = media_repo::soft_delete_title(pool, id).await?;
    let now = now_iso();
    tombstones_repo::record_tombstones_batch(pool, "media", &item_ids, &now).await?;
    for item_id in &item_ids {
        let _ = search_repo::delete_index_entry(pool, item_id).await?;
    }
    Ok(item_ids.len() as u64)
}

pub async fn reorder_titles(pool: &SqlitePool, ordered_ids: &[String]) -> Result<(), String> {
    media_repo::reorder_titles(pool, ordered_ids).await
}

pub async fn save_collection(
    pool: &SqlitePool,
    id_opt: Option<&str>,
    input: &MediaCollectionInput,
) -> Result<MediaCollection, String> {
    let saved = media_repo::save_collection(pool, id_opt, input).await?;
    if id_opt.is_some() {
        reindex_items_for_collection(pool, &saved.id).await?;
    }
    Ok(saved)
}

pub async fn delete_collection(pool: &SqlitePool, id: &str) -> Result<u64, String> {
    let item_ids = media_repo::soft_delete_collection(pool, id).await?;
    let now = now_iso();
    tombstones_repo::record_tombstones_batch(pool, "media", &item_ids, &now).await?;
    for item_id in &item_ids {
        let _ = search_repo::delete_index_entry(pool, item_id).await?;
    }
    Ok(item_ids.len() as u64)
}

pub async fn reorder_collections(
    pool: &SqlitePool,
    title_id: &str,
    ordered_ids: &[String],
) -> Result<(), String> {
    media_repo::reorder_collections(pool, title_id, ordered_ids).await
}

pub async fn list_items(
    pool: &SqlitePool,
    query: &MediaListQuery,
) -> Result<PageResponse<MediaItemDto>, String> {
    media_repo::list_items_paginated(pool, query).await
}

pub async fn get_item(pool: &SqlitePool, id: &str) -> Result<Option<MediaItemDto>, String> {
    media_repo::get_item_by_id(pool, id).await
}

pub async fn save_item(
    pool: &SqlitePool,
    id_opt: Option<&str>,
    input: &MediaItemInput,
) -> Result<MediaItemDto, String> {
    save_item_with_data_dir(pool, None, id_opt, input).await
}

pub async fn save_item_with_data_dir(
    pool: &SqlitePool,
    data_dir: Option<&Path>,
    id_opt: Option<&str>,
    input: &MediaItemInput,
) -> Result<MediaItemDto, String> {
    let prev_attachment_id: Option<String> = if let Some(existing_id) = id_opt {
        sqlx::query_scalar("SELECT attachment_id FROM media_items WHERE id = ?1")
            .bind(existing_id)
            .fetch_optional(pool)
            .await
            .map_err(|e| format!("Error consultando portada previa de Media: {}", e))?
            .flatten()
    } else {
        None
    };

    let saved = media_repo::save_item(pool, id_opt, input).await?;
    tombstones_repo::clear_tombstone(pool, "media", &saved.id).await?;
    reindex_media_item(pool, &saved).await?;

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

pub async fn soft_delete_item(pool: &SqlitePool, id: &str) -> Result<bool, String> {
    let removed = media_repo::soft_delete_item(pool, id).await?;
    if removed {
        tombstones_repo::record_tombstone(pool, "media", id, &now_iso()).await?;
        let _ = search_repo::delete_index_entry(pool, id).await?;
    }
    Ok(removed)
}

pub async fn list_trash(pool: &SqlitePool) -> Result<Vec<MediaItemDto>, String> {
    media_repo::list_trash_items(pool).await
}

pub async fn restore_item(
    pool: &SqlitePool,
    id: &str,
    target_collection_id: Option<&str>,
) -> Result<Option<MediaItemDto>, String> {
    let restored = media_repo::restore_item(pool, id, target_collection_id).await?;
    if let Some(ref item) = restored {
        tombstones_repo::clear_tombstone(pool, "media", &item.id).await?;
        reindex_media_item(pool, item).await?;
    }
    Ok(restored)
}

pub async fn hard_delete_item(pool: &SqlitePool, id: &str) -> Result<bool, String> {
    hard_delete_item_with_data_dir(pool, None, id).await
}

pub async fn hard_delete_item_with_data_dir(
    pool: &SqlitePool,
    data_dir: Option<&Path>,
    id: &str,
) -> Result<bool, String> {
    let prev_attachment_id: Option<String> =
        sqlx::query_scalar("SELECT attachment_id FROM media_items WHERE id = ?1")
            .bind(id)
            .fetch_optional(pool)
            .await
            .map_err(|e| format!("Error consultando portada de Media antes de borrar: {}", e))?
            .flatten();

    let removed = media_repo::hard_delete_item(pool, id).await?;
    if removed {
        tombstones_repo::record_tombstone(pool, "media", id, &now_iso()).await?;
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
        .map_err(|e| format!("Error iniciando vaciado de papelera Media: {}", e))?;

    let rows: Vec<(String, Option<String>)> =
        sqlx::query_as("SELECT id, attachment_id FROM media_items WHERE deleted_at IS NOT NULL")
            .fetch_all(&mut *tx)
            .await
            .map_err(|e| format!("Error consultando papelera Media: {}", e))?;

    let removed_count = rows.len() as u64;

    sqlx::query("DELETE FROM media_items WHERE deleted_at IS NOT NULL")
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Error vaciando fichas de papelera Media: {}", e))?;

    sqlx::query(
        "DELETE FROM media_collections WHERE deleted_at IS NOT NULL AND id NOT IN (SELECT collection_id FROM media_items)",
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error limpiando colecciones eliminadas de Media: {}", e))?;

    sqlx::query(
        "DELETE FROM media_titles WHERE deleted_at IS NOT NULL AND id NOT IN (SELECT title_id FROM media_collections)",
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error limpiando bibliotecas eliminadas de Media: {}", e))?;

    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando vaciado de papelera Media: {}", e))?;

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
    tombstones_repo::record_tombstones_batch(pool, "media", &removed_ids, &now).await?;
    for att_id in att_ids {
        let _ = attachment_cleanup::delete_attachment_if_orphan_in_dir(pool, data_dir, &att_id)
            .await?;
    }

    Ok(removed_count)
}

fn collect_metadata_strings(meta: &Value) -> String {
    let Some(map) = meta.as_object() else {
        return String::new();
    };
    let mut parts = Vec::new();
    for val in map.values() {
        match val {
            Value::String(s) if !s.trim().is_empty() => parts.push(s.trim().to_string()),
            Value::Number(n) => parts.push(n.to_string()),
            _ => {}
        }
    }
    parts.join(" ")
}

/// Rebuilds the `search_index` entry for a single active Media item, including metadata values,
/// parent title/collection names, and all multilingual aliases of its assigned tags.
pub async fn reindex_media_item(pool: &SqlitePool, item: &MediaItemDto) -> Result<(), String> {
    if item.deleted_at.is_some() {
        let _ = search_repo::delete_index_entry(pool, &item.id).await?;
        return Ok(());
    }

    let tags: Vec<Tag> = sqlx::query_as::<_, Tag>(
        r#"
        SELECT t.id, t.color, t.name_es, t.name_en, t.name_jp, t.name_romaji,
               t.aliases_text, t.created_at, t.updated_at, t.deleted_at
        FROM tags t
        INNER JOIN media_item_tags mit ON mit.tag_id = t.id
        WHERE mit.item_id = ?1 AND t.deleted_at IS NULL
        ORDER BY t.name_es COLLATE NOCASE ASC
        "#,
    )
    .bind(&item.id)
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error cargando tags para indexar Media: {}", e))?;

    let mut tag_parts = Vec::new();
    let mut previews = Vec::new();
    for (idx, tag) in tags.iter().enumerate() {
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

    let meta_text = collect_metadata_strings(&item.metadata);
    let joined_tags = tag_parts.join(" ");
    let searchable = build_searchable_text(&[
        Some(item.title_name.as_str()),
        Some(item.collection_name.as_str()),
        Some(item.title.as_str()),
        item.alt_title_en.as_deref(),
        item.alt_title_jp.as_deref(),
        item.alt_title_romaji.as_deref(),
        item.synopsis.as_deref(),
        item.notes.as_deref(),
        Some(meta_text.as_str()),
        Some(joined_tags.as_str()),
    ]);

    search_repo::upsert_index_entry(
        pool,
        &SearchIndexEntry {
            entity_type: "media_item".into(),
            entity_id: item.id.clone(),
            module: "media".into(),
            title_display: item.title.clone(),
            thumb_path: item.cover_thumb_path.clone().unwrap_or_default(),
            tags_preview: Value::Array(previews).to_string(),
            searchable_text: searchable,
        },
    )
    .await
}

pub async fn reindex_media_items_for_tag(pool: &SqlitePool, tag_id: &str) -> Result<(), String> {
    let ids: Vec<(String,)> = sqlx::query_as(
        r#"
        SELECT mi.id
        FROM media_items mi
        INNER JOIN media_item_tags mit ON mit.item_id = mi.id
        WHERE mit.tag_id = ?1 AND mi.deleted_at IS NULL
        "#,
    )
    .bind(tag_id)
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error buscando fichas Media para tag '{}': {}", tag_id, e))?;

    for (item_id,) in ids {
        if let Some(item) = media_repo::get_item_by_id(pool, &item_id).await? {
            reindex_media_item(pool, &item).await?;
        }
    }
    Ok(())
}

async fn reindex_items_for_collection(pool: &SqlitePool, col_id: &str) -> Result<(), String> {
    let ids: Vec<(String,)> = sqlx::query_as(
        "SELECT id FROM media_items WHERE collection_id = ?1 AND deleted_at IS NULL",
    )
    .bind(col_id)
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error consultando fichas para reindexar colección: {}", e))?;

    for (item_id,) in ids {
        if let Some(item) = media_repo::get_item_by_id(pool, &item_id).await? {
            reindex_media_item(pool, &item).await?;
        }
    }
    Ok(())
}

async fn reindex_items_for_title(pool: &SqlitePool, title_id: &str) -> Result<(), String> {
    let ids: Vec<(String,)> = sqlx::query_as(
        r#"
        SELECT mi.id
        FROM media_items mi
        INNER JOIN media_collections mc ON mc.id = mi.collection_id
        WHERE mc.title_id = ?1 AND mi.deleted_at IS NULL
        "#,
    )
    .bind(title_id)
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error consultando fichas para reindexar título: {}", e))?;

    for (item_id,) in ids {
        if let Some(item) = media_repo::get_item_by_id(pool, &item_id).await? {
            reindex_media_item(pool, &item).await?;
        }
    }
    Ok(())
}
