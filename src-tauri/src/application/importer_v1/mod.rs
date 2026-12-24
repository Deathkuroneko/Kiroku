mod media_importer;
mod models;
mod tech_importer;

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use sqlx::{SqliteConnection, SqlitePool};
use tauri::AppHandle;

pub use models::ImportV1Summary;
use models::{LegacyDatabaseV2, LegacyRoot, LegacyTitle};

use crate::domain::common::{new_id, now_iso};
use crate::domain::core::AttachmentUpsertInput;
use crate::infrastructure::image_engine;
use crate::infrastructure::paths::{app_data_root, AttachmentCategory};
use crate::infrastructure::repositories::attachments_repo;

pub(crate) type TagLookup = HashMap<String, (String, String, String)>;
pub(crate) type ProcessedMap = HashMap<String, AttachmentUpsertInput>;
pub(crate) type AttachmentCache = HashMap<String, (String, String)>;

/// Imports a legacy DevSnippets v1 / v1.9.8 `snippets.json` file from disk.
pub async fn import_legacy_v1_json(
    pool: &SqlitePool,
    app_handle: Option<&AppHandle>,
    json_path: &Path,
    attachments_dir_opt: Option<&Path>,
    replace_existing_legacy: bool,
) -> Result<ImportV1Summary, String> {
    let raw_json = fs::read_to_string(json_path)
        .map_err(|e| format!("No se pudo leer el archivo JSON '{}': {}", json_path.display(), e))?;

    let json_dir = json_path.parent().map(Path::to_path_buf);
    let effective_attachments = attachments_dir_opt.map(Path::to_path_buf).or_else(|| {
        let sibling = json_dir.as_ref()?.join("attachments");
        sibling.is_dir().then_some(sibling)
    });

    let target_data_dir = match app_handle {
        Some(handle) => Some(app_data_root(handle)?),
        None => None,
    };

    import_legacy_v1_core(
        pool,
        app_handle,
        target_data_dir.as_deref(),
        &raw_json,
        effective_attachments.as_deref(),
        json_dir.as_deref(),
        replace_existing_legacy,
    )
    .await
}

/// Imports a legacy DevSnippets JSON string with explicit target data dir (for unit/integration tests).
pub async fn import_legacy_v1_str_into_dir(
    pool: &SqlitePool,
    target_data_dir: Option<&Path>,
    raw_json: &str,
    attachments_dir_opt: Option<&Path>,
    json_dir_opt: Option<&Path>,
    replace_existing_legacy: bool,
) -> Result<ImportV1Summary, String> {
    import_legacy_v1_core(
        pool,
        None,
        target_data_dir,
        raw_json,
        attachments_dir_opt,
        json_dir_opt,
        replace_existing_legacy,
    )
    .await
}

/// Convenience helper for in-memory tests without image directories.
pub async fn import_legacy_v1_str(
    pool: &SqlitePool,
    app_handle: Option<&AppHandle>,
    raw_json: &str,
    attachments_dir_opt: Option<&Path>,
    replace_existing_legacy: bool,
) -> Result<ImportV1Summary, String> {
    let target_data_dir = match app_handle {
        Some(handle) => Some(app_data_root(handle)?),
        None => None,
    };
    import_legacy_v1_core(
        pool,
        app_handle,
        target_data_dir.as_deref(),
        raw_json,
        attachments_dir_opt,
        None,
        replace_existing_legacy,
    )
    .await
}

async fn import_legacy_v1_core(
    pool: &SqlitePool,
    app_handle: Option<&AppHandle>,
    target_data_dir: Option<&Path>,
    raw_json: &str,
    attachments_dir_opt: Option<&Path>,
    json_dir_opt: Option<&Path>,
    replace_existing_legacy: bool,
) -> Result<ImportV1Summary, String> {
    let root: LegacyRoot = serde_json::from_str(raw_json)
        .map_err(|e| format!("JSON de DevSnippets inválido: {}", e))?;

    let db = match root {
        LegacyRoot::V2(v2) => v2,
        LegacyRoot::V1Array(titles) => LegacyDatabaseV2 {
            titles,
            tags: Vec::new(),
        },
    };

    let mut summary = ImportV1Summary {
        tags_imported: 0,
        tech_snippets_imported: 0,
        media_items_imported: 0,
        images_linked: 0,
        warnings: Vec::new(),
    };

    let processed = pre_process_images(
        &db.titles,
        app_handle,
        target_data_dir,
        attachments_dir_opt,
        json_dir_opt,
        &mut summary.warnings,
    )
    .await;

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Error iniciando transacción de importación: {}", e))?;

    if replace_existing_legacy {
        clear_tech_and_media(&mut tx).await?;
    }

    let now = now_iso();
    let tag_lookup = import_tags(&mut tx, &db, &now, &mut summary).await?;
    let mut att_cache: AttachmentCache = HashMap::new();

    for (title_pos, title) in db.titles.iter().enumerate() {
        let is_media = title
            .title_type
            .as_deref()
            .map(|t| t.eq_ignore_ascii_case("media"))
            .unwrap_or(false)
            || (!title.collections.is_empty() && title.categories.is_empty());

        if is_media {
            media_importer::import_media_title(
                &mut tx,
                title,
                title_pos as i64,
                &now,
                &tag_lookup,
                &processed,
                &mut att_cache,
                &mut summary,
            )
            .await?;
        } else {
            tech_importer::import_tech_title(
                &mut tx,
                title,
                title_pos as i64,
                &now,
                &processed,
                &mut att_cache,
                &mut summary,
            )
            .await?;
        }
    }

    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando transacción de importación: {}", e))?;

    Ok(summary)
}

async fn clear_tech_and_media(conn: &mut SqliteConnection) -> Result<(), String> {
    sqlx::query("DELETE FROM search_index WHERE module IN ('tech', 'media')")
        .execute(&mut *conn)
        .await
        .map_err(|e| format!("Error limpiando search_index de Tech/Media: {}", e))?;

    sqlx::query("DELETE FROM tech_titles")
        .execute(&mut *conn)
        .await
        .map_err(|e| format!("Error limpiando datos previos de Tech: {}", e))?;

    sqlx::query("DELETE FROM media_titles")
        .execute(&mut *conn)
        .await
        .map_err(|e| format!("Error limpiando datos previos de Media: {}", e))?;

    Ok(())
}

async fn pre_process_images(
    titles: &[LegacyTitle],
    app_handle: Option<&AppHandle>,
    target_data_dir: Option<&Path>,
    attachments_dir_opt: Option<&Path>,
    json_dir_opt: Option<&Path>,
    warnings: &mut Vec<String>,
) -> ProcessedMap {
    let mut results = HashMap::new();
    let Some(data_dir) = target_data_dir else {
        return results;
    };

    let mut refs: Vec<(String, Option<String>, AttachmentCategory)> = Vec::new();
    for title in titles {
        for cat in &title.categories {
            for sub in &cat.subtitles {
                for snip in &sub.snippets {
                    if let Some(img) = &snip.image {
                        refs.push((img.clone(), snip.thumbnail.clone(), AttachmentCategory::Tech));
                    }
                }
            }
        }
        for sub in &title.subcategories {
            for snip in &sub.snippets {
                if let Some(img) = &snip.image {
                    refs.push((img.clone(), snip.thumbnail.clone(), AttachmentCategory::Tech));
                }
            }
        }
        for col in &title.collections {
            for card in &col.cards {
                if let Some(img) = &card.image {
                    refs.push((img.clone(), card.thumbnail.clone(), AttachmentCategory::Media));
                }
            }
        }
    }

    for (raw_ref, thumb_ref, category) in refs {
        let trimmed = raw_ref.trim();
        if trimmed.is_empty() || trimmed.starts_with("data:") || results.contains_key(trimmed) {
            continue;
        }
        let Some(disk_path) =
            resolve_legacy_image_path(trimmed, attachments_dir_opt, json_dir_opt)
        else {
            warnings.push(format!("Imagen no encontrada en disco: {}", trimmed));
            continue;
        };

        let explicit_thumb = thumb_ref
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.starts_with("data:"))
            .and_then(|t| resolve_legacy_image_path(t, attachments_dir_opt, json_dir_opt));

        match image_engine::process_image_file_into_dir(
            app_handle.cloned(),
            data_dir.to_path_buf(),
            disk_path,
            explicit_thumb,
            category,
            None,
        )
        .await
        {
            Ok(dto) => {
                results.insert(
                    trimmed.to_string(),
                    AttachmentUpsertInput {
                        sha256_hash: dto.sha256_hash,
                        category: category.as_str().to_string(),
                        relative_path: dto.relative_path,
                        thumb_path: dto.thumb_path,
                        width: (dto.width > 0).then_some(dto.width as i64),
                        height: (dto.height > 0).then_some(dto.height as i64),
                        size_bytes: Some(dto.size_bytes as i64),
                    },
                );
            }
            Err(err) => warnings.push(format!("Error procesando imagen '{}': {}", trimmed, err)),
        }
    }

    results
}

fn dir_ends_with_attachments(dir: &Path) -> bool {
    dir.file_name()
        .and_then(|n| n.to_str())
        .map(|s| s.eq_ignore_ascii_case("attachments"))
        .unwrap_or(false)
}

fn resolve_legacy_image_path(
    raw_ref: &str,
    attachments_dir_opt: Option<&Path>,
    json_dir_opt: Option<&Path>,
) -> Option<PathBuf> {
    let cleaned = raw_ref
        .trim()
        .replace('\\', "/")
        .trim_start_matches("./")
        .trim_start_matches('/')
        .to_string();

    if cleaned.is_empty() {
        return None;
    }

    let without_prefix = cleaned
        .strip_prefix("attachments/")
        .or_else(|| cleaned.strip_prefix("Attachments/"));

    let mut candidates: Vec<PathBuf> = Vec::new();

    if let Some(att_dir) = attachments_dir_opt {
        if dir_ends_with_attachments(att_dir) {
            if let Some(stripped) = without_prefix {
                candidates.push(att_dir.join(stripped));
            } else {
                candidates.push(att_dir.join(&cleaned));
            }
            if let Some(parent) = att_dir.parent() {
                candidates.push(parent.join(&cleaned));
            }
        } else {
            candidates.push(att_dir.join(&cleaned));
            if let Some(stripped) = without_prefix {
                candidates.push(att_dir.join("attachments").join(stripped));
                candidates.push(att_dir.join(stripped));
            }
        }
    }

    if let Some(json_dir) = json_dir_opt {
        candidates.push(json_dir.join(&cleaned));
        if let Some(stripped) = without_prefix {
            candidates.push(json_dir.join("attachments").join(stripped));
        } else {
            candidates.push(json_dir.join("attachments").join(&cleaned));
        }
    }

    candidates.into_iter().find(|p| p.is_file())
}

pub(crate) async fn link_attachment(
    conn: &mut SqliteConnection,
    image_ref: Option<&str>,
    processed: &ProcessedMap,
    att_cache: &mut AttachmentCache,
    summary: &mut ImportV1Summary,
) -> Result<(Option<String>, String), String> {
    let Some(raw) = image_ref.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok((None, String::new()));
    };
    if let Some((att_id, thumb)) = att_cache.get(raw) {
        summary.images_linked += 1;
        return Ok((Some(att_id.clone()), thumb.clone()));
    }
    let Some(input) = processed.get(raw) else {
        return Ok((None, String::new()));
    };
    let saved = attachments_repo::upsert_by_hash_conn(conn, input).await?;
    att_cache.insert(raw.to_string(), (saved.id.clone(), saved.thumb_path.clone()));
    summary.images_linked += 1;
    Ok((Some(saved.id), saved.thumb_path))
}

async fn import_tags(
    conn: &mut SqliteConnection,
    db: &LegacyDatabaseV2,
    now: &str,
    summary: &mut ImportV1Summary,
) -> Result<TagLookup, String> {
    let existing: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT id, name_es, color FROM tags WHERE deleted_at IS NULL",
    )
    .fetch_all(&mut *conn)
    .await
    .map_err(|e| format!("Error consultando tags existentes: {}", e))?;

    let mut map: TagLookup = HashMap::new();
    for (id, name_es, color) in existing {
        map.insert(name_es.to_lowercase(), (id, name_es, color));
    }

    for tag in &db.tags {
        let name = tag.name.trim();
        if name.is_empty() {
            continue;
        }
        let lower = name.to_lowercase();
        let entry = if let Some(found) = map.get(&lower) {
            found.clone()
        } else {
            let id = new_id();
            let color = tag.color.as_deref().unwrap_or("blue").to_string();
            sqlx::query(
                "INSERT INTO tags (id, color, name_es, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)",
            )
            .bind(&id)
            .bind(&color)
            .bind(name)
            .bind(now)
            .execute(&mut *conn)
            .await
            .map_err(|e| format!("Error importando tag '{}': {}", name, e))?;
            summary.tags_imported += 1;
            let created = (id, name.to_string(), color);
            map.insert(lower, created.clone());
            created
        };

        if let Some(legacy_id) = &tag.id {
            map.insert(legacy_id.clone(), entry);
        }
    }
    Ok(map)
}
