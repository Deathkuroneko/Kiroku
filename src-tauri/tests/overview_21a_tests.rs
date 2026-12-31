use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;

use kiroku_lib::application::backups::bundle_models::BackupConfig;
use kiroku_lib::application::backups::incremental;
use kiroku_lib::application::{
    media_service, system_overview_service, tech_service, vault_service,
};
use kiroku_lib::domain::common::new_id;
use kiroku_lib::domain::core::{AttachmentUpsertInput, StorageRootInput, TagInput};
use kiroku_lib::domain::media::{MediaItemInput, MediaTitleInput};
use kiroku_lib::domain::tech::{TechSnippetInput, TechTitleInput};
use kiroku_lib::domain::vault::VaultItemInput;
use kiroku_lib::infrastructure::db::{init_db_at_path, DB_FILE_NAME};
use kiroku_lib::infrastructure::repositories::{
    attachments_repo, storage_roots_repo, tags_repo,
};

struct TempDir(PathBuf);

impl TempDir {
    fn new(prefix: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "kiroku_ov_{}_{}_{}",
            prefix,
            std::process::id(),
            new_id()
        ));
        fs::create_dir_all(dir.join("attachments/tech/thumb")).unwrap();
        fs::create_dir_all(dir.join("attachments/media/thumb")).unwrap();
        fs::create_dir_all(dir.join("attachments/vault/thumb")).unwrap();
        Self(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

async fn write_avif(
    pool: &sqlx::SqlitePool,
    data_dir: &Path,
    category: &str,
    hash: &str,
    full_bytes: &[u8],
    thumb_bytes: &[u8],
) -> String {
    let rel = format!("attachments/{}/{}.avif", category, hash);
    let thumb = format!("attachments/{}/thumb/{}_thumb.avif", category, hash);
    fs::write(data_dir.join(&rel), full_bytes).unwrap();
    fs::write(data_dir.join(&thumb), thumb_bytes).unwrap();

    let att = attachments_repo::upsert_by_hash(
        pool,
        &AttachmentUpsertInput {
            sha256_hash: hash.into(),
            category: category.into(),
            relative_path: rel,
            thumb_path: thumb,
            width: Some(256),
            height: Some(256),
            size_bytes: Some(full_bytes.len() as i64),
        },
    )
    .await
    .unwrap();

    att.id
}

#[tokio::test]
async fn test_system_overview_metrics_and_strict_vault_privacy() {
    let ws = TempDir::new("metrics");
    let pool = init_db_at_path(&ws.path().join(DB_FILE_NAME))
        .await
        .unwrap();

    let tech_att = write_avif(&pool, ws.path(), "tech", "ov_tech", &[1; 100], &[2; 40]).await;
    let media_att = write_avif(&pool, ws.path(), "media", "ov_media", &[3; 200], &[4; 50]).await;
    let vault_att = write_avif(&pool, ws.path(), "vault", "ov_vault", &[5; 400], &[6; 60]).await;

    tags_repo::create(
        &pool,
        &TagInput {
            color: Some("blue".into()),
            name_es: "Rust".into(),
            name_en: None,
            name_jp: None,
            name_romaji: None,
            aliases_text: None,
        },
    )
    .await
    .unwrap();
    storage_roots_repo::create(
        &pool,
        &StorageRootInput {
            name: "NAS".into(),
            location_type: "server".into(),
            path_windows: Some(r"\\NAS\Data".into()),
            path_linux: None,
            notes: None,
        },
    )
    .await
    .unwrap();

    // Tech: 1 active favorite + 1 trashed
    let space = tech_service::save_title(&pool, None, &TechTitleInput { name: "Rust".into() })
        .await
        .unwrap();
    let t_act = tech_service::save_snippet(
        &pool,
        None,
        &TechSnippetInput {
            subtitle_id: None,
            category_id: None,
            title_id: Some(space.id.clone()),
            title: "Snippet Favorito".into(),
            description: None,
            is_favorite: true,
            attachment_id: Some(tech_att),
            blocks: Vec::new(),
        },
    )
    .await
    .unwrap();
    let t_del = tech_service::save_snippet(
        &pool,
        None,
        &TechSnippetInput {
            subtitle_id: None,
            category_id: None,
            title_id: Some(space.id),
            title: "Snippet Papelera".into(),
            description: None,
            is_favorite: true,
            attachment_id: None,
            blocks: Vec::new(),
        },
    )
    .await
    .unwrap();
    tech_service::soft_delete_snippet(&pool, &t_del.id)
        .await
        .unwrap();

    // Media: 1 active
    let lib = media_service::save_title(&pool, None, &MediaTitleInput { name: "Anime".into() })
        .await
        .unwrap();
    let m_act = media_service::save_item(
        &pool,
        None,
        &MediaItemInput {
            collection_id: None,
            title_id: Some(lib.id),
            subtype: "episodic".into(),
            title: "Steins;Gate".into(),
            alt_title_en: None,
            alt_title_jp: None,
            alt_title_romaji: None,
            status: "completed".into(),
            release_year: Some(2011),
            synopsis: None,
            notes: None,
            attachment_id: Some(media_att),
            metadata: json!({}),
            links: Vec::new(),
            custom_fields: Vec::new(),
            tag_ids: Vec::new(),
        },
    )
    .await
    .unwrap();

    // Vault: 1 active + 1 trashed
    let make_vault = |title: &str, att: Option<String>| VaultItemInput {
        title: title.into(),
        alt_title_en: None,
        alt_title_jp: None,
        alt_title_romaji: None,
        aliases_text: None,
        status: "playing".into(),
        version_label: Some("v1.0".into()),
        rating: Some(9),
        description: None,
        notes: None,
        attachment_id: att,
        execution_type: "portable".into(),
        storage_status: "none".into(),
        storage_root_id: None,
        relative_folder: None,
        file_name: None,
        file_ext: None,
        file_size_bytes: None,
        links: Vec::new(),
        custom_fields: Vec::new(),
        tag_ids: Vec::new(),
    };
    let v_act = vault_service::save_item(&pool, None, &make_vault("Vault Privado", Some(vault_att)))
        .await
        .unwrap();
    let v_del = vault_service::save_item(&pool, None, &make_vault("Vault Papelera", None))
        .await
        .unwrap();
    vault_service::soft_delete(&pool, &v_del.id).await.unwrap();

    // Deterministic timestamps for recent ordering check (Vault > Media > Tech)
    sqlx::query("UPDATE tech_snippets SET updated_at = '2026-01-01T10:00:00Z' WHERE id = ?1")
        .bind(&t_act.id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE media_items SET updated_at = '2026-01-02T10:00:00Z' WHERE id = ?1")
        .bind(&m_act.id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE vault_items SET updated_at = '2026-01-03T10:00:00Z' WHERE id = ?1")
        .bind(&v_act.id)
        .execute(&pool)
        .await
        .unwrap();

    // 1. With include_vault = true
    let full = system_overview_service::get_system_overview(&pool, ws.path(), true)
        .await
        .unwrap();
    assert!(full.db_bytes > 0);
    assert_eq!(full.storage_buckets.len(), 4);
    assert_eq!(full.total_attachments_files, 6);
    assert_eq!(full.total_attachments_bytes, 140 + 250 + 460);
    assert_eq!(full.tech_counts.active, 1);
    assert_eq!(full.tech_counts.trash, 1);
    assert_eq!(full.media_counts.active, 1);
    assert_eq!(full.media_counts.trash, 0);
    let vc = full.vault_counts.as_ref().unwrap();
    assert_eq!(vc.active, 1);
    assert_eq!(vc.trash, 1);
    assert_eq!(full.total_tags, 1);
    assert_eq!(full.total_storage_roots, 1);
    assert_eq!(full.tech_favorites.len(), 1);
    assert_eq!(full.tech_favorites[0].snippet_id, t_act.id);
    assert_eq!(full.recent_items.len(), 3);
    assert_eq!(full.recent_items[0].module, "vault");
    assert_eq!(full.recent_items[1].module, "media");
    assert_eq!(full.recent_items[2].module, "tech");

    // 2. With include_vault = false (strict privacy mode)
    let hidden = system_overview_service::get_system_overview(&pool, ws.path(), false)
        .await
        .unwrap();
    assert!(hidden.vault_counts.is_none());
    assert_eq!(hidden.storage_buckets.len(), 3);
    assert!(hidden.storage_buckets.iter().all(|b| b.key != "vault"));
    assert_eq!(hidden.total_attachments_files, 4);
    assert_eq!(hidden.total_attachments_bytes, 140 + 250);
    assert_eq!(hidden.recent_items.len(), 2);
    assert!(hidden.recent_items.iter().all(|i| i.module != "vault"));
}

#[tokio::test]
async fn test_backup_health_counts_snapshots_and_handles_disconnected_target() {
    let ws = TempDir::new("backup_health");
    let target = TempDir::new("backup_target");
    let pool = init_db_at_path(&ws.path().join(DB_FILE_NAME))
        .await
        .unwrap();

    // Unconfigured initially
    let empty_health = system_overview_service::get_backup_health(&pool)
        .await
        .unwrap();
    assert!(empty_health.target_dir.is_none());
    assert!(!empty_health.target_accessible);
    assert!(empty_health.snapshot_count.is_none());

    // Connected folder with 2 .db snapshots + 1 unrelated .txt
    let snaps_dir = target.path().join("snapshots");
    fs::create_dir_all(&snaps_dir).unwrap();
    fs::write(snaps_dir.join("kiroku_2026-01-01_10-00-00.db"), b"db1").unwrap();
    fs::write(snaps_dir.join("kiroku_2026-01-02_10-00-00.db"), b"db2").unwrap();
    fs::write(snaps_dir.join("readme.txt"), b"ignore").unwrap();

    incremental::save_backup_config(
        &pool,
        BackupConfig {
            target_dir: target.path().to_string_lossy().to_string(),
            retention_count: 10,
            last_backup_at: Some("2026-01-02T10:00:00Z".into()),
            last_snapshot_path: None,
            ..BackupConfig::default()
        },
    )
    .await
    .unwrap();

    let ok_health = system_overview_service::get_backup_health(&pool)
        .await
        .unwrap();
    assert!(ok_health.target_accessible);
    assert_eq!(ok_health.snapshot_count, Some(2));
    assert_eq!(ok_health.retention_count, 10);

    // Disconnected / missing target path must not error
    let missing_path = ws.path().join("disconnected_external_drive_xyz");
    incremental::save_backup_config(
        &pool,
        BackupConfig {
            target_dir: missing_path.to_string_lossy().to_string(),
            retention_count: 5,
            last_backup_at: Some("2026-01-02T10:00:00Z".into()),
            last_snapshot_path: None,
            ..BackupConfig::default()
        },
    )
    .await
    .unwrap();

    let disconnected = system_overview_service::get_backup_health(&pool)
        .await
        .unwrap();
    assert!(!disconnected.target_accessible);
    assert!(disconnected.snapshot_count.is_none());
    assert_eq!(disconnected.retention_count, 5);
}
