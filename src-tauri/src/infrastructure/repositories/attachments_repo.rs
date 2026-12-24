use sqlx::{SqliteConnection, SqlitePool};

use crate::domain::common::{new_id, now_iso};
use crate::domain::core::{Attachment, AttachmentUpsertInput};

pub async fn upsert_by_hash(
    pool: &SqlitePool,
    input: &AttachmentUpsertInput,
) -> Result<Attachment, String> {
    let mut conn = pool
        .acquire()
        .await
        .map_err(|e| format!("Error obteniendo conexión SQLite: {}", e))?;
    upsert_by_hash_conn(&mut conn, input).await
}

pub async fn upsert_by_hash_conn(
    conn: &mut SqliteConnection,
    input: &AttachmentUpsertInput,
) -> Result<Attachment, String> {
    if let Some(existing) = find_by_hash_conn(conn, &input.sha256_hash).await? {
        return Ok(existing);
    }

    let id = new_id();
    let created_at = now_iso();

    sqlx::query(
        r#"
        INSERT INTO attachments (
            id, sha256_hash, category, relative_path, thumb_path,
            width, height, size_bytes, created_at
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
        "#,
    )
    .bind(&id)
    .bind(&input.sha256_hash)
    .bind(&input.category)
    .bind(&input.relative_path)
    .bind(&input.thumb_path)
    .bind(input.width)
    .bind(input.height)
    .bind(input.size_bytes)
    .bind(&created_at)
    .execute(&mut *conn)
    .await
    .map_err(|e| format!("Error guardando attachment en SQLite: {}", e))?;

    Ok(Attachment {
        id,
        sha256_hash: input.sha256_hash.clone(),
        category: input.category.clone(),
        relative_path: input.relative_path.clone(),
        thumb_path: input.thumb_path.clone(),
        width: input.width,
        height: input.height,
        size_bytes: input.size_bytes,
        created_at,
    })
}

pub async fn find_by_hash_conn(
    conn: &mut SqliteConnection,
    sha256_hash: &str,
) -> Result<Option<Attachment>, String> {
    sqlx::query_as::<_, Attachment>(
        r#"
        SELECT id, sha256_hash, category, relative_path, thumb_path,
               width, height, size_bytes, created_at
        FROM attachments
        WHERE sha256_hash = ?1
        "#,
    )
    .bind(sha256_hash)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|e| format!("Error buscando attachment por hash: {}", e))
}

pub async fn find_by_id(pool: &SqlitePool, id: &str) -> Result<Option<Attachment>, String> {
    sqlx::query_as::<_, Attachment>(
        r#"
        SELECT id, sha256_hash, category, relative_path, thumb_path,
               width, height, size_bytes, created_at
        FROM attachments
        WHERE id = ?1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .map_err(|e| format!("Error buscando attachment por id: {}", e))
}

pub async fn find_orphans(pool: &SqlitePool) -> Result<Vec<Attachment>, String> {
    sqlx::query_as::<_, Attachment>(
        r#"
        SELECT a.id, a.sha256_hash, a.category, a.relative_path, a.thumb_path,
               a.width, a.height, a.size_bytes, a.created_at
        FROM attachments a
        WHERE NOT EXISTS (SELECT 1 FROM tech_snippets s WHERE s.attachment_id = a.id)
          AND NOT EXISTS (SELECT 1 FROM media_items m WHERE m.attachment_id = a.id)
          AND NOT EXISTS (SELECT 1 FROM vault_items v WHERE v.attachment_id = a.id)
        ORDER BY a.created_at ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error buscando attachments huérfanos: {}", e))
}

pub async fn delete_by_id(pool: &SqlitePool, id: &str) -> Result<bool, String> {
    let result = sqlx::query("DELETE FROM attachments WHERE id = ?1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| format!("Error eliminando attachment: {}", e))?;

    Ok(result.rows_affected() > 0)
}
