use sqlx::SqlitePool;

use crate::domain::common::{new_id, now_iso};
use crate::domain::links::{LinkFolderDto, SaveLinkFolderInput};

#[derive(sqlx::FromRow)]
struct FolderRow {
    id: String,
    name: String,
    color: Option<String>,
    sort_order: i64,
    active_count: i64,
    created_at: String,
    updated_at: String,
}

impl From<FolderRow> for LinkFolderDto {
    fn from(r: FolderRow) -> Self {
        Self {
            id: r.id,
            name: r.name,
            color: r.color,
            sort_order: r.sort_order,
            active_count: r.active_count,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

pub async fn list_folders(pool: &SqlitePool) -> Result<Vec<LinkFolderDto>, String> {
    let rows = sqlx::query_as::<_, FolderRow>(
        r#"
        SELECT f.id, f.name, f.color, f.sort_order,
               COUNT(l.id) AS active_count,
               f.created_at, f.updated_at
        FROM link_folders f
        LEFT JOIN links l ON l.folder_id = f.id AND l.deleted_at IS NULL
        GROUP BY f.id
        ORDER BY f.sort_order ASC, f.name COLLATE NOCASE ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error listando carpetas de recursos: {}", e))?;

    Ok(rows.into_iter().map(Into::into).collect())
}

pub async fn get_folder_by_id(
    pool: &SqlitePool,
    id: &str,
) -> Result<Option<LinkFolderDto>, String> {
    let row = sqlx::query_as::<_, FolderRow>(
        r#"
        SELECT f.id, f.name, f.color, f.sort_order,
               COUNT(l.id) AS active_count,
               f.created_at, f.updated_at
        FROM link_folders f
        LEFT JOIN links l ON l.folder_id = f.id AND l.deleted_at IS NULL
        WHERE f.id = ?1
        GROUP BY f.id
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .map_err(|e| format!("Error consultando carpeta '{}': {}", id, e))?;

    Ok(row.map(Into::into))
}

pub async fn save_folder(
    pool: &SqlitePool,
    input: &SaveLinkFolderInput,
) -> Result<LinkFolderDto, String> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err("El nombre de la carpeta no puede estar vacío.".into());
    }
    let color = input
        .color
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    let now = now_iso();

    let id = match input.id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(existing_id) => {
            let res = sqlx::query(
                r#"
                UPDATE link_folders
                SET name = ?1, color = ?2, updated_at = ?3
                WHERE id = ?4
                "#,
            )
            .bind(name)
            .bind(&color)
            .bind(&now)
            .bind(existing_id)
            .execute(pool)
            .await
            .map_err(|e| format!("Error actualizando carpeta '{}': {}", existing_id, e))?;

            if res.rows_affected() == 0 {
                return Err(format!("Carpeta '{}' no encontrada.", existing_id));
            }
            existing_id.to_string()
        }
        None => {
            let new_folder_id = new_id();
            let (next_order,): (i64,) =
                sqlx::query_as("SELECT COALESCE(MAX(sort_order), -1) + 1 FROM link_folders")
                    .fetch_one(pool)
                    .await
                    .map_err(|e| format!("Error calculando orden de carpeta: {}", e))?;

            sqlx::query(
                r#"
                INSERT INTO link_folders (id, name, color, sort_order, created_at, updated_at)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                "#,
            )
            .bind(&new_folder_id)
            .bind(name)
            .bind(&color)
            .bind(next_order)
            .bind(&now)
            .bind(&now)
            .execute(pool)
            .await
            .map_err(|e| format!("Error creando carpeta '{}': {}", name, e))?;

            new_folder_id
        }
    };

    get_folder_by_id(pool, &id)
        .await?
        .ok_or_else(|| "Error recuperando carpeta guardada.".into())
}

pub async fn list_active_link_ids_in_folder(
    pool: &SqlitePool,
    folder_id: &str,
) -> Result<Vec<String>, String> {
    let rows: Vec<(String,)> =
        sqlx::query_as("SELECT id FROM links WHERE folder_id = ?1 AND deleted_at IS NULL")
            .bind(folder_id)
            .fetch_all(pool)
            .await
            .map_err(|e| format!("Error consultando links de carpeta '{}': {}", folder_id, e))?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}

/// Deletes a folder (`ON DELETE SET NULL` keeps all its links intact in "Sin carpeta").
/// Returns the IDs of active links that were in this folder so they can be reindexed.
pub async fn delete_folder(pool: &SqlitePool, id: &str) -> Result<Vec<String>, String> {
    let affected_ids = list_active_link_ids_in_folder(pool, id).await?;

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Error iniciando transacción de borrado de carpeta: {}", e))?;

    sqlx::query("UPDATE links SET folder_id = NULL WHERE folder_id = ?1")
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Error desvinculando links de carpeta '{}': {}", id, e))?;

    sqlx::query("DELETE FROM link_folders WHERE id = ?1")
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Error eliminando carpeta '{}': {}", id, e))?;

    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando borrado de carpeta: {}", e))?;

    Ok(affected_ids)
}
