use serde_json::{json, Value};
use sqlx::SqlitePool;

use crate::domain::common::now_iso;
use crate::domain::links::{
    normalize_link_url, validate_and_normalize_url, LinkDuplicateMatchDto, LinkFilterQuery,
    LinkFolderDto, LinkItemDto, PaginatedLinksDto, SaveLinkFolderInput, SaveLinkInput,
    DEFAULT_LINK_KIND,
};
use crate::domain::search::SearchIndexEntry;
use crate::infrastructure::db::text_normalizer::build_searchable_text;
use crate::infrastructure::repositories::{links_repo, search_repo, tombstones_repo};

pub async fn list_folders(pool: &SqlitePool) -> Result<Vec<LinkFolderDto>, String> {
    links_repo::list_folders(pool).await
}

pub async fn save_folder(
    pool: &SqlitePool,
    input: &SaveLinkFolderInput,
) -> Result<LinkFolderDto, String> {
    let is_update = input
        .id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .is_some();
    let saved = links_repo::save_folder(pool, input).await?;
    if is_update {
        let affected_ids = links_repo::list_active_link_ids_in_folder(pool, &saved.id).await?;
        for link_id in affected_ids {
            if let Some(item) = links_repo::get_by_id(pool, &link_id).await? {
                reindex_link(pool, &item).await?;
            }
        }
    }
    Ok(saved)
}

pub async fn delete_folder(pool: &SqlitePool, id: &str) -> Result<u64, String> {
    let affected_ids = links_repo::delete_folder(pool, id).await?;
    for link_id in &affected_ids {
        if let Some(item) = links_repo::get_by_id(pool, link_id).await? {
            reindex_link(pool, &item).await?;
        }
    }
    Ok(affected_ids.len() as u64)
}

pub async fn list_links(
    pool: &SqlitePool,
    query: &LinkFilterQuery,
) -> Result<PaginatedLinksDto, String> {
    links_repo::list_paginated(pool, query).await
}

pub async fn get_by_id(pool: &SqlitePool, id: &str) -> Result<Option<LinkItemDto>, String> {
    links_repo::get_by_id(pool, id).await
}

pub async fn save_link(
    pool: &SqlitePool,
    input: &SaveLinkInput,
) -> Result<LinkItemDto, String> {
    if input.title.trim().is_empty() {
        return Err("El título del recurso no puede estar vacío.".into());
    }

    let (stored_url, url_normalized) = validate_and_normalize_url(&input.url)?;

    let trimmed_kind = input.kind.trim();
    let kind = if trimmed_kind.is_empty() {
        DEFAULT_LINK_KIND
    } else {
        trimmed_kind
    };

    let saved = links_repo::save_link(pool, input, &stored_url, &url_normalized, kind).await?;
    tombstones_repo::clear_tombstone(pool, "links", &saved.id).await?;
    reindex_link(pool, &saved).await?;
    Ok(saved)
}

pub async fn toggle_favorite(pool: &SqlitePool, id: &str) -> Result<Option<LinkItemDto>, String> {
    links_repo::toggle_favorite(pool, id).await
}

pub async fn check_duplicate_url(
    pool: &SqlitePool,
    url: &str,
    exclude_id: Option<&str>,
) -> Result<Vec<LinkDuplicateMatchDto>, String> {
    let norm = normalize_link_url(url);
    if norm.is_empty() {
        return Ok(Vec::new());
    }
    links_repo::find_duplicates_by_url(pool, &norm, exclude_id).await
}

pub async fn list_kinds(pool: &SqlitePool) -> Result<Vec<String>, String> {
    links_repo::list_distinct_kinds(pool).await
}

pub async fn soft_delete(pool: &SqlitePool, id: &str) -> Result<bool, String> {
    let deleted = links_repo::soft_delete(pool, id).await?;
    if deleted {
        let _ = search_repo::delete_index_entry(pool, id).await?;
        tombstones_repo::record_tombstone(pool, "links", id, &now_iso()).await?;
    }
    Ok(deleted)
}

pub async fn restore(pool: &SqlitePool, id: &str) -> Result<Option<LinkItemDto>, String> {
    let restored = links_repo::restore(pool, id).await?;
    if let Some(item) = &restored {
        tombstones_repo::clear_tombstone(pool, "links", &item.id).await?;
        reindex_link(pool, item).await?;
    }
    Ok(restored)
}

pub async fn hard_delete(pool: &SqlitePool, id: &str) -> Result<bool, String> {
    let deleted = links_repo::hard_delete(pool, id).await?;
    if deleted {
        let _ = search_repo::delete_index_entry(pool, id).await?;
        tombstones_repo::record_tombstone(pool, "links", id, &now_iso()).await?;
    }
    Ok(deleted)
}

pub async fn list_trash(pool: &SqlitePool) -> Result<Vec<LinkItemDto>, String> {
    links_repo::list_trash(pool).await
}

pub async fn empty_trash(pool: &SqlitePool) -> Result<u64, String> {
    let removed_ids = links_repo::empty_trash(pool).await?;
    let now = now_iso();
    for id in &removed_ids {
        let _ = search_repo::delete_index_entry(pool, id).await?;
    }
    tombstones_repo::record_tombstones_batch(pool, "links", &removed_ids, &now).await?;
    Ok(removed_ids.len() as u64)
}

pub async fn reindex_link(pool: &SqlitePool, item: &LinkItemDto) -> Result<(), String> {
    if item.deleted_at.is_some() {
        let _ = search_repo::delete_index_entry(pool, &item.id).await?;
        return Ok(());
    }

    let mut tag_parts = Vec::new();
    let mut previews = Vec::new();
    for (idx, tag) in item.tags.iter().enumerate() {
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

    let joined_tags = tag_parts.join(" ");
    let searchable = build_searchable_text(&[
        Some(item.title.as_str()),
        Some(item.url.as_str()),
        Some(item.notes.as_str()),
        Some(item.kind.as_str()),
        item.folder_name.as_deref(),
        Some(joined_tags.as_str()),
    ]);

    search_repo::upsert_index_entry(
        pool,
        &SearchIndexEntry {
            entity_type: "link".into(),
            entity_id: item.id.clone(),
            module: "links".into(),
            title_display: item.title.clone(),
            thumb_path: String::new(),
            tags_preview: Value::Array(previews).to_string(),
            searchable_text: searchable,
        },
    )
    .await
}

pub async fn reindex_links_for_tag(pool: &SqlitePool, tag_id: &str) -> Result<(), String> {
    let ids: Vec<(String,)> = sqlx::query_as(
        r#"
        SELECT l.id
        FROM links l
        INNER JOIN link_tags lt ON lt.link_id = l.id
        WHERE lt.tag_id = ?1 AND l.deleted_at IS NULL
        "#,
    )
    .bind(tag_id)
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error buscando recursos para tag '{}': {}", tag_id, e))?;

    for (link_id,) in ids {
        if let Some(item) = links_repo::get_by_id(pool, &link_id).await? {
            reindex_link(pool, &item).await?;
        }
    }
    Ok(())
}
