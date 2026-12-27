use std::fs;
use std::path::Path;

use sqlx::SqlitePool;
use tauri::AppHandle;

use crate::infrastructure::paths::{
    app_data_root, AttachmentCategory, ATTACHMENTS_DIR, THUMB_DIR,
};

pub const RESET_CONFIRMATION_PHRASE: &str = "REINICIAR";

fn clear_avif_files_in_dir(data_dir: &Path) -> u64 {
    let mut removed = 0_u64;
    for category in AttachmentCategory::ALL {
        let base = data_dir.join(ATTACHMENTS_DIR).join(category.as_str());
        for folder in [base.clone(), base.join(THUMB_DIR)] {
            let Ok(entries) = fs::read_dir(&folder) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_file() {
                    continue;
                }
                let is_avif = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case("avif"))
                    .unwrap_or(false);
                if is_avif && fs::remove_file(&path).is_ok() {
                    removed += 1;
                }
            }
        }
    }
    removed
}

/// Permanently deletes all user library data (`tech_*`, `media_*`, `vault_*`, `tags`,
/// `storage_roots`, `attachments`, `search_index`) and physical `.avif` files while
/// preserving user preferences (theme, PIN) inside `app_settings`.
pub async fn reset_all_library_data_in_dir(
    pool: &SqlitePool,
    data_dir: Option<&Path>,
    confirmation_phrase: &str,
) -> Result<u64, String> {
    if confirmation_phrase != RESET_CONFIRMATION_PHRASE {
        return Err(format!(
            "Frase de confirmación incorrecta. Debes escribir exactamente '{}'.",
            RESET_CONFIRMATION_PHRASE
        ));
    }

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Error iniciando reinicio de datos: {}", e))?;

    let statements = [
        "DELETE FROM search_index",
        "DELETE FROM deletion_tombstones",
        "DELETE FROM tech_snippet_blocks",
        "DELETE FROM tech_snippets",
        "DELETE FROM tech_subtitle_links",
        "DELETE FROM tech_subtitles",
        "DELETE FROM tech_categories",
        "DELETE FROM tech_titles",
        "DELETE FROM media_item_tags",
        "DELETE FROM media_items",
        "DELETE FROM media_collections",
        "DELETE FROM media_titles",
        "DELETE FROM vault_item_tags",
        "DELETE FROM vault_items",
        "DELETE FROM link_tags",
        "DELETE FROM links",
        "DELETE FROM link_folders",
        "DELETE FROM note_attachments",
        "DELETE FROM note_tags",
        "DELETE FROM notes",
        "DELETE FROM note_subtopics",
        "DELETE FROM note_topics",
        "DELETE FROM tags",
        "DELETE FROM storage_roots",
        "DELETE FROM attachments",
    ];

    for sql in statements {
        sqlx::query(sql)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Error limpiando tabla ({}): {}", sql, e))?;
    }

    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando reinicio de datos: {}", e))?;

    let files_removed = data_dir.map(clear_avif_files_in_dir).unwrap_or(0);
    Ok(files_removed)
}

pub async fn reset_all_library_data(
    pool: &SqlitePool,
    app: &AppHandle,
    confirmation_phrase: &str,
) -> Result<u64, String> {
    let dir = app_data_root(app)?;
    reset_all_library_data_in_dir(pool, Some(&dir), confirmation_phrase).await
}
