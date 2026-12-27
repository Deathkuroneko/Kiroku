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
use kiroku_lib::application::{link_service, reset_service, system_overview_service};
use kiroku_lib::domain::common::new_id;
use kiroku_lib::domain::core::TagInput;
use kiroku_lib::domain::links::{
    normalize_link_url, LinkFilterQuery, SaveLinkFolderInput, SaveLinkInput,
};
use kiroku_lib::domain::search::{PaginatedSearchRequest, QuickSearchRequest};
use kiroku_lib::infrastructure::db::{init_db_at_path, init_in_memory_db, DB_FILE_NAME};
use kiroku_lib::infrastructure::repositories::{search_repo, tags_repo, tombstones_repo};

struct TempDir(PathBuf);

impl TempDir {
    fn new(prefix: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "kiroku_22a_{}_{}_{}",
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

#[tokio::test]
async fn test_links_folders_custom_kinds_and_folder_delete_preserves_links() {
    let pool = init_in_memory_db().await.unwrap();

    let folder = link_service::save_folder(
        &pool,
        &SaveLinkFolderInput {
            id: None,
            name: "IA Generativa".into(),
            color: Some("violet".into()),
        },
    )
    .await
    .unwrap();
    assert_eq!(folder.active_count, 0);

    // Save link with custom kind inside folder
    let link_custom = link_service::save_link(
        &pool,
        &SaveLinkInput {
            id: None,
            folder_id: Some(folder.id.clone()),
            title: "Civitai LoRAs".into(),
            url: "civitai.com/models".into(),
            notes: Some("Modelos SDXL y Flux".into()),
            kind: "Prompts & LoRAs".into(),
            is_favorite: true,
            tag_ids: Vec::new(),
        },
    )
    .await
    .unwrap();
    assert_eq!(link_custom.url, "https://civitai.com/models");
    assert_eq!(link_custom.kind, "Prompts & LoRAs");
    assert_eq!(link_custom.folder_name.as_deref(), Some("IA Generativa"));

    // Save link with empty kind -> falls back to "Herramienta"
    let link_default = link_service::save_link(
        &pool,
        &SaveLinkInput {
            id: None,
            folder_id: None,
            title: "Excalidraw".into(),
            url: "https://excalidraw.com/".into(),
            notes: None,
            kind: "   ".into(),
            is_favorite: false,
            tag_ids: Vec::new(),
        },
    )
    .await
    .unwrap();
    assert_eq!(link_default.kind, "Herramienta");

    let folders = link_service::list_folders(&pool).await.unwrap();
    assert_eq!(folders.len(), 1);
    assert_eq!(folders[0].active_count, 1);

    let kinds = link_service::list_kinds(&pool).await.unwrap();
    assert!(kinds.contains(&"Herramienta".to_string()));
    assert!(kinds.contains(&"Repositorio".to_string()));
    assert!(kinds.contains(&"Prompts & LoRAs".to_string()));
    assert_eq!(kinds.len(), 6);

    // Rename folder -> updates search_index for its links
    let renamed = link_service::save_folder(
        &pool,
        &SaveLinkFolderInput {
            id: Some(folder.id.clone()),
            name: "Difusión".into(),
            color: Some("sky".into()),
        },
    )
    .await
    .unwrap();
    assert_eq!(renamed.name, "Difusión");
    let hits_renamed = search_repo::quick_search_top5(
        &pool,
        &QuickSearchRequest {
            query: "difusion".into(),
            module_filter: Some("links".into()),
            include_vault: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(hits_renamed.len(), 1);
    assert_eq!(
        hits_renamed[0].context_label.as_deref(),
        Some("Difusión › Prompts & LoRAs")
    );

    // Delete folder -> link remains intact in "Sin carpeta" (folder_id = None)
    let affected = link_service::delete_folder(&pool, &folder.id)
        .await
        .unwrap();
    assert_eq!(affected, 1);
    assert!(link_service::list_folders(&pool).await.unwrap().is_empty());

    let after_del = link_service::get_by_id(&pool, &link_custom.id)
        .await
        .unwrap()
        .unwrap();
    assert!(after_del.folder_id.is_none());
    assert!(after_del.folder_name.is_none());
    assert!(after_del.deleted_at.is_none());

    let hits_after = search_repo::quick_search_top5(
        &pool,
        &QuickSearchRequest {
            query: "Civitai".into(),
            module_filter: Some("links".into()),
            include_vault: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(hits_after.len(), 1);
    assert_eq!(
        hits_after[0].context_label.as_deref(),
        Some("Prompts & LoRAs")
    );
}

#[tokio::test]
async fn test_url_normalization_and_duplicate_detection() {
    assert_eq!(
        normalize_link_url("  HTTPS://GitHub.COM/Deathkuroneko/Kiroku/  "),
        "https://github.com/Deathkuroneko/Kiroku"
    );
    assert_eq!(
        normalize_link_url("https://civitai.com/models/123/?v=1"),
        "https://civitai.com/models/123?v=1"
    );
    assert_ne!(
        normalize_link_url("https://civitai.com/models/123?v=1"),
        normalize_link_url("https://civitai.com/models/123?v=2")
    );

    let pool = init_in_memory_db().await.unwrap();

    // Invalid URL scheme rejected
    let bad = link_service::save_link(
        &pool,
        &SaveLinkInput {
            id: None,
            folder_id: None,
            title: "XSS".into(),
            url: "javascript:alert(1)".into(),
            notes: None,
            kind: "Herramienta".into(),
            is_favorite: false,
            tag_ids: Vec::new(),
        },
    )
    .await;
    assert!(bad.is_err());

    let l1 = link_service::save_link(
        &pool,
        &SaveLinkInput {
            id: None,
            folder_id: None,
            title: "Kiroku Repo".into(),
            url: "https://github.com/Deathkuroneko/Kiroku?v=1".into(),
            notes: None,
            kind: "Repositorio".into(),
            is_favorite: false,
            tag_ids: Vec::new(),
        },
    )
    .await
    .unwrap();

    // Matches with different case and trailing slash
    let dups = link_service::check_duplicate_url(
        &pool,
        "HTTPS://GITHUB.COM/Deathkuroneko/Kiroku/?v=1",
        None,
    )
    .await
    .unwrap();
    assert_eq!(dups.len(), 1);
    assert_eq!(dups[0].id, l1.id);
    assert!(!dups[0].is_in_trash);

    // Excludes self when editing
    let dups_self = link_service::check_duplicate_url(
        &pool,
        "https://github.com/Deathkuroneko/Kiroku?v=1",
        Some(&l1.id),
    )
    .await
    .unwrap();
    assert!(dups_self.is_empty());

    // Different query param does NOT collide
    let dups_v2 = link_service::check_duplicate_url(
        &pool,
        "https://github.com/Deathkuroneko/Kiroku?v=2",
        None,
    )
    .await
    .unwrap();
    assert!(dups_v2.is_empty());

    // Soft-deleted match still detected with is_in_trash = true
    link_service::soft_delete(&pool, &l1.id).await.unwrap();
    let dups_trash = link_service::check_duplicate_url(
        &pool,
        "github.com/Deathkuroneko/Kiroku?v=1",
        None,
    )
    .await
    .unwrap();
    assert_eq!(dups_trash.len(), 1);
    assert!(dups_trash[0].is_in_trash);
}

#[tokio::test]
async fn test_links_filters_pagination_global_search_and_tag_reindex() {
    let pool = init_in_memory_db().await.unwrap();

    let tag = tags_repo::create(
        &pool,
        &TagInput {
            color: Some("blue".into()),
            name_es: "Programación".into(),
            name_en: Some("Coding".into()),
            name_jp: Some("開発".into()),
            name_romaji: Some("kaihatsu".into()),
            aliases_text: Some("dev, rustlang".into()),
        },
    )
    .await
    .unwrap();

    let folder = link_service::save_folder(
        &pool,
        &SaveLinkFolderInput {
            id: None,
            name: "Docs".into(),
            color: Some("emerald".into()),
        },
    )
    .await
    .unwrap();

    let l1 = link_service::save_link(
        &pool,
        &SaveLinkInput {
            id: None,
            folder_id: Some(folder.id.clone()),
            title: "Rust Book".into(),
            url: "https://doc.rust-lang.org/book/".into(),
            notes: Some("Guía oficial de Rust".into()),
            kind: "Documentación".into(),
            is_favorite: true,
            tag_ids: vec![tag.id.clone()],
        },
    )
    .await
    .unwrap();

    let _l2 = link_service::save_link(
        &pool,
        &SaveLinkInput {
            id: None,
            folder_id: None,
            title: "Tauri v2 Docs".into(),
            url: "https://v2.tauri.app".into(),
            notes: Some("Desktop apps con Rust y Vue".into()),
            kind: "Documentación".into(),
            is_favorite: false,
            tag_ids: Vec::new(),
        },
    )
    .await
    .unwrap();

    // Combined filter: folder + kind + tag + favorite + accent-insensitive search
    let page = link_service::list_links(
        &pool,
        &LinkFilterQuery {
            folder_id: Some(folder.id.clone()),
            uncategorized_only: false,
            kind: Some("Documentación".into()),
            tag_id: Some(tag.id.clone()),
            favorites_only: true,
            search: Some("kaihatsu".into()),
            sort_by: Some("title_asc".into()),
            page: 1,
            page_size: 10,
        },
    )
    .await
    .unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].id, l1.id);

    // Uncategorized filter + pagination
    let uncat = link_service::list_links(
        &pool,
        &LinkFilterQuery {
            uncategorized_only: true,
            page: 1,
            page_size: 1,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(uncat.total, 1);
    assert_eq!(uncat.items[0].title, "Tauri v2 Docs");

    // Global search finds link via multilingual tag alias & populates context_label
    let global_hits = search_repo::search_paginated(
        &pool,
        &PaginatedSearchRequest {
            query: "rustlang".into(),
            module_filter: Some("links".into()),
            include_vault: false,
            page: 1,
            page_size: 10,
        },
    )
    .await
    .unwrap();
    assert_eq!(global_hits.total, 1);
    assert_eq!(global_hits.items[0].entity_id, l1.id);
    assert_eq!(
        global_hits.items[0].context_label.as_deref(),
        Some("Docs › Documentación")
    );

    // Rename tag + reindex links for tag -> searchable under new alias
    tags_repo::update(
        &pool,
        &tag.id,
        &TagInput {
            color: Some("purple".into()),
            name_es: "Sistemas".into(),
            name_en: Some("Systems".into()),
            name_jp: None,
            name_romaji: None,
            aliases_text: Some("lowlevel".into()),
        },
    )
    .await
    .unwrap();
    link_service::reindex_links_for_tag(&pool, &tag.id)
        .await
        .unwrap();

    let after_rename = search_repo::quick_search_top5(
        &pool,
        &QuickSearchRequest {
            query: "lowlevel".into(),
            module_filter: Some("links".into()),
            include_vault: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(after_rename.len(), 1);
    assert_eq!(after_rename[0].entity_id, l1.id);
}

#[tokio::test]
async fn test_links_trash_tombstones_dsbundle_reconcile_and_legacy_compat() {
    let pc_a = TempDir::new("links_a");
    let pc_b = TempDir::new("links_b");
    let pool_a = init_db_at_path(&pc_a.path().join(DB_FILE_NAME))
        .await
        .unwrap();
    let pool_b = init_db_at_path(&pc_b.path().join(DB_FILE_NAME))
        .await
        .unwrap();

    let folder_a = link_service::save_folder(
        &pool_a,
        &SaveLinkFolderInput {
            id: None,
            name: "Diseño".into(),
            color: Some("rose".into()),
        },
    )
    .await
    .unwrap();
    let l_keep = link_service::save_link(
        &pool_a,
        &SaveLinkInput {
            id: None,
            folder_id: Some(folder_a.id.clone()),
            title: "Tailwind CSS".into(),
            url: "https://tailwindcss.com".into(),
            notes: None,
            kind: "Documentación".into(),
            is_favorite: true,
            tag_ids: Vec::new(),
        },
    )
    .await
    .unwrap();
    let l_del_a = link_service::save_link(
        &pool_a,
        &SaveLinkInput {
            id: None,
            folder_id: Some(folder_a.id.clone()),
            title: "Iconos Viejos".into(),
            url: "https://old-icons.example.com".into(),
            notes: None,
            kind: "Referencia".into(),
            is_favorite: false,
            tag_ids: Vec::new(),
        },
    )
    .await
    .unwrap();
    let l_del_b = link_service::save_link(
        &pool_a,
        &SaveLinkInput {
            id: None,
            folder_id: None,
            title: "Tool Obsoleta".into(),
            url: "https://obsolete.example.com".into(),
            notes: None,
            kind: "Herramienta".into(),
            is_favorite: false,
            tag_ids: Vec::new(),
        },
    )
    .await
    .unwrap();

    // Sync 1 (scope = Links): PC A -> PC B
    let b1 = pc_a.path().join("links_sync1.dsbundle");
    let exp1 = bundle_export::export_dsbundle_in_dir(
        &pool_a,
        None,
        pc_a.path(),
        &BundleExportRequest {
            scope: BundleScope::Links,
            include_vault: false,
            include_images: false,
            tech_snippet_ids: Vec::new(),
            media_item_ids: Vec::new(),
            vault_item_ids: Vec::new(),
            link_ids: Vec::new(),
            note_ids: Vec::new(),
            output_path: b1.to_string_lossy().to_string(),
        },
    )
    .await
    .unwrap();
    assert_eq!(exp1.manifest.counts.links, 3);
    assert_eq!(exp1.manifest.counts.link_folders, 1);

    let imp1 = bundle_import::import_dsbundle_in_dir(
        &pool_b,
        None,
        pc_b.path(),
        &b1,
        BundleImportStrategy::Skip,
    )
    .await
    .unwrap();
    assert_eq!(imp1.links_imported, 3);

    // On PC A: soft_delete + empty_trash l_del_a, and add a brand-new link l_new_a
    link_service::soft_delete(&pool_a, &l_del_a.id)
        .await
        .unwrap();
    assert_eq!(link_service::empty_trash(&pool_a).await.unwrap(), 1);
    let _l_new_a = link_service::save_link(
        &pool_a,
        &SaveLinkInput {
            id: None,
            folder_id: Some(folder_a.id.clone()),
            title: "Lucide Icons".into(),
            url: "https://lucide.dev".into(),
            notes: None,
            kind: "Herramienta".into(),
            is_favorite: false,
            tag_ids: Vec::new(),
        },
    )
    .await
    .unwrap();

    // On PC B: delete l_del_b (hard_delete) and create a local-only link
    link_service::hard_delete(&pool_b, &l_del_b.id)
        .await
        .unwrap();
    let l_local_b = link_service::save_link(
        &pool_b,
        &SaveLinkInput {
            id: None,
            folder_id: None,
            title: "Solo En PC B".into(),
            url: "https://local-b.example.com".into(),
            notes: None,
            kind: "Referencia".into(),
            is_favorite: false,
            tag_ids: Vec::new(),
        },
    )
    .await
    .unwrap();

    // Export Sync 2 (scope = All) from PC A
    let b2 = pc_a.path().join("all_sync2.dsbundle");
    bundle_export::export_dsbundle_in_dir(
        &pool_a,
        None,
        pc_a.path(),
        &BundleExportRequest {
            scope: BundleScope::All,
            include_vault: false,
            include_images: false,
            tech_snippet_ids: Vec::new(),
            media_item_ids: Vec::new(),
            vault_item_ids: Vec::new(),
            link_ids: Vec::new(),
            note_ids: Vec::new(),
            output_path: b2.to_string_lossy().to_string(),
        },
    )
    .await
    .unwrap();

    // Preview on PC B checks BOTH directions:
    // Direction 1: l_del_a (deleted_in_source), l_local_b (local_only)
    // Direction 2: l_del_b (incoming_locally_deleted), l_new_a (new_items_count = 1)
    let prev = bundle_reconcile::preview_dsbundle_import(&pool_b, &b2, false)
        .await
        .unwrap();
    assert!(prev.reconciliation_supported);
    assert_eq!(prev.deleted_in_source_count, 1);
    assert_eq!(prev.local_only_count, 1);
    assert_eq!(prev.new_items_count, 1);
    assert_eq!(prev.incoming_locally_deleted.len(), 1);
    assert_eq!(prev.incoming_locally_deleted[0].entity_id, l_del_b.id);
    assert!(prev
        .missing_local_items
        .iter()
        .any(|m| m.entity_id == l_del_a.id && m.status == "deleted_in_source"));
    assert!(prev
        .missing_local_items
        .iter()
        .any(|m| m.entity_id == l_local_b.id && m.status == "local_only"));

    // Import discarding l_del_a (to Trash) and skipping l_del_b (do not resurrect)
    let rep = bundle_import::import_dsbundle_reconciled_in_dir(
        &pool_b,
        None,
        pc_b.path(),
        &b2,
        BundleImportStrategy::Skip,
        &[BundleDiscardRef {
            module: "links".into(),
            entity_id: l_del_a.id.clone(),
        }],
        &[BundleDiscardRef {
            module: "links".into(),
            entity_id: l_del_b.id.clone(),
        }],
        false,
    )
    .await
    .unwrap();
    assert_eq!(rep.links_imported, 1); // l_new_a
    assert_eq!(rep.moved_to_trash, 1); // l_del_a
    assert_eq!(rep.skipped_locally_deleted, 1); // l_del_b
    assert!(link_service::get_by_id(&pool_b, &l_del_a.id)
        .await
        .unwrap()
        .unwrap()
        .deleted_at
        .is_some());
    assert!(link_service::get_by_id(&pool_b, &l_del_b.id)
        .await
        .unwrap()
        .is_none());
    assert_eq!(
        tombstones_repo::list_tombstones_for_modules(&pool_b, &["links"])
            .await
            .unwrap()
            .len(),
        2
    );

    // Custom export of 1 link works cleanly
    let b_custom = pc_a.path().join("custom_link.dsbundle");
    let exp_c = bundle_export::export_dsbundle_in_dir(
        &pool_a,
        None,
        pc_a.path(),
        &BundleExportRequest {
            scope: BundleScope::Custom,
            include_vault: false,
            include_images: false,
            tech_snippet_ids: Vec::new(),
            media_item_ids: Vec::new(),
            vault_item_ids: Vec::new(),
            link_ids: vec![l_keep.id.clone()],
            note_ids: Vec::new(),
            output_path: b_custom.to_string_lossy().to_string(),
        },
    )
    .await
    .unwrap();
    assert_eq!(exp_c.manifest.counts.links, 1);
    assert_eq!(exp_c.manifest.counts.link_folders, 1);

    // Legacy v2.1.0 bundle without links/link_folders/link_tags imports without error
    let legacy_path = pc_b.path().join("legacy_v210.dsbundle");
    {
        let file = File::create(&legacy_path).unwrap();
        let mut zip = ZipWriter::new(file);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        let manifest = json!({
            "format_version": 1,
            "app": "Kiroku",
            "exported_at": "2026-06-01T00:00:00Z",
            "scope": "all",
            "includes_vault": false,
            "includes_images": false,
            "counts": {
                "tech_titles": 0, "tech_categories": 0, "tech_subtitles": 0, "tech_snippets": 0,
                "media_titles": 0, "media_collections": 0, "media_items": 0, "vault_items": 0,
                "tags": 0, "storage_roots": 0, "attachments": 0
            }
        });
        let data = json!({
            "attachments": [], "storage_roots": [], "tags": [],
            "tech_titles": [], "tech_categories": [], "tech_subtitles": [],
            "tech_subtitle_links": [], "tech_snippets": [], "tech_snippet_blocks": [],
            "media_titles": [], "media_collections": [], "media_items": [],
            "media_item_tags": [], "vault_items": [], "vault_item_tags": [],
            "tombstones": []
        });
        zip.start_file("manifest.json", opts).unwrap();
        zip.write_all(manifest.to_string().as_bytes()).unwrap();
        zip.start_file("data.json", opts).unwrap();
        zip.write_all(data.to_string().as_bytes()).unwrap();
        zip.finish().unwrap();
    }
    let legacy_imp = bundle_import::import_dsbundle_in_dir(
        &pool_b,
        None,
        pc_b.path(),
        &legacy_path,
        BundleImportStrategy::Skip,
    )
    .await
    .unwrap();
    assert_eq!(legacy_imp.links_imported, 0);
}

#[tokio::test]
async fn test_system_overview_and_reset_include_links() {
    let ws = TempDir::new("overview_links");
    let pool = init_db_at_path(&ws.path().join(DB_FILE_NAME))
        .await
        .unwrap();

    let folder = link_service::save_folder(
        &pool,
        &SaveLinkFolderInput {
            id: None,
            name: "Dev".into(),
            color: None,
        },
    )
    .await
    .unwrap();
    let active_link = link_service::save_link(
        &pool,
        &SaveLinkInput {
            id: None,
            folder_id: Some(folder.id.clone()),
            title: "MDN Web Docs".into(),
            url: "https://developer.mozilla.org".into(),
            notes: None,
            kind: "Documentación".into(),
            is_favorite: false,
            tag_ids: Vec::new(),
        },
    )
    .await
    .unwrap();
    let trashed_link = link_service::save_link(
        &pool,
        &SaveLinkInput {
            id: None,
            folder_id: None,
            title: "Papelera Link".into(),
            url: "https://trash.example.com".into(),
            notes: None,
            kind: "Referencia".into(),
            is_favorite: false,
            tag_ids: Vec::new(),
        },
    )
    .await
    .unwrap();
    link_service::soft_delete(&pool, &trashed_link.id)
        .await
        .unwrap();

    let overview = system_overview_service::get_system_overview(&pool, ws.path(), false)
        .await
        .unwrap();
    assert_eq!(overview.links_counts.active, 1);
    assert_eq!(overview.links_counts.trash, 1);
    let recent_link = overview
        .recent_items
        .iter()
        .find(|r| r.module == "links" && r.entity_id == active_link.id)
        .expect("El link activo debe aparecer en recent_items");
    assert_eq!(recent_link.context_label, "Dev › Documentación");
    assert!(recent_link.thumb_path.is_none());

    // Reset library clears links, link_tags and link_folders
    reset_service::reset_all_library_data_in_dir(&pool, Some(ws.path()), "REINICIAR")
        .await
        .unwrap();
    let overview_after = system_overview_service::get_system_overview(&pool, ws.path(), false)
        .await
        .unwrap();
    assert_eq!(overview_after.links_counts.active, 0);
    assert_eq!(overview_after.links_counts.trash, 0);
    assert!(link_service::list_folders(&pool).await.unwrap().is_empty());
}
