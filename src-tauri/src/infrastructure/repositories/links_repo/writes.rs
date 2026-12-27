use std::collections::HashSet;

use sqlx::SqlitePool;

use crate::domain::common::{new_id, now_iso};
use crate::domain::links::{LinkItemDto, SaveLinkInput};
use crate::infrastructure::repositories::links_repo::queries::get_by_id;

pub async fn save_link(
    pool: &SqlitePool,
    input: &SaveLinkInput,
    stored_url: &str,
    url_normalized: &str,
    kind: &str,
) -> Result<LinkItemDto, String> {
    let title = input.title.trim();
    let notes = input.notes.as_deref().unwrap_or("").trim();
    let folder_id = input
        .folder_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    let is_fav = if input.is_favorite { 1_i64 } else { 0_i64 };
    let now = now_iso();

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Error iniciando transacción de recurso: {}", e))?;

    let link_id = match input.id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(existing_id) => {
            let res = sqlx::query(
                r#"
                UPDATE links
                SET folder_id = ?1, title = ?2, url = ?3, url_normalized = ?4,
                    notes = ?5, kind = ?6, is_favorite = ?7, updated_at = ?8
                WHERE id = ?9
                "#,
            )
            .bind(&folder_id)
            .bind(title)
            .bind(stored_url)
            .bind(url_normalized)
            .bind(notes)
            .bind(kind)
            .bind(is_fav)
            .bind(&now)
            .bind(existing_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Error actualizando recurso '{}': {}", existing_id, e))?;

            if res.rows_affected() == 0 {
                return Err(format!("Recurso '{}' no encontrado.", existing_id));
            }
            existing_id.to_string()
        }
        None => {
            let id = new_id();
            sqlx::query(
                r#"
                INSERT INTO links (
                    id, folder_id, title, url, url_normalized, notes, kind,
                    is_favorite, created_at, updated_at, deleted_at
                )
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, NULL)
                "#,
            )
            .bind(&id)
            .bind(&folder_id)
            .bind(title)
            .bind(stored_url)
            .bind(url_normalized)
            .bind(notes)
            .bind(kind)
            .bind(is_fav)
            .bind(&now)
            .bind(&now)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Error creando recurso '{}': {}", title, e))?;
            id
        }
    };

    sqlx::query("DELETE FROM link_tags WHERE link_id = ?1")
        .bind(&link_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Error actualizando tags del recurso: {}", e))?;

    let mut seen_tags = HashSet::new();
    for raw_tag_id in &input.tag_ids {
        let tid = raw_tag_id.trim();
        if tid.is_empty() || !seen_tags.insert(tid.to_string()) {
            continue;
        }
        sqlx::query("INSERT OR IGNORE INTO link_tags (link_id, tag_id) VALUES (?1, ?2)")
            .bind(&link_id)
            .bind(tid)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Error asociando tag '{}' al recurso: {}", tid, e))?;
    }

    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando guardado de recurso: {}", e))?;

    get_by_id(pool, &link_id)
        .await?
        .ok_or_else(|| "Error recuperando recurso guardado.".into())
}

pub async fn toggle_favorite(pool: &SqlitePool, id: &str) -> Result<Option<LinkItemDto>, String> {
    let now = now_iso();
    let res = sqlx::query(
        r#"
        UPDATE links
        SET is_favorite = CASE WHEN is_favorite = 1 THEN 0 ELSE 1 END,
            updated_at = ?1
        WHERE id = ?2 AND deleted_at IS NULL
        "#,
    )
    .bind(&now)
    .bind(id)
    .execute(pool)
    .await
    .map_err(|e| format!("Error cambiando favorito del recurso '{}': {}", id, e))?;

    if res.rows_affected() == 0 {
        return Ok(None);
    }
    get_by_id(pool, id).await
}

pub async fn soft_delete(pool: &SqlitePool, id: &str) -> Result<bool, String> {
    let now = now_iso();
    let res = sqlx::query(
        "UPDATE links SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
    )
    .bind(&now)
    .bind(id)
    .execute(pool)
    .await
    .map_err(|e| format!("Error enviando recurso '{}' a papelera: {}", id, e))?;
    Ok(res.rows_affected() > 0)
}

pub async fn restore(pool: &SqlitePool, id: &str) -> Result<Option<LinkItemDto>, String> {
    let now = now_iso();
    let res = sqlx::query(
        "UPDATE links SET deleted_at = NULL, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NOT NULL",
    )
    .bind(&now)
    .bind(id)
    .execute(pool)
    .await
    .map_err(|e| format!("Error restaurando recurso '{}': {}", id, e))?;

    if res.rows_affected() == 0 {
        return Ok(None);
    }
    get_by_id(pool, id).await
}

pub async fn hard_delete(pool: &SqlitePool, id: &str) -> Result<bool, String> {
    let res = sqlx::query("DELETE FROM links WHERE id = ?1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| format!("Error eliminando definitivamente recurso '{}': {}", id, e))?;
    Ok(res.rows_affected() > 0)
}

/// Permanently removes all trashed links and returns their IDs for tombstone & search cleanup.
pub async fn empty_trash(pool: &SqlitePool) -> Result<Vec<String>, String> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Error iniciando vaciado de papelera de recursos: {}", e))?;

    let rows: Vec<(String,)> =
        sqlx::query_as("SELECT id FROM links WHERE deleted_at IS NOT NULL")
            .fetch_all(&mut *tx)
            .await
            .map_err(|e| format!("Error consultando papelera de recursos: {}", e))?;

    let ids: Vec<String> = rows.into_iter().map(|(id,)| id).collect();
    if !ids.is_empty() {
        sqlx::query("DELETE FROM links WHERE deleted_at IS NOT NULL")
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Error vaciando papelera de recursos: {}", e))?;
    }

    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando vaciado de papelera de recursos: {}", e))?;

    Ok(ids)
}
