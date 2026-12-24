use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;

use kiroku_lib::application::{
    media_service, privacy_service, reset_service, tech_service, vault_service,
};
use kiroku_lib::domain::common::new_id;
use kiroku_lib::domain::core::{AttachmentUpsertInput, StorageRootInput, TagInput};
use kiroku_lib::domain::media::{MediaItemInput, MediaTitleInput};
use kiroku_lib::domain::tech::{TechSnippetInput, TechTitleInput};
use kiroku_lib::domain::vault::VaultItemInput;
use kiroku_lib::infrastructure::db::init_in_memory_db;
use kiroku_lib::infrastructure::repositories::{
    attachments_repo, settings_repo, storage_roots_repo, tags_repo,
};

struct TempDirGuard(PathBuf);

impl TempDirGuard {
    fn new(prefix: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "kiroku_4e_{}_{}_{}",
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

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

async fn seed_attachment(
    pool: &sqlx::SqlitePool,
    data_dir: &Path,
    category: &str,
    hash: &str,
) -> (String, PathBuf, PathBuf) {
    let rel = format!("attachments/{}/{}.avif", category, hash);
    let thumb = format!("attachments/{}/thumb/{}_thumb.avif", category, hash);
    let full_p = data_dir.join(&rel);
    let thumb_p = data_dir.join(&thumb);
    fs::write(&full_p, b"avif-full-bytes").unwrap();
    fs::write(&thumb_p, b"avif-thumb-bytes").unwrap();

    let att = attachments_repo::upsert_by_hash(
        pool,
        &AttachmentUpsertInput {
            sha256_hash: hash.into(),
            category: category.into(),
            relative_path: rel,
            thumb_path: thumb,
            width: Some(640),
            height: Some(480),
            size_bytes: Some(32),
        },
    )
    .await
    .unwrap();

    (att.id, full_p, thumb_p)
}

fn vault_input(title: &str, attachment_id: Option<String>) -> VaultItemInput {
    VaultItemInput {
        title: title.into(),
        alt_title_en: None,
        alt_title_jp: None,
        alt_title_romaji: None,
        aliases_text: None,
        status: "pending".into(),
        version_label: None,
        rating: None,
        description: None,
        notes: None,
        attachment_id,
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

#[tokio::test]
async fn test_empty_trash_across_tech_media_and_vault_frees_orphans_only() {
    let pool = init_in_memory_db().await.unwrap();
    let temp = TempDirGuard::new("empty_trash");

    // Tech: 1 active + 1 trashed
    let (t_act_att, t_act_f, _) = seed_attachment(&pool, temp.path(), "tech", "tech_act").await;
    let (t_del_att, t_del_f, t_del_th) =
        seed_attachment(&pool, temp.path(), "tech", "tech_del").await;
    let t_space = tech_service::save_title(&pool, None, &TechTitleInput { name: "Rust".into() })
        .await
        .unwrap();

    let t_active = tech_service::save_snippet(
        &pool,
        None,
        &TechSnippetInput {
            subtitle_id: None,
            category_id: None,
            title_id: Some(t_space.id.clone()),
            title: "Activo".into(),
            description: None,
            is_favorite: false,
            attachment_id: Some(t_act_att.clone()),
            blocks: Vec::new(),
        },
    )
    .await
    .unwrap();
    let t_trashed = tech_service::save_snippet(
        &pool,
        None,
        &TechSnippetInput {
            subtitle_id: None,
            category_id: None,
            title_id: Some(t_space.id.clone()),
            title: "En Papelera".into(),
            description: None,
            is_favorite: false,
            attachment_id: Some(t_del_att.clone()),
            blocks: Vec::new(),
        },
    )
    .await
    .unwrap();
    tech_service::soft_delete_snippet(&pool, &t_trashed.id)
        .await
        .unwrap();

    assert_eq!(
        tech_service::empty_trash_with_data_dir(&pool, Some(temp.path()))
            .await
            .unwrap(),
        1
    );
    assert!(tech_service::list_trash(&pool).await.unwrap().is_empty());
    assert!(tech_service::get_snippet(&pool, &t_active.id).await.unwrap().is_some());
    assert!(t_act_f.exists());
    assert!(attachments_repo::find_by_id(&pool, &t_del_att).await.unwrap().is_none());
    assert!(!t_del_f.exists() && !t_del_th.exists());

    // Media: 1 active + 1 trashed
    let (m_act_att, m_act_f, _) = seed_attachment(&pool, temp.path(), "media", "media_act").await;
    let (m_del_att, m_del_f, m_del_th) =
        seed_attachment(&pool, temp.path(), "media", "media_del").await;
    let m_lib = media_service::save_title(&pool, None, &MediaTitleInput { name: "Anime".into() })
        .await
        .unwrap();

    let make_media = |title: &str, att: String| MediaItemInput {
        collection_id: None,
        title_id: Some(m_lib.id.clone()),
        subtype: "episodic".into(),
        title: title.into(),
        alt_title_en: None,
        alt_title_jp: None,
        alt_title_romaji: None,
        status: "watching".into(),
        release_year: Some(2025),
        synopsis: None,
        notes: None,
        attachment_id: Some(att),
        metadata: json!({}),
        links: Vec::new(),
        custom_fields: Vec::new(),
        tag_ids: Vec::new(),
    };
    let m_active = media_service::save_item(&pool, None, &make_media("Activo", m_act_att.clone()))
        .await
        .unwrap();
    let m_trashed = media_service::save_item(&pool, None, &make_media("Borrado", m_del_att.clone()))
        .await
        .unwrap();
    media_service::soft_delete_item(&pool, &m_trashed.id)
        .await
        .unwrap();

    assert_eq!(
        media_service::empty_trash_with_data_dir(&pool, Some(temp.path()))
            .await
            .unwrap(),
        1
    );
    assert!(media_service::list_trash(&pool).await.unwrap().is_empty());
    assert!(media_service::get_item(&pool, &m_active.id).await.unwrap().is_some());
    assert!(m_act_f.exists());
    assert!(attachments_repo::find_by_id(&pool, &m_del_att).await.unwrap().is_none());
    assert!(!m_del_f.exists() && !m_del_th.exists());

    // Vault: 1 active + 1 trashed
    let (v_act_att, v_act_f, _) = seed_attachment(&pool, temp.path(), "vault", "vault_act").await;
    let (v_del_att, v_del_f, v_del_th) =
        seed_attachment(&pool, temp.path(), "vault", "vault_del").await;

    let v_active = vault_service::save_item(&pool, None, &vault_input("Activo", Some(v_act_att)))
        .await
        .unwrap();
    let v_trashed =
        vault_service::save_item(&pool, None, &vault_input("Borrado", Some(v_del_att.clone())))
            .await
            .unwrap();
    vault_service::soft_delete(&pool, &v_trashed.id)
        .await
        .unwrap();

    assert_eq!(
        vault_service::empty_trash_with_data_dir(&pool, Some(temp.path()))
            .await
            .unwrap(),
        1
    );
    assert!(vault_service::list_trash(&pool).await.unwrap().is_empty());
    assert!(vault_service::get_by_id(&pool, &v_active.id).await.unwrap().is_some());
    assert!(v_act_f.exists());
    assert!(attachments_repo::find_by_id(&pool, &v_del_att).await.unwrap().is_none());
    assert!(!v_del_f.exists() && !v_del_th.exists());
}

#[tokio::test]
async fn test_privacy_pin_lifecycle_and_validation() {
    let pool = init_in_memory_db().await.unwrap();

    assert!(!privacy_service::get_pin_status(&pool).await.unwrap());
    assert!(!privacy_service::verify_pin(&pool, "1234").await.unwrap());

    // Invalid formats rejected
    assert!(privacy_service::set_pin(&pool, None, "123").await.is_err());
    assert!(privacy_service::set_pin(&pool, None, "123456789").await.is_err());
    assert!(privacy_service::set_pin(&pool, None, "12ab").await.is_err());

    // Set initial PIN
    privacy_service::set_pin(&pool, None, "2580").await.unwrap();
    assert!(privacy_service::get_pin_status(&pool).await.unwrap());

    // Stored value must be salted hash, never plaintext
    let raw_setting = settings_repo::get_setting(&pool, privacy_service::VAULT_PIN_SETTING_KEY)
        .await
        .unwrap()
        .unwrap()
        .to_string();
    assert!(!raw_setting.contains("2580"));

    assert!(!privacy_service::verify_pin(&pool, "0000").await.unwrap());
    assert!(privacy_service::verify_pin(&pool, "2580").await.unwrap());

    // Changing PIN requires current PIN
    assert!(privacy_service::set_pin(&pool, None, "4321").await.is_err());
    assert!(privacy_service::set_pin(&pool, Some("9999"), "4321").await.is_err());
    privacy_service::set_pin(&pool, Some("2580"), "4321")
        .await
        .unwrap();
    assert!(!privacy_service::verify_pin(&pool, "2580").await.unwrap());
    assert!(privacy_service::verify_pin(&pool, "4321").await.unwrap());

    // Removing PIN requires current PIN
    assert!(privacy_service::remove_pin(&pool, "0000").await.is_err());
    privacy_service::remove_pin(&pool, "4321").await.unwrap();
    assert!(!privacy_service::get_pin_status(&pool).await.unwrap());
}

#[tokio::test]
async fn test_reset_all_library_data_requires_exact_phrase_and_preserves_settings() {
    let pool = init_in_memory_db().await.unwrap();
    let temp = TempDirGuard::new("reset_all");

    // Seed preferences (theme + PIN)
    settings_repo::set_setting(&pool, "ui.theme", &json!("dark"))
        .await
        .unwrap();
    privacy_service::set_pin(&pool, None, "1357").await.unwrap();

    // Seed library data + physical AVIF files
    let (att_id, full_p, thumb_p) = seed_attachment(&pool, temp.path(), "vault", "reset_hash").await;
    tags_repo::create(
        &pool,
        &TagInput {
            color: Some("blue".into()),
            name_es: "Sci-Fi".into(),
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
            name: "Disco D".into(),
            location_type: "pc".into(),
            path_windows: Some("D:\\Vault".into()),
            path_linux: None,
            notes: None,
        },
    )
    .await
    .unwrap();

    let t = tech_service::save_title(&pool, None, &TechTitleInput { name: "Tech".into() })
        .await
        .unwrap();
    tech_service::save_snippet(
        &pool,
        None,
        &TechSnippetInput {
            subtitle_id: None,
            category_id: None,
            title_id: Some(t.id),
            title: "Snip".into(),
            description: None,
            is_favorite: false,
            attachment_id: None,
            blocks: Vec::new(),
        },
    )
    .await
    .unwrap();
    let m = media_service::save_title(&pool, None, &MediaTitleInput { name: "Media".into() })
        .await
        .unwrap();
    media_service::save_item(
        &pool,
        None,
        &MediaItemInput {
            collection_id: None,
            title_id: Some(m.id),
            subtype: "general".into(),
            title: "Libro".into(),
            alt_title_en: None,
            alt_title_jp: None,
            alt_title_romaji: None,
            status: "none".into(),
            release_year: None,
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
    vault_service::save_item(&pool, None, &vault_input("Vault Item", Some(att_id)))
        .await
        .unwrap();

    // Wrong confirmation phrases must fail without touching data
    assert!(
        reset_service::reset_all_library_data_in_dir(&pool, Some(temp.path()), "reiniciar")
            .await
            .is_err()
    );
    assert!(
        reset_service::reset_all_library_data_in_dir(&pool, Some(temp.path()), "")
            .await
            .is_err()
    );
    assert!(full_p.exists());

    // Exact phrase succeeds and cleans all library tables & AVIF files
    let files_removed =
        reset_service::reset_all_library_data_in_dir(&pool, Some(temp.path()), "REINICIAR")
            .await
            .unwrap();
    assert_eq!(files_removed, 2);
    assert!(!full_p.exists() && !thumb_p.exists());
    assert!(temp.path().join("attachments/vault/thumb").is_dir());

    assert!(tech_service::get_tree(&pool).await.unwrap().is_empty());
    assert!(media_service::get_tree(&pool).await.unwrap().is_empty());
    assert!(tags_repo::list_active(&pool).await.unwrap().is_empty());
    assert!(storage_roots_repo::list_all(&pool).await.unwrap().is_empty());
    let (search_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM search_index")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(search_count, 0);

    // Preferences (theme + PIN) remain intact!
    assert_eq!(
        settings_repo::get_setting(&pool, "ui.theme").await.unwrap(),
        Some(json!("dark"))
    );
    assert!(privacy_service::get_pin_status(&pool).await.unwrap());
    assert!(privacy_service::verify_pin(&pool, "1357").await.unwrap());
}
