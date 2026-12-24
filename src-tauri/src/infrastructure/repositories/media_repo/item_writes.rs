use sqlx::{SqliteConnection, SqlitePool};

use super::queries::get_item_by_id;
use crate::domain::common::{new_id, now_iso};
use crate::domain::media::{MediaItemDto, MediaItemInput};

const SYSTEM_DIRECT_NAME: &str = "__direct__";

fn non_empty(opt: Option<&str>) -> Option<&str> {
    opt.map(str::trim).filter(|s| !s.is_empty())
}

async fn resolve_target_collection_tx(
    conn: &mut SqliteConnection,
    title_id_opt: Option<&str>,
    collection_id_opt: Option<&str>,
    now: &str,
) -> Result<String, String> {
    if let Some(col_id) = non_empty(collection_id_opt) {
        return Ok(col_id.to_string());
    }
    let Some(title_id) = non_empty(title_id_opt) else {
        return Err("Debe seleccionar un título o colección para la ficha Media".into());
    };

    let existing: Option<(String, Option<String>)> = sqlx::query_as(
        "SELECT id, deleted_at FROM media_collections WHERE title_id = ?1 AND is_system_default = 1 LIMIT 1",
    )
    .bind(title_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|e| format!("Error buscando colección directa Media: {}", e))?;

    if let Some((id, deleted_at)) = existing {
        if deleted_at.is_some() {
            sqlx::query(
                "UPDATE media_collections SET deleted_at = NULL, updated_at = ?1 WHERE id = ?2",
            )
            .bind(now)
            .bind(&id)
            .execute(&mut *conn)
            .await
            .map_err(|e| format!("Error restaurando colección directa Media: {}", e))?;
        }
        return Ok(id);
    }

    let id = new_id();
    sqlx::query(
        r#"
        INSERT INTO media_collections (
            id, title_id, name, is_system_default, position, created_at, updated_at
        )
        VALUES (?1, ?2, ?3, 1, -1, ?4, ?4)
        "#,
    )
    .bind(&id)
    .bind(title_id)
    .bind(SYSTEM_DIRECT_NAME)
    .bind(now)
    .execute(&mut *conn)
    .await
    .map_err(|e| format!("Error creando colección directa Media: {}", e))?;

    Ok(id)
}

pub async fn save_item(
    pool: &SqlitePool,
    id_opt: Option<&str>,
    input: &MediaItemInput,
) -> Result<MediaItemDto, String> {
    input.validate()?;
    let now = now_iso();
    let title = input.title.trim().to_string();
    let metadata_json = serde_json::to_string(&input.metadata).unwrap_or_else(|_| "{}".into());
    let links_json = serde_json::to_string(&input.links).unwrap_or_else(|_| "[]".into());
    let custom_fields_json =
        serde_json::to_string(&input.custom_fields).unwrap_or_else(|_| "[]".into());

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Error iniciando transacción de ficha Media: {}", e))?;

    let target_collection_id = resolve_target_collection_tx(
        &mut tx,
        input.title_id.as_deref(),
        input.collection_id.as_deref(),
        &now,
    )
    .await?;

    let item_id = match id_opt {
        Some(existing_id) => {
            let res = sqlx::query(
                r#"
                UPDATE media_items
                SET collection_id = ?1, subtype = ?2, title = ?3,
                    alt_title_en = ?4, alt_title_jp = ?5, alt_title_romaji = ?6,
                    status = ?7, release_year = ?8, synopsis = ?9, notes = ?10,
                    attachment_id = ?11, metadata_json = ?12, links_json = ?13,
                    custom_fields_json = ?14, updated_at = ?15
                WHERE id = ?16 AND deleted_at IS NULL
                "#,
            )
            .bind(&target_collection_id)
            .bind(&input.subtype)
            .bind(&title)
            .bind(&input.alt_title_en)
            .bind(&input.alt_title_jp)
            .bind(&input.alt_title_romaji)
            .bind(&input.status)
            .bind(input.release_year)
            .bind(&input.synopsis)
            .bind(&input.notes)
            .bind(&input.attachment_id)
            .bind(&metadata_json)
            .bind(&links_json)
            .bind(&custom_fields_json)
            .bind(&now)
            .bind(existing_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Error actualizando ficha Media: {}", e))?;
            if res.rows_affected() == 0 {
                return Err(format!("Ficha Media no encontrada: {}", existing_id));
            }
            existing_id.to_string()
        }
        None => {
            let new_item_id = new_id();
            let (next_pos,): (i64,) = sqlx::query_as(
                "SELECT COALESCE(MAX(position) + 1, 0) FROM media_items WHERE collection_id = ?1 AND deleted_at IS NULL",
            )
            .bind(&target_collection_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(|e| format!("Error calculando posición de ficha Media: {}", e))?;

            sqlx::query(
                r#"
                INSERT INTO media_items (
                    id, collection_id, subtype, title, alt_title_en, alt_title_jp, alt_title_romaji,
                    status, release_year, synopsis, notes, attachment_id,
                    metadata_json, links_json, custom_fields_json, position, created_at, updated_at
                )
                VALUES (
                    ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?17
                )
                "#,
            )
            .bind(&new_item_id)
            .bind(&target_collection_id)
            .bind(&input.subtype)
            .bind(&title)
            .bind(&input.alt_title_en)
            .bind(&input.alt_title_jp)
            .bind(&input.alt_title_romaji)
            .bind(&input.status)
            .bind(input.release_year)
            .bind(&input.synopsis)
            .bind(&input.notes)
            .bind(&input.attachment_id)
            .bind(&metadata_json)
            .bind(&links_json)
            .bind(&custom_fields_json)
            .bind(next_pos)
            .bind(&now)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Error creando ficha Media: {}", e))?;
            new_item_id
        }
    };

    sync_tags_tx(&mut tx, &item_id, &input.tag_ids).await?;
    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando transacción de ficha Media: {}", e))?;

    get_item_by_id(pool, &item_id)
        .await?
        .ok_or_else(|| "Ficha Media no encontrada tras guardar".into())
}

async fn sync_tags_tx(
    conn: &mut SqliteConnection,
    item_id: &str,
    tag_ids: &[String],
) -> Result<(), String> {
    sqlx::query("DELETE FROM media_item_tags WHERE item_id = ?1")
        .bind(item_id)
        .execute(&mut *conn)
        .await
        .map_err(|e| format!("Error limpiando tags de Media: {}", e))?;

    for tag_id in tag_ids {
        let trimmed = tag_id.trim();
        if trimmed.is_empty() {
            continue;
        }
        sqlx::query("INSERT OR IGNORE INTO media_item_tags (item_id, tag_id) VALUES (?1, ?2)")
            .bind(item_id)
            .bind(trimmed)
            .execute(&mut *conn)
            .await
            .map_err(|e| format!("Error vinculando tag a Media: {}", e))?;
    }
    Ok(())
}

pub async fn soft_delete_item(pool: &SqlitePool, id: &str) -> Result<bool, String> {
    let now = now_iso();
    let res = sqlx::query(
        "UPDATE media_items SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
    )
    .bind(&now)
    .bind(id)
    .execute(pool)
    .await
    .map_err(|e| format!("Error moviendo ficha Media a papelera: {}", e))?;
    Ok(res.rows_affected() > 0)
}

/// Restores a trashed Media item. If its parent collection or title was also soft-deleted,
/// restores them automatically (or moves the item to `target_collection_id` if provided).
pub async fn restore_item(
    pool: &SqlitePool,
    id: &str,
    target_collection_id: Option<&str>,
) -> Result<Option<MediaItemDto>, String> {
    let now = now_iso();
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Error iniciando restauración de ficha Media: {}", e))?;

    let existing: Option<(String, String)> = sqlx::query_as(
        r#"
        SELECT mi.collection_id, mc.title_id
        FROM media_items mi
        INNER JOIN media_collections mc ON mc.id = mi.collection_id
        WHERE mi.id = ?1 AND mi.deleted_at IS NOT NULL
        "#,
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| format!("Error consultando ficha Media en papelera: {}", e))?;

    let Some((orig_col_id, orig_title_id)) = existing else {
        return Ok(None);
    };

    if let Some(target_col) = target_collection_id.map(str::trim).filter(|s| !s.is_empty()) {
        sqlx::query(
            "UPDATE media_items SET collection_id = ?1, deleted_at = NULL, updated_at = ?2 WHERE id = ?3",
        )
        .bind(target_col)
        .bind(&now)
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Error restaurando ficha en nueva colección: {}", e))?;
    } else {
        sqlx::query(
            "UPDATE media_titles SET deleted_at = NULL, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NOT NULL",
        )
        .bind(&now)
        .bind(&orig_title_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Error restaurando título padre: {}", e))?;

        sqlx::query(
            "UPDATE media_collections SET deleted_at = NULL, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NOT NULL",
        )
        .bind(&now)
        .bind(&orig_col_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Error restaurando colección padre: {}", e))?;

        sqlx::query("UPDATE media_items SET deleted_at = NULL, updated_at = ?1 WHERE id = ?2")
            .bind(&now)
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Error restaurando ficha Media: {}", e))?;
    }

    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando restauración de ficha Media: {}", e))?;

    get_item_by_id(pool, id).await
}

pub async fn hard_delete_item(pool: &SqlitePool, id: &str) -> Result<bool, String> {
    let res = sqlx::query("DELETE FROM media_items WHERE id = ?1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| format!("Error eliminando definitivamente ficha Media: {}", e))?;
    Ok(res.rows_affected() > 0)
}
