use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

use image::{ImageFormat, Rgba, RgbaImage};
use serde_json::json;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use kiroku_lib::application::backups::bundle_models::{
    BundleDiscardRef, BundleExportRequest, BundleImportStrategy, BundleScope,
};
use kiroku_lib::application::backups::{bundle_export, bundle_import, bundle_reconcile};
use kiroku_lib::application::{
    attachment_cleanup, note_export, note_service, reset_service, system_overview_service,
};
use kiroku_lib::domain::common::new_id;
use kiroku_lib::domain::core::TagInput;
use kiroku_lib::domain::notes::{
    NoteFilterQuery, SaveNoteInput, SaveNoteSubtopicInput, SaveNoteTopicInput, DEFAULT_NOTE_TITLE,
};
use kiroku_lib::domain::search::{PaginatedSearchRequest, QuickSearchRequest};
use kiroku_lib::infrastructure::db::{init_db_at_path, init_in_memory_db, DB_FILE_NAME};
use kiroku_lib::infrastructure::repositories::{search_repo, tags_repo, tombstones_repo};

struct TempDir(PathBuf);

impl TempDir {
    fn new(prefix: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "kiroku_23a_{}_{}_{}",
            prefix,
            std::process::id(),
            new_id()
        ));
        fs::create_dir_all(dir.join("attachments/tech/thumb")).unwrap();
        fs::create_dir_all(dir.join("attachments/media/thumb")).unwrap();
        fs::create_dir_all(dir.join("attachments/vault/thumb")).unwrap();
        fs::create_dir_all(dir.join("attachments/notes/thumb")).unwrap();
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

fn make_png_bytes(r: u8, g: u8, b: u8) -> Vec<u8> {
    let mut img = RgbaImage::new(8, 8);
    for px in img.pixels_mut() {
        *px = Rgba([r, g, b, 255]);
    }
    let mut out = Cursor::new(Vec::new());
    img.write_to(&mut out, ImageFormat::Png).unwrap();
    out.into_inner()
}

#[tokio::test]
async fn test_notes_flexible_tree_cascade_soft_delete_and_restore() {
    let pool = init_in_memory_db().await.unwrap();

    // 1. Create Topic (auto-creates hidden is_system_default = 1 subtopic)
    let topic = note_service::save_topic(
        &pool,
        &SaveNoteTopicInput {
            id: None,
            name: "Arquitectura".into(),
            color: Some("cyan".into()),
        },
    )
    .await
    .unwrap();
    assert!(topic.default_subtopic_id.is_some());
    assert!(topic.subtopics.is_empty());

    // 2. Create manual Subtopic
    let sub = note_service::save_subtopic(
        &pool,
        &SaveNoteSubtopicInput {
            id: None,
            topic_id: topic.id.clone(),
            name: "SQLite".into(),
        },
    )
    .await
    .unwrap();

    // 3. Direct note inside Topic, note inside Subtopic, and loose note ("Sin tema") with empty title
    let n_direct = note_service::save_note_in_dir(
        &pool,
        None,
        &SaveNoteInput {
            id: None,
            topic_id: Some(topic.id.clone()),
            subtopic_id: None,
            title: "Resumen general".into(),
            content: "# Principios\nOffline-first y local.".into(),
            is_favorite: true,
            tag_ids: Vec::new(),
            attachment_ids: Vec::new(),
        },
    )
    .await
    .unwrap();
    assert!(n_direct.is_direct_in_topic);
    assert_eq!(n_direct.topic_name.as_deref(), Some("Arquitectura"));
    assert!(n_direct.subtopic_name.is_none());

    let n_sub = note_service::save_note_in_dir(
        &pool,
        None,
        &SaveNoteInput {
            id: None,
            topic_id: None,
            subtopic_id: Some(sub.id.clone()),
            title: "FTS5 Trigram".into(),
            content: "Consultas rápidas sin tildes.".into(),
            is_favorite: false,
            tag_ids: Vec::new(),
            attachment_ids: Vec::new(),
        },
    )
    .await
    .unwrap();
    assert!(!n_sub.is_direct_in_topic);
    assert_eq!(n_sub.subtopic_name.as_deref(), Some("SQLite"));

    let n_loose = note_service::save_note_in_dir(
        &pool,
        None,
        &SaveNoteInput {
            id: None,
            topic_id: None,
            subtopic_id: None,
            title: "   ".into(),
            content: "Nota rápida sin título explícito".into(),
            is_favorite: false,
            tag_ids: Vec::new(),
            attachment_ids: Vec::new(),
        },
    )
    .await
    .unwrap();
    assert_eq!(n_loose.title, DEFAULT_NOTE_TITLE);
    assert!(n_loose.subtopic_id.is_none());

    let tree = note_service::get_tree(&pool).await.unwrap();
    assert_eq!(tree.total_active, 3);
    assert_eq!(tree.uncategorized_count, 1);
    assert_eq!(tree.trash_count, 0);
    assert_eq!(tree.topics.len(), 1);
    assert_eq!(tree.topics[0].direct_count, 1);
    assert_eq!(tree.topics[0].total_count, 2);
    assert_eq!(tree.topics[0].subtopics.len(), 1);
    assert_eq!(tree.topics[0].subtopics[0].active_count, 1);

    // 4. Cascade soft-delete Topic -> both notes go to Trash & record tombstones
    let trashed = note_service::soft_delete_topic(&pool, &topic.id)
        .await
        .unwrap();
    assert_eq!(trashed, 2);
    let tree_after = note_service::get_tree(&pool).await.unwrap();
    assert!(tree_after.topics.is_empty());
    assert_eq!(tree_after.total_active, 1);
    assert_eq!(tree_after.trash_count, 2);
    assert_eq!(
        tombstones_repo::list_tombstones_for_modules(&pool, &["notes"])
            .await
            .unwrap()
            .len(),
        2
    );

    // 5. Restore n_sub -> automatically reactivates its subtopic & topic and clears tombstone
    let restored = note_service::restore(&pool, &n_sub.id)
        .await
        .unwrap()
        .unwrap();
    assert!(restored.deleted_at.is_none());
    let tree_restored = note_service::get_tree(&pool).await.unwrap();
    assert_eq!(tree_restored.topics.len(), 1);
    assert_eq!(tree_restored.topics[0].subtopics.len(), 1);
    assert_eq!(tree_restored.topics[0].total_count, 1);
    assert_eq!(
        tombstones_repo::list_tombstones_for_modules(&pool, &["notes"])
            .await
            .unwrap()
            .len(),
        1
    );
}

#[tokio::test]
async fn test_notes_filters_pagination_global_search_and_reindex() {
    let pool = init_in_memory_db().await.unwrap();

    let tag = tags_repo::create(
        &pool,
        &TagInput {
            color: Some("purple".into()),
            name_es: "Ideas".into(),
            name_en: Some("Brainstorm".into()),
            name_jp: Some("アイデア".into()),
            name_romaji: Some("aidea".into()),
            aliases_text: Some("borrador".into()),
        },
    )
    .await
    .unwrap();

    let topic = note_service::save_topic(
        &pool,
        &SaveNoteTopicInput {
            id: None,
            name: "Proyecto Kiroku".into(),
            color: Some("blue".into()),
        },
    )
    .await
    .unwrap();
    let sub = note_service::save_subtopic(
        &pool,
        &SaveNoteSubtopicInput {
            id: None,
            topic_id: topic.id.clone(),
            name: "Diseño".into(),
        },
    )
    .await
    .unwrap();

    let n_direct = note_service::save_note_in_dir(
        &pool,
        None,
        &SaveNoteInput {
            id: None,
            topic_id: Some(topic.id.clone()),
            subtopic_id: None,
            title: "Roadmap 2026".into(),
            content: "Planificación de módulos futuros.".into(),
            is_favorite: true,
            tag_ids: vec![tag.id.clone()],
            attachment_ids: Vec::new(),
        },
    )
    .await
    .unwrap();
    let n_sub = note_service::save_note_in_dir(
        &pool,
        None,
        &SaveNoteInput {
            id: None,
            topic_id: None,
            subtopic_id: Some(sub.id.clone()),
            title: "Paleta Visual".into(),
            content: "Colores sobrios para modo oscuro.".into(),
            is_favorite: false,
            tag_ids: Vec::new(),
            attachment_ids: Vec::new(),
        },
    )
    .await
    .unwrap();
    let n_loose = note_service::save_note_in_dir(
        &pool,
        None,
        &SaveNoteInput {
            id: None,
            topic_id: None,
            subtopic_id: None,
            title: "Lista rápida".into(),
            content: "Comprar cable DisplayPort.".into(),
            is_favorite: false,
            tag_ids: Vec::new(),
            attachment_ids: Vec::new(),
        },
    )
    .await
    .unwrap();

    // topic_id without direct_only returns both notes in topic
    let all_in_topic = note_service::list_notes(
        &pool,
        &NoteFilterQuery {
            topic_id: Some(topic.id.clone()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(all_in_topic.total, 2);

    // topic_id + direct_only + tag + favorites + multilingual search
    let direct_filtered = note_service::list_notes(
        &pool,
        &NoteFilterQuery {
            topic_id: Some(topic.id.clone()),
            direct_only: true,
            tag_id: Some(tag.id.clone()),
            favorites_only: true,
            search: Some("aidea".into()),
            page: 1,
            page_size: 10,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(direct_filtered.total, 1);
    assert_eq!(direct_filtered.items[0].id, n_direct.id);

    // uncategorized_only
    let uncat = note_service::list_notes(
        &pool,
        &NoteFilterQuery {
            uncategorized_only: true,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(uncat.total, 1);
    assert_eq!(uncat.items[0].id, n_loose.id);

    // Global search context_labels for subtopic, direct, and loose notes
    let hit_sub = search_repo::quick_search_top5(
        &pool,
        &QuickSearchRequest {
            query: "Paleta".into(),
            module_filter: Some("notes".into()),
            include_vault: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(hit_sub.len(), 1);
    assert_eq!(hit_sub[0].entity_id, n_sub.id);
    assert_eq!(
        hit_sub[0].context_label.as_deref(),
        Some("Proyecto Kiroku › Diseño")
    );

    let hit_direct = search_repo::quick_search_top5(
        &pool,
        &QuickSearchRequest {
            query: "Roadmap".into(),
            module_filter: Some("notes".into()),
            include_vault: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(
        hit_direct[0].context_label.as_deref(),
        Some("Proyecto Kiroku")
    );

    let hit_loose = search_repo::search_paginated(
        &pool,
        &PaginatedSearchRequest {
            query: "DisplayPort".into(),
            module_filter: Some("notes".into()),
            include_vault: false,
            page: 1,
            page_size: 10,
        },
    )
    .await
    .unwrap();
    assert_eq!(hit_loose.total, 1);
    assert_eq!(hit_loose.items[0].context_label.as_deref(), Some("Sin tema"));

    // Rename topic -> reindexes notes
    note_service::save_topic(
        &pool,
        &SaveNoteTopicInput {
            id: Some(topic.id.clone()),
            name: "Kiroku Core".into(),
            color: Some("blue".into()),
        },
    )
    .await
    .unwrap();
    let hit_renamed_topic = search_repo::quick_search_top5(
        &pool,
        &QuickSearchRequest {
            query: "Kiroku Core".into(),
            module_filter: Some("notes".into()),
            include_vault: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(hit_renamed_topic.len(), 2);

    // Rename tag + reindex notes for tag
    tags_repo::update(
        &pool,
        &tag.id,
        &TagInput {
            color: Some("green".into()),
            name_es: "Estrategia".into(),
            name_en: Some("Strategy".into()),
            name_jp: None,
            name_romaji: None,
            aliases_text: Some("planificacion_clave".into()),
        },
    )
    .await
    .unwrap();
    note_service::reindex_notes_for_tag(&pool, &tag.id)
        .await
        .unwrap();
    let hit_tag = search_repo::quick_search_top5(
        &pool,
        &QuickSearchRequest {
            query: "planificacion_clave".into(),
            module_filter: Some("notes".into()),
            include_vault: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(hit_tag.len(), 1);
    assert_eq!(hit_tag[0].entity_id, n_direct.id);
}

#[tokio::test]
async fn test_notes_avif_attachments_protection_and_orphan_cleanup() {
    let ws = TempDir::new("avif");
    let pool = init_db_at_path(&ws.path().join(DB_FILE_NAME))
        .await
        .unwrap();

    // Upload 2 distinct images into attachments/notes/
    let att_kept = note_service::upload_image_bytes_in_dir(
        &pool,
        None,
        ws.path().to_path_buf(),
        make_png_bytes(40, 160, 220),
        None,
        None,
    )
    .await
    .unwrap();
    let att_unlinked = note_service::upload_image_bytes_in_dir(
        &pool,
        None,
        ws.path().to_path_buf(),
        make_png_bytes(220, 60, 80),
        None,
        None,
    )
    .await
    .unwrap();

    assert!(att_kept.file_path.starts_with("attachments/notes/"));
    assert!(ws.path().join(&att_kept.file_path).is_file());
    assert!(ws.path().join(&att_kept.thumb_path).is_file());
    assert!(ws.path().join(&att_unlinked.file_path).is_file());

    // Save note linking ONLY att_kept (att_unlinked remains staged/orphan)
    let note = note_service::save_note_in_dir(
        &pool,
        Some(ws.path()),
        &SaveNoteInput {
            id: None,
            topic_id: None,
            subtopic_id: None,
            title: "Diagrama de Red".into(),
            content: format!("![Diagrama]({})", att_kept.file_path),
            is_favorite: false,
            tag_ids: Vec::new(),
            attachment_ids: vec![att_kept.id.clone()],
        },
    )
    .await
    .unwrap();
    assert_eq!(note.attachments.len(), 1);

    // 1. Sweep cleans unlinked staged attachment, PRESERVES active note's AVIF
    let rep1 = attachment_cleanup::sweep_all_orphan_attachments_in_dir(&pool, ws.path())
        .await
        .unwrap();
    assert_eq!(rep1.db_rows_removed, 1);
    assert_eq!(rep1.files_removed, 2); // full + thumb of att_unlinked
    assert!(!ws.path().join(&att_unlinked.file_path).exists());
    assert!(ws.path().join(&att_kept.file_path).is_file());
    assert!(ws.path().join(&att_kept.thumb_path).is_file());

    // 2. Soft-delete note (in Trash) + sweep -> AVIF STILL PROTECTED!
    note_service::soft_delete(&pool, &note.id).await.unwrap();
    let rep2 = attachment_cleanup::sweep_all_orphan_attachments_in_dir(&pool, ws.path())
        .await
        .unwrap();
    assert_eq!(rep2.files_removed, 0);
    assert!(ws.path().join(&att_kept.file_path).is_file());
    assert!(ws.path().join(&att_kept.thumb_path).is_file());

    // 3. Hard-delete note -> physical AVIF files cleaned immediately
    assert!(note_service::hard_delete_in_dir(&pool, Some(ws.path()), &note.id)
        .await
        .unwrap());
    assert!(!ws.path().join(&att_kept.file_path).exists());
    assert!(!ws.path().join(&att_kept.thumb_path).exists());
}

#[tokio::test]
async fn test_notes_tombstones_dsbundle_reconcile_avif_and_legacy_compat() {
    let pc_a = TempDir::new("notes_a");
    let pc_b = TempDir::new("notes_b");
    let pool_a = init_db_at_path(&pc_a.path().join(DB_FILE_NAME))
        .await
        .unwrap();
    let pool_b = init_db_at_path(&pc_b.path().join(DB_FILE_NAME))
        .await
        .unwrap();

    let topic_a = note_service::save_topic(
        &pool_a,
        &SaveNoteTopicInput {
            id: None,
            name: "Estudio".into(),
            color: Some("emerald".into()),
        },
    )
    .await
    .unwrap();
    let att_a = note_service::upload_image_bytes_in_dir(
        &pool_a,
        None,
        pc_a.path().to_path_buf(),
        make_png_bytes(10, 200, 120),
        None,
        None,
    )
    .await
    .unwrap();

    let n_keep = note_service::save_note_in_dir(
        &pool_a,
        Some(pc_a.path()),
        &SaveNoteInput {
            id: None,
            topic_id: Some(topic_a.id.clone()),
            subtopic_id: None,
            title: "Apuntes con Imagen".into(),
            content: "Contenido con diagrama adjunto.".into(),
            is_favorite: true,
            tag_ids: Vec::new(),
            attachment_ids: vec![att_a.id.clone()],
        },
    )
    .await
    .unwrap();
    let n_del_a = note_service::save_note_in_dir(
        &pool_a,
        Some(pc_a.path()),
        &SaveNoteInput {
            id: None,
            topic_id: Some(topic_a.id.clone()),
            subtopic_id: None,
            title: "Borrada en A".into(),
            content: "Se eliminará en origen.".into(),
            is_favorite: false,
            tag_ids: Vec::new(),
            attachment_ids: Vec::new(),
        },
    )
    .await
    .unwrap();
    let n_del_b = note_service::save_note_in_dir(
        &pool_a,
        Some(pc_a.path()),
        &SaveNoteInput {
            id: None,
            topic_id: None,
            subtopic_id: None,
            title: "Borrada en B".into(),
            content: "Se eliminará localmente en B.".into(),
            is_favorite: false,
            tag_ids: Vec::new(),
            attachment_ids: Vec::new(),
        },
    )
    .await
    .unwrap();

    // Sync 1 (scope = Notes) with images: PC A -> PC B
    let b1 = pc_a.path().join("notes_sync1.dsbundle");
    let exp1 = bundle_export::export_dsbundle_in_dir(
        &pool_a,
        None,
        pc_a.path(),
        &BundleExportRequest {
            scope: BundleScope::Notes,
            include_vault: false,
            include_images: true,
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
    assert_eq!(exp1.manifest.counts.notes, 3);
    assert_eq!(exp1.images_packed, 2); // full + thumb AVIF

    let imp1 = bundle_import::import_dsbundle_in_dir(
        &pool_b,
        None,
        pc_b.path(),
        &b1,
        BundleImportStrategy::Skip,
    )
    .await
    .unwrap();
    assert_eq!(imp1.notes_imported, 3);
    assert_eq!(imp1.attachments_restored, 2);
    assert!(pc_b.path().join(&att_a.file_path).is_file());
    assert!(pc_b.path().join(&att_a.thumb_path).is_file());

    // On PC A: soft_delete + empty_trash n_del_a, add brand-new note n_new_a
    note_service::soft_delete(&pool_a, &n_del_a.id)
        .await
        .unwrap();
    assert_eq!(
        note_service::empty_trash_in_dir(&pool_a, Some(pc_a.path()))
            .await
            .unwrap(),
        1
    );
    let _n_new_a = note_service::save_note_in_dir(
        &pool_a,
        Some(pc_a.path()),
        &SaveNoteInput {
            id: None,
            topic_id: Some(topic_a.id.clone()),
            subtopic_id: None,
            title: "Nueva Nota en A".into(),
            content: "Agregada tras sync 1.".into(),
            is_favorite: false,
            tag_ids: Vec::new(),
            attachment_ids: Vec::new(),
        },
    )
    .await
    .unwrap();

    // On PC B: hard_delete n_del_b + create local-only note
    note_service::hard_delete_in_dir(&pool_b, Some(pc_b.path()), &n_del_b.id)
        .await
        .unwrap();
    let n_local_b = note_service::save_note_in_dir(
        &pool_b,
        Some(pc_b.path()),
        &SaveNoteInput {
            id: None,
            topic_id: None,
            subtopic_id: None,
            title: "Solo En PC B".into(),
            content: "Nota local.".into(),
            is_favorite: false,
            tag_ids: Vec::new(),
            attachment_ids: Vec::new(),
        },
    )
    .await
    .unwrap();

    // Sync 2 (scope = All) from PC A
    let b2 = pc_a.path().join("all_sync2.dsbundle");
    bundle_export::export_dsbundle_in_dir(
        &pool_a,
        None,
        pc_a.path(),
        &BundleExportRequest {
            scope: BundleScope::All,
            include_vault: false,
            include_images: true,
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

    // Bidirectional preview on PC B
    let prev = bundle_reconcile::preview_dsbundle_import(&pool_b, &b2, false)
        .await
        .unwrap();
    assert!(prev.reconciliation_supported);
    assert_eq!(prev.deleted_in_source_count, 1);
    assert_eq!(prev.local_only_count, 1);
    assert_eq!(prev.new_items_count, 1);
    assert_eq!(prev.incoming_locally_deleted.len(), 1);
    assert_eq!(prev.incoming_locally_deleted[0].entity_id, n_del_b.id);
    assert!(prev
        .missing_local_items
        .iter()
        .any(|m| m.entity_id == n_del_a.id && m.status == "deleted_in_source"));
    assert!(prev
        .missing_local_items
        .iter()
        .any(|m| m.entity_id == n_local_b.id && m.status == "local_only"));

    // Import discarding n_del_a (to Trash) and skipping n_del_b (no resurrection)
    let rep = bundle_import::import_dsbundle_reconciled_in_dir(
        &pool_b,
        None,
        pc_b.path(),
        &b2,
        BundleImportStrategy::Skip,
        &[BundleDiscardRef {
            module: "notes".into(),
            entity_id: n_del_a.id.clone(),
        }],
        &[BundleDiscardRef {
            module: "notes".into(),
            entity_id: n_del_b.id.clone(),
        }],
        false,
    )
    .await
    .unwrap();
    assert_eq!(rep.notes_imported, 1);
    assert_eq!(rep.moved_to_trash, 1);
    assert_eq!(rep.skipped_locally_deleted, 1);
    assert!(note_service::get_by_id(&pool_b, &n_del_a.id)
        .await
        .unwrap()
        .unwrap()
        .deleted_at
        .is_some());
    assert!(note_service::get_by_id(&pool_b, &n_del_b.id)
        .await
        .unwrap()
        .is_none());

    // Custom export of 1 note with image works cleanly
    let b_custom = pc_a.path().join("custom_note.dsbundle");
    let exp_c = bundle_export::export_dsbundle_in_dir(
        &pool_a,
        None,
        pc_a.path(),
        &BundleExportRequest {
            scope: BundleScope::Custom,
            include_vault: false,
            include_images: true,
            tech_snippet_ids: Vec::new(),
            media_item_ids: Vec::new(),
            vault_item_ids: Vec::new(),
            link_ids: Vec::new(),
            note_ids: vec![n_keep.id.clone()],
            output_path: b_custom.to_string_lossy().to_string(),
        },
    )
    .await
    .unwrap();
    assert_eq!(exp_c.manifest.counts.notes, 1);
    assert_eq!(exp_c.manifest.counts.note_topics, 1);
    assert_eq!(exp_c.images_packed, 2);

    // Backwards compatibility with legacy v2.2.0 bundle missing all note_* fields
    let legacy_path = pc_b.path().join("legacy_v220.dsbundle");
    {
        let file = File::create(&legacy_path).unwrap();
        let mut zip = ZipWriter::new(file);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        let manifest = json!({
            "format_version": 1,
            "app": "Kiroku",
            "exported_at": "2026-08-01T00:00:00Z",
            "scope": "all",
            "includes_vault": false,
            "includes_images": false,
            "counts": {
                "tech_titles": 0, "tech_categories": 0, "tech_subtitles": 0, "tech_snippets": 0,
                "media_titles": 0, "media_collections": 0, "media_items": 0, "vault_items": 0,
                "link_folders": 0, "links": 0,
                "tags": 0, "storage_roots": 0, "attachments": 0
            }
        });
        let data = json!({
            "attachments": [], "storage_roots": [], "tags": [],
            "tech_titles": [], "tech_categories": [], "tech_subtitles": [],
            "tech_subtitle_links": [], "tech_snippets": [], "tech_snippet_blocks": [],
            "media_titles": [], "media_collections": [], "media_items": [],
            "media_item_tags": [], "vault_items": [], "vault_item_tags": [],
            "link_folders": [], "links": [], "link_tags": [],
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
    assert_eq!(legacy_imp.notes_imported, 0);
}

#[tokio::test]
async fn test_system_overview_and_reset_include_notes() {
    let ws = TempDir::new("overview_notes");
    let pool = init_db_at_path(&ws.path().join(DB_FILE_NAME))
        .await
        .unwrap();

    let topic = note_service::save_topic(
        &pool,
        &SaveNoteTopicInput {
            id: None,
            name: "Personal".into(),
            color: None,
        },
    )
    .await
    .unwrap();
    let att = note_service::upload_image_bytes_in_dir(
        &pool,
        None,
        ws.path().to_path_buf(),
        make_png_bytes(90, 120, 240),
        None,
        None,
    )
    .await
    .unwrap();

    let active_note = note_service::save_note_in_dir(
        &pool,
        Some(ws.path()),
        &SaveNoteInput {
            id: None,
            topic_id: Some(topic.id.clone()),
            subtopic_id: None,
            title: "Checklist Viaje".into(),
            content: "Pasaporte, cargador, adaptador.".into(),
            is_favorite: false,
            tag_ids: Vec::new(),
            attachment_ids: vec![att.id.clone()],
        },
    )
    .await
    .unwrap();
    let trashed_note = note_service::save_note_in_dir(
        &pool,
        Some(ws.path()),
        &SaveNoteInput {
            id: None,
            topic_id: None,
            subtopic_id: None,
            title: "Nota Papelera".into(),
            content: "Descartada.".into(),
            is_favorite: false,
            tag_ids: Vec::new(),
            attachment_ids: Vec::new(),
        },
    )
    .await
    .unwrap();
    note_service::soft_delete(&pool, &trashed_note.id)
        .await
        .unwrap();

    let overview = system_overview_service::get_system_overview(&pool, ws.path(), false)
        .await
        .unwrap();
    assert_eq!(overview.notes_counts.active, 1);
    assert_eq!(overview.notes_counts.trash, 1);

    let notes_bucket = overview
        .storage_buckets
        .iter()
        .find(|b| b.key == "notes")
        .expect("Debe existir el bucket de almacenamiento 'notes'");
    assert_eq!(notes_bucket.label, "Notas");
    assert_eq!(notes_bucket.files, 2);
    assert!(notes_bucket.bytes > 0);

    let recent_note = overview
        .recent_items
        .iter()
        .find(|r| r.module == "notes" && r.entity_id == active_note.id)
        .expect("La nota activa debe aparecer en recent_items");
    assert_eq!(recent_note.context_label, "Personal");
    assert_eq!(
        recent_note.thumb_path.as_deref(),
        Some(att.thumb_path.as_str())
    );

    // Reset clears notes tables AND physical attachments/notes/*.avif files
    let files_removed =
        reset_service::reset_all_library_data_in_dir(&pool, Some(ws.path()), "REINICIAR")
            .await
            .unwrap();
    assert_eq!(files_removed, 2);
    assert!(!ws.path().join(&att.file_path).exists());
    let after = system_overview_service::get_system_overview(&pool, ws.path(), false)
        .await
        .unwrap();
    assert_eq!(after.notes_counts.active, 0);
    assert_eq!(after.notes_counts.trash, 0);
    assert!(note_service::get_tree(&pool).await.unwrap().topics.is_empty());
}

#[tokio::test]
async fn test_note_export_text_and_zip() {
    let ws = TempDir::new("export_note");
    let pool = init_db_at_path(&ws.path().join(DB_FILE_NAME))
        .await
        .unwrap();

    let att = note_service::upload_image_bytes_in_dir(
        &pool,
        None,
        ws.path().to_path_buf(),
        make_png_bytes(50, 180, 90),
        None,
        None,
    )
    .await
    .unwrap();

    let note = note_service::save_note_in_dir(
        &pool,
        Some(ws.path()),
        &SaveNoteInput {
            id: None,
            topic_id: None,
            subtopic_id: None,
            title: "Guía Rápida AVIF".into(),
            content: format!(
                "Paso 1: revisar captura\n![captura](kiroku-note-img://{})\nPaso 2: listo.",
                att.file_path
            ),
            is_favorite: false,
            tag_ids: Vec::new(),
            attachment_ids: vec![att.id.clone()],
        },
    )
    .await
    .unwrap();

    // 1. Export as .txt (no kiroku-note-img://, contains clean [Imagen 1])
    let txt_path = ws.path().join("guia.txt");
    note_export::export_note_text(&pool, &note.id, &txt_path, "txt")
        .await
        .unwrap();
    let txt_content = fs::read_to_string(&txt_path).unwrap();
    assert!(txt_content.contains("Guía Rápida AVIF"));
    assert!(txt_content.contains("[Imagen 1]"));
    assert!(!txt_content.contains("kiroku-note-img://"));

    // 2. Export as .zip (contains .txt, .md, and imagenes/imagen_01.avif)
    let zip_path = ws.path().join("guia.zip");
    let packed = note_export::export_note_zip_in_dir(&pool, ws.path(), &note.id, &zip_path)
        .await
        .unwrap();
    assert_eq!(packed, 1);

    let mut archive = ZipArchive::new(File::open(&zip_path).unwrap()).unwrap();
    let mut txt_in_zip = String::new();
    archive
        .by_name("guia-rapida-avif.txt")
        .unwrap()
        .read_to_string(&mut txt_in_zip)
        .unwrap();
    assert!(txt_in_zip.contains("[Imagen 1 -> imagenes/imagen_01.avif]"));
    assert!(!txt_in_zip.contains("kiroku-note-img://"));

    let mut md_in_zip = String::new();
    archive
        .by_name("guia-rapida-avif.md")
        .unwrap()
        .read_to_string(&mut md_in_zip)
        .unwrap();
    assert!(md_in_zip.contains("![Imagen 1](imagenes/imagen_01.avif)"));

    let mut img_bytes = Vec::new();
    archive
        .by_name("imagenes/imagen_01.avif")
        .unwrap()
        .read_to_end(&mut img_bytes)
        .unwrap();
    let orig_bytes = fs::read(ws.path().join(&att.file_path)).unwrap();
    assert_eq!(img_bytes, orig_bytes);
}
