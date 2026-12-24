use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;

use kiroku_lib::application::{attachment_cleanup, media_service, tech_service, vault_service};
use kiroku_lib::domain::common::new_id;
use kiroku_lib::domain::core::AttachmentUpsertInput;
use kiroku_lib::domain::media::{MediaItemInput, MediaTitleInput};
use kiroku_lib::domain::search::QuickSearchRequest;
use kiroku_lib::domain::tech::{TechCategoryInput, TechSnippetInput, TechTitleInput};
use kiroku_lib::domain::vault::VaultItemInput;
use kiroku_lib::infrastructure::db::init_in_memory_db;
use kiroku_lib::infrastructure::repositories::{attachments_repo, search_repo};

struct TempDataDir(PathBuf);

impl TempDataDir {
    fn new(prefix: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "kiroku_test_{}_{}_{}",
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

impl Drop for TempDataDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn write_fake_attachment_files(data_dir: &Path, category: &str, hash: &str) -> (String, String) {
    let rel = format!("attachments/{}/{}.avif", category, hash);
    let thumb = format!("attachments/{}/thumb/{}_thumb.avif", category, hash);
    fs::write(data_dir.join(&rel), b"fake-avif-full-content-1234567890").unwrap();
    fs::write(data_dir.join(&thumb), b"fake-avif-thumb-12345").unwrap();
    (rel, thumb)
}

#[tokio::test]
async fn test_orphan_cleanup_protects_trash_and_cleans_on_replace_and_hard_delete() {
    let pool = init_in_memory_db().await.unwrap();
    let temp = TempDataDir::new("orphan_cleanup");

    let (rel_a, thumb_a) = write_fake_attachment_files(temp.path(), "tech", "hash_alpha");
    let (rel_b, thumb_b) = write_fake_attachment_files(temp.path(), "tech", "hash_beta");
    // Extra dangling physical file not tracked in SQLite
    let dangling_file = temp.path().join("attachments/tech/dangling_ghost.avif");
    fs::write(&dangling_file, b"ghost-avif-bytes").unwrap();

    let att_a = attachments_repo::upsert_by_hash(
        &pool,
        &AttachmentUpsertInput {
            sha256_hash: "hash_alpha".into(),
            category: "tech".into(),
            relative_path: rel_a.clone(),
            thumb_path: thumb_a.clone(),
            width: Some(800),
            height: Some(600),
            size_bytes: Some(32),
        },
    )
    .await
    .unwrap();

    let att_b = attachments_repo::upsert_by_hash(
        &pool,
        &AttachmentUpsertInput {
            sha256_hash: "hash_beta".into(),
            category: "tech".into(),
            relative_path: rel_b.clone(),
            thumb_path: thumb_b.clone(),
            width: Some(800),
            height: Some(600),
            size_bytes: Some(32),
        },
    )
    .await
    .unwrap();

    let title = tech_service::save_title(&pool, None, &TechTitleInput { name: "ComfyUI".into() })
        .await
        .unwrap();

    let snip = tech_service::save_snippet_with_data_dir(
        &pool,
        Some(temp.path()),
        None,
        &TechSnippetInput {
            subtitle_id: None,
            category_id: None,
            title_id: Some(title.id.clone()),
            title: "Prompt Retrato".into(),
            description: None,
            is_favorite: false,
            attachment_id: Some(att_a.id.clone()),
            blocks: Vec::new(),
        },
    )
    .await
    .unwrap();

    // Move to Trash: att_a must NOT be deleted while snippet is in Trash!
    assert!(tech_service::soft_delete_snippet(&pool, &snip.id).await.unwrap());
    assert!(
        !attachment_cleanup::delete_attachment_if_orphan_in_dir(
            &pool,
            Some(temp.path()),
            &att_a.id
        )
        .await
        .unwrap()
    );

    // Global sweep removes dangling_ghost.avif and unreferenced att_b, but preserves att_a in Trash.
    let sweep_report =
        attachment_cleanup::sweep_all_orphan_attachments_in_dir(&pool, temp.path())
            .await
            .unwrap();
    assert_eq!(sweep_report.db_rows_removed, 1); // att_b was not referenced yet
    assert_eq!(sweep_report.files_removed, 3); // att_b (full + thumb) + dangling_ghost.avif
    assert!(sweep_report.bytes_freed > 0);
    assert!(!dangling_file.exists());
    assert!(attachments_repo::find_by_id(&pool, &att_b.id).await.unwrap().is_none());
    assert!(attachments_repo::find_by_id(&pool, &att_a.id).await.unwrap().is_some());
    assert!(temp.path().join(&rel_a).exists());
    assert!(temp.path().join(&thumb_a).exists());

    // Recreate att_b, restore snippet, and replace att_a -> att_b: att_a must be auto-cleaned!
    let (rel_b2, thumb_b2) = write_fake_attachment_files(temp.path(), "tech", "hash_beta");
    let att_b2 = attachments_repo::upsert_by_hash(
        &pool,
        &AttachmentUpsertInput {
            sha256_hash: "hash_beta".into(),
            category: "tech".into(),
            relative_path: rel_b2.clone(),
            thumb_path: thumb_b2.clone(),
            width: Some(800),
            height: Some(600),
            size_bytes: Some(32),
        },
    )
    .await
    .unwrap();

    tech_service::restore_snippet(&pool, &snip.id).await.unwrap();
    tech_service::save_snippet_with_data_dir(
        &pool,
        Some(temp.path()),
        Some(&snip.id),
        &TechSnippetInput {
            subtitle_id: Some(snip.subtitle_id.clone()),
            category_id: None,
            title_id: None,
            title: "Prompt Retrato v2".into(),
            description: None,
            is_favorite: false,
            attachment_id: Some(att_b2.id.clone()),
            blocks: Vec::new(),
        },
    )
    .await
    .unwrap();

    assert!(attachments_repo::find_by_id(&pool, &att_a.id).await.unwrap().is_none());
    assert!(!temp.path().join(&rel_a).exists());
    assert!(!temp.path().join(&thumb_a).exists());
    assert!(temp.path().join(&rel_b2).exists());

    // Hard delete removes att_b2 from DB and disk.
    assert!(
        tech_service::hard_delete_snippet_with_data_dir(&pool, Some(temp.path()), &snip.id)
            .await
            .unwrap()
    );
    assert!(attachments_repo::find_by_id(&pool, &att_b2.id).await.unwrap().is_none());
    assert!(!temp.path().join(&rel_b2).exists());
    assert!(!temp.path().join(&thumb_b2).exists());
}

#[tokio::test]
async fn test_flexible_placement_hides_system_defaults_and_preserves_counts() {
    let pool = init_in_memory_db().await.unwrap();

    // Tech: create only Title, save snippet directly under Title
    let title = tech_service::save_title(&pool, None, &TechTitleInput { name: "PRUEBAS".into() })
        .await
        .unwrap();

    let direct_title_snip = tech_service::save_snippet(
        &pool,
        None,
        &TechSnippetInput {
            subtitle_id: None,
            category_id: None,
            title_id: Some(title.id.clone()),
            title: "Snippet en Título".into(),
            description: None,
            is_favorite: false,
            attachment_id: None,
            blocks: Vec::new(),
        },
    )
    .await
    .unwrap();

    assert!(direct_title_snip.category_is_default);
    assert!(direct_title_snip.subtitle_is_default);
    assert_eq!(direct_title_snip.title_name, "PRUEBAS");
    assert_eq!(direct_title_snip.category_name, "");
    assert_eq!(direct_title_snip.subtitle_name, "");

    // Tech: create Category without subtitles, save snippet directly under Category
    let cat = tech_service::save_category(
        &pool,
        None,
        &TechCategoryInput {
            title_id: title.id.clone(),
            name: "ASD".into(),
            color: Some("purple".into()),
        },
    )
    .await
    .unwrap();

    let direct_cat_snip = tech_service::save_snippet(
        &pool,
        None,
        &TechSnippetInput {
            subtitle_id: None,
            category_id: Some(cat.id.clone()),
            title_id: None,
            title: "Snippet en Categoría".into(),
            description: None,
            is_favorite: false,
            attachment_id: None,
            blocks: Vec::new(),
        },
    )
    .await
    .unwrap();

    assert!(!direct_cat_snip.category_is_default);
    assert!(direct_cat_snip.subtitle_is_default);
    assert_eq!(direct_cat_snip.category_name, "ASD");
    assert_eq!(direct_cat_snip.subtitle_name, "");

    // Tree hides system default category & subtitles, while keeping exact counts
    let tech_tree = tech_service::get_tree(&pool).await.unwrap();
    assert_eq!(tech_tree.len(), 1);
    assert_eq!(tech_tree[0].snippet_count, 2);
    assert_eq!(tech_tree[0].categories.len(), 1);
    assert_eq!(tech_tree[0].categories[0].name, "ASD");
    assert_eq!(tech_tree[0].categories[0].snippet_count, 1);
    assert!(tech_tree[0].categories[0].subtitles.is_empty());
    assert!(tech_service::list_primary_subtitles(&pool).await.unwrap().is_empty());

    // Media: create only Title, save item directly under Title
    let media_title =
        media_service::save_title(&pool, None, &MediaTitleInput { name: "Películas".into() })
            .await
            .unwrap();

    let media_item = media_service::save_item(
        &pool,
        None,
        &MediaItemInput {
            collection_id: None,
            title_id: Some(media_title.id.clone()),
            subtype: "general".into(),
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

    assert!(media_item.collection_is_default);
    assert_eq!(media_item.title_name, "Películas");
    assert_eq!(media_item.collection_name, "");

    let media_tree = media_service::get_tree(&pool).await.unwrap();
    assert_eq!(media_tree.len(), 1);
    assert_eq!(media_tree[0].item_count, 1);
    assert!(media_tree[0].collections.is_empty());
}

#[tokio::test]
async fn test_attach_cover_to_entity_updates_db_search_index_and_cleans_previous() {
    let pool = init_in_memory_db().await.unwrap();
    let temp = TempDataDir::new("deferred_cover");

    let (rel_old, thumb_old) = write_fake_attachment_files(temp.path(), "vault", "vault_old_hash");
    let (rel_new, thumb_new) = write_fake_attachment_files(temp.path(), "vault", "vault_new_hash");

    let att_old = attachments_repo::upsert_by_hash(
        &pool,
        &AttachmentUpsertInput {
            sha256_hash: "vault_old_hash".into(),
            category: "vault".into(),
            relative_path: rel_old.clone(),
            thumb_path: thumb_old.clone(),
            width: Some(500),
            height: Some(500),
            size_bytes: Some(32),
        },
    )
    .await
    .unwrap();

    let att_new = attachments_repo::upsert_by_hash(
        &pool,
        &AttachmentUpsertInput {
            sha256_hash: "vault_new_hash".into(),
            category: "vault".into(),
            relative_path: rel_new.clone(),
            thumb_path: thumb_new.clone(),
            width: Some(500),
            height: Some(500),
            size_bytes: Some(32),
        },
    )
    .await
    .unwrap();

    let item = vault_service::save_item_with_data_dir(
        &pool,
        Some(temp.path()),
        None,
        &VaultItemInput {
            title: "Starlight Archive".into(),
            alt_title_en: None,
            alt_title_jp: None,
            alt_title_romaji: None,
            aliases_text: None,
            status: "pending".into(),
            version_label: None,
            rating: None,
            description: None,
            notes: None,
            attachment_id: Some(att_old.id.clone()),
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
        },
    )
    .await
    .unwrap();

    // Deferred background cover attachment replaces att_old -> att_new
    attachment_cleanup::attach_cover_to_entity_in_dir(
        &pool,
        Some(temp.path()),
        "vault",
        &item.id,
        &att_new.id,
    )
    .await
    .unwrap();

    let reloaded = vault_service::get_by_id(&pool, &item.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(reloaded.attachment_id.as_deref(), Some(att_new.id.as_str()));

    // search_index.thumb_path reflects att_new.thumb_path
    let hits = search_repo::quick_search_top5(
        &pool,
        &QuickSearchRequest {
            query: "starlight".into(),
            module_filter: Some("vault".into()),
            include_vault: true,
        },
    )
    .await
    .unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].thumb_path, thumb_new);

    // Previous cover was orphaned and deleted from DB + disk
    assert!(attachments_repo::find_by_id(&pool, &att_old.id).await.unwrap().is_none());
    assert!(!temp.path().join(&rel_old).exists());
    assert!(!temp.path().join(&thumb_old).exists());
}
