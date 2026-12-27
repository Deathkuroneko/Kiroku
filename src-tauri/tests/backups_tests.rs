use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use serde_json::json;

use kiroku_lib::application::backups::bundle_models::{
    BundleExportRequest, BundleImportStrategy, BundleScope,
};
use kiroku_lib::application::backups::{bundle_export, bundle_import, incremental};
use kiroku_lib::application::{media_service, tech_service, vault_service};
use kiroku_lib::domain::common::new_id;
use kiroku_lib::domain::core::{AttachmentUpsertInput, StorageRootInput, TagInput};
use kiroku_lib::domain::media::{MediaItemInput, MediaTitleInput};
use kiroku_lib::domain::search::QuickSearchRequest;
use kiroku_lib::domain::tech::{TechSnippetBlockInput, TechSnippetInput, TechTitleInput};
use kiroku_lib::domain::vault::VaultItemInput;
use kiroku_lib::infrastructure::db::{
    apply_pending_restore_if_present, init_db_at_path, DB_FILE_NAME, PRE_RESTORE_BAK_FILE,
};
use kiroku_lib::infrastructure::repositories::{
    attachments_repo, search_repo, storage_roots_repo, tags_repo,
};

struct TempWorkspace(PathBuf);

impl TempWorkspace {
    fn new(prefix: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "kiroku_bkp_{}_{}_{}",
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

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

async fn seed_avif(
    pool: &sqlx::SqlitePool,
    data_dir: &Path,
    category: &str,
    hash: &str,
) -> (String, PathBuf, PathBuf) {
    let rel = format!("attachments/{}/{}.avif", category, hash);
    let thumb = format!("attachments/{}/thumb/{}_thumb.avif", category, hash);
    let full_path = data_dir.join(&rel);
    let thumb_path = data_dir.join(&thumb);
    fs::write(&full_path, format!("full-{}", hash)).unwrap();
    fs::write(&thumb_path, format!("thumb-{}", hash)).unwrap();

    let att = attachments_repo::upsert_by_hash(
        pool,
        &AttachmentUpsertInput {
            sha256_hash: hash.into(),
            category: category.into(),
            relative_path: rel,
            thumb_path: thumb,
            width: Some(512),
            height: Some(512),
            size_bytes: Some(24),
        },
    )
    .await
    .unwrap();

    (att.id, full_path, thumb_path)
}

#[tokio::test]
async fn test_incremental_backup_deduplicates_avif_prunes_retention_and_stages_restore() {
    let app_ws = TempWorkspace::new("inc_app");
    let backup_ws = TempWorkspace::new("inc_target");
    let db_path = app_ws.path().join(DB_FILE_NAME);
    let pool = init_db_at_path(&db_path).await.unwrap();

    let (att_id, full_path, thumb_path) =
        seed_avif(&pool, app_ws.path(), "tech", "inc_hash_01").await;
    let space = tech_service::save_title(&pool, None, &TechTitleInput { name: "DevOps".into() })
        .await
        .unwrap();
    tech_service::save_snippet(
        &pool,
        None,
        &TechSnippetInput {
            subtitle_id: None,
            category_id: None,
            title_id: Some(space.id),
            title: "Nginx TLS".into(),
            description: None,
            is_favorite: true,
            attachment_id: Some(att_id),
            blocks: Vec::new(),
        },
    )
    .await
    .unwrap();

    // Run 1: copies both AVIF files and writes valid SQLite snapshot
    let r1 = incremental::run_incremental_backup_in_dir(
        &pool,
        None,
        app_ws.path(),
        backup_ws.path(),
        2,
    )
    .await
    .unwrap();
    assert_eq!(r1.attachments_copied, 2);
    assert_eq!(r1.attachments_skipped, 0);
    assert_eq!(r1.old_snapshots_pruned, 0);
    assert!(r1.snapshot_size_bytes > 0);

    let mut hdr = [0_u8; 16];
    File::open(&r1.snapshot_path)
        .unwrap()
        .read_exact(&mut hdr)
        .unwrap();
    assert_eq!(&hdr, b"SQLite format 3\0");

    // Run 2: AVIF files already exist -> 0 copied, 2 skipped
    let r2 = incremental::run_incremental_backup_in_dir(
        &pool,
        None,
        app_ws.path(),
        backup_ws.path(),
        2,
    )
    .await
    .unwrap();
    assert_eq!(r2.attachments_copied, 0);
    assert_eq!(r2.attachments_skipped, 2);
    assert_eq!(r2.old_snapshots_pruned, 0);

    // Run 3 with retention=2: oldest snapshot is pruned
    let r3 = incremental::run_incremental_backup_in_dir(
        &pool,
        None,
        app_ws.path(),
        backup_ws.path(),
        2,
    )
    .await
    .unwrap();
    assert_eq!(r3.old_snapshots_pruned, 1);

    let snapshots_count = fs::read_dir(backup_ws.path().join("snapshots"))
        .unwrap()
        .flatten()
        .filter(|e| e.path().extension().and_then(|x| x.to_str()) == Some("db"))
        .count();
    assert_eq!(snapshots_count, 2);

    // Remove local AVIF, stage restore from r3, and verify startup hook swaps DB safely
    fs::remove_file(&full_path).unwrap();
    fs::remove_file(&thumb_path).unwrap();
    let stage = incremental::stage_snapshot_restore_in_dir(
        app_ws.path(),
        Path::new(&r3.snapshot_path),
        None,
    )
    .unwrap();
    assert!(stage.staged);
    assert_eq!(stage.attachments_restored, 2);
    assert!(full_path.is_file() && thumb_path.is_file());

    pool.close().await;
    assert!(apply_pending_restore_if_present(&db_path).unwrap());
    assert!(app_ws.path().join(PRE_RESTORE_BAK_FILE).is_file());
}

#[tokio::test]
async fn test_dsbundle_custom_export_inspect_import_and_conflict_strategies() {
    let src_ws = TempWorkspace::new("bundle_src");
    let dst_ws = TempWorkspace::new("bundle_dst");
    let src_pool = init_db_at_path(&src_ws.path().join(DB_FILE_NAME))
        .await
        .unwrap();

    // Seed Tech (2 snippets, will select 1), Media (1 item, not selected), Vault (1 item, selected)
    let (tech_att, _, _) = seed_avif(&src_pool, src_ws.path(), "tech", "bundle_tech_img").await;
    let (vault_att, _, _) = seed_avif(&src_pool, src_ws.path(), "vault", "bundle_vault_img").await;

    let tag = tags_repo::create(
        &src_pool,
        &TagInput {
            color: Some("purple".into()),
            name_es: "Fantasía".into(),
            name_en: Some("Fantasy".into()),
            name_jp: None,
            name_romaji: None,
            aliases_text: None,
        },
    )
    .await
    .unwrap();
    let root = storage_roots_repo::create(
        &src_pool,
        &StorageRootInput {
            name: "NAS".into(),
            location_type: "server".into(),
            path_windows: Some(r"\\NAS\Games".into()),
            path_linux: Some("/mnt/nas/games".into()),
            notes: None,
        },
    )
    .await
    .unwrap();

    let space = tech_service::save_title(&src_pool, None, &TechTitleInput { name: "Rust".into() })
        .await
        .unwrap();
    let snip_selected = tech_service::save_snippet(
        &src_pool,
        None,
        &TechSnippetInput {
            subtitle_id: None,
            category_id: None,
            title_id: Some(space.id.clone()),
            title: "Async SQLx".into(),
            description: Some("Snippet elegido".into()),
            is_favorite: true,
            attachment_id: Some(tech_att),
            blocks: vec![TechSnippetBlockInput {
                id: None,
                block_type: "code".into(),
                title: Some("Pool".into()),
                language: Some("rust".into()),
                content: "SqlitePoolOptions::new()".into(),
                is_collapsed: false,
                position: 0,
            }],
        },
    )
    .await
    .unwrap();
    let _snip_ignored = tech_service::save_snippet(
        &src_pool,
        None,
        &TechSnippetInput {
            subtitle_id: None,
            category_id: None,
            title_id: Some(space.id),
            title: "No Exportar".into(),
            description: None,
            is_favorite: false,
            attachment_id: None,
            blocks: Vec::new(),
        },
    )
    .await
    .unwrap();

    let m_lib = media_service::save_title(&src_pool, None, &MediaTitleInput { name: "Anime".into() })
        .await
        .unwrap();
    media_service::save_item(
        &src_pool,
        None,
        &MediaItemInput {
            collection_id: None,
            title_id: Some(m_lib.id),
            subtype: "episodic".into(),
            title: "Media Ignorada".into(),
            alt_title_en: None,
            alt_title_jp: None,
            alt_title_romaji: None,
            status: "watching".into(),
            release_year: Some(2024),
            synopsis: None,
            notes: None,
            attachment_id: None,
            metadata: json!({}),
            links: Vec::new(),
            custom_fields: Vec::new(),
            tag_ids: Vec::new(),
        },
    )
    .await
    .unwrap();

    let vault_selected = vault_service::save_item(
        &src_pool,
        None,
        &VaultItemInput {
            title: "Chronicle Portable".into(),
            alt_title_en: Some("Portable Edition".into()),
            alt_title_jp: None,
            alt_title_romaji: None,
            aliases_text: None,
            status: "completed".into(),
            version_label: Some("v2.0".into()),
            rating: Some(9),
            description: None,
            notes: None,
            attachment_id: Some(vault_att),
            execution_type: "portable".into(),
            storage_status: "server".into(),
            storage_root_id: Some(root.id.clone()),
            relative_folder: Some("RPG".into()),
            file_name: Some("Chronicle.7z".into()),
            file_ext: Some(".7z".into()),
            file_size_bytes: Some(12345),
            links: Vec::new(),
            custom_fields: Vec::new(),
            tag_ids: vec![tag.id.clone()],
        },
    )
    .await
    .unwrap();

    // Export custom selection (1 Tech + 1 Vault) with images
    let bundle_file = src_ws.path().join("export_custom.dsbundle");
    let exp = bundle_export::export_dsbundle_in_dir(
        &src_pool,
        None,
        src_ws.path(),
        &BundleExportRequest {
            scope: BundleScope::Custom,
            include_vault: true,
            include_images: true,
            tech_snippet_ids: vec![snip_selected.id.clone()],
            media_item_ids: Vec::new(),
            vault_item_ids: vec![vault_selected.id.clone()],
            link_ids: Vec::new(),
            note_ids: Vec::new(),
            output_path: bundle_file.to_string_lossy().to_string(),
        },
    )
    .await
    .unwrap();
    assert_eq!(exp.images_packed, 4); // 2 attachments x (full + thumb)

    // Inspect manifest.json without touching any DB
    let manifest = bundle_import::inspect_dsbundle(&bundle_file).unwrap();
    assert_eq!(manifest.scope, BundleScope::Custom);
    assert_eq!(manifest.counts.tech_snippets, 1);
    assert_eq!(manifest.counts.media_items, 0);
    assert_eq!(manifest.counts.vault_items, 1);
    assert_eq!(manifest.counts.tags, 1);
    assert_eq!(manifest.counts.storage_roots, 1);
    assert_eq!(manifest.counts.attachments, 2);

    // Import into clean destination DB
    let dst_pool = init_db_at_path(&dst_ws.path().join(DB_FILE_NAME))
        .await
        .unwrap();
    let imp = bundle_import::import_dsbundle_in_dir(
        &dst_pool,
        None,
        dst_ws.path(),
        &bundle_file,
        BundleImportStrategy::Skip,
    )
    .await
    .unwrap();
    assert_eq!(imp.tech_imported, 1);
    assert_eq!(imp.vault_imported, 1);
    assert_eq!(imp.tags_imported, 1);
    assert_eq!(imp.roots_imported, 1);
    assert_eq!(imp.attachments_restored, 4);

    // Verify physical AVIF restored and search_index populated
    assert!(dst_ws.path().join("attachments/tech/bundle_tech_img.avif").is_file());
    assert!(dst_ws.path().join("attachments/vault/thumb/bundle_vault_img_thumb.avif").is_file());

    let tech_hits = search_repo::quick_search_top5(
        &dst_pool,
        &QuickSearchRequest {
            query: "SqlitePoolOptions".into(),
            module_filter: Some("tech".into()),
            include_vault: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(tech_hits.len(), 1);
    assert_eq!(tech_hits[0].entity_id, snip_selected.id);

    let vault_hits = search_repo::quick_search_top5(
        &dst_pool,
        &QuickSearchRequest {
            query: "fantasy".into(),
            module_filter: Some("vault".into()),
            include_vault: true,
        },
    )
    .await
    .unwrap();
    assert_eq!(vault_hits.len(), 1);
    assert_eq!(vault_hits[0].entity_id, vault_selected.id);

    // Modify local title, then test Skip vs Overwrite on re-import
    sqlx::query("UPDATE tech_snippets SET title = 'Editado Local' WHERE id = ?1")
        .bind(&snip_selected.id)
        .execute(&dst_pool)
        .await
        .unwrap();

    let reimp_skip = bundle_import::import_dsbundle_in_dir(
        &dst_pool,
        None,
        dst_ws.path(),
        &bundle_file,
        BundleImportStrategy::Skip,
    )
    .await
    .unwrap();
    assert_eq!(reimp_skip.tech_imported, 0);
    assert_eq!(reimp_skip.tech_skipped, 1);
    assert_eq!(reimp_skip.vault_skipped, 1);
    assert_eq!(
        tech_service::get_snippet(&dst_pool, &snip_selected.id)
            .await
            .unwrap()
            .unwrap()
            .title,
        "Editado Local"
    );

    let reimp_overwrite = bundle_import::import_dsbundle_in_dir(
        &dst_pool,
        None,
        dst_ws.path(),
        &bundle_file,
        BundleImportStrategy::Overwrite,
    )
    .await
    .unwrap();
    assert_eq!(reimp_overwrite.tech_imported, 1);
    assert_eq!(reimp_overwrite.vault_imported, 1);
    assert_eq!(
        tech_service::get_snippet(&dst_pool, &snip_selected.id)
            .await
            .unwrap()
            .unwrap()
            .title,
        "Async SQLx"
    );
}
