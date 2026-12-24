use sqlx::SqlitePool;

use crate::domain::common::{new_id, now_iso};
use crate::domain::core::{StorageRoot, StorageRootInput};

pub async fn list_all(pool: &SqlitePool) -> Result<Vec<StorageRoot>, String> {
    sqlx::query_as::<_, StorageRoot>(
        r#"
        SELECT id, name, location_type, path_windows, path_linux, notes, created_at, updated_at
        FROM storage_roots
        ORDER BY name ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error listando storage_roots: {}", e))
}

pub async fn find_by_id(pool: &SqlitePool, id: &str) -> Result<Option<StorageRoot>, String> {
    sqlx::query_as::<_, StorageRoot>(
        r#"
        SELECT id, name, location_type, path_windows, path_linux, notes, created_at, updated_at
        FROM storage_roots
        WHERE id = ?1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .map_err(|e| format!("Error buscando storage_root: {}", e))
}

pub async fn create(pool: &SqlitePool, input: &StorageRootInput) -> Result<StorageRoot, String> {
    input.validate()?;

    let id = new_id();
    let now = now_iso();
    let name = input.name.trim().to_string();

    sqlx::query(
        r#"
        INSERT INTO storage_roots (
            id, name, location_type, path_windows, path_linux, notes, created_at, updated_at
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
        "#,
    )
    .bind(&id)
    .bind(&name)
    .bind(&input.location_type)
    .bind(&input.path_windows)
    .bind(&input.path_linux)
    .bind(&input.notes)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .map_err(|e| format!("Error creando storage_root: {}", e))?;

    Ok(StorageRoot {
        id,
        name,
        location_type: input.location_type.clone(),
        path_windows: input.path_windows.clone(),
        path_linux: input.path_linux.clone(),
        notes: input.notes.clone(),
        created_at: now.clone(),
        updated_at: now,
    })
}

pub async fn update(
    pool: &SqlitePool,
    id: &str,
    input: &StorageRootInput,
) -> Result<StorageRoot, String> {
    input.validate()?;

    let now = now_iso();
    let name = input.name.trim().to_string();

    let result = sqlx::query(
        r#"
        UPDATE storage_roots
        SET name = ?1,
            location_type = ?2,
            path_windows = ?3,
            path_linux = ?4,
            notes = ?5,
            updated_at = ?6
        WHERE id = ?7
        "#,
    )
    .bind(&name)
    .bind(&input.location_type)
    .bind(&input.path_windows)
    .bind(&input.path_linux)
    .bind(&input.notes)
    .bind(&now)
    .bind(id)
    .execute(pool)
    .await
    .map_err(|e| format!("Error actualizando storage_root: {}", e))?;

    if result.rows_affected() == 0 {
        return Err(format!("StorageRoot no encontrado: {}", id));
    }

    find_by_id(pool, id)
        .await?
        .ok_or_else(|| format!("StorageRoot no encontrado tras actualizar: {}", id))
}

pub async fn delete_by_id(pool: &SqlitePool, id: &str) -> Result<bool, String> {
    let result = sqlx::query("DELETE FROM storage_roots WHERE id = ?1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| format!("Error eliminando storage_root: {}", e))?;

    Ok(result.rows_affected() > 0)
}
