use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use tauri::AppHandle;

use crate::application::{media_service, tech_service, vault_service};
use crate::domain::common::now_iso;
use crate::infrastructure::paths::{
    app_data_root, normalize_relative_path, AttachmentCategory, ATTACHMENTS_DIR, THUMB_DIR,
};
use crate::infrastructure::repositories::attachments_repo;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OrphanCleanupReport {
    pub db_rows_removed: u64,
    pub files_removed: u64,
    pub bytes_freed: u64,
}

fn resolve_in_dir(data_dir: &Path, relative_path: &str) -> Result<PathBuf, String> {
    let normalized = normalize_relative_path(Path::new(relative_path))?;
    let mut full = data_dir.to_path_buf();
    for segment in normalized.split('/') {
        if !segment.is_empty() {
            full.push(segment);
        }
    }
    Ok(full)
}

fn remove_file_if_exists(path: &Path) -> (u64, u64) {
    if !path.is_file() {
        return (0, 0);
    }
    let size = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    match fs::remove_file(path) {
        Ok(()) => (1, size),
        Err(_) => (0, 0),
    }
}

fn remove_attachment_files(data_dir: &Path, relative_path: &str, thumb_path: &str) -> (u64, u64) {
    let mut files = 0_u64;
    let mut bytes = 0_u64;

    if !relative_path.trim().is_empty() {
        if let Ok(full_path) = resolve_in_dir(data_dir, relative_path) {
            let (f, b) = remove_file_if_exists(&full_path);
            files += f;
            bytes += b;
        }
    }
    if !thumb_path.trim().is_empty() && thumb_path != relative_path {
        if let Ok(thumb_full) = resolve_in_dir(data_dir, thumb_path) {
            let (f, b) = remove_file_if_exists(&thumb_full);
            files += f;
            bytes += b;
        }
    }

    (files, bytes)
}

/// Counts references across `tech_snippets`, `media_items`, and `vault_items`,
/// intentionally INCLUDING rows in Trash (`deleted_at IS NOT NULL`) so trashed items keep covers.
pub async fn count_attachment_references(
    pool: &SqlitePool,
    attachment_id: &str,
) -> Result<i64, String> {
    let (count,): (i64,) = sqlx::query_as(
        r#"
        SELECT
            (SELECT COUNT(*) FROM tech_snippets WHERE attachment_id = ?1)
          + (SELECT COUNT(*) FROM media_items WHERE attachment_id = ?1)
          + (SELECT COUNT(*) FROM vault_items WHERE attachment_id = ?1)
        "#,
    )
    .bind(attachment_id)
    .fetch_one(pool)
    .await
    .map_err(|e| format!("Error contando referencias del adjunto '{}': {}", attachment_id, e))?;

    Ok(count)
}

/// Deletes an attachment from SQLite (and disk if `data_dir` is provided) when no
/// Tech snippet, Media item, or Vault item (active or trashed) references it anymore.
pub async fn delete_attachment_if_orphan_in_dir(
    pool: &SqlitePool,
    data_dir: Option<&Path>,
    attachment_id: &str,
) -> Result<bool, String> {
    let trimmed = attachment_id.trim();
    if trimmed.is_empty() {
        return Ok(false);
    }

    if count_attachment_references(pool, trimmed).await? > 0 {
        return Ok(false);
    }

    let Some(att) = attachments_repo::find_by_id(pool, trimmed).await? else {
        return Ok(false);
    };

    let deleted = attachments_repo::delete_by_id(pool, trimmed).await?;
    if !deleted {
        return Ok(false);
    }

    if let Some(dir) = data_dir {
        let _ = remove_attachment_files(dir, &att.relative_path, &att.thumb_path);
    }

    Ok(true)
}

pub async fn delete_attachment_if_orphan(
    pool: &SqlitePool,
    app: &AppHandle,
    attachment_id: &str,
) -> Result<bool, String> {
    let dir = app_data_root(app)?;
    delete_attachment_if_orphan_in_dir(pool, Some(&dir), attachment_id).await
}

fn sweep_unreferenced_disk_files(
    data_dir: &Path,
    referenced: &HashSet<String>,
) -> (u64, u64) {
    let mut files_removed = 0_u64;
    let mut bytes_freed = 0_u64;

    for category in AttachmentCategory::ALL {
        let cat_dir = data_dir.join(ATTACHMENTS_DIR).join(category.as_str());
        let folders = [cat_dir.clone(), cat_dir.join(THUMB_DIR)];

        for folder in folders {
            let Ok(entries) = fs::read_dir(&folder) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_file() {
                    continue;
                }
                let is_avif = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case("avif"))
                    .unwrap_or(false);
                if !is_avif {
                    continue;
                }

                let Ok(rel) = path.strip_prefix(data_dir) else {
                    continue;
                };
                let Ok(norm) = normalize_relative_path(rel) else {
                    continue;
                };

                if !referenced.contains(&norm) {
                    let (f, b) = remove_file_if_exists(&path);
                    files_removed += f;
                    bytes_freed += b;
                }
            }
        }
    }

    (files_removed, bytes_freed)
}

/// Deletes physical AVIF files from `attachments/notes/` when no `note_attachments` row
/// (active or trashed note) and no `attachments` row still references those paths.
pub async fn cleanup_note_attachment_paths_if_orphan(
    pool: &SqlitePool,
    data_dir: Option<&Path>,
    paths: &[(String, String)],
) -> Result<(), String> {
    let Some(dir) = data_dir else {
        return Ok(());
    };
    if paths.is_empty() {
        return Ok(());
    }

    let mut unique_paths = HashSet::new();
    for (fp, tp) in paths {
        if !fp.trim().is_empty() {
            unique_paths.insert(fp.trim().to_string());
        }
        if !tp.trim().is_empty() {
            unique_paths.insert(tp.trim().to_string());
        }
    }

    for rel in unique_paths {
        let (refs,): (i64,) = sqlx::query_as(
            r#"
            SELECT
                (SELECT COUNT(*) FROM note_attachments WHERE file_path = ?1 OR thumb_path = ?1)
              + (SELECT COUNT(*) FROM attachments WHERE relative_path = ?1 OR thumb_path = ?1)
            "#,
        )
        .bind(&rel)
        .fetch_one(pool)
        .await
        .map_err(|e| format!("Error verificando referencias de '{}': {}", rel, e))?;

        if refs == 0 {
            if let Ok(full_path) = resolve_in_dir(dir, &rel) {
                let _ = remove_file_if_exists(&full_path);
            }
        }
    }
    Ok(())
}

/// Removes all unreferenced DB rows from `attachments` (and unlinked `note_attachments`)
/// AND sweeps any dangling `.avif` files inside `attachments/{tech,media,vault,notes}` (including `thumb/`).
pub async fn sweep_all_orphan_attachments_in_dir(
    pool: &SqlitePool,
    data_dir: &Path,
) -> Result<OrphanCleanupReport, String> {
    let mut report = OrphanCleanupReport::default();

    let orphans = attachments_repo::find_orphans(pool).await?;
    for att in orphans {
        if attachments_repo::delete_by_id(pool, &att.id).await? {
            report.db_rows_removed += 1;
        }
        let (f, b) = remove_attachment_files(data_dir, &att.relative_path, &att.thumb_path);
        report.files_removed += f;
        report.bytes_freed += b;
    }

    // Remove staged/unlinked note_attachments (note_id IS NULL)
    let unlinked_notes_res = sqlx::query("DELETE FROM note_attachments WHERE note_id IS NULL")
        .execute(pool)
        .await
        .map_err(|e| format!("Error limpiando adjuntos de notas sin vincular: {}", e))?;
    report.db_rows_removed += unlinked_notes_res.rows_affected();

    let active_paths: Vec<(String, String)> =
        sqlx::query_as("SELECT relative_path, thumb_path FROM attachments")
            .fetch_all(pool)
            .await
            .map_err(|e| format!("Error listando rutas activas de adjuntos: {}", e))?;

    let active_note_paths: Vec<(String, String)> = sqlx::query_as(
        "SELECT file_path, thumb_path FROM note_attachments WHERE note_id IS NOT NULL",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error listando rutas activas de adjuntos de notas: {}", e))?;

    let mut referenced = HashSet::with_capacity((active_paths.len() + active_note_paths.len()) * 2);
    for (rel, thumb) in active_paths.into_iter().chain(active_note_paths) {
        if let Ok(norm) = normalize_relative_path(Path::new(&rel)) {
            referenced.insert(norm);
        }
        if let Ok(norm) = normalize_relative_path(Path::new(&thumb)) {
            referenced.insert(norm);
        }
    }

    let (extra_files, extra_bytes) = sweep_unreferenced_disk_files(data_dir, &referenced);
    report.files_removed += extra_files;
    report.bytes_freed += extra_bytes;

    Ok(report)
}

pub async fn sweep_all_orphan_attachments(
    pool: &SqlitePool,
    app: &AppHandle,
) -> Result<OrphanCleanupReport, String> {
    let dir = app_data_root(app)?;
    sweep_all_orphan_attachments_in_dir(pool, &dir).await
}

/// Attaches a background-processed AVIF cover to an existing Tech, Media, or Vault entity,
/// cleans up its previous cover if orphaned, and updates `search_index.thumb_path`.
pub async fn attach_cover_to_entity_in_dir(
    pool: &SqlitePool,
    data_dir: Option<&Path>,
    module: &str,
    entity_id: &str,
    attachment_id: &str,
) -> Result<(), String> {
    let Some(_att) = attachments_repo::find_by_id(pool, attachment_id).await? else {
        return Err(format!("Adjunto no encontrado: {}", attachment_id));
    };

    let now = now_iso();
    let prev_attachment_id: Option<String> = match module.trim().to_ascii_lowercase().as_str() {
        "tech" => {
            let prev: Option<(Option<String>,)> =
                sqlx::query_as("SELECT attachment_id FROM tech_snippets WHERE id = ?1")
                    .bind(entity_id)
                    .fetch_optional(pool)
                    .await
                    .map_err(|e| format!("Error consultando snippet Tech: {}", e))?;
            let Some((prev_id,)) = prev else {
                return Err(format!("Snippet Tech no encontrado: {}", entity_id));
            };

            sqlx::query(
                "UPDATE tech_snippets SET attachment_id = ?1, updated_at = ?2 WHERE id = ?3",
            )
            .bind(attachment_id)
            .bind(&now)
            .bind(entity_id)
            .execute(pool)
            .await
            .map_err(|e| format!("Error vinculando portada al snippet Tech: {}", e))?;

            if let Some(snip) = tech_service::get_snippet(pool, entity_id).await? {
                tech_service::reindex_tech_snippet(pool, &snip).await?;
            }
            prev_id
        }
        "media" => {
            let prev: Option<(Option<String>,)> =
                sqlx::query_as("SELECT attachment_id FROM media_items WHERE id = ?1")
                    .bind(entity_id)
                    .fetch_optional(pool)
                    .await
                    .map_err(|e| format!("Error consultando ficha Media: {}", e))?;
            let Some((prev_id,)) = prev else {
                return Err(format!("Ficha Media no encontrada: {}", entity_id));
            };

            sqlx::query(
                "UPDATE media_items SET attachment_id = ?1, updated_at = ?2 WHERE id = ?3",
            )
            .bind(attachment_id)
            .bind(&now)
            .bind(entity_id)
            .execute(pool)
            .await
            .map_err(|e| format!("Error vinculando portada a ficha Media: {}", e))?;

            if let Some(item) = media_service::get_item(pool, entity_id).await? {
                media_service::reindex_media_item(pool, &item).await?;
            }
            prev_id
        }
        "vault" => {
            let prev: Option<(Option<String>,)> =
                sqlx::query_as("SELECT attachment_id FROM vault_items WHERE id = ?1")
                    .bind(entity_id)
                    .fetch_optional(pool)
                    .await
                    .map_err(|e| format!("Error consultando registro Vault: {}", e))?;
            let Some((prev_id,)) = prev else {
                return Err(format!("Registro Vault no encontrado: {}", entity_id));
            };

            sqlx::query(
                "UPDATE vault_items SET attachment_id = ?1, updated_at = ?2 WHERE id = ?3",
            )
            .bind(attachment_id)
            .bind(&now)
            .bind(entity_id)
            .execute(pool)
            .await
            .map_err(|e| format!("Error vinculando portada a registro Vault: {}", e))?;

            if let Some(item) = vault_service::get_by_id(pool, entity_id).await? {
                vault_service::reindex_vault_item(pool, &item).await?;
            }
            prev_id
        }
        other => {
            return Err(format!(
                "Módulo inválido '{}'. Valores permitidos: tech, media, vault.",
                other
            ));
        }
    };

    if let Some(prev) = prev_attachment_id {
        if prev != attachment_id {
            let _ = delete_attachment_if_orphan_in_dir(pool, data_dir, &prev).await?;
        }
    }

    Ok(())
}

pub async fn attach_cover_to_entity(
    pool: &SqlitePool,
    app: &AppHandle,
    module: &str,
    entity_id: &str,
    attachment_id: &str,
) -> Result<(), String> {
    let dir = app_data_root(app)?;
    attach_cover_to_entity_in_dir(pool, Some(&dir), module, entity_id, attachment_id).await
}
