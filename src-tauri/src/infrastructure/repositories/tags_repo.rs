use sqlx::SqlitePool;

use crate::domain::common::{new_id, now_iso};
use crate::domain::core::{Tag, TagInput};

pub async fn list_active(pool: &SqlitePool) -> Result<Vec<Tag>, String> {
    sqlx::query_as::<_, Tag>(
        r#"
        SELECT id, color, name_es, name_en, name_jp, name_romaji,
               aliases_text, created_at, updated_at, deleted_at
        FROM tags
        WHERE deleted_at IS NULL
        ORDER BY name_es COLLATE NOCASE ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error listando tags activos: {}", e))
}

pub async fn find_by_id(pool: &SqlitePool, id: &str) -> Result<Option<Tag>, String> {
    sqlx::query_as::<_, Tag>(
        r#"
        SELECT id, color, name_es, name_en, name_jp, name_romaji,
               aliases_text, created_at, updated_at, deleted_at
        FROM tags
        WHERE id = ?1 AND deleted_at IS NULL
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .map_err(|e| format!("Error buscando tag por id: {}", e))
}

pub async fn create(pool: &SqlitePool, input: &TagInput) -> Result<Tag, String> {
    input.validate()?;

    let id = new_id();
    let now = now_iso();
    let color = input
        .color
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("blue")
        .to_string();
    let name_es = input.name_es.trim().to_string();

    sqlx::query(
        r#"
        INSERT INTO tags (
            id, color, name_es, name_en, name_jp, name_romaji,
            aliases_text, created_at, updated_at, deleted_at
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, NULL)
        "#,
    )
    .bind(&id)
    .bind(&color)
    .bind(&name_es)
    .bind(&input.name_en)
    .bind(&input.name_jp)
    .bind(&input.name_romaji)
    .bind(&input.aliases_text)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .map_err(|e| format!("Error creando tag: {}", e))?;

    Ok(Tag {
        id,
        color,
        name_es,
        name_en: input.name_en.clone(),
        name_jp: input.name_jp.clone(),
        name_romaji: input.name_romaji.clone(),
        aliases_text: input.aliases_text.clone(),
        created_at: now.clone(),
        updated_at: now,
        deleted_at: None,
    })
}

pub async fn update(pool: &SqlitePool, id: &str, input: &TagInput) -> Result<Tag, String> {
    input.validate()?;

    let now = now_iso();
    let color = input
        .color
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("blue")
        .to_string();
    let name_es = input.name_es.trim().to_string();

    let result = sqlx::query(
        r#"
        UPDATE tags
        SET color = ?1,
            name_es = ?2,
            name_en = ?3,
            name_jp = ?4,
            name_romaji = ?5,
            aliases_text = ?6,
            updated_at = ?7
        WHERE id = ?8 AND deleted_at IS NULL
        "#,
    )
    .bind(&color)
    .bind(&name_es)
    .bind(&input.name_en)
    .bind(&input.name_jp)
    .bind(&input.name_romaji)
    .bind(&input.aliases_text)
    .bind(&now)
    .bind(id)
    .execute(pool)
    .await
    .map_err(|e| format!("Error actualizando tag: {}", e))?;

    if result.rows_affected() == 0 {
        return Err(format!("Tag no encontrado o eliminado: {}", id));
    }

    find_by_id(pool, id)
        .await?
        .ok_or_else(|| format!("Tag no encontrado tras actualizar: {}", id))
}

pub async fn soft_delete(pool: &SqlitePool, id: &str) -> Result<bool, String> {
    let now = now_iso();
    let result = sqlx::query(
        r#"
        UPDATE tags
        SET deleted_at = ?1, updated_at = ?1
        WHERE id = ?2 AND deleted_at IS NULL
        "#,
    )
    .bind(&now)
    .bind(id)
    .execute(pool)
    .await
    .map_err(|e| format!("Error aplicando soft delete al tag: {}", e))?;

    Ok(result.rows_affected() > 0)
}
