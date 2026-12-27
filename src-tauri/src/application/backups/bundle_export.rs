use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;

use sqlx::{QueryBuilder, Sqlite, SqlitePool};
use tauri::AppHandle;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use super::bundle_models::{
    BundleCounts, BundleExportReport, BundleExportRequest, BundleManifest, BundlePayload,
    BundleScope, BundleTechSubtitleLinkRow, BundleTombstone, BUNDLE_FORMAT_VERSION,
};
use super::incremental::emit_backup_progress;
use crate::domain::common::now_iso;
use crate::infrastructure::paths::{app_data_root, normalize_relative_path};
use crate::infrastructure::repositories::tombstones_repo;

async fn fetch_by_ids<T>(
    pool: &SqlitePool,
    prefix: &str,
    ids: &HashSet<String>,
    suffix: &str,
) -> Result<Vec<T>, String>
where
    T: for<'r> sqlx::FromRow<'r, sqlx::sqlite::SqliteRow> + Send + Unpin,
{
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(prefix);
    qb.push(" (");
    let mut sep = qb.separated(", ");
    for id in ids {
        sep.push_bind(id);
    }
    sep.push_unseparated(") ");
    qb.push(suffix);

    qb.build_query_as::<T>()
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error consultando registros para .dsbundle: {}", e))
}

async fn load_tech_slice(
    pool: &SqlitePool,
    req: &BundleExportRequest,
    payload: &mut BundlePayload,
) -> Result<(), String> {
    let include_all_tech = matches!(req.scope, BundleScope::All | BundleScope::Tech);
    let custom_ids: HashSet<String> = if req.scope == BundleScope::Custom {
        req.tech_snippet_ids
            .iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    } else {
        HashSet::new()
    };

    if !include_all_tech && custom_ids.is_empty() {
        return Ok(());
    }

    payload.tech_snippets = if include_all_tech {
        sqlx::query_as(
            "SELECT id, subtitle_id, title, description, is_favorite, attachment_id, position, created_at, updated_at FROM tech_snippets WHERE deleted_at IS NULL",
        )
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error exportando tech_snippets: {}", e))?
    } else {
        fetch_by_ids(
            pool,
            "SELECT id, subtitle_id, title, description, is_favorite, attachment_id, position, created_at, updated_at FROM tech_snippets WHERE deleted_at IS NULL AND id IN",
            &custom_ids,
            "",
        )
        .await?
    };

    let snip_ids: HashSet<String> = payload.tech_snippets.iter().map(|s| s.id.clone()).collect();
    payload.tech_snippet_blocks = fetch_by_ids(
        pool,
        "SELECT id, snippet_id, block_type, title, language, content, is_collapsed, position FROM tech_snippet_blocks WHERE snippet_id IN",
        &snip_ids,
        "ORDER BY position ASC",
    )
    .await?;

    if include_all_tech {
        payload.tech_titles = sqlx::query_as(
            "SELECT id, name, position, created_at, updated_at FROM tech_titles WHERE deleted_at IS NULL",
        )
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;
        payload.tech_categories = sqlx::query_as(
            "SELECT id, title_id, name, color, position, is_system_default, created_at, updated_at FROM tech_categories WHERE deleted_at IS NULL",
        )
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;
        payload.tech_subtitles = sqlx::query_as(
            "SELECT id, category_id, name, is_primary, position, is_system_default, created_at, updated_at FROM tech_subtitles WHERE deleted_at IS NULL",
        )
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;
    } else {
        let sub_ids: HashSet<String> = payload
            .tech_snippets
            .iter()
            .map(|s| s.subtitle_id.clone())
            .collect();
        payload.tech_subtitles = fetch_by_ids(
            pool,
            "SELECT id, category_id, name, is_primary, position, is_system_default, created_at, updated_at FROM tech_subtitles WHERE id IN",
            &sub_ids,
            "",
        )
        .await?;
        let cat_ids: HashSet<String> = payload
            .tech_subtitles
            .iter()
            .map(|s| s.category_id.clone())
            .collect();
        payload.tech_categories = fetch_by_ids(
            pool,
            "SELECT id, title_id, name, color, position, is_system_default, created_at, updated_at FROM tech_categories WHERE id IN",
            &cat_ids,
            "",
        )
        .await?;
        let title_ids: HashSet<String> = payload
            .tech_categories
            .iter()
            .map(|c| c.title_id.clone())
            .collect();
        payload.tech_titles = fetch_by_ids(
            pool,
            "SELECT id, name, position, created_at, updated_at FROM tech_titles WHERE id IN",
            &title_ids,
            "",
        )
        .await?;
    }

    let valid_sub_ids: HashSet<&str> = payload.tech_subtitles.iter().map(|s| s.id.as_str()).collect();
    if !valid_sub_ids.is_empty() {
        let all_links: Vec<BundleTechSubtitleLinkRow> = sqlx::query_as(
            "SELECT secondary_subtitle_id, primary_subtitle_id FROM tech_subtitle_links",
        )
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;
        payload.tech_subtitle_links = all_links
            .into_iter()
            .filter(|l| {
                valid_sub_ids.contains(l.secondary_subtitle_id.as_str())
                    && valid_sub_ids.contains(l.primary_subtitle_id.as_str())
            })
            .collect();
    }

    Ok(())
}

async fn load_media_slice(
    pool: &SqlitePool,
    req: &BundleExportRequest,
    payload: &mut BundlePayload,
) -> Result<(), String> {
    let include_all = matches!(req.scope, BundleScope::All | BundleScope::Media);
    let custom_ids: HashSet<String> = if req.scope == BundleScope::Custom {
        req.media_item_ids
            .iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    } else {
        HashSet::new()
    };

    if !include_all && custom_ids.is_empty() {
        return Ok(());
    }

    payload.media_items = if include_all {
        sqlx::query_as(
            "SELECT id, collection_id, subtype, title, alt_title_en, alt_title_jp, alt_title_romaji, status, release_year, synopsis, notes, attachment_id, metadata_json, links_json, custom_fields_json, position, created_at, updated_at FROM media_items WHERE deleted_at IS NULL",
        )
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error exportando media_items: {}", e))?
    } else {
        fetch_by_ids(
            pool,
            "SELECT id, collection_id, subtype, title, alt_title_en, alt_title_jp, alt_title_romaji, status, release_year, synopsis, notes, attachment_id, metadata_json, links_json, custom_fields_json, position, created_at, updated_at FROM media_items WHERE deleted_at IS NULL AND id IN",
            &custom_ids,
            "",
        )
        .await?
    };

    let item_ids: HashSet<String> = payload.media_items.iter().map(|i| i.id.clone()).collect();
    payload.media_item_tags = fetch_by_ids(
        pool,
        "SELECT item_id, tag_id FROM media_item_tags WHERE item_id IN",
        &item_ids,
        "",
    )
    .await?;

    if include_all {
        payload.media_titles = sqlx::query_as(
            "SELECT id, name, position, created_at, updated_at FROM media_titles WHERE deleted_at IS NULL",
        )
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;
        payload.media_collections = sqlx::query_as(
            "SELECT id, title_id, name, position, is_system_default, created_at, updated_at FROM media_collections WHERE deleted_at IS NULL",
        )
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;
    } else {
        let col_ids: HashSet<String> = payload
            .media_items
            .iter()
            .map(|i| i.collection_id.clone())
            .collect();
        payload.media_collections = fetch_by_ids(
            pool,
            "SELECT id, title_id, name, position, is_system_default, created_at, updated_at FROM media_collections WHERE id IN",
            &col_ids,
            "",
        )
        .await?;
        let title_ids: HashSet<String> = payload
            .media_collections
            .iter()
            .map(|c| c.title_id.clone())
            .collect();
        payload.media_titles = fetch_by_ids(
            pool,
            "SELECT id, name, position, created_at, updated_at FROM media_titles WHERE id IN",
            &title_ids,
            "",
        )
        .await?;
    }

    Ok(())
}

async fn load_vault_slice(
    pool: &SqlitePool,
    req: &BundleExportRequest,
    payload: &mut BundlePayload,
) -> Result<(), String> {
    if !req.include_vault {
        return Ok(());
    }

    let include_all = matches!(req.scope, BundleScope::All | BundleScope::Vault);
    let custom_ids: HashSet<String> = if req.scope == BundleScope::Custom {
        req.vault_item_ids
            .iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    } else {
        HashSet::new()
    };

    if !include_all && custom_ids.is_empty() {
        return Ok(());
    }

    payload.vault_items = if include_all {
        sqlx::query_as(
            "SELECT id, title, alt_title_en, alt_title_jp, alt_title_romaji, aliases_text, status, version_label, rating, description, notes, attachment_id, execution_type, storage_status, storage_root_id, relative_folder, file_name, file_ext, file_size_bytes, links_json, custom_fields_json, created_at, updated_at FROM vault_items WHERE deleted_at IS NULL",
        )
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error exportando vault_items: {}", e))?
    } else {
        fetch_by_ids(
            pool,
            "SELECT id, title, alt_title_en, alt_title_jp, alt_title_romaji, aliases_text, status, version_label, rating, description, notes, attachment_id, execution_type, storage_status, storage_root_id, relative_folder, file_name, file_ext, file_size_bytes, links_json, custom_fields_json, created_at, updated_at FROM vault_items WHERE deleted_at IS NULL AND id IN",
            &custom_ids,
            "",
        )
        .await?
    };

    let item_ids: HashSet<String> = payload.vault_items.iter().map(|v| v.id.clone()).collect();
    payload.vault_item_tags = fetch_by_ids(
        pool,
        "SELECT item_id, tag_id FROM vault_item_tags WHERE item_id IN",
        &item_ids,
        "",
    )
    .await?;

    Ok(())
}

async fn load_links_slice(
    pool: &SqlitePool,
    req: &BundleExportRequest,
    payload: &mut BundlePayload,
) -> Result<(), String> {
    let include_all = matches!(req.scope, BundleScope::All | BundleScope::Links);
    let custom_ids: HashSet<String> = if req.scope == BundleScope::Custom {
        req.link_ids
            .iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    } else {
        HashSet::new()
    };

    if !include_all && custom_ids.is_empty() {
        return Ok(());
    }

    payload.links = if include_all {
        sqlx::query_as(
            "SELECT id, folder_id, title, url, url_normalized, notes, kind, is_favorite, created_at, updated_at FROM links WHERE deleted_at IS NULL",
        )
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error exportando links: {}", e))?
    } else {
        fetch_by_ids(
            pool,
            "SELECT id, folder_id, title, url, url_normalized, notes, kind, is_favorite, created_at, updated_at FROM links WHERE deleted_at IS NULL AND id IN",
            &custom_ids,
            "",
        )
        .await?
    };

    let link_ids: HashSet<String> = payload.links.iter().map(|l| l.id.clone()).collect();
    payload.link_tags = fetch_by_ids(
        pool,
        "SELECT link_id, tag_id FROM link_tags WHERE link_id IN",
        &link_ids,
        "",
    )
    .await?;

    if include_all {
        payload.link_folders = sqlx::query_as(
            "SELECT id, name, color, sort_order, created_at, updated_at FROM link_folders",
        )
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error exportando link_folders: {}", e))?;
    } else {
        let folder_ids: HashSet<String> = payload
            .links
            .iter()
            .filter_map(|l| l.folder_id.clone())
            .collect();
        payload.link_folders = fetch_by_ids(
            pool,
            "SELECT id, name, color, sort_order, created_at, updated_at FROM link_folders WHERE id IN",
            &folder_ids,
            "",
        )
        .await?;
    }

    Ok(())
}

async fn load_notes_slice(
    pool: &SqlitePool,
    req: &BundleExportRequest,
    payload: &mut BundlePayload,
) -> Result<(), String> {
    let include_all = matches!(req.scope, BundleScope::All | BundleScope::Notes);
    let custom_ids: HashSet<String> = if req.scope == BundleScope::Custom {
        req.note_ids
            .iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    } else {
        HashSet::new()
    };

    if !include_all && custom_ids.is_empty() {
        return Ok(());
    }

    payload.notes = if include_all {
        sqlx::query_as(
            "SELECT id, subtopic_id, title, content, is_favorite, created_at, updated_at FROM notes WHERE deleted_at IS NULL",
        )
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error exportando notes: {}", e))?
    } else {
        fetch_by_ids(
            pool,
            "SELECT id, subtopic_id, title, content, is_favorite, created_at, updated_at FROM notes WHERE deleted_at IS NULL AND id IN",
            &custom_ids,
            "",
        )
        .await?
    };

    let note_ids: HashSet<String> = payload.notes.iter().map(|n| n.id.clone()).collect();
    payload.note_tags = fetch_by_ids(
        pool,
        "SELECT note_id, tag_id FROM note_tags WHERE note_id IN",
        &note_ids,
        "",
    )
    .await?;

    payload.note_attachments = fetch_by_ids(
        pool,
        "SELECT id, note_id, file_path, thumb_path, sha256, created_at FROM note_attachments WHERE note_id IN",
        &note_ids,
        "ORDER BY created_at ASC",
    )
    .await?;

    if include_all {
        payload.note_topics = sqlx::query_as(
            "SELECT id, name, color, sort_order, created_at, updated_at FROM note_topics WHERE deleted_at IS NULL",
        )
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error exportando note_topics: {}", e))?;
        payload.note_subtopics = sqlx::query_as(
            "SELECT id, topic_id, name, is_system_default, sort_order, created_at, updated_at FROM note_subtopics WHERE deleted_at IS NULL",
        )
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error exportando note_subtopics: {}", e))?;
    } else {
        let sub_ids: HashSet<String> = payload
            .notes
            .iter()
            .filter_map(|n| n.subtopic_id.clone())
            .collect();
        payload.note_subtopics = fetch_by_ids(
            pool,
            "SELECT id, topic_id, name, is_system_default, sort_order, created_at, updated_at FROM note_subtopics WHERE id IN",
            &sub_ids,
            "",
        )
        .await?;
        let topic_ids: HashSet<String> = payload
            .note_subtopics
            .iter()
            .map(|s| s.topic_id.clone())
            .collect();
        payload.note_topics = fetch_by_ids(
            pool,
            "SELECT id, name, color, sort_order, created_at, updated_at FROM note_topics WHERE id IN",
            &topic_ids,
            "",
        )
        .await?;
    }

    Ok(())
}

async fn load_dependencies(
    pool: &SqlitePool,
    req: &BundleExportRequest,
    payload: &mut BundlePayload,
) -> Result<(), String> {
    if req.scope == BundleScope::All {
        payload.tags = sqlx::query_as(
            "SELECT id, color, name_es, name_en, name_jp, name_romaji, aliases_text, created_at, updated_at FROM tags WHERE deleted_at IS NULL",
        )
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;
    } else {
        let mut tag_ids: HashSet<String> = HashSet::new();
        for mt in &payload.media_item_tags {
            tag_ids.insert(mt.tag_id.clone());
        }
        for vt in &payload.vault_item_tags {
            tag_ids.insert(vt.tag_id.clone());
        }
        for lt in &payload.link_tags {
            tag_ids.insert(lt.tag_id.clone());
        }
        for nt in &payload.note_tags {
            tag_ids.insert(nt.tag_id.clone());
        }
        payload.tags = fetch_by_ids(
            pool,
            "SELECT id, color, name_es, name_en, name_jp, name_romaji, aliases_text, created_at, updated_at FROM tags WHERE deleted_at IS NULL AND id IN",
            &tag_ids,
            "",
        )
        .await?;
    }

    let mut root_ids: HashSet<String> = HashSet::new();
    for v in &payload.vault_items {
        if let Some(rid) = &v.storage_root_id {
            root_ids.insert(rid.clone());
        }
    }
    if req.scope == BundleScope::All || (req.scope == BundleScope::Vault && req.include_vault) {
        payload.storage_roots = sqlx::query_as(
            "SELECT id, name, location_type, path_windows, path_linux, notes, created_at, updated_at FROM storage_roots",
        )
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;
    } else {
        payload.storage_roots = fetch_by_ids(
            pool,
            "SELECT id, name, location_type, path_windows, path_linux, notes, created_at, updated_at FROM storage_roots WHERE id IN",
            &root_ids,
            "",
        )
        .await?;
    }

    let mut att_ids: HashSet<String> = HashSet::new();
    for s in &payload.tech_snippets {
        if let Some(aid) = &s.attachment_id {
            att_ids.insert(aid.clone());
        }
    }
    for m in &payload.media_items {
        if let Some(aid) = &m.attachment_id {
            att_ids.insert(aid.clone());
        }
    }
    for v in &payload.vault_items {
        if let Some(aid) = &v.attachment_id {
            att_ids.insert(aid.clone());
        }
    }
    payload.attachments = fetch_by_ids(
        pool,
        "SELECT id, sha256_hash, category, relative_path, thumb_path, width, height, size_bytes, created_at FROM attachments WHERE id IN",
        &att_ids,
        "",
    )
    .await?;

    Ok(())
}

async fn load_tombstones(
    pool: &SqlitePool,
    req: &BundleExportRequest,
    payload: &mut BundlePayload,
) -> Result<(), String> {
    if req.scope == BundleScope::Custom {
        payload.tombstones = Vec::new();
        return Ok(());
    }

    let mut modules: Vec<&str> = Vec::new();
    match req.scope {
        BundleScope::All => {
            modules.push("tech");
            modules.push("media");
            modules.push("links");
            modules.push("notes");
            if req.include_vault {
                modules.push("vault");
            }
        }
        BundleScope::Tech => modules.push("tech"),
        BundleScope::Media => modules.push("media"),
        BundleScope::Links => modules.push("links"),
        BundleScope::Notes => modules.push("notes"),
        BundleScope::Vault => {
            if req.include_vault {
                modules.push("vault");
            }
        }
        BundleScope::Custom => {}
    }
    if modules.is_empty() {
        return Ok(());
    }

    let mut active_keys: HashSet<(String, String)> = HashSet::new();
    for s in &payload.tech_snippets {
        active_keys.insert(("tech".into(), s.id.clone()));
    }
    for m in &payload.media_items {
        active_keys.insert(("media".into(), m.id.clone()));
    }
    for v in &payload.vault_items {
        active_keys.insert(("vault".into(), v.id.clone()));
    }
    for l in &payload.links {
        active_keys.insert(("links".into(), l.id.clone()));
    }
    for n in &payload.notes {
        active_keys.insert(("notes".into(), n.id.clone()));
    }

    let mut merged: HashMap<(String, String), String> = HashMap::new();
    let stored = tombstones_repo::list_tombstones_for_modules(pool, &modules).await?;
    for t in stored {
        let key = (t.module, t.entity_id);
        if !active_keys.contains(&key) {
            merged.insert(key, t.deleted_at);
        }
    }

    // Also include items currently in Trash (`deleted_at IS NOT NULL`) to cover
    // items trashed before migration 0003.
    for module in &modules {
        let sql = match *module {
            "tech" => "SELECT id, deleted_at FROM tech_snippets WHERE deleted_at IS NOT NULL",
            "media" => "SELECT id, deleted_at FROM media_items WHERE deleted_at IS NOT NULL",
            "vault" => "SELECT id, deleted_at FROM vault_items WHERE deleted_at IS NOT NULL",
            "links" => "SELECT id, deleted_at FROM links WHERE deleted_at IS NOT NULL",
            "notes" => "SELECT id, deleted_at FROM notes WHERE deleted_at IS NOT NULL",
            _ => continue,
        };
        let rows: Vec<(String, String)> = sqlx::query_as(sql)
            .fetch_all(pool)
            .await
            .map_err(|e| format!("Error consultando papelera de '{}' para lápidas: {}", module, e))?;
        for (id, deleted_at) in rows {
            let key = ((*module).to_string(), id);
            if active_keys.contains(&key) {
                continue;
            }
            merged
                .entry(key)
                .and_modify(|existing| {
                    if deleted_at > *existing {
                        *existing = deleted_at.clone();
                    }
                })
                .or_insert(deleted_at);
        }
    }

    let mut out: Vec<BundleTombstone> = merged
        .into_iter()
        .map(|((module, entity_id), deleted_at)| BundleTombstone {
            entity_id,
            module,
            deleted_at,
        })
        .collect();
    out.sort_by(|a, b| b.deleted_at.cmp(&a.deleted_at));
    payload.tombstones = out;
    Ok(())
}

pub async fn export_dsbundle_in_dir(
    pool: &SqlitePool,
    app: Option<&AppHandle>,
    data_dir: &Path,
    req: &BundleExportRequest,
) -> Result<BundleExportReport, String> {
    if req.output_path.trim().is_empty() {
        return Err("Debes especificar la ruta destino del archivo .dsbundle.".into());
    }
    if req.scope == BundleScope::Vault && !req.include_vault {
        return Err("Vault está oculto por el Modo Privacidad y no puede exportarse.".into());
    }

    emit_backup_progress(app, "Recopilando registros seleccionados...", 15);
    let mut payload = BundlePayload::default();
    load_tech_slice(pool, req, &mut payload).await?;
    load_media_slice(pool, req, &mut payload).await?;
    load_vault_slice(pool, req, &mut payload).await?;
    load_links_slice(pool, req, &mut payload).await?;
    load_notes_slice(pool, req, &mut payload).await?;
    load_dependencies(pool, req, &mut payload).await?;
    load_tombstones(pool, req, &mut payload).await?;

    let includes_vault = match req.scope {
        BundleScope::All | BundleScope::Vault => req.include_vault,
        BundleScope::Custom => req.include_vault && !payload.vault_items.is_empty(),
        BundleScope::Tech | BundleScope::Media | BundleScope::Links | BundleScope::Notes => false,
    };

    let manifest = BundleManifest {
        format_version: BUNDLE_FORMAT_VERSION,
        app: "Kiroku".into(),
        exported_at: now_iso(),
        scope: req.scope,
        includes_vault,
        includes_images: req.include_images,
        counts: BundleCounts {
            tech_titles: payload.tech_titles.len() as u64,
            tech_categories: payload.tech_categories.len() as u64,
            tech_subtitles: payload.tech_subtitles.len() as u64,
            tech_snippets: payload.tech_snippets.len() as u64,
            media_titles: payload.media_titles.len() as u64,
            media_collections: payload.media_collections.len() as u64,
            media_items: payload.media_items.len() as u64,
            vault_items: payload.vault_items.len() as u64,
            link_folders: payload.link_folders.len() as u64,
            links: payload.links.len() as u64,
            note_topics: payload.note_topics.len() as u64,
            note_subtopics: payload.note_subtopics.len() as u64,
            notes: payload.notes.len() as u64,
            tags: payload.tags.len() as u64,
            storage_roots: payload.storage_roots.len() as u64,
            attachments: (payload.attachments.len() + payload.note_attachments.len()) as u64,
        },
    };

    emit_backup_progress(app, "Serializando manifest.json y data.json...", 45);
    let output_path = Path::new(req.output_path.trim());
    if let Some(parent) = output_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("No se pudo crear la carpeta destino: {}", e))?;
        }
    }

    let file = File::create(output_path)
        .map_err(|e| format!("No se pudo crear el paquete .dsbundle: {}", e))?;
    let mut zip = ZipWriter::new(file);

    let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);

    let manifest_bytes = serde_json::to_vec_pretty(&manifest)
        .map_err(|e| format!("Error serializando manifest.json: {}", e))?;
    zip.start_file("manifest.json", deflated)
        .map_err(|e| e.to_string())?;
    zip.write_all(&manifest_bytes).map_err(|e| e.to_string())?;

    let data_bytes = serde_json::to_vec(&payload)
        .map_err(|e| format!("Error serializando data.json: {}", e))?;
    zip.start_file("data.json", deflated)
        .map_err(|e| e.to_string())?;
    zip.write_all(&data_bytes).map_err(|e| e.to_string())?;

    let mut images_packed = 0_u64;
    if req.include_images && (!payload.attachments.is_empty() || !payload.note_attachments.is_empty())
    {
        emit_backup_progress(app, "Empaquetando imágenes AVIF (Stored)...", 70);
        let mut packed_paths = HashSet::new();
        let all_pairs = payload
            .attachments
            .iter()
            .map(|a| (a.relative_path.as_str(), a.thumb_path.as_str()))
            .chain(
                payload
                    .note_attachments
                    .iter()
                    .map(|na| (na.file_path.as_str(), na.thumb_path.as_str())),
            );
        for (rel_a, rel_b) in all_pairs {
            for rel in [rel_a, rel_b] {
                let Ok(norm) = normalize_relative_path(Path::new(rel)) else {
                    continue;
                };
                if norm.is_empty() || !packed_paths.insert(norm.clone()) {
                    continue;
                }
                let mut disk_path = data_dir.to_path_buf();
                for seg in norm.split('/') {
                    disk_path.push(seg);
                }
                if !disk_path.is_file() {
                    continue;
                }
                let mut buf = Vec::new();
                if File::open(&disk_path)
                    .and_then(|mut f| f.read_to_end(&mut buf))
                    .is_ok()
                {
                    zip.start_file(&norm, stored).map_err(|e| e.to_string())?;
                    zip.write_all(&buf).map_err(|e| e.to_string())?;
                    images_packed += 1;
                }
            }
        }
    }

    zip.finish()
        .map_err(|e| format!("Error cerrando archivo ZIP .dsbundle: {}", e))?;
    let file_size_bytes = fs::metadata(output_path).map(|m| m.len()).unwrap_or(0);

    emit_backup_progress(app, "Exportación .dsbundle completada", 100);
    Ok(BundleExportReport {
        output_path: output_path.to_string_lossy().to_string(),
        file_size_bytes,
        images_packed,
        manifest,
    })
}

pub async fn export_dsbundle(
    pool: &SqlitePool,
    app: &AppHandle,
    req: &BundleExportRequest,
) -> Result<BundleExportReport, String> {
    let data_dir = app_data_root(app)?;
    export_dsbundle_in_dir(pool, Some(app), &data_dir, req).await
}
