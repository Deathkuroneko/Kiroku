use serde_json::json;

use kiroku_lib::application::media_service;
use kiroku_lib::domain::core::TagInput;
use kiroku_lib::domain::media::{
    CustomField, ExternalLink, MediaCollectionInput, MediaItemInput, MediaListQuery,
    MediaTitleInput,
};
use kiroku_lib::domain::search::QuickSearchRequest;
use kiroku_lib::infrastructure::db::init_in_memory_db;
use kiroku_lib::infrastructure::repositories::{search_repo, tags_repo};

fn base_query() -> MediaListQuery {
    MediaListQuery {
        title_id: None,
        collection_id: None,
        search: None,
        subtype: None,
        status: None,
        tag_ids: Vec::new(),
        sort_by: "position_asc".into(),
        page: 1,
        page_size: 20,
    }
}

fn base_item(collection_id: &str, subtype: &str, title: &str) -> MediaItemInput {
    MediaItemInput {
        collection_id: Some(collection_id.into()),
        title_id: None,
        subtype: subtype.into(),
        title: title.into(),
        alt_title_en: None,
        alt_title_jp: None,
        alt_title_romaji: None,
        status: "none".into(),
        release_year: Some(2024),
        synopsis: None,
        notes: None,
        attachment_id: None,
        metadata: json!({}),
        links: vec![ExternalLink {
            label: "Sitio".into(),
            url: "https://example.com".into(),
        }],
        custom_fields: vec![CustomField {
            key: "Edición".into(),
            value: "Definitiva".into(),
        }],
        tag_ids: Vec::new(),
    }
}

#[tokio::test]
async fn test_media_tree_crud_and_exact_counts() {
    let pool = init_in_memory_db().await.unwrap();

    let anime = media_service::save_title(&pool, None, &MediaTitleInput { name: "Anime".into() })
        .await
        .unwrap();
    let games = media_service::save_title(&pool, None, &MediaTitleInput { name: "Juegos".into() })
        .await
        .unwrap();

    let col_mono = media_service::save_collection(
        &pool,
        None,
        &MediaCollectionInput {
            title_id: anime.id.clone(),
            name: "Monogatari".into(),
        },
    )
    .await
    .unwrap();
    let col_rpg = media_service::save_collection(
        &pool,
        None,
        &MediaCollectionInput {
            title_id: games.id.clone(),
            name: "JRPG".into(),
        },
    )
    .await
    .unwrap();

    media_service::save_item(&pool, None, &base_item(&col_mono.id, "episodic", "Bakemonogatari"))
        .await
        .unwrap();
    media_service::save_item(&pool, None, &base_item(&col_mono.id, "episodic", "Kizumonogatari"))
        .await
        .unwrap();
    media_service::save_item(&pool, None, &base_item(&col_rpg.id, "game", "Chrono Trigger"))
        .await
        .unwrap();

    // Reorder titles: Juegos before Anime
    media_service::reorder_titles(&pool, &[games.id.clone(), anime.id.clone()])
        .await
        .unwrap();

    let tree = media_service::get_tree(&pool).await.unwrap();
    assert_eq!(tree.len(), 2);
    assert_eq!(tree[0].name, "Juegos");
    assert_eq!(tree[0].item_count, 1);
    assert_eq!(tree[1].name, "Anime");
    assert_eq!(tree[1].item_count, 2);
    assert_eq!(tree[1].collections[0].item_count, 2);
}

#[tokio::test]
async fn test_media_items_subtypes_move_and_multilingual_search() {
    let pool = init_in_memory_db().await.unwrap();

    let title = media_service::save_title(&pool, None, &MediaTitleInput { name: "Biblioteca".into() })
        .await
        .unwrap();
    let col_a = media_service::save_collection(
        &pool,
        None,
        &MediaCollectionInput {
            title_id: title.id.clone(),
            name: "Colección A".into(),
        },
    )
    .await
    .unwrap();
    let col_b = media_service::save_collection(
        &pool,
        None,
        &MediaCollectionInput {
            title_id: title.id.clone(),
            name: "Colección B".into(),
        },
    )
    .await
    .unwrap();

    let tag = tags_repo::create(
        &pool,
        &TagInput {
            color: Some("cyan".into()),
            name_es: "Viaje Temporal".into(),
            name_en: Some("Time Travel".into()),
            name_jp: Some("タイムリープ".into()),
            name_romaji: Some("Taimu Riipu".into()),
            aliases_text: Some("paradoja".into()),
        },
    )
    .await
    .unwrap();

    let mut ep = base_item(&col_a.id, "episodic", "Puerta del Tiempo");
    ep.alt_title_en = Some("Steins Gate".into());
    ep.alt_title_jp = Some("シュタインズ・ゲート".into());
    ep.alt_title_romaji = Some("Shutainzu Geeto".into());
    ep.status = "watching".into();
    ep.metadata = json!({ "studio": "White Fox", "seasons": 1, "episodes": 24 });
    ep.tag_ids = vec![tag.id.clone()];
    let saved_ep = media_service::save_item(&pool, None, &ep).await.unwrap();

    let mut game = base_item(&col_a.id, "game", "Elden Ring");
    game.status = "playing".into();
    game.metadata = json!({ "developer": "FromSoftware", "platform": "PC", "hours_played": 120 });
    media_service::save_item(&pool, None, &game).await.unwrap();

    let mut general = base_item(&col_a.id, "general", "Clean Architecture");
    general.metadata = json!({ "author": "Robert C. Martin" });
    media_service::save_item(&pool, None, &general).await.unwrap();

    // Move episodic item from col_a to col_b
    let mut moved_input = ep.clone();
    moved_input.collection_id = Some(col_b.id.clone());
    moved_input.title_id = None;
    let moved = media_service::save_item(&pool, Some(&saved_ep.id), &moved_input)
        .await
        .unwrap();
    assert_eq!(moved.collection_id, col_b.id);
    assert_eq!(moved.collection_name, "Colección B");

    // Search via JP, EN, Romaji, studio metadata, and multilingual tag
    for term in ["シュタインズ", "steins", "shutainzu", "white fox", "taimu", "paradoja"] {
        let mut q = base_query();
        q.search = Some(term.into());
        let res = media_service::list_items(&pool, &q).await.unwrap();
        assert_eq!(res.total, 1, "Debe encontrar ficha Media para '{}'", term);
        assert_eq!(res.items[0].id, saved_ep.id);
    }

    // Filter by status = playing finds Elden Ring
    let mut q_game = base_query();
    q_game.status = Some("playing".into());
    let res_game = media_service::list_items(&pool, &q_game).await.unwrap();
    assert_eq!(res_game.total, 1);
    assert_eq!(res_game.items[0].title, "Elden Ring");
}

#[tokio::test]
async fn test_media_trash_restore_and_tag_reindex() {
    let pool = init_in_memory_db().await.unwrap();

    let title = media_service::save_title(&pool, None, &MediaTitleInput { name: "Series".into() })
        .await
        .unwrap();
    let col = media_service::save_collection(
        &pool,
        None,
        &MediaCollectionInput {
            title_id: title.id.clone(),
            name: "Sci-Fi".into(),
        },
    )
    .await
    .unwrap();
    let tag = tags_repo::create(
        &pool,
        &TagInput {
            color: Some("green".into()),
            name_es: "Distopía".into(),
            name_en: Some("Dystopia".into()),
            name_jp: None,
            name_romaji: None,
            aliases_text: None,
        },
    )
    .await
    .unwrap();

    let mut input = base_item(&col.id, "episodic", "Psycho-Pass");
    input.tag_ids = vec![tag.id.clone()];
    let item = media_service::save_item(&pool, None, &input).await.unwrap();

    // Soft delete removes from list & search_index
    assert!(media_service::soft_delete_item(&pool, &item.id).await.unwrap());
    assert_eq!(media_service::list_items(&pool, &base_query()).await.unwrap().total, 0);
    assert_eq!(media_service::list_trash(&pool).await.unwrap().len(), 1);

    let hits_trashed = search_repo::quick_search_top5(
        &pool,
        &QuickSearchRequest {
            query: "psycho".into(),
            module_filter: Some("media".into()),
            include_vault: false,
        },
    )
    .await
    .unwrap();
    assert!(hits_trashed.is_empty());

    // Restore brings it back and reindexes
    let restored = media_service::restore_item(&pool, &item.id, None).await.unwrap();
    assert!(restored.is_some());
    assert_eq!(media_service::list_items(&pool, &base_query()).await.unwrap().total, 1);

    let hits_restored = search_repo::quick_search_top5(
        &pool,
        &QuickSearchRequest {
            query: "psycho".into(),
            module_filter: Some("media".into()),
            include_vault: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(hits_restored.len(), 1);

    // Update global tag and trigger reindex_media_items_for_tag
    tags_repo::update(
        &pool,
        &tag.id,
        &TagInput {
            color: Some("orange".into()),
            name_es: "Distopía".into(),
            name_en: Some("Cyberpunk Noir".into()),
            name_jp: None,
            name_romaji: None,
            aliases_text: None,
        },
    )
    .await
    .unwrap();
    media_service::reindex_media_items_for_tag(&pool, &tag.id)
        .await
        .unwrap();

    let hits_tag_updated = search_repo::quick_search_top5(
        &pool,
        &QuickSearchRequest {
            query: "cyberpunk noir".into(),
            module_filter: Some("media".into()),
            include_vault: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(hits_tag_updated.len(), 1);
    assert_eq!(hits_tag_updated[0].entity_id, item.id);
}
