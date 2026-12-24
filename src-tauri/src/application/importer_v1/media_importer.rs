use serde_json::{json, Map, Value};
use sqlx::SqliteConnection;

use super::models::{
    normalize_media_status, normalize_media_subtype, parse_year_value, ImportV1Summary,
    LegacyMediaCard, LegacyTitle,
};
use super::{link_attachment, AttachmentCache, ProcessedMap, TagLookup};
use crate::domain::common::new_id;
use crate::domain::search::SearchIndexEntry;
use crate::infrastructure::db::text_normalizer::build_searchable_text;
use crate::infrastructure::repositories::search_repo;

const METADATA_KEYS: [&str; 8] = [
    "studio",
    "author",
    "developer",
    "seasons",
    "episodes",
    "chapters",
    "platform",
    "hoursPlayed",
];

#[allow(clippy::too_many_arguments)]
pub(super) async fn import_media_title(
    conn: &mut SqliteConnection,
    title: &LegacyTitle,
    pos: i64,
    now: &str,
    tag_lookup: &TagLookup,
    processed: &ProcessedMap,
    att_cache: &mut AttachmentCache,
    summary: &mut ImportV1Summary,
) -> Result<(), String> {
    let title_id = new_id();
    let title_name = if title.name.trim().is_empty() {
        "Biblioteca"
    } else {
        title.name.trim()
    };

    sqlx::query(
        "INSERT INTO media_titles (id, name, position, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)",
    )
    .bind(&title_id)
    .bind(title_name)
    .bind(pos)
    .bind(now)
    .execute(&mut *conn)
    .await
    .map_err(|e| format!("Error importando media_title '{}': {}", title_name, e))?;

    for (col_pos, col) in title.collections.iter().enumerate() {
        let col_id = new_id();
        let col_name = if col.name.trim().is_empty() {
            "General"
        } else {
            col.name.trim()
        };

        sqlx::query(
            "INSERT INTO media_collections (id, title_id, name, position, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
        )
        .bind(&col_id)
        .bind(&title_id)
        .bind(col_name)
        .bind(col_pos as i64)
        .bind(now)
        .execute(&mut *conn)
        .await
        .map_err(|e| format!("Error importando media_collection '{}': {}", col_name, e))?;

        for (item_pos, card) in col.cards.iter().enumerate() {
            import_media_card(
                conn,
                &col_id,
                title_name,
                col_name,
                card,
                item_pos as i64,
                now,
                tag_lookup,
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
async fn import_media_card(
    conn: &mut SqliteConnection,
    col_id: &str,
    title_name: &str,
    col_name: &str,
    card: &LegacyMediaCard,
    pos: i64,
    now: &str,
    tag_lookup: &TagLookup,
    processed: &ProcessedMap,
    att_cache: &mut AttachmentCache,
    summary: &mut ImportV1Summary,
) -> Result<(), String> {
    let item_id = new_id();
    let item_title = if card.title.trim().is_empty() {
        "Ficha"
    } else {
        card.title.trim()
    };
    let subtype = normalize_media_subtype(card.subtype.as_deref());
    let status = normalize_media_status(card.status.as_deref());
    let release_year = parse_year_value(card.year.as_ref());
    let alt_en = card.alt_title_en.clone().or_else(|| card.alt_title.clone());

    let mut metadata_map = Map::new();
    for key in METADATA_KEYS {
        if let Some(val) = card.extra.get(key) {
            metadata_map.insert(key.to_string(), val.clone());
        }
    }
    let metadata_json = Value::Object(metadata_map).to_string();
    let links_json = serde_json::to_string(
        &card
            .links
            .iter()
            .map(|l| json!({ "label": l.label, "url": l.url }))
            .collect::<Vec<_>>(),
    )
    .unwrap_or_else(|_| "[]".into());
    let custom_fields_json = serde_json::to_string(
        &card
            .custom_fields
            .iter()
            .map(|f| json!({ "key": f.key, "value": f.value }))
            .collect::<Vec<_>>(),
    )
    .unwrap_or_else(|_| "[]".into());

    let (att_id, thumb_path) =
        link_attachment(conn, card.image.as_deref(), processed, att_cache, summary).await?;

    sqlx::query(
        r#"
        INSERT INTO media_items (
            id, collection_id, subtype, title, alt_title_en, alt_title_jp, alt_title_romaji,
            status, release_year, synopsis, notes, attachment_id,
            metadata_json, links_json, custom_fields_json, position, created_at, updated_at
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?17)
        "#,
    )
    .bind(&item_id)
    .bind(col_id)
    .bind(subtype)
    .bind(item_title)
    .bind(&alt_en)
    .bind(&card.alt_title_jp)
    .bind(&card.alt_title_romaji)
    .bind(&status)
    .bind(release_year)
    .bind(&card.synopsis)
    .bind(&card.notes)
    .bind(&att_id)
    .bind(&metadata_json)
    .bind(&links_json)
    .bind(&custom_fields_json)
    .bind(pos)
    .bind(now)
    .execute(&mut *conn)
    .await
    .map_err(|e| format!("Error importando media_item '{}': {}", item_title, e))?;

    let mut tag_names: Vec<String> = Vec::new();
    let mut tag_previews: Vec<Value> = Vec::new();
    for raw_tag in &card.tags {
        if let Some((tag_id, tag_name, tag_color)) =
            tag_lookup.get(raw_tag).or_else(|| tag_lookup.get(&raw_tag.to_lowercase()))
        {
            let _ = sqlx::query(
                "INSERT OR IGNORE INTO media_item_tags (item_id, tag_id) VALUES (?1, ?2)",
            )
            .bind(&item_id)
            .bind(tag_id)
            .execute(&mut *conn)
            .await;
            tag_names.push(tag_name.clone());
            tag_previews.push(json!({ "name": tag_name, "color": tag_color }));
        }
    }

    let joined_tags = tag_names.join(" ");
    let searchable = build_searchable_text(&[
        Some(title_name),
        Some(col_name),
        Some(item_title),
        alt_en.as_deref(),
        card.alt_title_jp.as_deref(),
        card.alt_title_romaji.as_deref(),
        card.synopsis.as_deref(),
        Some(joined_tags.as_str()),
    ]);

    search_repo::upsert_index_entry_conn(
        conn,
        &SearchIndexEntry {
            entity_type: "media_item".into(),
            entity_id: item_id,
            module: "media".into(),
            title_display: item_title.to_string(),
            thumb_path,
            tags_preview: Value::Array(tag_previews).to_string(),
            searchable_text: searchable,
        },
    )
    .await?;

    summary.media_items_imported += 1;
    Ok(())
}
