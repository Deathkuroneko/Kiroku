use std::collections::HashMap;

use sqlx::SqliteConnection;

use super::models::{ImportV1Summary, LegacySnippet, LegacySubtitle, LegacyTitle};
use super::{link_attachment, AttachmentCache, ProcessedMap};
use crate::domain::common::new_id;
use crate::domain::search::SearchIndexEntry;
use crate::infrastructure::db::text_normalizer::build_searchable_text;
use crate::infrastructure::repositories::search_repo;

pub(super) async fn import_tech_title(
    conn: &mut SqliteConnection,
    title: &LegacyTitle,
    pos: i64,
    now: &str,
    processed: &ProcessedMap,
    att_cache: &mut AttachmentCache,
    summary: &mut ImportV1Summary,
) -> Result<(), String> {
    let title_id = new_id();
    let title_name = if title.name.trim().is_empty() {
        "Sin título"
    } else {
        title.name.trim()
    };

    sqlx::query(
        "INSERT INTO tech_titles (id, name, position, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)",
    )
    .bind(&title_id)
    .bind(title_name)
    .bind(pos)
    .bind(now)
    .execute(&mut *conn)
    .await
    .map_err(|e| format!("Error importando tech_title '{}': {}", title_name, e))?;

    let mut legacy_sub_map: HashMap<String, String> = HashMap::new();
    let mut pending_links: Vec<(String, String)> = Vec::new();

    if !title.categories.is_empty() {
        for (cat_pos, cat) in title.categories.iter().enumerate() {
            let cat_name = if cat.name.trim().is_empty() {
                "General"
            } else {
                cat.name.trim()
            };
            let color = cat.color.as_deref().unwrap_or("blue");
            import_category_with_subtitles(
                conn,
                &title_id,
                title_name,
                cat_name,
                color,
                cat_pos as i64,
                &cat.subtitles,
                now,
                processed,
                att_cache,
                &mut legacy_sub_map,
                &mut pending_links,
                summary,
            )
            .await?;
        }
    } else if !title.subcategories.is_empty() {
        import_category_with_subtitles(
            conn,
            &title_id,
            title_name,
            "General",
            "blue",
            0,
            &title.subcategories,
            now,
            processed,
            att_cache,
            &mut legacy_sub_map,
            &mut pending_links,
            summary,
        )
        .await?;
    }

    for (sec_id, old_primary_id) in pending_links {
        if let Some(prim_id) = legacy_sub_map.get(&old_primary_id) {
            let _ = sqlx::query(
                "INSERT OR IGNORE INTO tech_subtitle_links (secondary_subtitle_id, primary_subtitle_id) VALUES (?1, ?2)",
            )
            .bind(&sec_id)
            .bind(prim_id)
            .execute(&mut *conn)
            .await;
        }
    }

    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn import_category_with_subtitles(
    conn: &mut SqliteConnection,
    title_id: &str,
    title_name: &str,
    cat_name: &str,
    color: &str,
    cat_pos: i64,
    subtitles: &[LegacySubtitle],
    now: &str,
    processed: &ProcessedMap,
    att_cache: &mut AttachmentCache,
    legacy_sub_map: &mut HashMap<String, String>,
    pending_links: &mut Vec<(String, String)>,
    summary: &mut ImportV1Summary,
) -> Result<(), String> {
    let cat_id = new_id();
    sqlx::query(
        "INSERT INTO tech_categories (id, title_id, name, color, position, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
    )
    .bind(&cat_id)
    .bind(title_id)
    .bind(cat_name)
    .bind(color)
    .bind(cat_pos)
    .bind(now)
    .execute(&mut *conn)
    .await
    .map_err(|e| format!("Error importando tech_category '{}': {}", cat_name, e))?;

    for (sub_pos, sub) in subtitles.iter().enumerate() {
        let sub_id = new_id();
        let sub_name = if sub.name.trim().is_empty() {
            "General"
        } else {
            sub.name.trim()
        };
        let is_primary = sub.is_primary.unwrap_or_else(|| {
            !matches!(sub.subtitle_type.as_deref(), Some("secondary" | "secundario"))
        });

        sqlx::query(
            "INSERT INTO tech_subtitles (id, category_id, name, is_primary, position, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
        )
        .bind(&sub_id)
        .bind(&cat_id)
        .bind(sub_name)
        .bind(if is_primary { 1_i64 } else { 0_i64 })
        .bind(sub_pos as i64)
        .bind(now)
        .execute(&mut *conn)
        .await
        .map_err(|e| format!("Error importando tech_subtitle '{}': {}", sub_name, e))?;

        if let Some(old_id) = &sub.id {
            legacy_sub_map.insert(old_id.clone(), sub_id.clone());
        }
        for target in &sub.linked_ids {
            pending_links.push((sub_id.clone(), target.clone()));
        }

        for (snip_pos, snip) in sub.snippets.iter().enumerate() {
            import_snippet(
                conn,
                &sub_id,
                title_name,
                cat_name,
                sub_name,
                snip,
                snip_pos as i64,
                now,
                processed,
                att_cache,
                summary,
            )
            .await?;
        }
    }

    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn import_snippet(
    conn: &mut SqliteConnection,
    sub_id: &str,
    title_name: &str,
    cat_name: &str,
    sub_name: &str,
    snip: &LegacySnippet,
    pos: i64,
    now: &str,
    processed: &ProcessedMap,
    att_cache: &mut AttachmentCache,
    summary: &mut ImportV1Summary,
) -> Result<(), String> {
    let snip_id = new_id();
    let snip_title = if snip.title.trim().is_empty() {
        "Snippet"
    } else {
        snip.title.trim()
    };
    let (att_id, thumb_path) =
        link_attachment(conn, snip.image.as_deref(), processed, att_cache, summary).await?;

    sqlx::query(
        "INSERT INTO tech_snippets (id, subtitle_id, title, description, is_favorite, attachment_id, position, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8)",
    )
    .bind(&snip_id)
    .bind(sub_id)
    .bind(snip_title)
    .bind(&snip.description)
    .bind(if snip.is_favorite { 1_i64 } else { 0_i64 })
    .bind(&att_id)
    .bind(pos)
    .bind(now)
    .execute(&mut *conn)
    .await
    .map_err(|e| format!("Error importando tech_snippet '{}': {}", snip_title, e))?;

    let mut block_texts: Vec<String> = Vec::new();
    if !snip.blocks.is_empty() {
        for (b_pos, blk) in snip.blocks.iter().enumerate() {
            let b_type = if matches!(blk.block_type.as_deref(), Some("text")) {
                "text"
            } else {
                "code"
            };
            sqlx::query(
                "INSERT INTO tech_snippet_blocks (id, snippet_id, block_type, title, language, content, is_collapsed, position) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            )
            .bind(new_id())
            .bind(&snip_id)
            .bind(b_type)
            .bind(&blk.title)
            .bind(&blk.language)
            .bind(&blk.content)
            .bind(if blk.is_collapsed { 1_i64 } else { 0_i64 })
            .bind(b_pos as i64)
            .execute(&mut *conn)
            .await
            .map_err(|e| format!("Error importando bloque de snippet: {}", e))?;

            if let Some(t) = &blk.title {
                block_texts.push(t.clone());
            }
            block_texts.push(blk.content.clone());
        }
    } else if let Some(code) = &snip.code {
        sqlx::query(
            "INSERT INTO tech_snippet_blocks (id, snippet_id, block_type, content, is_collapsed, position) VALUES (?1, ?2, 'code', ?3, 0, 0)",
        )
        .bind(new_id())
        .bind(&snip_id)
        .bind(code)
        .execute(&mut *conn)
        .await
        .map_err(|e| format!("Error importando bloque legacy: {}", e))?;
        block_texts.push(code.clone());
    }

    let joined_blocks = block_texts.join(" ");
    let searchable = build_searchable_text(&[
        Some(title_name),
        Some(cat_name),
        Some(sub_name),
        Some(snip_title),
        snip.description.as_deref(),
        Some(joined_blocks.as_str()),
    ]);

    search_repo::upsert_index_entry_conn(
        conn,
        &SearchIndexEntry {
            entity_type: "tech_snippet".into(),
            entity_id: snip_id,
            module: "tech".into(),
            title_display: snip_title.to_string(),
            thumb_path,
            tags_preview: "[]".into(),
            searchable_text: searchable,
        },
    )
    .await?;

    summary.tech_snippets_imported += 1;
    Ok(())
}
