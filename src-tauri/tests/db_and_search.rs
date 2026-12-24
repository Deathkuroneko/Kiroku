use std::fs;

use serde_json::json;

use kiroku_lib::application::importer_v1::{import_legacy_v1_str, import_legacy_v1_str_into_dir};
use kiroku_lib::domain::core::{AttachmentUpsertInput, StorageRootInput, TagInput};
use kiroku_lib::domain::search::{PaginatedSearchRequest, QuickSearchRequest, SearchIndexEntry};
use kiroku_lib::infrastructure::db::init_in_memory_db;
use kiroku_lib::infrastructure::db::text_normalizer::normalize_for_search;
use kiroku_lib::infrastructure::repositories::{
    attachments_repo, search_repo, settings_repo, storage_roots_repo, tags_repo,
};

#[tokio::test]
async fn test_initial_migration_and_core_repositories() {
    let pool = init_in_memory_db().await.expect("in-memory DB init failed");

    let tables: Vec<(String,)> = sqlx::query_as(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
    )
    .fetch_all(&pool)
    .await
    .expect("query sqlite_master failed");
    let names: Vec<&str> = tables.iter().map(|(n,)| n.as_str()).collect();
    for expected in [
        "app_settings", "attachments", "storage_roots", "tags",
        "tech_titles", "tech_snippets", "media_items", "vault_items", "search_index",
    ] {
        assert!(names.contains(&expected), "Tabla faltante: {}", expected);
    }

    let att_input = AttachmentUpsertInput {
        sha256_hash: "abc123deadbeef".into(),
        category: "media".into(),
        relative_path: "attachments/media/abc123deadbeef.avif".into(),
        thumb_path: "attachments/media/thumb/abc123deadbeef_thumb.avif".into(),
        width: Some(1920),
        height: Some(1080),
        size_bytes: Some(42000),
    };
    let att1 = attachments_repo::upsert_by_hash(&pool, &att_input).await.unwrap();
    let att2 = attachments_repo::upsert_by_hash(&pool, &att_input).await.unwrap();
    assert_eq!(att1.id, att2.id);
    assert_eq!(attachments_repo::find_orphans(&pool).await.unwrap().len(), 1);
    assert!(attachments_repo::delete_by_id(&pool, &att1.id).await.unwrap());

    let root = storage_roots_repo::create(
        &pool,
        &StorageRootInput {
            name: "PC Juegos D".into(),
            location_type: "pc".into(),
            path_windows: Some(r"D:\Juegos".into()),
            path_linux: None,
            notes: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(storage_roots_repo::list_all(&pool).await.unwrap().len(), 1);
    assert!(storage_roots_repo::delete_by_id(&pool, &root.id).await.unwrap());

    let tag = tags_repo::create(
        &pool,
        &TagInput {
            color: Some("purple".into()),
            name_es: "Fantasía".into(),
            name_en: Some("Fantasy".into()),
            name_jp: Some("ファンタジー".into()),
            name_romaji: Some("Fantajii".into()),
            aliases_text: Some("magia, isekai".into()),
        },
    )
    .await
    .unwrap();
    assert_eq!(tags_repo::list_active(&pool).await.unwrap().len(), 1);
    assert!(tags_repo::soft_delete(&pool, &tag.id).await.unwrap());
    assert_eq!(tags_repo::list_active(&pool).await.unwrap().len(), 0);

    settings_repo::set_setting(&pool, "ui.theme", &json!({ "mode": "dark" }))
        .await
        .unwrap();
    assert_eq!(
        settings_repo::get_setting(&pool, "ui.theme").await.unwrap(),
        Some(json!({ "mode": "dark" }))
    );
}

#[tokio::test]
async fn test_normalization_and_fts5_trigram_search() {
    assert_eq!(normalize_for_search("  Árbol   Mágico  "), "arbol magico");
    assert_eq!(normalize_for_search("Tōkyō がっこう 木"), "tokyo がっこう 木");

    let pool = init_in_memory_db().await.unwrap();
    search_repo::upsert_index_entry(
        &pool,
        &SearchIndexEntry {
            entity_type: "media_item".into(),
            entity_id: "item-arbol-1".into(),
            module: "media".into(),
            title_display: "El Árbol del Bosque (森の木)".into(),
            thumb_path: "attachments/media/thumb/1.avif".into(),
            tags_preview: r#"[{"name":"Fantasía","color":"green"}]"#.into(),
            searchable_text: "El Árbol del Bosque 森の木 がっこう fantasía".into(),
        },
    )
    .await
    .unwrap();

    for (q, module_filter) in [
        ("arbol", None),
        ("ÁRBOL", None),
        ("rbol", Some("media".to_string())),
        ("木", None),
        ("がっこう", None),
    ] {
        let hits = search_repo::quick_search_top5(
            &pool,
            &QuickSearchRequest {
                query: q.into(),
                module_filter,
                include_vault: false,
            },
        )
        .await
        .unwrap();
        assert_eq!(hits.len(), 1, "Búsqueda esperada para '{}'", q);
        assert_eq!(hits[0].entity_id, "item-arbol-1");
    }
}

#[tokio::test]
async fn test_privacy_mode_strictly_excludes_vault_items() {
    let pool = init_in_memory_db().await.unwrap();

    for (entity_type, entity_id, module, title, text) in [
        ("tech_snippet", "tech-secret-1", "tech", "Secret Docker Compose", "secret docker compose"),
        ("vault_item", "vault-secret-1", "vault", "Secret Vault Archive", "secret vault archive"),
    ] {
        search_repo::upsert_index_entry(
            &pool,
            &SearchIndexEntry {
                entity_type: entity_type.into(),
                entity_id: entity_id.into(),
                module: module.into(),
                title_display: title.into(),
                thumb_path: String::new(),
                tags_preview: "[]".into(),
                searchable_text: text.into(),
            },
        )
        .await
        .unwrap();
    }

    let quick_private = search_repo::quick_search_top5(
        &pool,
        &QuickSearchRequest {
            query: "secret".into(),
            module_filter: None,
            include_vault: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(quick_private.len(), 1);
    assert!(quick_private.iter().all(|h| h.module != "vault"));

    let quick_vault_blocked = search_repo::quick_search_top5(
        &pool,
        &QuickSearchRequest {
            query: "secret".into(),
            module_filter: Some("vault".into()),
            include_vault: false,
        },
    )
    .await
    .unwrap();
    assert!(quick_vault_blocked.is_empty());

    let page_private = search_repo::search_paginated(
        &pool,
        &PaginatedSearchRequest {
            query: "secret".into(),
            module_filter: None,
            include_vault: false,
            page: 1,
            page_size: 10,
        },
    )
    .await
    .unwrap();
    assert_eq!(page_private.total, 1);

    let page_full = search_repo::search_paginated(
        &pool,
        &PaginatedSearchRequest {
            query: "secret".into(),
            module_filter: None,
            include_vault: true,
            page: 1,
            page_size: 10,
        },
    )
    .await
    .unwrap();
    assert_eq!(page_full.total, 2);
}

#[tokio::test]
async fn test_import_legacy_v1_9_8_json() {
    let pool = init_in_memory_db().await.unwrap();
    let sample_json = r#"{
        "tags": [
            {"id":"t1","name":"Ciencia Ficción","color":"cyan"},
            {"id":"t2","name":"RPG","color":"purple"}
        ],
        "titles": [
            {
                "name":"Rust","type":"technical",
                "categories":[{"name":"Backend","color":"orange","subtitles":[
                    {"id":"sub-1","name":"SQLx","isPrimary":true,"snippets":[
                        {"title":"Pool SQLite WAL","description":"Configuración óptima en modo WAL","favorite":true,
                         "blocks":[{"type":"code","title":"Init","language":"rust","content":"SqliteJournalMode::Wal"},
                                   {"type":"text","title":"Nota","content":"Habilitar claves foráneas"}]}
                    ]},
                    {"id":"sub-2","name":"Migraciones","isPrimary":false,"linkedSubtitles":["sub-1"],"snippets":[
                        {"title":"Ejecutar migraciones","blocks":[{"type":"code","language":"rust","content":"sqlx::migrate!().run(&pool).await"}]}
                    ]}
                ]}]
            },
            {
                "name":"Anime y Juegos","type":"media",
                "collections":[{"name":"Favoritos","cards":[
                    {"subtype":"episodic","title":"Steins;Gate","altTitle":"シュタインズ・ゲート","status":"Completado","year":2011,
                     "studio":"White Fox","seasons":1,"episodes":24,"synopsis":"Viajes en el tiempo desde Akihabara",
                     "tags":["t1"],"links":[{"label":"MAL","url":"https://myanimelist.net"}],"customFields":[{"key":"Score","value":"10/10"}]},
                    {"subtype":"game","title":"Chrono Trigger","status":"Jugando","year":1995,"developer":"Square","platform":"SNES","tags":["t1","t2"]}
                ]}]
            }
        ]
    }"#;

    let summary = import_legacy_v1_str(&pool, None, sample_json, None, true)
        .await
        .expect("legacy v1 import failed");
    assert_eq!(summary.tags_imported, 2);
    assert_eq!(summary.tech_snippets_imported, 2);
    assert_eq!(summary.media_items_imported, 2);

    let (link_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM tech_subtitle_links")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(link_count, 1);

    let tech_hits = search_repo::quick_search_top5(
        &pool,
        &QuickSearchRequest {
            query: "configuracion wal".into(),
            module_filter: Some("tech".into()),
            include_vault: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(tech_hits.len(), 1);
    assert_eq!(tech_hits[0].title_display, "Pool SQLite WAL");

    let media_hits = search_repo::quick_search_top5(
        &pool,
        &QuickSearchRequest {
            query: "ficcion".into(),
            module_filter: Some("media".into()),
            include_vault: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(media_hits.len(), 2);
}

#[tokio::test]
async fn test_avif_passthrough_import_and_replace_without_duplicates() {
    let pool = init_in_memory_db().await.unwrap();

    // Seed a storage root and vault item to ensure replace_existing_legacy never touches Vault/Roots
    storage_roots_repo::create(
        &pool,
        &StorageRootInput {
            name: "NAS".into(),
            location_type: "server".into(),
            path_windows: None,
            path_linux: Some("/mnt/nas".into()),
            notes: None,
        },
    )
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO vault_items (id, title, created_at, updated_at) VALUES ('v-keep', 'Keep Vault', '2026-01-01', '2026-01-01')",
    )
    .execute(&pool)
    .await
    .unwrap();

    // Build a temporary legacy directory with a valid minimal AVIF header (ftypavif + ispe 1280x720)
    // and a distinct sibling thumbnail in attachments/media/thumb/
    let unique = format!(
        "kiroku_test_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let temp_root = std::env::temp_dir().join(unique);
    let legacy_att_dir = temp_root.join("legacy").join("attachments");
    let legacy_media_dir = legacy_att_dir.join("media");
    let legacy_thumb_dir = legacy_media_dir.join("thumb");
    let target_data_dir = temp_root.join("kiroku_data");
    fs::create_dir_all(&legacy_thumb_dir).unwrap();
    fs::create_dir_all(&target_data_dir).unwrap();

    // Minimal AVIF payload: ftyp box (20 bytes) + ispe box (20 bytes, 1280x720)
    let mut fake_avif_hd = Vec::new();
    fake_avif_hd.extend_from_slice(&20u32.to_be_bytes());
    fake_avif_hd.extend_from_slice(b"ftypavif");
    fake_avif_hd.extend_from_slice(&0u32.to_be_bytes());
    fake_avif_hd.extend_from_slice(b"mif1");
    fake_avif_hd.extend_from_slice(&20u32.to_be_bytes());
    fake_avif_hd.extend_from_slice(b"ispe");
    fake_avif_hd.extend_from_slice(&0u32.to_be_bytes());
    fake_avif_hd.extend_from_slice(&1280u32.to_be_bytes());
    fake_avif_hd.extend_from_slice(&720u32.to_be_bytes());

    let mut fake_avif_thumb = Vec::new();
    fake_avif_thumb.extend_from_slice(&20u32.to_be_bytes());
    fake_avif_thumb.extend_from_slice(b"ftypavif");
    fake_avif_thumb.extend_from_slice(&0u32.to_be_bytes());
    fake_avif_thumb.extend_from_slice(b"avis");
    fake_avif_thumb.extend_from_slice(b"THUMB_MARKER");

    fs::write(legacy_media_dir.join("poster_1.avif"), &fake_avif_hd).unwrap();
    fs::write(legacy_thumb_dir.join("poster_1_thumb.avif"), &fake_avif_thumb).unwrap();

    let legacy_json = r#"{
        "tags": [{"id":"tg1","name":"Anime","color":"blue"}],
        "titles": [
            {
                "name": "Dev",
                "type": "technical",
                "categories": [{"name":"CLI","subtitles":[{"name":"Git","snippets":[{"title":"Status","code":"git status"}]}]}]
            },
            {
                "name": "Anime",
                "type": "media",
                "collections": [{"name":"Películas","cards":[
                    {"subtype":"episodic","title":"Akira","coverImage":"attachments/media/poster_1.avif","tags":["tg1"]}
                ]}]
            }
        ]
    }"#;

    // Pass attachments_dir ending in `attachments` while JSON starts with `attachments/`
    let first = import_legacy_v1_str_into_dir(
        &pool,
        Some(&target_data_dir),
        legacy_json,
        Some(&legacy_att_dir),
        None,
        true,
    )
    .await
    .expect("first import failed");

    assert_eq!(first.images_linked, 1);
    assert!(first.warnings.is_empty(), "Warnings inesperados: {:?}", first.warnings);

    // Verify stored AVIF + copied sibling thumb on disk and dimensions extracted from ispe
    let (att_rel, att_thumb, width, height): (String, String, Option<i64>, Option<i64>) =
        sqlx::query_as("SELECT relative_path, thumb_path, width, height FROM attachments LIMIT 1")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(width, Some(1280));
    assert_eq!(height, Some(720));
    let copied_thumb = fs::read(target_data_dir.join(&att_thumb)).unwrap();
    assert_eq!(copied_thumb, fake_avif_thumb);
    assert!(target_data_dir.join(&att_rel).is_file());

    // Re-import with replace_existing_legacy = true -> zero duplicates, Vault & Roots preserved
    let second = import_legacy_v1_str_into_dir(
        &pool,
        Some(&target_data_dir),
        legacy_json,
        Some(&legacy_att_dir),
        None,
        true,
    )
    .await
    .expect("second import failed");
    assert_eq!(second.tags_imported, 0);
    assert_eq!(second.tech_snippets_imported, 1);
    assert_eq!(second.media_items_imported, 1);
    assert_eq!(second.images_linked, 1);

    let (snip_cnt,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM tech_snippets")
        .fetch_one(&pool)
        .await
        .unwrap();
    let (media_cnt,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM media_items")
        .fetch_one(&pool)
        .await
        .unwrap();
    let (vault_cnt,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM vault_items")
        .fetch_one(&pool)
        .await
        .unwrap();
    let (root_cnt,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM storage_roots")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(snip_cnt, 1);
    assert_eq!(media_cnt, 1);
    assert_eq!(vault_cnt, 1);
    assert_eq!(root_cnt, 1);

    let _ = fs::remove_dir_all(&temp_root);
}
