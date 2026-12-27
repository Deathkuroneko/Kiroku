use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

use sqlx::{SqliteConnection, SqlitePool};
use tauri::AppHandle;
use zip::ZipArchive;

use super::bundle_models::{
    BundleDiscardRef, BundleImportReport, BundleImportStrategy, BundleManifest, BundlePayload,
};
use super::bundle_reconcile::apply_bundle_discards_tx;
use super::incremental::emit_backup_progress;
use crate::application::{link_service, media_service, note_service, tech_service, vault_service};
use crate::domain::common::now_iso;
use crate::infrastructure::paths::{app_data_root, normalize_relative_path};
use crate::infrastructure::repositories::{search_repo, tombstones_repo};

pub fn inspect_dsbundle(bundle_path: &Path) -> Result<BundleManifest, String> {
    if !bundle_path.is_file() {
        return Err(format!("Archivo .dsbundle no encontrado: '{}'", bundle_path.display()));
    }
    let file = File::open(bundle_path)
        .map_err(|e| format!("No se pudo abrir '{}': {}", bundle_path.display(), e))?;
    let mut archive = ZipArchive::new(file)
        .map_err(|e| format!("El archivo no es un paquete .dsbundle (ZIP) válido: {}", e))?;

    let mut manifest_entry = archive
        .by_name("manifest.json")
        .map_err(|_| "El paquete .dsbundle no contiene manifest.json.".to_string())?;
    let mut raw = String::new();
    manifest_entry
        .read_to_string(&mut raw)
        .map_err(|e| format!("Error leyendo manifest.json: {}", e))?;

    serde_json::from_str::<BundleManifest>(&raw)
        .map_err(|e| format!("manifest.json inválido: {}", e))
}

pub(crate) fn read_bundle_payload(bundle_path: &Path) -> Result<BundlePayload, String> {
    let file = File::open(bundle_path)
        .map_err(|e| format!("No se pudo abrir '{}': {}", bundle_path.display(), e))?;
    let mut archive = ZipArchive::new(file)
        .map_err(|e| format!("El archivo no es un paquete .dsbundle válido: {}", e))?;

    let mut data_entry = archive
        .by_name("data.json")
        .map_err(|_| "El paquete .dsbundle no contiene data.json.".to_string())?;
    let mut raw = String::new();
    data_entry
        .read_to_string(&mut raw)
        .map_err(|e| format!("Error leyendo data.json: {}", e))?;

    serde_json::from_str::<BundlePayload>(&raw)
        .map_err(|e| format!("data.json inválido en .dsbundle: {}", e))
}

fn extract_bundle_attachments(bundle_path: &Path, data_dir: &Path) -> Result<u64, String> {
    let file = File::open(bundle_path).map_err(|e| e.to_string())?;
    let mut archive = ZipArchive::new(file).map_err(|e| e.to_string())?;
    let mut restored = 0_u64;

    for idx in 0..archive.len() {
        let mut entry = archive.by_index(idx).map_err(|e| e.to_string())?;
        if entry.is_dir() {
            continue;
        }
        let Ok(norm) = normalize_relative_path(Path::new(entry.name())) else {
            continue;
        };
        if !norm.starts_with("attachments/") || !norm.to_ascii_lowercase().ends_with(".avif") {
            continue;
        }

        let mut dest = data_dir.to_path_buf();
        for seg in norm.split('/') {
            dest.push(seg);
        }
        if dest.is_file() {
            continue;
        }
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut out = File::create(&dest).map_err(|e| e.to_string())?;
        std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
        restored += 1;
    }

    Ok(restored)
}

async fn row_exists(conn: &mut SqliteConnection, table: &str, id: &str) -> Result<bool, String> {
    let sql = format!("SELECT 1 FROM {} WHERE id = ?1 LIMIT 1", table);
    let found: Option<(i64,)> = sqlx::query_as(&sql)
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(|e| e.to_string())?;
    Ok(found.is_some())
}

async fn active_row_exists(
    conn: &mut SqliteConnection,
    table: &str,
    id: &str,
) -> Result<bool, String> {
    let sql = format!(
        "SELECT 1 FROM {} WHERE id = ?1 AND deleted_at IS NULL LIMIT 1",
        table
    );
    let found: Option<(i64,)> = sqlx::query_as(&sql)
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(|e| e.to_string())?;
    Ok(found.is_some())
}

fn build_skip_set(skip_incoming_items: &[BundleDiscardRef]) -> HashSet<(String, String)> {
    skip_incoming_items
        .iter()
        .filter_map(|item| {
            let id = item.entity_id.trim();
            if id.is_empty() {
                None
            } else {
                Some((item.module.trim().to_ascii_lowercase(), id.to_string()))
            }
        })
        .collect()
}

fn map_att(att_id: &Option<String>, map: &HashMap<String, String>) -> Option<String> {
    att_id
        .as_ref()
        .map(|id| map.get(id).cloned().unwrap_or_else(|| id.clone()))
}

pub async fn import_dsbundle_in_dir(
    pool: &SqlitePool,
    app: Option<&AppHandle>,
    data_dir: &Path,
    bundle_path: &Path,
    strategy: BundleImportStrategy,
) -> Result<BundleImportReport, String> {
    import_dsbundle_reconciled_in_dir(
        pool,
        app,
        data_dir,
        bundle_path,
        strategy,
        &[],
        &[],
        true,
    )
    .await
}

pub async fn import_dsbundle_with_discards_in_dir(
    pool: &SqlitePool,
    app: Option<&AppHandle>,
    data_dir: &Path,
    bundle_path: &Path,
    strategy: BundleImportStrategy,
    discard_items: &[BundleDiscardRef],
    include_vault: bool,
) -> Result<BundleImportReport, String> {
    import_dsbundle_reconciled_in_dir(
        pool,
        app,
        data_dir,
        bundle_path,
        strategy,
        discard_items,
        &[],
        include_vault,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn import_dsbundle_reconciled_in_dir(
    pool: &SqlitePool,
    app: Option<&AppHandle>,
    data_dir: &Path,
    bundle_path: &Path,
    strategy: BundleImportStrategy,
    discard_items: &[BundleDiscardRef],
    skip_incoming_items: &[BundleDiscardRef],
    include_vault: bool,
) -> Result<BundleImportReport, String> {
    let _manifest = inspect_dsbundle(bundle_path)?;
    emit_backup_progress(app, "Leyendo paquete .dsbundle...", 15);
    let payload = read_bundle_payload(bundle_path)?;
    let skip_set = build_skip_set(skip_incoming_items);

    let overwrite = strategy == BundleImportStrategy::Overwrite;
    let mut report = BundleImportReport::default();
    let mut reindex_tech = Vec::new();
    let mut reindex_media = Vec::new();
    let mut reindex_vault = Vec::new();
    let mut reindex_links = Vec::new();
    let mut reindex_notes = Vec::new();

    emit_backup_progress(app, "Importando registros en SQLite...", 40);
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;

    // 1. Attachments (deduplicate cleanly on sha256_hash)
    let mut att_id_map: HashMap<String, String> = HashMap::new();
    for att in &payload.attachments {
        let by_hash: Option<(String,)> =
            sqlx::query_as("SELECT id FROM attachments WHERE sha256_hash = ?1 LIMIT 1")
                .bind(&att.sha256_hash)
                .fetch_optional(&mut *tx)
                .await
                .map_err(|e| e.to_string())?;
        if let Some((existing_id,)) = by_hash {
            att_id_map.insert(att.id.clone(), existing_id);
            continue;
        }
        sqlx::query(
            "INSERT OR IGNORE INTO attachments (id, sha256_hash, category, relative_path, thumb_path, width, height, size_bytes, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        )
        .bind(&att.id)
        .bind(&att.sha256_hash)
        .bind(&att.category)
        .bind(&att.relative_path)
        .bind(&att.thumb_path)
        .bind(att.width)
        .bind(att.height)
        .bind(att.size_bytes)
        .bind(&att.created_at)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
        att_id_map.insert(att.id.clone(), att.id.clone());
    }

    // 2. Storage Roots
    for root in &payload.storage_roots {
        let existed = row_exists(&mut tx, "storage_roots", &root.id).await?;
        if existed && !overwrite {
            continue;
        }
        sqlx::query(
            r#"
            INSERT INTO storage_roots (id, name, location_type, path_windows, path_linux, notes, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name, location_type = excluded.location_type,
                path_windows = excluded.path_windows, path_linux = excluded.path_linux,
                notes = excluded.notes, updated_at = excluded.updated_at
            "#,
        )
        .bind(&root.id)
        .bind(&root.name)
        .bind(&root.location_type)
        .bind(&root.path_windows)
        .bind(&root.path_linux)
        .bind(&root.notes)
        .bind(&root.created_at)
        .bind(&root.updated_at)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
        report.roots_imported += 1;
    }

    // 3. Tags
    for tag in &payload.tags {
        let existed = row_exists(&mut tx, "tags", &tag.id).await?;
        if existed && !overwrite {
            continue;
        }
        sqlx::query(
            r#"
            INSERT INTO tags (id, color, name_es, name_en, name_jp, name_romaji, aliases_text, created_at, updated_at, deleted_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, NULL)
            ON CONFLICT(id) DO UPDATE SET
                color = excluded.color, name_es = excluded.name_es, name_en = excluded.name_en,
                name_jp = excluded.name_jp, name_romaji = excluded.name_romaji,
                aliases_text = excluded.aliases_text, updated_at = excluded.updated_at, deleted_at = NULL
            "#,
        )
        .bind(&tag.id)
        .bind(&tag.color)
        .bind(&tag.name_es)
        .bind(&tag.name_en)
        .bind(&tag.name_jp)
        .bind(&tag.name_romaji)
        .bind(&tag.aliases_text)
        .bind(&tag.created_at)
        .bind(&tag.updated_at)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
        report.tags_imported += 1;
    }

    // 4. Tech hierarchy & snippets
    for t in &payload.tech_titles {
        let sql = if overwrite {
            "INSERT INTO tech_titles (id, name, position, created_at, updated_at, deleted_at) VALUES (?1, ?2, ?3, ?4, ?5, NULL) ON CONFLICT(id) DO UPDATE SET name = excluded.name, position = excluded.position, updated_at = excluded.updated_at, deleted_at = NULL"
        } else {
            "INSERT OR IGNORE INTO tech_titles (id, name, position, created_at, updated_at, deleted_at) VALUES (?1, ?2, ?3, ?4, ?5, NULL)"
        };
        sqlx::query(sql)
            .bind(&t.id)
            .bind(&t.name)
            .bind(t.position)
            .bind(&t.created_at)
            .bind(&t.updated_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;
    }

    for c in &payload.tech_categories {
        let sql = if overwrite {
            "INSERT INTO tech_categories (id, title_id, name, color, position, is_system_default, created_at, updated_at, deleted_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, NULL) ON CONFLICT(id) DO UPDATE SET title_id = excluded.title_id, name = excluded.name, color = excluded.color, position = excluded.position, is_system_default = excluded.is_system_default, updated_at = excluded.updated_at, deleted_at = NULL"
        } else {
            "INSERT OR IGNORE INTO tech_categories (id, title_id, name, color, position, is_system_default, created_at, updated_at, deleted_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, NULL)"
        };
        sqlx::query(sql)
            .bind(&c.id)
            .bind(&c.title_id)
            .bind(&c.name)
            .bind(&c.color)
            .bind(c.position)
            .bind(c.is_system_default)
            .bind(&c.created_at)
            .bind(&c.updated_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;
    }

    for s in &payload.tech_subtitles {
        let sql = if overwrite {
            "INSERT INTO tech_subtitles (id, category_id, name, is_primary, position, is_system_default, created_at, updated_at, deleted_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, NULL) ON CONFLICT(id) DO UPDATE SET category_id = excluded.category_id, name = excluded.name, is_primary = excluded.is_primary, position = excluded.position, is_system_default = excluded.is_system_default, updated_at = excluded.updated_at, deleted_at = NULL"
        } else {
            "INSERT OR IGNORE INTO tech_subtitles (id, category_id, name, is_primary, position, is_system_default, created_at, updated_at, deleted_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, NULL)"
        };
        sqlx::query(sql)
            .bind(&s.id)
            .bind(&s.category_id)
            .bind(&s.name)
            .bind(s.is_primary)
            .bind(s.position)
            .bind(s.is_system_default)
            .bind(&s.created_at)
            .bind(&s.updated_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;
    }

    for link in &payload.tech_subtitle_links {
        sqlx::query(
            "INSERT OR IGNORE INTO tech_subtitle_links (secondary_subtitle_id, primary_subtitle_id) VALUES (?1, ?2)",
        )
        .bind(&link.secondary_subtitle_id)
        .bind(&link.primary_subtitle_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
    }

    let mut imported_snip_ids = HashSet::new();
    for snip in &payload.tech_snippets {
        if skip_set.contains(&("tech".into(), snip.id.clone())) {
            report.skipped_locally_deleted += 1;
            continue;
        }
        let existed_active = active_row_exists(&mut tx, "tech_snippets", &snip.id).await?;
        if existed_active && !overwrite {
            report.tech_skipped += 1;
            continue;
        }
        let mapped_att = map_att(&snip.attachment_id, &att_id_map);
        sqlx::query(
            r#"
            INSERT INTO tech_snippets (id, subtitle_id, title, description, is_favorite, attachment_id, position, created_at, updated_at, deleted_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, NULL)
            ON CONFLICT(id) DO UPDATE SET
                subtitle_id = excluded.subtitle_id, title = excluded.title, description = excluded.description,
                is_favorite = excluded.is_favorite, attachment_id = excluded.attachment_id,
                position = excluded.position, updated_at = excluded.updated_at, deleted_at = NULL
            "#,
        )
        .bind(&snip.id)
        .bind(&snip.subtitle_id)
        .bind(&snip.title)
        .bind(&snip.description)
        .bind(snip.is_favorite)
        .bind(&mapped_att)
        .bind(snip.position)
        .bind(&snip.created_at)
        .bind(&snip.updated_at)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;

        // Ensure parent Tech hierarchy nodes are active if previously soft-deleted
        sqlx::query("UPDATE tech_subtitles SET deleted_at = NULL WHERE id = ?1 AND deleted_at IS NOT NULL")
            .bind(&snip.subtitle_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;
        sqlx::query("UPDATE tech_categories SET deleted_at = NULL WHERE id = (SELECT category_id FROM tech_subtitles WHERE id = ?1) AND deleted_at IS NOT NULL")
            .bind(&snip.subtitle_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;
        sqlx::query("UPDATE tech_titles SET deleted_at = NULL WHERE id = (SELECT c.title_id FROM tech_categories c INNER JOIN tech_subtitles s ON s.category_id = c.id WHERE s.id = ?1) AND deleted_at IS NOT NULL")
            .bind(&snip.subtitle_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;

        sqlx::query("DELETE FROM tech_snippet_blocks WHERE snippet_id = ?1")
            .bind(&snip.id)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;

        tombstones_repo::clear_tombstone(&mut *tx, "tech", &snip.id).await?;
        imported_snip_ids.insert(snip.id.clone());
        reindex_tech.push(snip.id.clone());
        report.tech_imported += 1;
    }

    for blk in &payload.tech_snippet_blocks {
        if !imported_snip_ids.contains(&blk.snippet_id) {
            continue;
        }
        sqlx::query(
            "INSERT OR REPLACE INTO tech_snippet_blocks (id, snippet_id, block_type, title, language, content, is_collapsed, position) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        )
        .bind(&blk.id)
        .bind(&blk.snippet_id)
        .bind(&blk.block_type)
        .bind(&blk.title)
        .bind(&blk.language)
        .bind(&blk.content)
        .bind(blk.is_collapsed)
        .bind(blk.position)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
    }

    // 5. Media hierarchy & items
    for mt in &payload.media_titles {
        let sql = if overwrite {
            "INSERT INTO media_titles (id, name, position, created_at, updated_at, deleted_at) VALUES (?1, ?2, ?3, ?4, ?5, NULL) ON CONFLICT(id) DO UPDATE SET name = excluded.name, position = excluded.position, updated_at = excluded.updated_at, deleted_at = NULL"
        } else {
            "INSERT OR IGNORE INTO media_titles (id, name, position, created_at, updated_at, deleted_at) VALUES (?1, ?2, ?3, ?4, ?5, NULL)"
        };
        sqlx::query(sql)
            .bind(&mt.id)
            .bind(&mt.name)
            .bind(mt.position)
            .bind(&mt.created_at)
            .bind(&mt.updated_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;
    }

    for mc in &payload.media_collections {
        let sql = if overwrite {
            "INSERT INTO media_collections (id, title_id, name, position, is_system_default, created_at, updated_at, deleted_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL) ON CONFLICT(id) DO UPDATE SET title_id = excluded.title_id, name = excluded.name, position = excluded.position, is_system_default = excluded.is_system_default, updated_at = excluded.updated_at, deleted_at = NULL"
        } else {
            "INSERT OR IGNORE INTO media_collections (id, title_id, name, position, is_system_default, created_at, updated_at, deleted_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL)"
        };
        sqlx::query(sql)
            .bind(&mc.id)
            .bind(&mc.title_id)
            .bind(&mc.name)
            .bind(mc.position)
            .bind(mc.is_system_default)
            .bind(&mc.created_at)
            .bind(&mc.updated_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;
    }

    let mut imported_media_ids = HashSet::new();
    for mi in &payload.media_items {
        if skip_set.contains(&("media".into(), mi.id.clone())) {
            report.skipped_locally_deleted += 1;
            continue;
        }
        let existed_active = active_row_exists(&mut tx, "media_items", &mi.id).await?;
        if existed_active && !overwrite {
            report.media_skipped += 1;
            continue;
        }
        let mapped_att = map_att(&mi.attachment_id, &att_id_map);
        sqlx::query(
            r#"
            INSERT INTO media_items (id, collection_id, subtype, title, alt_title_en, alt_title_jp, alt_title_romaji, status, release_year, synopsis, notes, attachment_id, metadata_json, links_json, custom_fields_json, position, created_at, updated_at, deleted_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, NULL)
            ON CONFLICT(id) DO UPDATE SET
                collection_id = excluded.collection_id, subtype = excluded.subtype, title = excluded.title,
                alt_title_en = excluded.alt_title_en, alt_title_jp = excluded.alt_title_jp,
                alt_title_romaji = excluded.alt_title_romaji, status = excluded.status,
                release_year = excluded.release_year, synopsis = excluded.synopsis, notes = excluded.notes,
                attachment_id = excluded.attachment_id, metadata_json = excluded.metadata_json,
                links_json = excluded.links_json, custom_fields_json = excluded.custom_fields_json,
                position = excluded.position, updated_at = excluded.updated_at, deleted_at = NULL
            "#,
        )
        .bind(&mi.id)
        .bind(&mi.collection_id)
        .bind(&mi.subtype)
        .bind(&mi.title)
        .bind(&mi.alt_title_en)
        .bind(&mi.alt_title_jp)
        .bind(&mi.alt_title_romaji)
        .bind(&mi.status)
        .bind(mi.release_year)
        .bind(&mi.synopsis)
        .bind(&mi.notes)
        .bind(&mapped_att)
        .bind(&mi.metadata_json)
        .bind(&mi.links_json)
        .bind(&mi.custom_fields_json)
        .bind(mi.position)
        .bind(&mi.created_at)
        .bind(&mi.updated_at)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;

        // Ensure parent Media hierarchy nodes are active if previously soft-deleted
        sqlx::query("UPDATE media_collections SET deleted_at = NULL WHERE id = ?1 AND deleted_at IS NOT NULL")
            .bind(&mi.collection_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;
        sqlx::query("UPDATE media_titles SET deleted_at = NULL WHERE id = (SELECT title_id FROM media_collections WHERE id = ?1) AND deleted_at IS NOT NULL")
            .bind(&mi.collection_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;

        sqlx::query("DELETE FROM media_item_tags WHERE item_id = ?1")
            .bind(&mi.id)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;

        tombstones_repo::clear_tombstone(&mut *tx, "media", &mi.id).await?;
        imported_media_ids.insert(mi.id.clone());
        reindex_media.push(mi.id.clone());
        report.media_imported += 1;
    }

    for mt in &payload.media_item_tags {
        if imported_media_ids.contains(&mt.item_id) {
            sqlx::query("INSERT OR IGNORE INTO media_item_tags (item_id, tag_id) VALUES (?1, ?2)")
                .bind(&mt.item_id)
                .bind(&mt.tag_id)
                .execute(&mut *tx)
                .await
                .map_err(|e| e.to_string())?;
        }
    }

    // 6. Vault items (strictly gated by include_vault)
    let mut imported_vault_ids = HashSet::new();
    if include_vault {
        for vi in &payload.vault_items {
            if skip_set.contains(&("vault".into(), vi.id.clone())) {
                report.skipped_locally_deleted += 1;
                continue;
            }
            let existed_active = active_row_exists(&mut tx, "vault_items", &vi.id).await?;
            if existed_active && !overwrite {
                report.vault_skipped += 1;
                continue;
            }
            let mapped_att = map_att(&vi.attachment_id, &att_id_map);
            sqlx::query(
                r#"
                INSERT INTO vault_items (id, title, alt_title_en, alt_title_jp, alt_title_romaji, aliases_text, status, version_label, rating, description, notes, attachment_id, execution_type, storage_status, storage_root_id, relative_folder, file_name, file_ext, file_size_bytes, links_json, custom_fields_json, created_at, updated_at, deleted_at)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, NULL)
                ON CONFLICT(id) DO UPDATE SET
                    title = excluded.title, alt_title_en = excluded.alt_title_en, alt_title_jp = excluded.alt_title_jp,
                    alt_title_romaji = excluded.alt_title_romaji, aliases_text = excluded.aliases_text,
                    status = excluded.status, version_label = excluded.version_label, rating = excluded.rating,
                    description = excluded.description, notes = excluded.notes, attachment_id = excluded.attachment_id,
                    execution_type = excluded.execution_type, storage_status = excluded.storage_status,
                    storage_root_id = excluded.storage_root_id, relative_folder = excluded.relative_folder,
                    file_name = excluded.file_name, file_ext = excluded.file_ext, file_size_bytes = excluded.file_size_bytes,
                    links_json = excluded.links_json, custom_fields_json = excluded.custom_fields_json,
                    updated_at = excluded.updated_at, deleted_at = NULL
                "#,
            )
            .bind(&vi.id)
            .bind(&vi.title)
            .bind(&vi.alt_title_en)
            .bind(&vi.alt_title_jp)
            .bind(&vi.alt_title_romaji)
            .bind(&vi.aliases_text)
            .bind(&vi.status)
            .bind(&vi.version_label)
            .bind(vi.rating)
            .bind(&vi.description)
            .bind(&vi.notes)
            .bind(&mapped_att)
            .bind(&vi.execution_type)
            .bind(&vi.storage_status)
            .bind(&vi.storage_root_id)
            .bind(&vi.relative_folder)
            .bind(&vi.file_name)
            .bind(&vi.file_ext)
            .bind(vi.file_size_bytes)
            .bind(&vi.links_json)
            .bind(&vi.custom_fields_json)
            .bind(&vi.created_at)
            .bind(&vi.updated_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;

            sqlx::query("DELETE FROM vault_item_tags WHERE item_id = ?1")
                .bind(&vi.id)
                .execute(&mut *tx)
                .await
                .map_err(|e| e.to_string())?;

            tombstones_repo::clear_tombstone(&mut *tx, "vault", &vi.id).await?;
            imported_vault_ids.insert(vi.id.clone());
            reindex_vault.push(vi.id.clone());
            report.vault_imported += 1;
        }
    }

    for vt in &payload.vault_item_tags {
        if imported_vault_ids.contains(&vt.item_id) {
            sqlx::query("INSERT OR IGNORE INTO vault_item_tags (item_id, tag_id) VALUES (?1, ?2)")
                .bind(&vt.item_id)
                .bind(&vt.tag_id)
                .execute(&mut *tx)
                .await
                .map_err(|e| e.to_string())?;
        }
    }

    // 7. Link folders & links
    for folder in &payload.link_folders {
        let sql = if overwrite {
            "INSERT INTO link_folders (id, name, color, sort_order, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6) ON CONFLICT(id) DO UPDATE SET name = excluded.name, color = excluded.color, sort_order = excluded.sort_order, updated_at = excluded.updated_at"
        } else {
            "INSERT OR IGNORE INTO link_folders (id, name, color, sort_order, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)"
        };
        sqlx::query(sql)
            .bind(&folder.id)
            .bind(&folder.name)
            .bind(&folder.color)
            .bind(folder.sort_order)
            .bind(&folder.created_at)
            .bind(&folder.updated_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;
    }

    let mut imported_link_ids = HashSet::new();
    for link in &payload.links {
        if skip_set.contains(&("links".into(), link.id.clone())) {
            report.skipped_locally_deleted += 1;
            continue;
        }
        let existed_active = active_row_exists(&mut tx, "links", &link.id).await?;
        if existed_active && !overwrite {
            report.links_skipped += 1;
            continue;
        }
        sqlx::query(
            r#"
            INSERT INTO links (id, folder_id, title, url, url_normalized, notes, kind, is_favorite, created_at, updated_at, deleted_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, NULL)
            ON CONFLICT(id) DO UPDATE SET
                folder_id = excluded.folder_id, title = excluded.title, url = excluded.url,
                url_normalized = excluded.url_normalized, notes = excluded.notes, kind = excluded.kind,
                is_favorite = excluded.is_favorite, updated_at = excluded.updated_at, deleted_at = NULL
            "#,
        )
        .bind(&link.id)
        .bind(&link.folder_id)
        .bind(&link.title)
        .bind(&link.url)
        .bind(&link.url_normalized)
        .bind(&link.notes)
        .bind(&link.kind)
        .bind(link.is_favorite)
        .bind(&link.created_at)
        .bind(&link.updated_at)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;

        sqlx::query("DELETE FROM link_tags WHERE link_id = ?1")
            .bind(&link.id)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;

        tombstones_repo::clear_tombstone(&mut *tx, "links", &link.id).await?;
        imported_link_ids.insert(link.id.clone());
        reindex_links.push(link.id.clone());
        report.links_imported += 1;
    }

    for lt in &payload.link_tags {
        if imported_link_ids.contains(&lt.link_id) {
            sqlx::query("INSERT OR IGNORE INTO link_tags (link_id, tag_id) VALUES (?1, ?2)")
                .bind(&lt.link_id)
                .bind(&lt.tag_id)
                .execute(&mut *tx)
                .await
                .map_err(|e| e.to_string())?;
        }
    }

    // 8. Note topics, subtopics, notes, tags & attachments
    for topic in &payload.note_topics {
        let sql = if overwrite {
            "INSERT INTO note_topics (id, name, color, sort_order, created_at, updated_at, deleted_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL) ON CONFLICT(id) DO UPDATE SET name = excluded.name, color = excluded.color, sort_order = excluded.sort_order, updated_at = excluded.updated_at, deleted_at = NULL"
        } else {
            "INSERT OR IGNORE INTO note_topics (id, name, color, sort_order, created_at, updated_at, deleted_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL)"
        };
        sqlx::query(sql)
            .bind(&topic.id)
            .bind(&topic.name)
            .bind(&topic.color)
            .bind(topic.sort_order)
            .bind(&topic.created_at)
            .bind(&topic.updated_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;
    }

    for sub in &payload.note_subtopics {
        let sql = if overwrite {
            "INSERT INTO note_subtopics (id, topic_id, name, is_system_default, sort_order, created_at, updated_at, deleted_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL) ON CONFLICT(id) DO UPDATE SET topic_id = excluded.topic_id, name = excluded.name, is_system_default = excluded.is_system_default, sort_order = excluded.sort_order, updated_at = excluded.updated_at, deleted_at = NULL"
        } else {
            "INSERT OR IGNORE INTO note_subtopics (id, topic_id, name, is_system_default, sort_order, created_at, updated_at, deleted_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL)"
        };
        sqlx::query(sql)
            .bind(&sub.id)
            .bind(&sub.topic_id)
            .bind(&sub.name)
            .bind(sub.is_system_default)
            .bind(sub.sort_order)
            .bind(&sub.created_at)
            .bind(&sub.updated_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;
    }

    let mut imported_note_ids = HashSet::new();
    for note in &payload.notes {
        if skip_set.contains(&("notes".into(), note.id.clone())) {
            report.skipped_locally_deleted += 1;
            continue;
        }
        let existed_active = active_row_exists(&mut tx, "notes", &note.id).await?;
        if existed_active && !overwrite {
            report.notes_skipped += 1;
            continue;
        }
        sqlx::query(
            r#"
            INSERT INTO notes (id, subtopic_id, title, content, is_favorite, created_at, updated_at, deleted_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL)
            ON CONFLICT(id) DO UPDATE SET
                subtopic_id = excluded.subtopic_id, title = excluded.title, content = excluded.content,
                is_favorite = excluded.is_favorite, updated_at = excluded.updated_at, deleted_at = NULL
            "#,
        )
        .bind(&note.id)
        .bind(&note.subtopic_id)
        .bind(&note.title)
        .bind(&note.content)
        .bind(note.is_favorite)
        .bind(&note.created_at)
        .bind(&note.updated_at)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;

        if let Some(sid) = &note.subtopic_id {
            sqlx::query("UPDATE note_subtopics SET deleted_at = NULL WHERE id = ?1 AND deleted_at IS NOT NULL")
                .bind(sid)
                .execute(&mut *tx)
                .await
                .map_err(|e| e.to_string())?;
            sqlx::query("UPDATE note_topics SET deleted_at = NULL WHERE id = (SELECT topic_id FROM note_subtopics WHERE id = ?1) AND deleted_at IS NOT NULL")
                .bind(sid)
                .execute(&mut *tx)
                .await
                .map_err(|e| e.to_string())?;
        }

        sqlx::query("DELETE FROM note_tags WHERE note_id = ?1")
            .bind(&note.id)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;
        sqlx::query("DELETE FROM note_attachments WHERE note_id = ?1")
            .bind(&note.id)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;

        tombstones_repo::clear_tombstone(&mut *tx, "notes", &note.id).await?;
        imported_note_ids.insert(note.id.clone());
        reindex_notes.push(note.id.clone());
        report.notes_imported += 1;
    }

    for nt in &payload.note_tags {
        if imported_note_ids.contains(&nt.note_id) {
            sqlx::query("INSERT OR IGNORE INTO note_tags (note_id, tag_id) VALUES (?1, ?2)")
                .bind(&nt.note_id)
                .bind(&nt.tag_id)
                .execute(&mut *tx)
                .await
                .map_err(|e| e.to_string())?;
        }
    }

    for na in &payload.note_attachments {
        if imported_note_ids.contains(&na.note_id) {
            sqlx::query(
                "INSERT OR REPLACE INTO note_attachments (id, note_id, file_path, thumb_path, sha256, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )
            .bind(&na.id)
            .bind(&na.note_id)
            .bind(&na.file_path)
            .bind(&na.thumb_path)
            .bind(&na.sha256)
            .bind(&na.created_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;
        }
    }

    let discarded_ids = if !discard_items.is_empty() {
        apply_bundle_discards_tx(&mut tx, discard_items, include_vault, &now_iso()).await?
    } else {
        Vec::new()
    };

    tx.commit().await.map_err(|e| e.to_string())?;

    report.moved_to_trash = discarded_ids.len() as u64;
    for discarded_id in &discarded_ids {
        let _ = search_repo::delete_index_entry(pool, discarded_id).await?;
    }

    emit_backup_progress(app, "Extrayendo imágenes AVIF...", 72);
    report.attachments_restored = extract_bundle_attachments(bundle_path, data_dir)?;

    emit_backup_progress(app, "Actualizando índice de búsqueda FTS5...", 88);
    for id in &reindex_tech {
        if let Some(snip) = tech_service::get_snippet(pool, id).await? {
            tech_service::reindex_tech_snippet(pool, &snip).await?;
        }
    }
    for id in &reindex_media {
        if let Some(item) = media_service::get_item(pool, id).await? {
            media_service::reindex_media_item(pool, &item).await?;
        }
    }
    for id in &reindex_vault {
        if let Some(item) = vault_service::get_by_id(pool, id).await? {
            vault_service::reindex_vault_item(pool, &item).await?;
        }
    }
    for id in &reindex_links {
        if let Some(item) = link_service::get_by_id(pool, id).await? {
            link_service::reindex_link(pool, &item).await?;
        }
    }
    for id in &reindex_notes {
        if let Some(note) = note_service::get_by_id(pool, id).await? {
            note_service::reindex_note(pool, &note).await?;
        }
    }

    emit_backup_progress(app, "Importación .dsbundle completada", 100);
    Ok(report)
}

#[allow(clippy::too_many_arguments)]
pub async fn import_dsbundle(
    pool: &SqlitePool,
    app: &AppHandle,
    bundle_path: &Path,
    strategy: BundleImportStrategy,
    discard_items: &[BundleDiscardRef],
    skip_incoming_items: &[BundleDiscardRef],
    include_vault: bool,
) -> Result<BundleImportReport, String> {
    let data_dir = app_data_root(app)?;
    import_dsbundle_reconciled_in_dir(
        pool,
        Some(app),
        &data_dir,
        bundle_path,
        strategy,
        discard_items,
        skip_incoming_items,
        include_vault,
    )
    .await
}
