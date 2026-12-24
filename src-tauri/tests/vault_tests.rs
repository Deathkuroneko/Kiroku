use kiroku_lib::application::vault_service;
use kiroku_lib::domain::core::{StorageRootInput, TagInput};
use kiroku_lib::domain::media::{CustomField, ExternalLink};
use kiroku_lib::domain::search::QuickSearchRequest;
use kiroku_lib::domain::vault::{VaultItemInput, VaultListQuery};
use kiroku_lib::infrastructure::db::init_in_memory_db;
use kiroku_lib::infrastructure::repositories::{search_repo, storage_roots_repo, tags_repo};

fn base_input(title: &str) -> VaultItemInput {
    VaultItemInput {
        title: title.into(),
        alt_title_en: None,
        alt_title_jp: None,
        alt_title_romaji: None,
        aliases_text: None,
        status: "pending".into(),
        version_label: Some("v1.0".into()),
        rating: Some(9),
        description: None,
        notes: None,
        attachment_id: None,
        execution_type: "portable".into(),
        storage_status: "server".into(),
        storage_root_id: None,
        relative_folder: None,
        file_name: None,
        file_ext: None,
        file_size_bytes: None,
        links: vec![ExternalLink {
            label: "Sitio".into(),
            url: "https://example.com".into(),
        }],
        custom_fields: vec![CustomField {
            key: "Motor".into(),
            value: "RPG Maker".into(),
        }],
        tag_ids: Vec::new(),
    }
}

fn base_query() -> VaultListQuery {
    VaultListQuery {
        search: None,
        status: None,
        execution_type: None,
        storage_status: None,
        storage_root_id: None,
        file_ext: None,
        tag_ids: Vec::new(),
        sort_by: "updated_desc".into(),
        page: 1,
        page_size: 20,
    }
}

#[tokio::test]
async fn test_vault_crud_multilingual_tags_and_filename_search() {
    let pool = init_in_memory_db().await.unwrap();

    let root = storage_roots_repo::create(
        &pool,
        &StorageRootInput {
            name: "NAS Casa".into(),
            location_type: "server".into(),
            path_windows: Some(r"\\NAS\Vault".into()),
            path_linux: Some("/mnt/nas/vault".into()),
            notes: None,
        },
    )
    .await
    .unwrap();

    let tag = tags_repo::create(
        &pool,
        &TagInput {
            color: Some("purple".into()),
            name_es: "Fantasía Oscura".into(),
            name_en: Some("Dark Fantasy".into()),
            name_jp: Some("ダークファンタジー".into()),
            name_romaji: Some("Daaku Fantajii".into()),
            aliases_text: Some("gótico".into()),
        },
    )
    .await
    .unwrap();

    let mut input = base_input("Crónica del Bosque");
    input.alt_title_en = Some("Forest Chronicle".into());
    input.alt_title_jp = Some("森の年代記".into());
    input.alt_title_romaji = Some("Mori no Nendaiki".into());
    input.storage_root_id = Some(root.id.clone());
    input.relative_folder = Some("2026".into());
    input.file_name = Some("ForestChronicle_v1.4.2.rar".into());
    input.file_ext = Some("RAR".into());
    input.file_size_bytes = Some(1_500_000_000);
    input.tag_ids = vec![tag.id.clone()];

    let created = vault_service::save_item(&pool, None, &input).await.unwrap();
    assert_eq!(created.file_ext.as_deref(), Some(".rar"));
    assert_eq!(created.storage_root_name.as_deref(), Some("NAS Casa"));
    assert_eq!(created.tag_ids, vec![tag.id.clone()]);

    // Search via ES (without accent), EN, JP, Romaji, multilingual tag alias, and filename
    for term in [
        "cronica",
        "chronicle",
        "森",
        "nendaiki",
        "ダーク",
        "gotico",
        "v1.4.2.rar",
    ] {
        let mut q = base_query();
        q.search = Some(term.into());
        let page = vault_service::list_paginated(&pool, &q).await.unwrap();
        assert_eq!(page.total, 1, "Debe encontrar Vault item para '{}'", term);
        assert_eq!(page.items[0].id, created.id);
    }

    // Filter by tag + extension
    let mut fq = base_query();
    fq.tag_ids = vec![tag.id.clone()];
    fq.file_ext = Some(".rar".into());
    assert_eq!(vault_service::list_paginated(&pool, &fq).await.unwrap().total, 1);
    assert_eq!(vault_service::list_extensions(&pool).await.unwrap(), vec![".rar"]);

    // Update tag and verify reindex propagates new alias
    tags_repo::update(
        &pool,
        &tag.id,
        &TagInput {
            color: Some("cyan".into()),
            name_es: "Fantasía Oscura".into(),
            name_en: Some("Grimdark".into()),
            name_jp: None,
            name_romaji: None,
            aliases_text: None,
        },
    )
    .await
    .unwrap();
    vault_service::reindex_vault_items_for_tag(&pool, &tag.id)
        .await
        .unwrap();

    let mut q_updated = base_query();
    q_updated.search = Some("grimdark".into());
    assert_eq!(
        vault_service::list_paginated(&pool, &q_updated)
            .await
            .unwrap()
            .total,
        1
    );
}

#[tokio::test]
async fn test_vault_duplicate_detection() {
    let pool = init_in_memory_db().await.unwrap();

    let first = vault_service::save_item(&pool, None, &base_input("Starlight Odyssey"))
        .await
        .unwrap();

    let found = vault_service::check_duplicates(&pool, "Starlight", None)
        .await
        .unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, first.id);

    // Excluding own ID when editing returns empty
    let excluded = vault_service::check_duplicates(&pool, "Starlight", Some(&first.id))
        .await
        .unwrap();
    assert!(excluded.is_empty());
}

#[tokio::test]
async fn test_vault_trash_soft_delete_restore_and_hard_delete() {
    let pool = init_in_memory_db().await.unwrap();

    let item = vault_service::save_item(&pool, None, &base_input("Nebula Archive"))
        .await
        .unwrap();

    // Soft delete removes from active list & search_index
    assert!(vault_service::soft_delete(&pool, &item.id).await.unwrap());
    assert_eq!(vault_service::list_paginated(&pool, &base_query()).await.unwrap().total, 0);
    assert_eq!(vault_service::list_trash(&pool).await.unwrap().len(), 1);

    let hits_while_trashed = search_repo::quick_search_top5(
        &pool,
        &QuickSearchRequest {
            query: "nebula".into(),
            module_filter: Some("vault".into()),
            include_vault: true,
        },
    )
    .await
    .unwrap();
    assert!(hits_while_trashed.is_empty());

    // Restore brings it back to active list & reindexes in search_index
    let restored = vault_service::restore_from_trash(&pool, &item.id)
        .await
        .unwrap();
    assert!(restored.is_some());
    assert_eq!(vault_service::list_paginated(&pool, &base_query()).await.unwrap().total, 1);

    let hits_after_restore = search_repo::quick_search_top5(
        &pool,
        &QuickSearchRequest {
            query: "nebula".into(),
            module_filter: Some("vault".into()),
            include_vault: true,
        },
    )
    .await
    .unwrap();
    assert_eq!(hits_after_restore.len(), 1);

    // Hard delete removes permanently
    assert!(vault_service::hard_delete(&pool, &item.id).await.unwrap());
    assert!(vault_service::get_by_id(&pool, &item.id).await.unwrap().is_none());
}

#[tokio::test]
async fn test_vault_privacy_isolation_in_global_search() {
    let pool = init_in_memory_db().await.unwrap();
    let item = vault_service::save_item(&pool, None, &base_input("Privado Exclusivo"))
        .await
        .unwrap();

    let blocked = search_repo::quick_search_top5(
        &pool,
        &QuickSearchRequest {
            query: "privado".into(),
            module_filter: None,
            include_vault: false,
        },
    )
    .await
    .unwrap();
    assert!(blocked.is_empty());

    let allowed = search_repo::quick_search_top5(
        &pool,
        &QuickSearchRequest {
            query: "privado".into(),
            module_filter: None,
            include_vault: true,
        },
    )
    .await
    .unwrap();
    assert_eq!(allowed.len(), 1);
    assert_eq!(allowed[0].entity_id, item.id);
}

#[test]
fn test_format_windows_select_arg_spaces_and_mixed_slashes() {
    use kiroku_lib::infrastructure::os_utils::format_windows_select_arg;

    let arg = format_windows_select_arg(r"\\?\D:/Mis Juegos/Carpeta Con Espacios\Juego v1.4.rar");
    assert_eq!(
        arg,
        r#"/select,"D:\Mis Juegos\Carpeta Con Espacios\Juego v1.4.rar""#
    );

    let simple = format_windows_select_arg("C:/Users/Test User/Desktop/archivo final.zip");
    assert_eq!(
        simple,
        r#"/select,"C:\Users\Test User\Desktop\archivo final.zip""#
    );
}
