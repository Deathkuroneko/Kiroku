use std::collections::HashSet;
use std::path::Path;

use sqlx::SqlitePool;
use tauri::AppHandle;

use crate::application::attachment_cleanup;
use crate::domain::common::{now_iso, PageResponse};
use crate::domain::search::SearchIndexEntry;
use crate::domain::tech::{
    TechCategory, TechCategoryInput, TechGalleryItem, TechLinkedSubtitleRef, TechListQuery,
    TechSnippetDto, TechSnippetInput, TechSubtitle, TechSubtitleInput, TechTitle, TechTitleInput,
    TechTitleNode,
};
use crate::infrastructure::db::text_normalizer::build_searchable_text;
use crate::infrastructure::paths::app_data_root;
use crate::infrastructure::repositories::{search_repo, tech_repo, tombstones_repo};

pub async fn get_tree(pool: &SqlitePool) -> Result<Vec<TechTitleNode>, String> {
    tech_repo::list_tree(pool).await
}

pub async fn save_title(
    pool: &SqlitePool,
    id_opt: Option<&str>,
    input: &TechTitleInput,
) -> Result<TechTitle, String> {
    let saved = tech_repo::save_title(pool, id_opt, input).await?;
    if id_opt.is_some() {
        reindex_snippets_for_title(pool, &saved.id).await?;
    }
    Ok(saved)
}

pub async fn delete_title(pool: &SqlitePool, id: &str) -> Result<u64, String> {
    let ids = tech_repo::soft_delete_title(pool, id).await?;
    let now = now_iso();
    tombstones_repo::record_tombstones_batch(pool, "tech", &ids, &now).await?;
    for snip_id in &ids {
        let _ = search_repo::delete_index_entry(pool, snip_id).await?;
    }
    Ok(ids.len() as u64)
}

pub async fn reorder_titles(pool: &SqlitePool, ordered_ids: &[String]) -> Result<(), String> {
    tech_repo::reorder_titles(pool, ordered_ids).await
}

pub async fn save_category(
    pool: &SqlitePool,
    id_opt: Option<&str>,
    input: &TechCategoryInput,
) -> Result<TechCategory, String> {
    let saved = tech_repo::save_category(pool, id_opt, input).await?;
    if id_opt.is_some() {
        reindex_snippets_for_category(pool, &saved.id).await?;
    }
    Ok(saved)
}

pub async fn delete_category(pool: &SqlitePool, id: &str) -> Result<u64, String> {
    let ids = tech_repo::soft_delete_category(pool, id).await?;
    let now = now_iso();
    tombstones_repo::record_tombstones_batch(pool, "tech", &ids, &now).await?;
    for snip_id in &ids {
        let _ = search_repo::delete_index_entry(pool, snip_id).await?;
    }
    Ok(ids.len() as u64)
}

pub async fn reorder_categories(
    pool: &SqlitePool,
    title_id: &str,
    ordered_ids: &[String],
) -> Result<(), String> {
    tech_repo::reorder_categories(pool, title_id, ordered_ids).await
}

pub async fn save_subtitle(
    pool: &SqlitePool,
    id_opt: Option<&str>,
    input: &TechSubtitleInput,
) -> Result<TechSubtitle, String> {
    let saved = tech_repo::save_subtitle(pool, id_opt, input).await?;
    if id_opt.is_some() {
        reindex_snippets_for_subtitle(pool, &saved.id).await?;
    }
    Ok(saved)
}

pub async fn delete_subtitle(pool: &SqlitePool, id: &str) -> Result<u64, String> {
    let ids = tech_repo::soft_delete_subtitle(pool, id).await?;
    let now = now_iso();
    tombstones_repo::record_tombstones_batch(pool, "tech", &ids, &now).await?;
    for snip_id in &ids {
        let _ = search_repo::delete_index_entry(pool, snip_id).await?;
    }
    Ok(ids.len() as u64)
}

pub async fn reorder_subtitles(
    pool: &SqlitePool,
    category_id: &str,
    ordered_ids: &[String],
) -> Result<(), String> {
    tech_repo::reorder_subtitles(pool, category_id, ordered_ids).await
}

pub async fn list_primary_subtitles(
    pool: &SqlitePool,
) -> Result<Vec<TechLinkedSubtitleRef>, String> {
    tech_repo::list_primary_subtitles(pool).await
}

pub async fn get_subtitle_associations(
    pool: &SqlitePool,
    subtitle_id: &str,
) -> Result<Vec<TechLinkedSubtitleRef>, String> {
    tech_repo::get_subtitle_associations(pool, subtitle_id).await
}

pub async fn list_snippets(
    pool: &SqlitePool,
    query: &TechListQuery,
) -> Result<PageResponse<TechSnippetDto>, String> {
    tech_repo::list_snippets_paginated(pool, query).await
}

pub async fn get_snippet(pool: &SqlitePool, id: &str) -> Result<Option<TechSnippetDto>, String> {
    tech_repo::get_snippet_by_id(pool, id).await
}

pub async fn save_snippet(
    pool: &SqlitePool,
    id_opt: Option<&str>,
    input: &TechSnippetInput,
) -> Result<TechSnippetDto, String> {
    save_snippet_with_data_dir(pool, None, id_opt, input).await
}

pub async fn save_snippet_with_data_dir(
    pool: &SqlitePool,
    data_dir: Option<&Path>,
    id_opt: Option<&str>,
    input: &TechSnippetInput,
) -> Result<TechSnippetDto, String> {
    let prev_attachment_id: Option<String> = if let Some(existing_id) = id_opt {
        sqlx::query_scalar("SELECT attachment_id FROM tech_snippets WHERE id = ?1")
            .bind(existing_id)
            .fetch_optional(pool)
            .await
            .map_err(|e| format!("Error consultando portada previa del snippet: {}", e))?
            .flatten()
    } else {
        None
    };

    let saved = tech_repo::save_snippet(pool, id_opt, input).await?;
    tombstones_repo::clear_tombstone(pool, "tech", &saved.id).await?;
    reindex_tech_snippet(pool, &saved).await?;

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

pub async fn toggle_favorite(pool: &SqlitePool, id: &str) -> Result<bool, String> {
    tech_repo::toggle_favorite(pool, id).await
}

pub async fn toggle_block_collapsed(pool: &SqlitePool, block_id: &str) -> Result<bool, String> {
    tech_repo::toggle_block_collapsed(pool, block_id).await
}

pub async fn soft_delete_snippet(pool: &SqlitePool, id: &str) -> Result<bool, String> {
    let removed = tech_repo::soft_delete_snippet(pool, id).await?;
    if removed {
        tombstones_repo::record_tombstone(pool, "tech", id, &now_iso()).await?;
        let _ = search_repo::delete_index_entry(pool, id).await?;
    }
    Ok(removed)
}

pub async fn list_trash(pool: &SqlitePool) -> Result<Vec<TechSnippetDto>, String> {
    tech_repo::list_trash_snippets(pool).await
}

pub async fn restore_snippet(pool: &SqlitePool, id: &str) -> Result<Option<TechSnippetDto>, String> {
    let restored = tech_repo::restore_snippet(pool, id).await?;
    if let Some(ref snip) = restored {
        tombstones_repo::clear_tombstone(pool, "tech", &snip.id).await?;
        reindex_tech_snippet(pool, snip).await?;
    }
    Ok(restored)
}

pub async fn hard_delete_snippet(pool: &SqlitePool, id: &str) -> Result<bool, String> {
    hard_delete_snippet_with_data_dir(pool, None, id).await
}

pub async fn hard_delete_snippet_with_data_dir(
    pool: &SqlitePool,
    data_dir: Option<&Path>,
    id: &str,
) -> Result<bool, String> {
    let prev_attachment_id: Option<String> =
        sqlx::query_scalar("SELECT attachment_id FROM tech_snippets WHERE id = ?1")
            .bind(id)
            .fetch_optional(pool)
            .await
            .map_err(|e| format!("Error consultando portada del snippet antes de borrar: {}", e))?
            .flatten();

    let removed = tech_repo::hard_delete_snippet(pool, id).await?;
    if removed {
        tombstones_repo::record_tombstone(pool, "tech", id, &now_iso()).await?;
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
        .map_err(|e| format!("Error iniciando vaciado de papelera Tech: {}", e))?;

    let rows: Vec<(String, Option<String>)> =
        sqlx::query_as("SELECT id, attachment_id FROM tech_snippets WHERE deleted_at IS NOT NULL")
            .fetch_all(&mut *tx)
            .await
            .map_err(|e| format!("Error consultando papelera Tech: {}", e))?;

    let removed_count = rows.len() as u64;

    sqlx::query("DELETE FROM tech_snippets WHERE deleted_at IS NOT NULL")
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Error vaciando snippets de papelera Tech: {}", e))?;

    sqlx::query(
        "DELETE FROM tech_subtitles WHERE deleted_at IS NOT NULL AND id NOT IN (SELECT subtitle_id FROM tech_snippets)",
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error limpiando subtítulos eliminados de Tech: {}", e))?;

    sqlx::query(
        "DELETE FROM tech_categories WHERE deleted_at IS NOT NULL AND id NOT IN (SELECT category_id FROM tech_subtitles)",
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error limpiando categorías eliminadas de Tech: {}", e))?;

    sqlx::query(
        "DELETE FROM tech_titles WHERE deleted_at IS NOT NULL AND id NOT IN (SELECT title_id FROM tech_categories)",
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error limpiando títulos eliminados de Tech: {}", e))?;

    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando vaciado de papelera Tech: {}", e))?;

    let now = now_iso();
    let mut removed_ids = Vec::with_capacity(rows.len());
    let mut att_ids = HashSet::new();
    for (snip_id, att_opt) in rows {
        let _ = search_repo::delete_index_entry(pool, &snip_id).await?;
        removed_ids.push(snip_id);
        if let Some(att_id) = att_opt {
            att_ids.insert(att_id);
        }
    }
    tombstones_repo::record_tombstones_batch(pool, "tech", &removed_ids, &now).await?;
    for att_id in att_ids {
        let _ = attachment_cleanup::delete_attachment_if_orphan_in_dir(pool, data_dir, &att_id)
            .await?;
    }

    Ok(removed_count)
}

pub async fn list_gallery(pool: &SqlitePool) -> Result<Vec<TechGalleryItem>, String> {
    tech_repo::list_gallery_items(pool).await
}

pub async fn reindex_tech_snippet(pool: &SqlitePool, snip: &TechSnippetDto) -> Result<(), String> {
    if snip.deleted_at.is_some() {
        let _ = search_repo::delete_index_entry(pool, &snip.id).await?;
        return Ok(());
    }

    let mut block_parts: Vec<String> = Vec::new();
    for b in &snip.blocks {
        if let Some(t) = &b.title {
            block_parts.push(t.clone());
        }
        if let Some(lang) = &b.language {
            block_parts.push(lang.clone());
        }
        block_parts.push(b.content.clone());
    }
    let joined_blocks = block_parts.join(" ");

    let searchable = build_searchable_text(&[
        Some(snip.title_name.as_str()),
        Some(snip.category_name.as_str()),
        Some(snip.subtitle_name.as_str()),
        Some(snip.title.as_str()),
        snip.description.as_deref(),
        Some(joined_blocks.as_str()),
    ]);

    search_repo::upsert_index_entry(
        pool,
        &SearchIndexEntry {
            entity_type: "tech_snippet".into(),
            entity_id: snip.id.clone(),
            module: "tech".into(),
            title_display: snip.title.clone(),
            thumb_path: snip.cover_thumb_path.clone().unwrap_or_default(),
            tags_preview: "[]".into(),
            searchable_text: searchable,
        },
    )
    .await
}

async fn reindex_snippets_for_subtitle(pool: &SqlitePool, sub_id: &str) -> Result<(), String> {
    let ids: Vec<(String,)> = sqlx::query_as(
        "SELECT id FROM tech_snippets WHERE subtitle_id = ?1 AND deleted_at IS NULL",
    )
    .bind(sub_id)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())?;
    for (id,) in ids {
        if let Some(snip) = tech_repo::get_snippet_by_id(pool, &id).await? {
            reindex_tech_snippet(pool, &snip).await?;
        }
    }
    Ok(())
}

async fn reindex_snippets_for_category(pool: &SqlitePool, cat_id: &str) -> Result<(), String> {
    let ids: Vec<(String,)> = sqlx::query_as(
        r#"
        SELECT s.id FROM tech_snippets s
        INNER JOIN tech_subtitles sub ON sub.id = s.subtitle_id
        WHERE sub.category_id = ?1 AND s.deleted_at IS NULL
        "#,
    )
    .bind(cat_id)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())?;
    for (id,) in ids {
        if let Some(snip) = tech_repo::get_snippet_by_id(pool, &id).await? {
            reindex_tech_snippet(pool, &snip).await?;
        }
    }
    Ok(())
}

async fn reindex_snippets_for_title(pool: &SqlitePool, title_id: &str) -> Result<(), String> {
    let ids: Vec<(String,)> = sqlx::query_as(
        r#"
        SELECT s.id FROM tech_snippets s
        INNER JOIN tech_subtitles sub ON sub.id = s.subtitle_id
        INNER JOIN tech_categories c ON c.id = sub.category_id
        WHERE c.title_id = ?1 AND s.deleted_at IS NULL
        "#,
    )
    .bind(title_id)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())?;
    for (id,) in ids {
        if let Some(snip) = tech_repo::get_snippet_by_id(pool, &id).await? {
            reindex_tech_snippet(pool, &snip).await?;
        }
    }
    Ok(())
}
