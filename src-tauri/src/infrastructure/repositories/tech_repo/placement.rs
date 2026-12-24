use sqlx::SqliteConnection;

use crate::domain::common::new_id;

const SYSTEM_DIRECT_NAME: &str = "__direct__";

fn non_empty(opt: Option<&str>) -> Option<&str> {
    opt.map(str::trim).filter(|s| !s.is_empty())
}

async fn get_or_create_default_subtitle_tx(
    conn: &mut SqliteConnection,
    category_id: &str,
    now: &str,
) -> Result<String, String> {
    let existing: Option<(String, Option<String>)> = sqlx::query_as(
        "SELECT id, deleted_at FROM tech_subtitles WHERE category_id = ?1 AND is_system_default = 1 LIMIT 1",
    )
    .bind(category_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|e| format!("Error buscando subtítulo directo: {}", e))?;

    if let Some((id, deleted_at)) = existing {
        if deleted_at.is_some() {
            sqlx::query(
                "UPDATE tech_subtitles SET deleted_at = NULL, updated_at = ?1 WHERE id = ?2",
            )
            .bind(now)
            .bind(&id)
            .execute(&mut *conn)
            .await
            .map_err(|e| format!("Error restaurando subtítulo directo: {}", e))?;
        }
        return Ok(id);
    }

    let id = new_id();
    sqlx::query(
        r#"
        INSERT INTO tech_subtitles (
            id, category_id, name, is_primary, is_system_default, position, created_at, updated_at
        )
        VALUES (?1, ?2, ?3, 0, 1, -1, ?4, ?4)
        "#,
    )
    .bind(&id)
    .bind(category_id)
    .bind(SYSTEM_DIRECT_NAME)
    .bind(now)
    .execute(&mut *conn)
    .await
    .map_err(|e| format!("Error creando subtítulo directo: {}", e))?;

    Ok(id)
}

async fn get_or_create_default_category_tx(
    conn: &mut SqliteConnection,
    title_id: &str,
    now: &str,
) -> Result<String, String> {
    let existing: Option<(String, Option<String>)> = sqlx::query_as(
        "SELECT id, deleted_at FROM tech_categories WHERE title_id = ?1 AND is_system_default = 1 LIMIT 1",
    )
    .bind(title_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|e| format!("Error buscando categoría directa: {}", e))?;

    if let Some((id, deleted_at)) = existing {
        if deleted_at.is_some() {
            sqlx::query(
                "UPDATE tech_categories SET deleted_at = NULL, updated_at = ?1 WHERE id = ?2",
            )
            .bind(now)
            .bind(&id)
            .execute(&mut *conn)
            .await
            .map_err(|e| format!("Error restaurando categoría directa: {}", e))?;
        }
        return Ok(id);
    }

    let id = new_id();
    sqlx::query(
        r#"
        INSERT INTO tech_categories (
            id, title_id, name, color, is_system_default, position, created_at, updated_at
        )
        VALUES (?1, ?2, ?3, 'slate', 1, -1, ?4, ?4)
        "#,
    )
    .bind(&id)
    .bind(title_id)
    .bind(SYSTEM_DIRECT_NAME)
    .bind(now)
    .execute(&mut *conn)
    .await
    .map_err(|e| format!("Error creando categoría directa: {}", e))?;

    Ok(id)
}

/// Resolves the target `subtitle_id` for a Tech snippet inside an active transaction,
/// automatically creating hidden `is_system_default = 1` category/subtitle nodes when
/// saving directly under a Title or Category.
pub async fn resolve_target_subtitle_tx(
    conn: &mut SqliteConnection,
    title_id_opt: Option<&str>,
    category_id_opt: Option<&str>,
    subtitle_id_opt: Option<&str>,
    now: &str,
) -> Result<String, String> {
    if let Some(sub_id) = non_empty(subtitle_id_opt) {
        return Ok(sub_id.to_string());
    }
    if let Some(cat_id) = non_empty(category_id_opt) {
        return get_or_create_default_subtitle_tx(conn, cat_id, now).await;
    }
    if let Some(title_id) = non_empty(title_id_opt) {
        let cat_id = get_or_create_default_category_tx(conn, title_id, now).await?;
        return get_or_create_default_subtitle_tx(conn, &cat_id, now).await;
    }
    Err("Debe seleccionar un título, categoría o subtítulo para el snippet".into())
}
