use kiroku_lib::application::tech_service;
use kiroku_lib::domain::core::AttachmentUpsertInput;
use kiroku_lib::domain::search::QuickSearchRequest;
use kiroku_lib::domain::tech::{
    TechCategoryInput, TechListQuery, TechSnippetBlockInput, TechSnippetInput, TechSubtitleInput,
    TechTitleInput,
};
use kiroku_lib::infrastructure::db::init_in_memory_db;
use kiroku_lib::infrastructure::repositories::{attachments_repo, search_repo};

fn base_query() -> TechListQuery {
    TechListQuery {
        title_id: None,
        category_id: None,
        subtitle_id: None,
        search: None,
        only_favorites: false,
        sort_by: "position_asc".into(),
        page: 1,
        page_size: 20,
    }
}

#[tokio::test]
async fn test_tech_four_level_tree_and_exact_counts() {
    let pool = init_in_memory_db().await.unwrap();

    let rust = tech_service::save_title(&pool, None, &TechTitleInput { name: "Rust".into() })
        .await
        .unwrap();
    let docker = tech_service::save_title(&pool, None, &TechTitleInput { name: "Docker".into() })
        .await
        .unwrap();

    let cat_db = tech_service::save_category(
        &pool,
        None,
        &TechCategoryInput {
            title_id: rust.id.clone(),
            name: "Base de Datos".into(),
            color: Some("orange".into()),
        },
    )
    .await
    .unwrap();
    let sub_sqlx = tech_service::save_subtitle(
        &pool,
        None,
        &TechSubtitleInput {
            category_id: cat_db.id.clone(),
            name: "SQLx".into(),
            is_primary: true,
            linked_primary_ids: Vec::new(),
        },
    )
    .await
    .unwrap();

    tech_service::save_snippet(
        &pool,
        None,
        &TechSnippetInput {
            subtitle_id: Some(sub_sqlx.id.clone()),
            category_id: None,
            title_id: None,
            title: "Pool SQLite".into(),
            description: Some("Inicialización en modo WAL".into()),
            is_favorite: true,
            attachment_id: None,
            blocks: vec![
                TechSnippetBlockInput {
                    id: None,
                    block_type: "code".into(),
                    title: Some("Connect".into()),
                    language: Some("rust".into()),
                    content: "SqliteJournalMode::Wal".into(),
                    is_collapsed: false,
                    position: 0,
                },
                TechSnippetBlockInput {
                    id: None,
                    block_type: "text".into(),
                    title: Some("Notas".into()),
                    language: None,
                    content: "Activar foreign_keys".into(),
                    is_collapsed: false,
                    position: 1,
                },
            ],
        },
    )
    .await
    .unwrap();

    tech_service::reorder_titles(&pool, &[docker.id.clone(), rust.id.clone()])
        .await
        .unwrap();

    let tree = tech_service::get_tree(&pool).await.unwrap();
    assert_eq!(tree.len(), 2);
    assert_eq!(tree[0].name, "Docker");
    assert_eq!(tree[0].snippet_count, 0);
    assert_eq!(tree[1].name, "Rust");
    assert_eq!(tree[1].snippet_count, 1);
    assert_eq!(tree[1].categories[0].snippet_count, 1);
    assert_eq!(tree[1].categories[0].subtitles[0].snippet_count, 1);
}

#[tokio::test]
async fn test_tech_subtitle_cross_associations() {
    let pool = init_in_memory_db().await.unwrap();

    let t1 = tech_service::save_title(&pool, None, &TechTitleInput { name: "Backend".into() })
        .await
        .unwrap();
    let t2 = tech_service::save_title(&pool, None, &TechTitleInput { name: "DevOps".into() })
        .await
        .unwrap();

    let c1 = tech_service::save_category(
        &pool,
        None,
        &TechCategoryInput {
            title_id: t1.id.clone(),
            name: "API".into(),
            color: Some("blue".into()),
        },
    )
    .await
    .unwrap();
    let c2 = tech_service::save_category(
        &pool,
        None,
        &TechCategoryInput {
            title_id: t2.id.clone(),
            name: "Contenedores".into(),
            color: Some("cyan".into()),
        },
    )
    .await
    .unwrap();

    let prim1 = tech_service::save_subtitle(
        &pool,
        None,
        &TechSubtitleInput {
            category_id: c1.id.clone(),
            name: "Autenticación".into(),
            is_primary: true,
            linked_primary_ids: Vec::new(),
        },
    )
    .await
    .unwrap();
    let prim2 = tech_service::save_subtitle(
        &pool,
        None,
        &TechSubtitleInput {
            category_id: c2.id.clone(),
            name: "Nginx Proxy".into(),
            is_primary: true,
            linked_primary_ids: Vec::new(),
        },
    )
    .await
    .unwrap();

    let secondary = tech_service::save_subtitle(
        &pool,
        None,
        &TechSubtitleInput {
            category_id: c2.id.clone(),
            name: "Despliegue JWT".into(),
            is_primary: false,
            linked_primary_ids: vec![prim1.id.clone(), prim2.id.clone()],
        },
    )
    .await
    .unwrap();

    let sec_assocs = tech_service::get_subtitle_associations(&pool, &secondary.id)
        .await
        .unwrap();
    assert_eq!(sec_assocs.len(), 2);

    let prim1_assocs = tech_service::get_subtitle_associations(&pool, &prim1.id)
        .await
        .unwrap();
    assert_eq!(prim1_assocs.len(), 1);
    assert_eq!(prim1_assocs[0].id, secondary.id);
}

#[tokio::test]
async fn test_tech_code_search_favorites_and_block_collapse() {
    let pool = init_in_memory_db().await.unwrap();

    let title = tech_service::save_title(&pool, None, &TechTitleInput { name: "Linux".into() })
        .await
        .unwrap();
    let cat = tech_service::save_category(
        &pool,
        None,
        &TechCategoryInput {
            title_id: title.id.clone(),
            name: "Red".into(),
            color: Some("green".into()),
        },
    )
    .await
    .unwrap();
    let sub = tech_service::save_subtitle(
        &pool,
        None,
        &TechSubtitleInput {
            category_id: cat.id.clone(),
            name: "Puertos".into(),
            is_primary: true,
            linked_primary_ids: Vec::new(),
        },
    )
    .await
    .unwrap();

    let snip = tech_service::save_snippet(
        &pool,
        None,
        &TechSnippetInput {
            subtitle_id: Some(sub.id.clone()),
            category_id: None,
            title_id: None,
            title: "Inspeccionar sockets".into(),
            description: None,
            is_favorite: false,
            attachment_id: None,
            blocks: vec![TechSnippetBlockInput {
                id: None,
                block_type: "code".into(),
                title: Some("ss".into()),
                language: Some("bash".into()),
                content: "ss -tulnp | grep 5432".into(),
                is_collapsed: false,
                position: 0,
            }],
        },
    )
    .await
    .unwrap();

    // Search by content inside the code block
    let mut q = base_query();
    q.search = Some("tulnp".into());
    let found = tech_service::list_snippets(&pool, &q).await.unwrap();
    assert_eq!(found.total, 1);
    assert_eq!(found.items[0].blocks.len(), 1);

    // Toggle favorite and test only_favorites filter
    let mut fav_q = base_query();
    fav_q.only_favorites = true;
    assert_eq!(tech_service::list_snippets(&pool, &fav_q).await.unwrap().total, 0);

    assert!(tech_service::toggle_favorite(&pool, &snip.id).await.unwrap());
    assert_eq!(tech_service::list_snippets(&pool, &fav_q).await.unwrap().total, 1);

    // Toggle block collapsed persists in DB
    let block_id = &snip.blocks[0].id;
    assert!(tech_service::toggle_block_collapsed(&pool, block_id).await.unwrap());
    let reloaded = tech_service::get_snippet(&pool, &snip.id)
        .await
        .unwrap()
        .unwrap();
    assert!(reloaded.blocks[0].is_collapsed);
}

#[tokio::test]
async fn test_tech_trash_restore_and_gallery() {
    let pool = init_in_memory_db().await.unwrap();

    let att = attachments_repo::upsert_by_hash(
        &pool,
        &AttachmentUpsertInput {
            sha256_hash: "techgalleryhash123".into(),
            category: "tech".into(),
            relative_path: "attachments/tech/techgalleryhash123.avif".into(),
            thumb_path: "attachments/tech/thumb/techgalleryhash123_thumb.avif".into(),
            width: Some(1280),
            height: Some(720),
            size_bytes: Some(25000),
        },
    )
    .await
    .unwrap();

    let title = tech_service::save_title(&pool, None, &TechTitleInput { name: "Arquitectura".into() })
        .await
        .unwrap();
    let cat = tech_service::save_category(
        &pool,
        None,
        &TechCategoryInput {
            title_id: title.id.clone(),
            name: "Diagramas".into(),
            color: Some("purple".into()),
        },
    )
    .await
    .unwrap();
    let sub = tech_service::save_subtitle(
        &pool,
        None,
        &TechSubtitleInput {
            category_id: cat.id.clone(),
            name: "Capas".into(),
            is_primary: true,
            linked_primary_ids: Vec::new(),
        },
    )
    .await
    .unwrap();

    let snip = tech_service::save_snippet(
        &pool,
        None,
        &TechSnippetInput {
            subtitle_id: Some(sub.id.clone()),
            category_id: None,
            title_id: None,
            title: "Hexagonal Diagram".into(),
            description: Some("Diagrama de puertos y adaptadores".into()),
            is_favorite: false,
            attachment_id: Some(att.id.clone()),
            blocks: Vec::new(),
        },
    )
    .await
    .unwrap();

    // Gallery returns the snippet with image
    let gallery = tech_service::list_gallery(&pool).await.unwrap();
    assert_eq!(gallery.len(), 1);
    assert_eq!(gallery[0].snippet_id, snip.id);

    // Soft delete removes from gallery, active list, and search_index
    assert!(tech_service::soft_delete_snippet(&pool, &snip.id).await.unwrap());
    assert!(tech_service::list_gallery(&pool).await.unwrap().is_empty());
    assert_eq!(tech_service::list_trash(&pool).await.unwrap().len(), 1);

    let hits_trashed = search_repo::quick_search_top5(
        &pool,
        &QuickSearchRequest {
            query: "hexagonal".into(),
            module_filter: Some("tech".into()),
            include_vault: false,
        },
    )
    .await
    .unwrap();
    assert!(hits_trashed.is_empty());

    // Restore brings back to gallery and reindexes in search_index
    let restored = tech_service::restore_snippet(&pool, &snip.id).await.unwrap();
    assert!(restored.is_some());
    assert_eq!(tech_service::list_gallery(&pool).await.unwrap().len(), 1);

    let hits_restored = search_repo::quick_search_top5(
        &pool,
        &QuickSearchRequest {
            query: "hexagonal".into(),
            module_filter: Some("tech".into()),
            include_vault: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(hits_restored.len(), 1);
}
