use std::fs;
use std::path::Path;

use sqlx::SqlitePool;

use crate::application::backups::incremental;
use crate::domain::system_overview::{
    BackupHealthDto, ModuleCountDto, QuickFavoriteDto, RecentActivityItemDto, StorageBucketDto,
    SystemOverviewDto,
};
use crate::infrastructure::db::DB_FILE_NAME;
use crate::infrastructure::paths::{AttachmentCategory, ATTACHMENTS_DIR, THUMB_DIR};

fn measure_db_bytes(data_dir: &Path) -> u64 {
    let candidates = [
        data_dir.join(DB_FILE_NAME),
        data_dir.join(format!("{}-wal", DB_FILE_NAME)),
        data_dir.join(format!("{}-shm", DB_FILE_NAME)),
    ];
    candidates
        .iter()
        .filter_map(|p| fs::metadata(p).ok())
        .filter(|m| m.is_file())
        .map(|m| m.len())
        .sum()
}

fn measure_category_avif(data_dir: &Path, cat: AttachmentCategory) -> (u64, u64) {
    let base = data_dir.join(ATTACHMENTS_DIR).join(cat.as_str());
    let mut bytes = 0_u64;
    let mut files = 0_u64;

    for folder in [base.clone(), base.join(THUMB_DIR)] {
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
            if let Ok(meta) = fs::metadata(&path) {
                bytes += meta.len();
                files += 1;
            }
        }
    }

    (bytes, files)
}

async fn count_active_and_trash(pool: &SqlitePool, table: &str) -> Result<ModuleCountDto, String> {
    let sql = format!(
        "SELECT COALESCE(SUM(CASE WHEN deleted_at IS NULL THEN 1 ELSE 0 END), 0), COALESCE(SUM(CASE WHEN deleted_at IS NOT NULL THEN 1 ELSE 0 END), 0) FROM {}",
        table
    );
    let (active, trash): (i64, i64) = sqlx::query_as(&sql)
        .fetch_one(pool)
        .await
        .map_err(|e| format!("Error contando registros de '{}': {}", table, e))?;

    Ok(ModuleCountDto { active, trash })
}

fn join_non_empty(parts: &[&str]) -> String {
    parts
        .iter()
        .copied()
        .filter(|p| !p.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" › ")
}

async fn load_recent_items(
    pool: &SqlitePool,
    include_vault: bool,
) -> Result<Vec<RecentActivityItemDto>, String> {
    let mut items = Vec::with_capacity(24);

    let tech_rows: Vec<(String, String, String, String, String, String, Option<String>)> =
        sqlx::query_as(
            r#"
            SELECT s.id, s.title, t.name,
                   CASE WHEN c.is_system_default = 1 THEN '' ELSE c.name END,
                   CASE WHEN sub.is_system_default = 1 THEN '' ELSE sub.name END,
                   s.updated_at, a.thumb_path
            FROM tech_snippets s
            INNER JOIN tech_subtitles sub ON sub.id = s.subtitle_id AND sub.deleted_at IS NULL
            INNER JOIN tech_categories c ON c.id = sub.category_id AND c.deleted_at IS NULL
            INNER JOIN tech_titles t ON t.id = c.title_id AND t.deleted_at IS NULL
            LEFT JOIN attachments a ON a.id = s.attachment_id
            WHERE s.deleted_at IS NULL
            ORDER BY s.updated_at DESC
            LIMIT 8
            "#,
        )
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error consultando actividad reciente Tech: {}", e))?;

    for (id, title, t, c, sub, updated_at, thumb_path) in tech_rows {
        items.push(RecentActivityItemDto {
            module: "tech".into(),
            entity_id: id,
            title,
            context_label: join_non_empty(&[&t, &c, &sub]),
            updated_at,
            thumb_path,
        });
    }

    let media_rows: Vec<(String, String, String, String, String, Option<String>)> = sqlx::query_as(
        r#"
        SELECT mi.id, mi.title, mt.name,
               CASE WHEN mc.is_system_default = 1 THEN '' ELSE mc.name END,
               mi.updated_at, a.thumb_path
        FROM media_items mi
        INNER JOIN media_collections mc ON mc.id = mi.collection_id AND mc.deleted_at IS NULL
        INNER JOIN media_titles mt ON mt.id = mc.title_id AND mt.deleted_at IS NULL
        LEFT JOIN attachments a ON a.id = mi.attachment_id
        WHERE mi.deleted_at IS NULL
        ORDER BY mi.updated_at DESC
        LIMIT 8
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error consultando actividad reciente Media: {}", e))?;

    for (id, title, t, c, updated_at, thumb_path) in media_rows {
        items.push(RecentActivityItemDto {
            module: "media".into(),
            entity_id: id,
            title,
            context_label: join_non_empty(&[&t, &c]),
            updated_at,
            thumb_path,
        });
    }

    if include_vault {
        let vault_rows: Vec<(String, String, String, Option<String>, String, Option<String>)> =
            sqlx::query_as(
                r#"
                SELECT v.id, v.title, v.status, v.version_label, v.updated_at, a.thumb_path
                FROM vault_items v
                LEFT JOIN attachments a ON a.id = v.attachment_id
                WHERE v.deleted_at IS NULL
                ORDER BY v.updated_at DESC
                LIMIT 8
                "#,
            )
            .fetch_all(pool)
            .await
            .map_err(|e| format!("Error consultando actividad reciente Vault: {}", e))?;

        for (id, title, status, version, updated_at, thumb_path) in vault_rows {
            let context_label = match version.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                Some(v) => format!("{} · {}", status, v),
                None => status,
            };
            items.push(RecentActivityItemDto {
                module: "vault".into(),
                entity_id: id,
                title,
                context_label,
                updated_at,
                thumb_path,
            });
        }
    }

    let link_rows: Vec<(String, String, Option<String>, String, String)> = sqlx::query_as(
        r#"
        SELECT l.id, l.title, f.name, l.kind, l.updated_at
        FROM links l
        LEFT JOIN link_folders f ON f.id = l.folder_id
        WHERE l.deleted_at IS NULL
        ORDER BY l.updated_at DESC
        LIMIT 8
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error consultando actividad reciente Recursos: {}", e))?;

    for (id, title, folder_name, kind, updated_at) in link_rows {
        let fname = folder_name.as_deref().unwrap_or("");
        items.push(RecentActivityItemDto {
            module: "links".into(),
            entity_id: id,
            title,
            context_label: join_non_empty(&[fname, &kind]),
            updated_at,
            thumb_path: None,
        });
    }

    let note_rows: Vec<(String, String, Option<String>, Option<String>, String, Option<String>)> =
        sqlx::query_as(
            r#"
            SELECT n.id, n.title, t.name,
                   CASE WHEN s.is_system_default = 1 THEN NULL ELSE s.name END,
                   n.updated_at,
                   (SELECT na.thumb_path FROM note_attachments na WHERE na.note_id = n.id ORDER BY na.created_at ASC LIMIT 1)
            FROM notes n
            LEFT JOIN note_subtopics s ON s.id = n.subtopic_id
            LEFT JOIN note_topics t ON t.id = s.topic_id
            WHERE n.deleted_at IS NULL
            ORDER BY n.updated_at DESC
            LIMIT 8
            "#,
        )
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error consultando actividad reciente Notas: {}", e))?;

    for (id, title, topic_name, sub_name, updated_at, thumb_path) in note_rows {
        let context_label = match (
            topic_name.as_deref().map(str::trim).filter(|s| !s.is_empty()),
            sub_name.as_deref().map(str::trim).filter(|s| !s.is_empty()),
        ) {
            (Some(t), Some(s)) => format!("{} › {}", t, s),
            (Some(t), None) => t.to_string(),
            _ => "Sin tema".to_string(),
        };
        items.push(RecentActivityItemDto {
            module: "notes".into(),
            entity_id: id,
            title,
            context_label,
            updated_at,
            thumb_path,
        });
    }

    items.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    items.truncate(8);
    Ok(items)
}

async fn load_tech_favorites(pool: &SqlitePool) -> Result<Vec<QuickFavoriteDto>, String> {
    let rows: Vec<(String, String, String, String, String, String, Option<String>)> =
        sqlx::query_as(
            r#"
            SELECT s.id, s.title, t.name,
                   CASE WHEN c.is_system_default = 1 THEN '' ELSE c.name END,
                   CASE WHEN sub.is_system_default = 1 THEN '' ELSE sub.name END,
                   s.updated_at, a.thumb_path
            FROM tech_snippets s
            INNER JOIN tech_subtitles sub ON sub.id = s.subtitle_id AND sub.deleted_at IS NULL
            INNER JOIN tech_categories c ON c.id = sub.category_id AND c.deleted_at IS NULL
            INNER JOIN tech_titles t ON t.id = c.title_id AND t.deleted_at IS NULL
            LEFT JOIN attachments a ON a.id = s.attachment_id
            WHERE s.deleted_at IS NULL AND s.is_favorite = 1
            ORDER BY s.updated_at DESC
            LIMIT 6
            "#,
        )
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error consultando favoritos Tech: {}", e))?;

    Ok(rows
        .into_iter()
        .map(|(id, title, t, c, sub, updated_at, thumb_path)| QuickFavoriteDto {
            snippet_id: id,
            title,
            context_label: join_non_empty(&[&t, &c, &sub]),
            updated_at,
            thumb_path,
        })
        .collect())
}

pub async fn get_backup_health(pool: &SqlitePool) -> Result<BackupHealthDto, String> {
    let cfg = incremental::get_backup_config(pool).await?;
    let trimmed = cfg.target_dir.trim().to_string();
    let target_dir = if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    };

    let (target_accessible, snapshot_count) = match target_dir.as_deref() {
        Some(dir_str) => {
            let dir_path = Path::new(dir_str);
            if dir_path.is_dir() {
                let snapshots_dir = dir_path.join("snapshots");
                let count = fs::read_dir(&snapshots_dir)
                    .ok()
                    .map(|entries| {
                        entries
                            .flatten()
                            .filter(|e| {
                                let p = e.path();
                                p.is_file()
                                    && p.extension()
                                        .and_then(|ext| ext.to_str())
                                        .map(|ext| ext.eq_ignore_ascii_case("db"))
                                        .unwrap_or(false)
                            })
                            .count() as u64
                    })
                    .unwrap_or(0);
                (true, Some(count))
            } else {
                (false, None)
            }
        }
        None => (false, None),
    };

    Ok(BackupHealthDto {
        target_dir,
        last_backup_at: cfg.last_backup_at,
        retention_count: cfg.retention_count,
        snapshot_count,
        target_accessible,
        auto_backup_frequency: cfg.auto_backup_frequency,
    })
}

pub async fn get_system_overview(
    pool: &SqlitePool,
    data_dir: &Path,
    include_vault: bool,
) -> Result<SystemOverviewDto, String> {
    let db_bytes = measure_db_bytes(data_dir);

    let mut storage_buckets = Vec::with_capacity(4);
    let mut total_attachments_bytes = 0_u64;
    let mut total_attachments_files = 0_u64;

    let categories: Vec<(AttachmentCategory, &str)> = if include_vault {
        vec![
            (AttachmentCategory::Tech, "Tech"),
            (AttachmentCategory::Media, "Media"),
            (AttachmentCategory::Notes, "Notas"),
            (AttachmentCategory::Vault, "Vault"),
        ]
    } else {
        vec![
            (AttachmentCategory::Tech, "Tech"),
            (AttachmentCategory::Media, "Media"),
            (AttachmentCategory::Notes, "Notas"),
        ]
    };

    for (cat, label) in categories {
        let (bytes, files) = measure_category_avif(data_dir, cat);
        total_attachments_bytes += bytes;
        total_attachments_files += files;
        storage_buckets.push(StorageBucketDto {
            key: cat.as_str().to_string(),
            label: label.to_string(),
            bytes,
            files,
        });
    }

    let tech_counts = count_active_and_trash(pool, "tech_snippets").await?;
    let media_counts = count_active_and_trash(pool, "media_items").await?;
    let links_counts = count_active_and_trash(pool, "links").await?;
    let notes_counts = count_active_and_trash(pool, "notes").await?;
    let vault_counts = if include_vault {
        Some(count_active_and_trash(pool, "vault_items").await?)
    } else {
        None
    };

    let (total_tags,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM tags WHERE deleted_at IS NULL")
        .fetch_one(pool)
        .await
        .map_err(|e| format!("Error contando tags: {}", e))?;

    let (total_storage_roots,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM storage_roots")
        .fetch_one(pool)
        .await
        .map_err(|e| format!("Error contando storage_roots: {}", e))?;

    let recent_items = load_recent_items(pool, include_vault).await?;
    let tech_favorites = load_tech_favorites(pool).await?;
    let backup_health = get_backup_health(pool).await?;

    Ok(SystemOverviewDto {
        db_bytes,
        total_attachments_bytes,
        total_attachments_files,
        storage_buckets,
        tech_counts,
        media_counts,
        links_counts,
        notes_counts,
        vault_counts,
        total_tags,
        total_storage_roots,
        recent_items,
        tech_favorites,
        backup_health,
    })
}
