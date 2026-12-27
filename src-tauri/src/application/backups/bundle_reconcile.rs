use std::collections::{HashMap, HashSet};
use std::path::Path;

use sqlx::{SqliteConnection, SqlitePool};

use super::bundle_import::{inspect_dsbundle, read_bundle_payload};
use super::bundle_models::{
    BundleDiscardRef, BundleImportPreview, BundleMissingLocalItem, BundleScope,
};
use super::bundle_reconcile_incoming::analyze_incoming_items;
use crate::infrastructure::repositories::tombstones_repo;

fn join_non_empty(parts: &[&str]) -> String {
    parts
        .iter()
        .copied()
        .filter(|p| !p.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" › ")
}

fn resolve_covered_modules(
    scope: BundleScope,
    manifest_includes_vault: bool,
    include_vault: bool,
) -> Vec<String> {
    match scope {
        BundleScope::All => {
            let mut mods = vec![
                "tech".to_string(),
                "media".to_string(),
                "links".to_string(),
                "notes".to_string(),
            ];
            if manifest_includes_vault && include_vault {
                mods.push("vault".to_string());
            }
            mods
        }
        BundleScope::Tech => vec!["tech".to_string()],
        BundleScope::Media => vec!["media".to_string()],
        BundleScope::Links => vec!["links".to_string()],
        BundleScope::Notes => vec!["notes".to_string()],
        BundleScope::Vault => {
            if manifest_includes_vault && include_vault {
                vec!["vault".to_string()]
            } else {
                Vec::new()
            }
        }
        BundleScope::Custom => Vec::new(),
    }
}

/// Inspects a `.dsbundle` against the local SQLite database (read-only) to identify
/// active local items that are absent from the bundle, classifying each as
/// `"deleted_in_source"` (present in bundle tombstones) or `"local_only"`.
pub async fn preview_dsbundle_import(
    pool: &SqlitePool,
    bundle_path: &Path,
    include_vault: bool,
) -> Result<BundleImportPreview, String> {
    let manifest = inspect_dsbundle(bundle_path)?;
    let payload = read_bundle_payload(bundle_path)?;
    let (new_items_count, incoming_locally_deleted) =
        analyze_incoming_items(pool, &payload, include_vault).await?;

    if manifest.scope == BundleScope::Custom {
        return Ok(BundleImportPreview {
            manifest,
            reconciliation_supported: false,
            covered_modules: Vec::new(),
            missing_local_items: Vec::new(),
            deleted_in_source_count: 0,
            local_only_count: 0,
            new_items_count,
            incoming_locally_deleted,
        });
    }

    let covered_modules =
        resolve_covered_modules(manifest.scope, manifest.includes_vault, include_vault);

    let mut tombstones_map: HashMap<(String, String), String> = HashMap::new();
    for t in payload.tombstones {
        if t.module == "vault" && !include_vault {
            continue;
        }
        tombstones_map.insert((t.module, t.entity_id), t.deleted_at);
    }

    let bundle_tech_ids: HashSet<String> = payload.tech_snippets.into_iter().map(|s| s.id).collect();
    let bundle_media_ids: HashSet<String> = payload.media_items.into_iter().map(|m| m.id).collect();
    let bundle_vault_ids: HashSet<String> = payload.vault_items.into_iter().map(|v| v.id).collect();
    let bundle_link_ids: HashSet<String> = payload.links.into_iter().map(|l| l.id).collect();
    let bundle_note_ids: HashSet<String> = payload.notes.into_iter().map(|n| n.id).collect();

    let mut missing = Vec::new();

    if covered_modules.iter().any(|m| m == "tech") {
        let local_tech: Vec<(String, String, String, String, String, String)> = sqlx::query_as(
            r#"
            SELECT s.id, s.title, t.name,
                   CASE WHEN c.is_system_default = 1 THEN '' ELSE c.name END,
                   CASE WHEN sub.is_system_default = 1 THEN '' ELSE sub.name END,
                   s.updated_at
            FROM tech_snippets s
            INNER JOIN tech_subtitles sub ON sub.id = s.subtitle_id AND sub.deleted_at IS NULL
            INNER JOIN tech_categories c ON c.id = sub.category_id AND c.deleted_at IS NULL
            INNER JOIN tech_titles t ON t.id = c.title_id AND t.deleted_at IS NULL
            WHERE s.deleted_at IS NULL
            "#,
        )
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error comparando snippets locales Tech: {}", e))?;

        for (id, title, t, c, sub, updated_at) in local_tech {
            if bundle_tech_ids.contains(&id) {
                continue;
            }
            let source_deleted_at = tombstones_map.get(&("tech".into(), id.clone())).cloned();
            let status = if source_deleted_at.is_some() {
                "deleted_in_source"
            } else {
                "local_only"
            };
            missing.push(BundleMissingLocalItem {
                module: "tech".into(),
                entity_id: id,
                title,
                context_label: join_non_empty(&[&t, &c, &sub]),
                updated_at,
                status: status.into(),
                source_deleted_at,
            });
        }
    }

    if covered_modules.iter().any(|m| m == "media") {
        let local_media: Vec<(String, String, String, String, String)> = sqlx::query_as(
            r#"
            SELECT mi.id, mi.title, mt.name,
                   CASE WHEN mc.is_system_default = 1 THEN '' ELSE mc.name END,
                   mi.updated_at
            FROM media_items mi
            INNER JOIN media_collections mc ON mc.id = mi.collection_id AND mc.deleted_at IS NULL
            INNER JOIN media_titles mt ON mt.id = mc.title_id AND mt.deleted_at IS NULL
            WHERE mi.deleted_at IS NULL
            "#,
        )
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error comparando fichas locales Media: {}", e))?;

        for (id, title, t, c, updated_at) in local_media {
            if bundle_media_ids.contains(&id) {
                continue;
            }
            let source_deleted_at = tombstones_map.get(&("media".into(), id.clone())).cloned();
            let status = if source_deleted_at.is_some() {
                "deleted_in_source"
            } else {
                "local_only"
            };
            missing.push(BundleMissingLocalItem {
                module: "media".into(),
                entity_id: id,
                title,
                context_label: join_non_empty(&[&t, &c]),
                updated_at,
                status: status.into(),
                source_deleted_at,
            });
        }
    }

    if include_vault && covered_modules.iter().any(|m| m == "vault") {
        let local_vault: Vec<(String, String, String, Option<String>, String)> = sqlx::query_as(
            r#"
            SELECT id, title, status, version_label, updated_at
            FROM vault_items
            WHERE deleted_at IS NULL
            "#,
        )
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error comparando registros locales Vault: {}", e))?;

        for (id, title, v_status, version, updated_at) in local_vault {
            if bundle_vault_ids.contains(&id) {
                continue;
            }
            let context_label = match version.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                Some(v) => format!("{} · {}", v_status, v),
                None => v_status,
            };
            let source_deleted_at = tombstones_map.get(&("vault".into(), id.clone())).cloned();
            let status = if source_deleted_at.is_some() {
                "deleted_in_source"
            } else {
                "local_only"
            };
            missing.push(BundleMissingLocalItem {
                module: "vault".into(),
                entity_id: id,
                title,
                context_label,
                updated_at,
                status: status.into(),
                source_deleted_at,
            });
        }
    }

    if covered_modules.iter().any(|m| m == "links") {
        let local_links: Vec<(String, String, Option<String>, String, String)> = sqlx::query_as(
            r#"
            SELECT l.id, l.title, f.name, l.kind, l.updated_at
            FROM links l
            LEFT JOIN link_folders f ON f.id = l.folder_id
            WHERE l.deleted_at IS NULL
            "#,
        )
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error comparando recursos locales: {}", e))?;

        for (id, title, folder_name, kind, updated_at) in local_links {
            if bundle_link_ids.contains(&id) {
                continue;
            }
            let source_deleted_at = tombstones_map.get(&("links".into(), id.clone())).cloned();
            let status = if source_deleted_at.is_some() {
                "deleted_in_source"
            } else {
                "local_only"
            };
            let fname = folder_name.as_deref().unwrap_or("");
            missing.push(BundleMissingLocalItem {
                module: "links".into(),
                entity_id: id,
                title,
                context_label: join_non_empty(&[fname, &kind]),
                updated_at,
                status: status.into(),
                source_deleted_at,
            });
        }
    }

    if covered_modules.iter().any(|m| m == "notes") {
        let local_notes: Vec<(String, String, Option<String>, Option<String>, String)> =
            sqlx::query_as(
                r#"
                SELECT n.id, n.title, t.name,
                       CASE WHEN s.is_system_default = 1 THEN NULL ELSE s.name END,
                       n.updated_at
                FROM notes n
                LEFT JOIN note_subtopics s ON s.id = n.subtopic_id
                LEFT JOIN note_topics t ON t.id = s.topic_id
                WHERE n.deleted_at IS NULL
                "#,
            )
            .fetch_all(pool)
            .await
            .map_err(|e| format!("Error comparando notas locales: {}", e))?;

        for (id, title, topic_name, sub_name, updated_at) in local_notes {
            if bundle_note_ids.contains(&id) {
                continue;
            }
            let source_deleted_at = tombstones_map.get(&("notes".into(), id.clone())).cloned();
            let status = if source_deleted_at.is_some() {
                "deleted_in_source"
            } else {
                "local_only"
            };
            let context_label = match (
                topic_name.as_deref().map(str::trim).filter(|s| !s.is_empty()),
                sub_name.as_deref().map(str::trim).filter(|s| !s.is_empty()),
            ) {
                (Some(t), Some(s)) => format!("{} › {}", t, s),
                (Some(t), None) => t.to_string(),
                _ => "Sin tema".to_string(),
            };
            missing.push(BundleMissingLocalItem {
                module: "notes".into(),
                entity_id: id,
                title,
                context_label,
                updated_at,
                status: status.into(),
                source_deleted_at,
            });
        }
    }

    missing.sort_by(|a, b| {
        let rank_a = if a.status == "deleted_in_source" { 0 } else { 1 };
        let rank_b = if b.status == "deleted_in_source" { 0 } else { 1 };
        rank_a
            .cmp(&rank_b)
            .then_with(|| b.updated_at.cmp(&a.updated_at))
    });

    let deleted_in_source_count = missing
        .iter()
        .filter(|i| i.status == "deleted_in_source")
        .count() as u64;
    let local_only_count = missing.len() as u64 - deleted_in_source_count;

    Ok(BundleImportPreview {
        manifest,
        reconciliation_supported: true,
        covered_modules,
        missing_local_items: missing,
        deleted_in_source_count,
        local_only_count,
        new_items_count,
        incoming_locally_deleted,
    })
}

/// Safely moves user-chosen discarded items to logical Trash (`deleted_at = now`) and
/// records tombstones. NEVER performs `hard_delete` and NEVER deletes AVIF files.
/// Returns the list of entity IDs actually moved to Trash (to remove from `search_index`).
pub async fn apply_bundle_discards_tx(
    conn: &mut SqliteConnection,
    discard_items: &[BundleDiscardRef],
    include_vault: bool,
    now: &str,
) -> Result<Vec<String>, String> {
    let mut seen: HashSet<(String, String)> = HashSet::new();
    let mut moved_ids = Vec::new();

    for item in discard_items {
        let module = item.module.trim().to_ascii_lowercase();
        let entity_id = item.entity_id.trim().to_string();
        if entity_id.is_empty() {
            continue;
        }
        if module == "vault" && !include_vault {
            continue;
        }
        if !seen.insert((module.clone(), entity_id.clone())) {
            continue;
        }

        let sql = match module.as_str() {
            "tech" => {
                "UPDATE tech_snippets SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL"
            }
            "media" => {
                "UPDATE media_items SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL"
            }
            "vault" => {
                "UPDATE vault_items SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL"
            }
            "links" => {
                "UPDATE links SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL"
            }
            "notes" => {
                "UPDATE notes SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL"
            }
            _ => continue,
        };

        let res = sqlx::query(sql)
            .bind(now)
            .bind(&entity_id)
            .execute(&mut *conn)
            .await
            .map_err(|e| format!("Error enviando a papelera ({}:{}): {}", module, entity_id, e))?;

        if res.rows_affected() > 0 {
            tombstones_repo::record_tombstone(&mut *conn, &module, &entity_id, now).await?;
            moved_ids.push(entity_id);
        }
    }

    Ok(moved_ids)
}
