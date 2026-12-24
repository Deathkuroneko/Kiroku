mod item_writes;
mod queries;

use sqlx::SqlitePool;

use crate::domain::common::{new_id, now_iso};
use crate::domain::media::{
    MediaCollection, MediaCollectionInput, MediaTitle, MediaTitleInput,
};

pub use item_writes::{hard_delete_item, restore_item, save_item, soft_delete_item};
pub use queries::{get_item_by_id, list_items_paginated, list_trash_items, list_tree};

pub async fn save_title(
    pool: &SqlitePool,
    id_opt: Option<&str>,
    input: &MediaTitleInput,
) -> Result<MediaTitle, String> {
    input.validate()?;
    let name = input.name.trim().to_string();
    let now = now_iso();

    let id = match id_opt {
        Some(existing_id) => {
            let res = sqlx::query(
                "UPDATE media_titles SET name = ?1, updated_at = ?2 WHERE id = ?3 AND deleted_at IS NULL",
            )
            .bind(&name)
            .bind(&now)
            .bind(existing_id)
            .execute(pool)
            .await
            .map_err(|e| format!("Error actualizando título Media: {}", e))?;
            if res.rows_affected() == 0 {
                return Err(format!("Título Media no encontrado: {}", existing_id));
            }
            existing_id.to_string()
        }
        None => {
            let new_title_id = new_id();
            let (next_pos,): (i64,) = sqlx::query_as(
                "SELECT COALESCE(MAX(position) + 1, 0) FROM media_titles WHERE deleted_at IS NULL",
            )
            .fetch_one(pool)
            .await
            .map_err(|e| format!("Error calculando posición de título Media: {}", e))?;

            sqlx::query(
                "INSERT INTO media_titles (id, name, position, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)",
            )
            .bind(&new_title_id)
            .bind(&name)
            .bind(next_pos)
            .bind(&now)
            .execute(pool)
            .await
            .map_err(|e| format!("Error creando título Media: {}", e))?;
            new_title_id
        }
    };

    sqlx::query_as::<_, MediaTitle>(
        "SELECT id, name, position, created_at, updated_at, deleted_at FROM media_titles WHERE id = ?1",
    )
    .bind(&id)
    .fetch_one(pool)
    .await
    .map_err(|e| format!("Error leyendo título Media guardado: {}", e))
}

/// Soft-deletes a title along with its collections and items, returning all affected item IDs.
pub async fn soft_delete_title(pool: &SqlitePool, id: &str) -> Result<Vec<String>, String> {
    let now = now_iso();
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Error iniciando borrado de título: {}", e))?;

    let item_ids: Vec<(String,)> = sqlx::query_as(
        r#"
        SELECT mi.id
        FROM media_items mi
        INNER JOIN media_collections mc ON mc.id = mi.collection_id
        WHERE mc.title_id = ?1 AND mi.deleted_at IS NULL
        "#,
    )
    .bind(id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| format!("Error consultando fichas del título Media: {}", e))?;

    sqlx::query(
        r#"
        UPDATE media_items SET deleted_at = ?1, updated_at = ?1
        WHERE collection_id IN (SELECT id FROM media_collections WHERE title_id = ?2)
          AND deleted_at IS NULL
        "#,
    )
    .bind(&now)
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error eliminando fichas del título Media: {}", e))?;

    sqlx::query(
        "UPDATE media_collections SET deleted_at = ?1, updated_at = ?1 WHERE title_id = ?2 AND deleted_at IS NULL",
    )
    .bind(&now)
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error eliminando colecciones del título Media: {}", e))?;

    sqlx::query(
        "UPDATE media_titles SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
    )
    .bind(&now)
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error eliminando título Media: {}", e))?;

    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando borrado de título Media: {}", e))?;

    Ok(item_ids.into_iter().map(|(i,)| i).collect())
}

pub async fn reorder_titles(pool: &SqlitePool, ordered_ids: &[String]) -> Result<(), String> {
    let now = now_iso();
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Error iniciando reordenamiento de títulos: {}", e))?;

    for (idx, id) in ordered_ids.iter().enumerate() {
        sqlx::query(
            "UPDATE media_titles SET position = ?1, updated_at = ?2 WHERE id = ?3 AND deleted_at IS NULL",
        )
        .bind(idx as i64)
        .bind(&now)
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Error reordenando título Media: {}", e))?;
    }

    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando reordenamiento de títulos: {}", e))
}

pub async fn save_collection(
    pool: &SqlitePool,
    id_opt: Option<&str>,
    input: &MediaCollectionInput,
) -> Result<MediaCollection, String> {
    input.validate()?;
    let name = input.name.trim().to_string();
    let now = now_iso();

    let id = match id_opt {
        Some(existing_id) => {
            let res = sqlx::query(
                "UPDATE media_collections SET title_id = ?1, name = ?2, updated_at = ?3 WHERE id = ?4 AND deleted_at IS NULL",
            )
            .bind(&input.title_id)
            .bind(&name)
            .bind(&now)
            .bind(existing_id)
            .execute(pool)
            .await
            .map_err(|e| format!("Error actualizando colección Media: {}", e))?;
            if res.rows_affected() == 0 {
                return Err(format!("Colección Media no encontrada: {}", existing_id));
            }
            existing_id.to_string()
        }
        None => {
            let new_col_id = new_id();
            let (next_pos,): (i64,) = sqlx::query_as(
                "SELECT COALESCE(MAX(position) + 1, 0) FROM media_collections WHERE title_id = ?1 AND deleted_at IS NULL",
            )
            .bind(&input.title_id)
            .fetch_one(pool)
            .await
            .map_err(|e| format!("Error calculando posición de colección: {}", e))?;

            sqlx::query(
                "INSERT INTO media_collections (id, title_id, name, position, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
            )
            .bind(&new_col_id)
            .bind(&input.title_id)
            .bind(&name)
            .bind(next_pos)
            .bind(&now)
            .execute(pool)
            .await
            .map_err(|e| format!("Error creando colección Media: {}", e))?;
            new_col_id
        }
    };

    sqlx::query_as::<_, MediaCollection>(
        "SELECT id, title_id, name, position, created_at, updated_at, deleted_at FROM media_collections WHERE id = ?1",
    )
    .bind(&id)
    .fetch_one(pool)
    .await
    .map_err(|e| format!("Error leyendo colección Media guardada: {}", e))
}

/// Soft-deletes a collection and its items, returning all affected item IDs.
pub async fn soft_delete_collection(pool: &SqlitePool, id: &str) -> Result<Vec<String>, String> {
    let now = now_iso();
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Error iniciando borrado de colección: {}", e))?;

    let item_ids: Vec<(String,)> = sqlx::query_as(
        "SELECT id FROM media_items WHERE collection_id = ?1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| format!("Error consultando fichas de la colección: {}", e))?;

    sqlx::query(
        "UPDATE media_items SET deleted_at = ?1, updated_at = ?1 WHERE collection_id = ?2 AND deleted_at IS NULL",
    )
    .bind(&now)
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error eliminando fichas de la colección: {}", e))?;

    sqlx::query(
        "UPDATE media_collections SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
    )
    .bind(&now)
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error eliminando colección Media: {}", e))?;

    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando borrado de colección: {}", e))?;

    Ok(item_ids.into_iter().map(|(i,)| i).collect())
}

pub async fn reorder_collections(
    pool: &SqlitePool,
    title_id: &str,
    ordered_ids: &[String],
) -> Result<(), String> {
    let now = now_iso();
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Error iniciando reordenamiento de colecciones: {}", e))?;

    for (idx, id) in ordered_ids.iter().enumerate() {
        sqlx::query(
            "UPDATE media_collections SET position = ?1, updated_at = ?2 WHERE id = ?3 AND title_id = ?4 AND deleted_at IS NULL",
        )
        .bind(idx as i64)
        .bind(&now)
        .bind(id)
        .bind(title_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Error reordenando colección Media: {}", e))?;
    }

    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando reordenamiento de colecciones: {}", e))
}
