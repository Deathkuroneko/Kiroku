use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::json;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use kiroku_lib::application::backups::bundle_models::{
    BundleDiscardRef, BundleExportRequest, BundleImportStrategy, BundleScope,
};
use kiroku_lib::application::backups::{bundle_export, bundle_import, bundle_reconcile};
use kiroku_lib::application::{media_service, tech_service, vault_service};
use kiroku_lib::domain::common::new_id;
use kiroku_lib::domain::core::AttachmentUpsertInput;
use kiroku_lib::domain::media::{MediaItemInput, MediaTitleInput};
use kiroku_lib::domain::search::QuickSearchRequest;
use kiroku_lib::domain::tech::{TechSnippetInput, TechTitleInput};
use kiroku_lib::domain::vault::VaultItemInput;
use kiroku_lib::infrastructure::db::{init_db_at_path, init_in_memory_db, DB_FILE_NAME};
use kiroku_lib::infrastructure::repositories::{attachments_repo, search_repo, tombstones_repo};

struct TempDir(PathBuf);

impl TempDir {
    fn new(prefix: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "kiroku_21b_{}_{}_{}",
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

fn sample_vault(title: &str) -> VaultItemInput {
    VaultItemInput {
        title: title.into(),
        alt_title_en: None,
        alt_title_jp: None,
        alt_title_romaji: None,
        aliases_text: None,
        status: "pending".into(),
        version_label: Some("v1.0".into()),
        rating: None,
        description: None,
        notes: None,
        attachment_id: None,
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
    }
}

async fn seed_tech_avif(pool: &sqlx::SqlitePool, dir: &Path, hash: &str) -> (String, PathBuf) {
    let rel = format!("attachments/tech/{}.avif", hash);
    let thumb = format!("attachments/tech/thumb/{}_thumb.avif", hash);
    let full_p = dir.join(&rel);
    fs::write(&full_p, b"avif-full").unwrap();
    fs::write(dir.join(&thumb), b"avif-thumb").unwrap();

    let att = attachments_repo::upsert_by_hash(
        pool,
        &AttachmentUpsertInput {
            sha256_hash: hash.into(),
            category: "tech".into(),
            relative_path: rel,
            thumb_path: thumb,
            width: Some(256),
            height: Some(256),
            size_bytes: Some(9),
        },
    )
    .await
    .unwrap();
    (att.id, full_p)
}

#[tokio::test]
async fn test_tombstones_lifecycle_soft_hard_empty_and_restore() {
    let pool = init_in_memory_db().await.unwrap();

    // Tech: soft_delete -> tombstone recorded; restore -> tombstone cleared
    let space = tech_service::save_title(&pool, None, &TechTitleInput { name: "Rust".into() })
        .await
        .unwrap();
    let snip = tech_service::save_snippet(
        &pool,
        None,
        &TechSnippetInput {
            subtitle_id: None,
            category_id: None,
            title_id: Some(space.id),
            title: "Lifetime".into(),
            description: None,
            is_favorite: false,
            attachment_id: None,
            blocks: Vec::new(),
        },
    )
    .await
    .unwrap();

    assert!(tech_service::soft_delete_snippet(&pool, &snip.id).await.unwrap());
    let tech_tombs = tombstones_repo::list_tombstones_for_modules(&pool, &["tech"])
        .await
        .unwrap();
    assert_eq!(tech_tombs.len(), 1);
    assert_eq!(tech_tombs[0].entity_id, snip.id);

    tech_service::restore_snippet(&pool, &snip.id).await.unwrap();
    assert!(
        tombstones_repo::list_tombstones_for_modules(&pool, &["tech"])
            .await
            .unwrap()
            .is_empty()
    );

    // Media: hard_delete records tombstone
    let lib = media_service::save_title(&pool, None, &MediaTitleInput { name: "Anime".into() })
        .await
        .unwrap();
    let m_item = media_service::save_item(
        &pool,
        None,
        &MediaItemInput {
            collection_id: None,
            title_id: Some(lib.id),
            subtype: "episodic".into(),
            title: "Bocchi".into(),
            alt_title_en: None,
            alt_title_jp: None,
            alt_title_romaji: None,
            status: "completed".into(),
            release_year: Some(2022),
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
    assert!(media_service::hard_delete_item(&pool, &m_item.id).await.unwrap());
    let media_tombs = tombstones_repo::list_tombstones_for_modules(&pool, &["media"])
        .await
        .unwrap();
    assert_eq!(media_tombs.len(), 1);
    assert_eq!(media_tombs[0].entity_id, m_item.id);

    // Vault: soft_delete + empty_trash preserves tombstone
    let v_item = vault_service::save_item(&pool, None, &sample_vault("Secreto"))
        .await
        .unwrap();
    vault_service::soft_delete(&pool, &v_item.id).await.unwrap();
    assert_eq!(vault_service::empty_trash_with_data_dir(&pool, None).await.unwrap(), 1);
    let vault_tombs = tombstones_repo::list_tombstones_for_modules(&pool, &["vault"])
        .await
        .unwrap();
    assert_eq!(vault_tombs.len(), 1);
    assert_eq!(vault_tombs[0].entity_id, v_item.id);
}

#[tokio::test]
async fn test_dsbundle_reconcile_preview_privacy_custom_and_soft_discards() {
    let pc_a = TempDir::new("pc_a");
    let pc_b = TempDir::new("pc_b");
    let pool_a = init_db_at_path(&pc_a.path().join(DB_FILE_NAME))
        .await
        .unwrap();
    let pool_b = init_db_at_path(&pc_b.path().join(DB_FILE_NAME))
        .await
        .unwrap();

    // Seed PC A with Tech (t1, t2 with AVIF) + Vault (v1)
    let space = tech_service::save_title(&pool_a, None, &TechTitleInput { name: "Docker".into() })
        .await
        .unwrap();
    let (att_t2, _) = seed_tech_avif(&pool_a, pc_a.path(), "t2_cover_hash").await;

    let t1 = tech_service::save_snippet(
        &pool_a,
        None,
        &TechSnippetInput {
            subtitle_id: None,
            category_id: None,
            title_id: Some(space.id.clone()),
            title: "Compose Base".into(),
            description: None,
            is_favorite: false,
            attachment_id: None,
            blocks: Vec::new(),
        },
    )
    .await
    .unwrap();
    let t2 = tech_service::save_snippet(
        &pool_a,
        None,
        &TechSnippetInput {
            subtitle_id: None,
            category_id: None,
            title_id: Some(space.id.clone()),
            title: "Old Dockerfile".into(),
            description: None,
            is_favorite: false,
            attachment_id: Some(att_t2),
            blocks: Vec::new(),
        },
    )
    .await
    .unwrap();
    let v1 = vault_service::save_item(&pool_a, None, &sample_vault("Archivo Privado"))
        .await
        .unwrap();

    // Initial full sync PC A -> PC B
    let bundle1 = pc_a.path().join("sync1.dsbundle");
    bundle_export::export_dsbundle_in_dir(
        &pool_a,
        None,
        pc_a.path(),
        &BundleExportRequest {
            scope: BundleScope::All,
            include_vault: true,
            include_images: true,
            tech_snippet_ids: Vec::new(),
            media_item_ids: Vec::new(),
            vault_item_ids: Vec::new(),
            link_ids: Vec::new(),
            note_ids: Vec::new(),
            output_path: bundle1.to_string_lossy().to_string(),
        },
    )
    .await
    .unwrap();
    bundle_import::import_dsbundle_in_dir(
        &pool_b,
        None,
        pc_b.path(),
        &bundle1,
        BundleImportStrategy::Skip,
    )
    .await
    .unwrap();

    // On PC A: delete t2 (soft) and v1 (hard), then export sync2
    tech_service::soft_delete_snippet(&pool_a, &t2.id)
        .await
        .unwrap();
    vault_service::hard_delete(&pool_a, &v1.id).await.unwrap();

    let bundle2 = pc_a.path().join("sync2.dsbundle");
    bundle_export::export_dsbundle_in_dir(
        &pool_a,
        None,
        pc_a.path(),
        &BundleExportRequest {
            scope: BundleScope::All,
            include_vault: true,
            include_images: true,
            tech_snippet_ids: Vec::new(),
            media_item_ids: Vec::new(),
            vault_item_ids: Vec::new(),
            link_ids: Vec::new(),
            note_ids: Vec::new(),
            output_path: bundle2.to_string_lossy().to_string(),
        },
    )
    .await
    .unwrap();

    // On PC B: create an extra local-only Tech snippet
    let t_local = tech_service::save_snippet(
        &pool_b,
        None,
        &TechSnippetInput {
            subtitle_id: None,
            category_id: None,
            title_id: Some(space.id.clone()),
            title: "Solo En PC B".into(),
            description: None,
            is_favorite: false,
            attachment_id: None,
            blocks: Vec::new(),
        },
    )
    .await
    .unwrap();

    // 1. Preview on PC B with include_vault = true
    let preview_full = bundle_reconcile::preview_dsbundle_import(&pool_b, &bundle2, true)
        .await
        .unwrap();
    assert!(preview_full.reconciliation_supported);
    assert_eq!(preview_full.deleted_in_source_count, 2); // t2 + v1
    assert_eq!(preview_full.local_only_count, 1); // t_local
    assert_eq!(preview_full.missing_local_items.len(), 3);
    assert_eq!(preview_full.missing_local_items[0].status, "deleted_in_source");
    assert_eq!(preview_full.missing_local_items[1].status, "deleted_in_source");
    assert_eq!(preview_full.missing_local_items[2].status, "local_only");
    assert_eq!(preview_full.missing_local_items[2].entity_id, t_local.id);

    // 2. Preview on PC B with include_vault = false (strict privacy mode)
    let preview_priv = bundle_reconcile::preview_dsbundle_import(&pool_b, &bundle2, false)
        .await
        .unwrap();
    assert_eq!(preview_priv.deleted_in_source_count, 1);
    assert_eq!(preview_priv.local_only_count, 1);
    assert!(preview_priv
        .missing_local_items
        .iter()
        .all(|i| i.module != "vault"));

    // 3. Custom bundle disables reconciliation
    let custom_bundle = pc_a.path().join("custom.dsbundle");
    bundle_export::export_dsbundle_in_dir(
        &pool_a,
        None,
        pc_a.path(),
        &BundleExportRequest {
            scope: BundleScope::Custom,
            include_vault: false,
            include_images: false,
            tech_snippet_ids: vec![t1.id.clone()],
            media_item_ids: Vec::new(),
            vault_item_ids: Vec::new(),
            link_ids: Vec::new(),
            note_ids: Vec::new(),
            output_path: custom_bundle.to_string_lossy().to_string(),
        },
    )
    .await
    .unwrap();
    let preview_custom = bundle_reconcile::preview_dsbundle_import(&pool_b, &custom_bundle, true)
        .await
        .unwrap();
    assert!(!preview_custom.reconciliation_supported);
    assert!(preview_custom.missing_local_items.is_empty());

    // 4. Import sync2 discarding ONLY t2 (plus attempting vault v1 while include_vault = false -> must be ignored!)
    let imp = bundle_import::import_dsbundle_with_discards_in_dir(
        &pool_b,
        None,
        pc_b.path(),
        &bundle2,
        BundleImportStrategy::Skip,
        &[
            BundleDiscardRef {
                module: "tech".into(),
                entity_id: t2.id.clone(),
            },
            BundleDiscardRef {
                module: "vault".into(),
                entity_id: v1.id.clone(),
            },
        ],
        false,
    )
    .await
    .unwrap();
    assert_eq!(imp.moved_to_trash, 1); // only t2; v1 protected by include_vault = false!

    // t2 is in Trash (soft-deleted), removed from search_index, and AVIF file preserved on disk
    let t2_b = tech_service::get_snippet(&pool_b, &t2.id)
        .await
        .unwrap()
        .unwrap();
    assert!(t2_b.deleted_at.is_some());
    assert!(pc_b.path().join("attachments/tech/t2_cover_hash.avif").is_file());
    let hits = search_repo::quick_search_top5(
        &pool_b,
        &QuickSearchRequest {
            query: "Dockerfile".into(),
            module_filter: Some("tech".into()),
            include_vault: false,
        },
    )
    .await
    .unwrap();
    assert!(hits.is_empty());

    // t_local and v1 remain active
    assert!(
        tech_service::get_snippet(&pool_b, &t_local.id)
            .await
            .unwrap()
            .unwrap()
            .deleted_at
            .is_none()
    );
    assert!(
        vault_service::get_by_id(&pool_b, &v1.id)
            .await
            .unwrap()
            .unwrap()
            .deleted_at
            .is_none()
    );

    // Restoring t2 from Trash works cleanly and clears its tombstone
    let restored = tech_service::restore_snippet(&pool_b, &t2.id)
        .await
        .unwrap()
        .unwrap();
    assert!(restored.deleted_at.is_none());
}

#[tokio::test]
async fn test_backwards_compatibility_with_v20x_bundle_missing_tombstones_field() {
    let ws = TempDir::new("legacy_bundle");
    let pool = init_db_at_path(&ws.path().join(DB_FILE_NAME))
        .await
        .unwrap();

    let bundle_path = ws.path().join("v201_legacy.dsbundle");
    {
        let file = File::create(&bundle_path).unwrap();
        let mut zip = ZipWriter::new(file);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

        let manifest = json!({
            "format_version": 1,
            "app": "Kiroku",
            "exported_at": "2026-01-01T00:00:00Z",
            "scope": "tech",
            "includes_vault": false,
            "includes_images": false,
            "counts": {
                "tech_titles": 0, "tech_categories": 0, "tech_subtitles": 0, "tech_snippets": 0,
                "media_titles": 0, "media_collections": 0, "media_items": 0, "vault_items": 0,
                "tags": 0, "storage_roots": 0, "attachments": 0
            }
        });
        // Intentionally omit `tombstones` field completely (v2.0.x payload shape)
        let data = json!({
            "attachments": [],
            "storage_roots": [],
            "tags": [],
            "tech_titles": [],
            "tech_categories": [],
            "tech_subtitles": [],
            "tech_subtitle_links": [],
            "tech_snippets": [],
            "tech_snippet_blocks": [],
            "media_titles": [],
            "media_collections": [],
            "media_items": [],
            "media_item_tags": [],
            "vault_items": [],
            "vault_item_tags": []
        });

        zip.start_file("manifest.json", opts).unwrap();
        zip.write_all(manifest.to_string().as_bytes()).unwrap();
        zip.start_file("data.json", opts).unwrap();
        zip.write_all(data.to_string().as_bytes()).unwrap();
        zip.finish().unwrap();
    }

    let preview = bundle_reconcile::preview_dsbundle_import(&pool, &bundle_path, false)
        .await
        .unwrap();
    assert!(preview.reconciliation_supported);
    assert_eq!(preview.deleted_in_source_count, 0);

    let report = bundle_import::import_dsbundle_in_dir(
        &pool,
        None,
        ws.path(),
        &bundle_path,
        BundleImportStrategy::Skip,
    )
    .await
    .unwrap();
    assert_eq!(report.moved_to_trash, 0);
}

#[tokio::test]
async fn test_direction2_incoming_locally_deleted_skip_and_recover() {
    let pc_a = TempDir::new("dir2_a");
    let pc_b = TempDir::new("dir2_b");
    let pool_a = init_db_at_path(&pc_a.path().join(DB_FILE_NAME))
        .await
        .unwrap();
    let pool_b = init_db_at_path(&pc_b.path().join(DB_FILE_NAME))
        .await
        .unwrap();

    // Seed PC A with items that will sync to PC B first
    let space = tech_service::save_title(&pool_a, None, &TechTitleInput { name: "Linux".into() })
        .await
        .unwrap();
    let t_existing = tech_service::save_snippet(
        &pool_a,
        None,
        &TechSnippetInput {
            subtitle_id: None,
            category_id: None,
            title_id: Some(space.id.clone()),
            title: "Systemd Timers".into(),
            description: None,
            is_favorite: false,
            attachment_id: None,
            blocks: Vec::new(),
        },
    )
    .await
    .unwrap();
    let t_trash = tech_service::save_snippet(
        &pool_a,
        None,
        &TechSnippetInput {
            subtitle_id: None,
            category_id: None,
            title_id: Some(space.id.clone()),
            title: "Cron Legacy".into(),
            description: None,
            is_favorite: false,
            attachment_id: None,
            blocks: Vec::new(),
        },
    )
    .await
    .unwrap();

    let lib = media_service::save_title(&pool_a, None, &MediaTitleInput { name: "Películas".into() })
        .await
        .unwrap();
    let m_emptied = media_service::save_item(
        &pool_a,
        None,
        &MediaItemInput {
            collection_id: None,
            title_id: Some(lib.id.clone()),
            subtype: "episodic".into(),
            title: "Akira".into(),
            alt_title_en: None,
            alt_title_jp: None,
            alt_title_romaji: None,
            status: "completed".into(),
            release_year: Some(1988),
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
    let v_deleted = vault_service::save_item(&pool_a, None, &sample_vault("Vault Antiguo"))
        .await
        .unwrap();

    // Initial sync PC A -> PC B
    let sync_initial = pc_a.path().join("initial.dsbundle");
    bundle_export::export_dsbundle_in_dir(
        &pool_a,
        None,
        pc_a.path(),
        &BundleExportRequest {
            scope: BundleScope::All,
            include_vault: true,
            include_images: false,
            tech_snippet_ids: Vec::new(),
            media_item_ids: Vec::new(),
            vault_item_ids: Vec::new(),
            link_ids: Vec::new(),
            note_ids: Vec::new(),
            output_path: sync_initial.to_string_lossy().to_string(),
        },
    )
    .await
    .unwrap();
    bundle_import::import_dsbundle_in_dir(
        &pool_b,
        None,
        pc_b.path(),
        &sync_initial,
        BundleImportStrategy::Skip,
    )
    .await
    .unwrap();

    // On PC A (which does NOT know about PC B's deletions), add one brand-new snippet and export
    let t_brand_new = tech_service::save_snippet(
        &pool_a,
        None,
        &TechSnippetInput {
            subtitle_id: None,
            category_id: None,
            title_id: Some(space.id.clone()),
            title: "Journalctl Filtros".into(),
            description: None,
            is_favorite: false,
            attachment_id: None,
            blocks: Vec::new(),
        },
    )
    .await
    .unwrap();

    let old_bundle = pc_a.path().join("old_from_a.dsbundle");
    bundle_export::export_dsbundle_in_dir(
        &pool_a,
        None,
        pc_a.path(),
        &BundleExportRequest {
            scope: BundleScope::All,
            include_vault: true,
            include_images: false,
            tech_snippet_ids: Vec::new(),
            media_item_ids: Vec::new(),
            vault_item_ids: Vec::new(),
            link_ids: Vec::new(),
            note_ids: Vec::new(),
            output_path: old_bundle.to_string_lossy().to_string(),
        },
    )
    .await
    .unwrap();

    let custom_bundle = pc_a.path().join("custom_dir2.dsbundle");
    bundle_export::export_dsbundle_in_dir(
        &pool_a,
        None,
        pc_a.path(),
        &BundleExportRequest {
            scope: BundleScope::Custom,
            include_vault: false,
            include_images: false,
            tech_snippet_ids: vec![t_brand_new.id.clone()],
            media_item_ids: vec![m_emptied.id.clone()],
            vault_item_ids: Vec::new(),
            link_ids: Vec::new(),
            note_ids: Vec::new(),
            output_path: custom_bundle.to_string_lossy().to_string(),
        },
    )
    .await
    .unwrap();

    // On PC B: delete t_trash (stays in Trash), soft_delete + empty_trash m_emptied, hard_delete v_deleted
    tech_service::soft_delete_snippet(&pool_b, &t_trash.id)
        .await
        .unwrap();
    media_service::soft_delete_item(&pool_b, &m_emptied.id)
        .await
        .unwrap();
    assert_eq!(
        media_service::empty_trash_with_data_dir(&pool_b, None)
            .await
            .unwrap(),
        1
    );
    vault_service::hard_delete(&pool_b, &v_deleted.id)
        .await
        .unwrap();

    // 1a. Preview full bundle with include_vault = true
    let prev_full = bundle_reconcile::preview_dsbundle_import(&pool_b, &old_bundle, true)
        .await
        .unwrap();
    assert_eq!(prev_full.new_items_count, 1); // t_brand_new only (t_existing is already active)
    assert_eq!(prev_full.incoming_locally_deleted.len(), 3);
    let del_ids: Vec<&str> = prev_full
        .incoming_locally_deleted
        .iter()
        .map(|i| i.entity_id.as_str())
        .collect();
    assert!(del_ids.contains(&t_trash.id.as_str()));
    assert!(del_ids.contains(&m_emptied.id.as_str()));
    assert!(del_ids.contains(&v_deleted.id.as_str()));
    let akira = prev_full
        .incoming_locally_deleted
        .iter()
        .find(|i| i.entity_id == m_emptied.id)
        .unwrap();
    assert_eq!(akira.context_label, "Películas");

    // 1b. Preview with include_vault = false strictly hides v_deleted
    let prev_priv = bundle_reconcile::preview_dsbundle_import(&pool_b, &old_bundle, false)
        .await
        .unwrap();
    assert_eq!(prev_priv.new_items_count, 1);
    assert_eq!(prev_priv.incoming_locally_deleted.len(), 2);
    assert!(prev_priv
        .incoming_locally_deleted
        .iter()
        .all(|i| i.module != "vault"));

    // 1c. Preview custom bundle also computes new_items_count & incoming_locally_deleted
    let prev_custom = bundle_reconcile::preview_dsbundle_import(&pool_b, &custom_bundle, false)
        .await
        .unwrap();
    assert!(!prev_custom.reconciliation_supported);
    assert_eq!(prev_custom.new_items_count, 1);
    assert_eq!(prev_custom.incoming_locally_deleted.len(), 1);
    assert_eq!(prev_custom.incoming_locally_deleted[0].entity_id, m_emptied.id);

    // 2. Import skipping all 3 locally-deleted items -> none resurrected, tombstones preserved
    let skip_refs = vec![
        BundleDiscardRef {
            module: "tech".into(),
            entity_id: t_trash.id.clone(),
        },
        BundleDiscardRef {
            module: "media".into(),
            entity_id: m_emptied.id.clone(),
        },
        BundleDiscardRef {
            module: "vault".into(),
            entity_id: v_deleted.id.clone(),
        },
    ];
    let rep_skip = bundle_import::import_dsbundle_reconciled_in_dir(
        &pool_b,
        None,
        pc_b.path(),
        &old_bundle,
        BundleImportStrategy::Skip,
        &[],
        &skip_refs,
        true,
    )
    .await
    .unwrap();
    assert_eq!(rep_skip.skipped_locally_deleted, 3);
    assert_eq!(rep_skip.tech_imported, 1); // t_brand_new
    assert_eq!(rep_skip.tech_skipped, 1); // t_existing
    assert_eq!(rep_skip.media_imported, 0);
    assert_eq!(rep_skip.vault_imported, 0);

    // Verify none of the 3 were resurrected and tombstones remain intact
    assert!(
        tech_service::get_snippet(&pool_b, &t_trash.id)
            .await
            .unwrap()
            .unwrap()
            .deleted_at
            .is_some()
    );
    assert!(media_service::get_item(&pool_b, &m_emptied.id).await.unwrap().is_none());
    assert!(vault_service::get_by_id(&pool_b, &v_deleted.id).await.unwrap().is_none());
    assert_eq!(
        tombstones_repo::list_tombstones_for_modules(&pool_b, &["tech", "media", "vault"])
            .await
            .unwrap()
            .len(),
        3
    );

    // 3. Re-import WITHOUT skip_incoming_items (user chooses to recover) under Strategy::Skip
    let rep_recover = bundle_import::import_dsbundle_reconciled_in_dir(
        &pool_b,
        None,
        pc_b.path(),
        &old_bundle,
        BundleImportStrategy::Skip,
        &[],
        &[],
        true,
    )
    .await
    .unwrap();
    assert_eq!(rep_recover.skipped_locally_deleted, 0);
    assert_eq!(rep_recover.tech_imported, 1); // t_trash restored from Trash!
    assert_eq!(rep_recover.media_imported, 1); // m_emptied reimported
    assert_eq!(rep_recover.vault_imported, 1); // v_deleted reimported

    // All 3 are active now and their tombstones are cleared
    assert!(
        tech_service::get_snippet(&pool_b, &t_trash.id)
            .await
            .unwrap()
            .unwrap()
            .deleted_at
            .is_none()
    );
    assert!(
        media_service::get_item(&pool_b, &m_emptied.id)
            .await
            .unwrap()
            .unwrap()
            .deleted_at
            .is_none()
    );
    assert!(
        vault_service::get_by_id(&pool_b, &v_deleted.id)
            .await
            .unwrap()
            .unwrap()
            .deleted_at
            .is_none()
    );
    assert!(
        tombstones_repo::list_tombstones_for_modules(&pool_b, &["tech", "media", "vault"])
            .await
            .unwrap()
            .is_empty()
    );
    // And t_existing is still intact
    assert!(
        tech_service::get_snippet(&pool_b, &t_existing.id)
            .await
            .unwrap()
            .unwrap()
            .deleted_at
            .is_none()
    );

    // Subsequent preview reports 0 differences
    let prev_after = bundle_reconcile::preview_dsbundle_import(&pool_b, &old_bundle, true)
        .await
        .unwrap();
    assert_eq!(prev_after.new_items_count, 0);
    assert!(prev_after.incoming_locally_deleted.is_empty());
    assert!(prev_after.missing_local_items.is_empty());
}
