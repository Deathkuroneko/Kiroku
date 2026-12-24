mod queries;

use sqlx::{FromRow, SqliteConnection, SqlitePool};

use crate::domain::common::{new_id, now_iso};
use crate::domain::vault::{VaultItemDto, VaultItemInput};

pub use queries::{
    find_similar_titles, get_by_id, list_distinct_extensions, list_paginated, list_trash,
};

#[derive(Debug, FromRow)]
pub(super) struct VaultJoinedRow {
    pub id: String,
    pub title: String,
    pub alt_title_en: Option<String>,
    pub alt_title_jp: Option<String>,
    pub alt_title_romaji: Option<String>,
    pub aliases_text: Option<String>,
    pub status: String,
    pub version_label: Option<String>,
    pub rating: Option<i64>,
    pub description: Option<String>,
    pub notes: Option<String>,
    pub attachment_id: Option<String>,
    pub cover_path: Option<String>,
    pub cover_thumb_path: Option<String>,
    pub execution_type: String,
    pub storage_status: String,
    pub storage_root_id: Option<String>,
    pub storage_root_name: Option<String>,
    pub relative_folder: Option<String>,
    pub file_name: Option<String>,
    pub file_ext: Option<String>,
    pub file_size_bytes: Option<i64>,
    pub links_json: String,
    pub custom_fields_json: String,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

pub(super) const VAULT_SELECT_JOIN: &str = r#"
    SELECT v.id, v.title, v.alt_title_en, v.alt_title_jp, v.alt_title_romaji,
           v.aliases_text, v.status, v.version_label, v.rating, v.description,
           v.notes, v.attachment_id,
           a.relative_path AS cover_path,
           a.thumb_path AS cover_thumb_path,
           v.execution_type, v.storage_status, v.storage_root_id,
           sr.name AS storage_root_name,
           v.relative_folder, v.file_name, v.file_ext, v.file_size_bytes,
           v.links_json, v.custom_fields_json,
           v.created_at, v.updated_at, v.deleted_at
    FROM vault_items v
    LEFT JOIN attachments a ON a.id = v.attachment_id
    LEFT JOIN storage_roots sr ON sr.id = v.storage_root_id
"#;

fn normalize_ext(raw: Option<&str>) -> Option<String> {
    let trimmed = raw?.trim().to_ascii_lowercase();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with('.') {
        Some(trimmed)
    } else {
        Some(format!(".{}", trimmed))
    }
}

pub async fn save_item(
    pool: &SqlitePool,
    id_opt: Option<&str>,
    input: &VaultItemInput,
) -> Result<VaultItemDto, String> {
    input.validate()?;

    let now = now_iso();
    let title = input.title.trim().to_string();
    let file_ext = normalize_ext(input.file_ext.as_deref());
    let links_json = serde_json::to_string(&input.links).unwrap_or_else(|_| "[]".into());
    let custom_fields_json =
        serde_json::to_string(&input.custom_fields).unwrap_or_else(|_| "[]".into());

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Error iniciando transacción Vault: {}", e))?;

    let item_id = match id_opt {
        Some(existing_id) => {
            let res = sqlx::query(
                r#"
                UPDATE vault_items
                SET title = ?1, alt_title_en = ?2, alt_title_jp = ?3, alt_title_romaji = ?4,
                    aliases_text = ?5, status = ?6, version_label = ?7, rating = ?8,
                    description = ?9, notes = ?10, attachment_id = ?11,
                    execution_type = ?12, storage_status = ?13, storage_root_id = ?14,
                    relative_folder = ?15, file_name = ?16, file_ext = ?17,
                    file_size_bytes = ?18, links_json = ?19, custom_fields_json = ?20,
                    updated_at = ?21
                WHERE id = ?22 AND deleted_at IS NULL
                "#,
            )
            .bind(&title)
            .bind(&input.alt_title_en)
            .bind(&input.alt_title_jp)
            .bind(&input.alt_title_romaji)
            .bind(&input.aliases_text)
            .bind(&input.status)
            .bind(&input.version_label)
            .bind(input.rating)
            .bind(&input.description)
            .bind(&input.notes)
            .bind(&input.attachment_id)
            .bind(&input.execution_type)
            .bind(&input.storage_status)
            .bind(&input.storage_root_id)
            .bind(&input.relative_folder)
            .bind(&input.file_name)
            .bind(&file_ext)
            .bind(input.file_size_bytes)
            .bind(&links_json)
            .bind(&custom_fields_json)
            .bind(&now)
            .bind(existing_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Error actualizando registro de Vault: {}", e))?;

            if res.rows_affected() == 0 {
                return Err(format!("Registro de Vault no encontrado: {}", existing_id));
            }
            existing_id.to_string()
        }
        None => {
            let new_item_id = new_id();
            sqlx::query(
                r#"
                INSERT INTO vault_items (
                    id, title, alt_title_en, alt_title_jp, alt_title_romaji,
                    aliases_text, status, version_label, rating, description, notes,
                    attachment_id, execution_type, storage_status, storage_root_id,
                    relative_folder, file_name, file_ext, file_size_bytes,
                    links_json, custom_fields_json, created_at, updated_at
                )
                VALUES (
                    ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11,
                    ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?22
                )
                "#,
            )
            .bind(&new_item_id)
            .bind(&title)
            .bind(&input.alt_title_en)
            .bind(&input.alt_title_jp)
            .bind(&input.alt_title_romaji)
            .bind(&input.aliases_text)
            .bind(&input.status)
            .bind(&input.version_label)
            .bind(input.rating)
            .bind(&input.description)
            .bind(&input.notes)
            .bind(&input.attachment_id)
            .bind(&input.execution_type)
            .bind(&input.storage_status)
            .bind(&input.storage_root_id)
            .bind(&input.relative_folder)
            .bind(&input.file_name)
            .bind(&file_ext)
            .bind(input.file_size_bytes)
            .bind(&links_json)
            .bind(&custom_fields_json)
            .bind(&now)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Error creando registro de Vault: {}", e))?;
            new_item_id
        }
    };

    sync_tags_tx(&mut tx, &item_id, &input.tag_ids).await?;
    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando transacción Vault: {}", e))?;

    get_by_id(pool, &item_id)
        .await?
        .ok_or_else(|| "Registro de Vault no encontrado tras guardar".into())
}

async fn sync_tags_tx(
    conn: &mut SqliteConnection,
    item_id: &str,
    tag_ids: &[String],
) -> Result<(), String> {
    sqlx::query("DELETE FROM vault_item_tags WHERE item_id = ?1")
        .bind(item_id)
        .execute(&mut *conn)
        .await
        .map_err(|e| format!("Error limpiando tags de Vault: {}", e))?;

    for tag_id in tag_ids {
        let trimmed = tag_id.trim();
        if trimmed.is_empty() {
            continue;
        }
        sqlx::query("INSERT OR IGNORE INTO vault_item_tags (item_id, tag_id) VALUES (?1, ?2)")
            .bind(item_id)
            .bind(trimmed)
            .execute(&mut *conn)
            .await
            .map_err(|e| format!("Error vinculando tag a Vault: {}", e))?;
    }
    Ok(())
}

pub async fn soft_delete(pool: &SqlitePool, id: &str) -> Result<bool, String> {
    let now = now_iso();
    let res = sqlx::query(
        "UPDATE vault_items SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
    )
    .bind(&now)
    .bind(id)
    .execute(pool)
    .await
    .map_err(|e| format!("Error moviendo registro de Vault a papelera: {}", e))?;
    Ok(res.rows_affected() > 0)
}

pub async fn restore_from_trash(pool: &SqlitePool, id: &str) -> Result<Option<VaultItemDto>, String> {
    let now = now_iso();
    let res = sqlx::query(
        "UPDATE vault_items SET deleted_at = NULL, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NOT NULL",
    )
    .bind(&now)
    .bind(id)
    .execute(pool)
    .await
    .map_err(|e| format!("Error restaurando registro de Vault: {}", e))?;

    if res.rows_affected() == 0 {
        return Ok(None);
    }
    get_by_id(pool, id).await
}

pub async fn hard_delete(pool: &SqlitePool, id: &str) -> Result<bool, String> {
    let res = sqlx::query("DELETE FROM vault_items WHERE id = ?1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| format!("Error eliminando definitivamente registro de Vault: {}", e))?;
    Ok(res.rows_affected() > 0)
}
