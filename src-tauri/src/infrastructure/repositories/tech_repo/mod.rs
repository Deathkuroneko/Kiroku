mod placement;
mod queries;
mod snippet_writes;
mod subtitle_writes;
mod tree_queries;

use sqlx::SqlitePool;

use crate::domain::common::{new_id, now_iso};
use crate::domain::tech::{TechCategory, TechCategoryInput, TechTitle, TechTitleInput};

pub use queries::{
    get_snippet_by_id, list_gallery_items, list_snippets_paginated, list_trash_snippets,
};
pub use snippet_writes::{
    hard_delete_snippet, restore_snippet, save_snippet, soft_delete_snippet,
    toggle_block_collapsed, toggle_favorite,
};
pub use subtitle_writes::{reorder_subtitles, save_subtitle, soft_delete_subtitle};
pub use tree_queries::{get_subtitle_associations, list_primary_subtitles, list_tree};

pub async fn save_title(
    pool: &SqlitePool,
    id_opt: Option<&str>,
    input: &TechTitleInput,
) -> Result<TechTitle, String> {
    input.validate()?;
    let name = input.name.trim().to_string();
    let now = now_iso();

    let id = match id_opt {
        Some(existing_id) => {
            let res = sqlx::query(
                "UPDATE tech_titles SET name = ?1, updated_at = ?2 WHERE id = ?3 AND deleted_at IS NULL",
            )
            .bind(&name)
            .bind(&now)
            .bind(existing_id)
            .execute(pool)
            .await
            .map_err(|e| format!("Error actualizando título Tech: {}", e))?;
            if res.rows_affected() == 0 {
                return Err(format!("Título Tech no encontrado: {}", existing_id));
            }
            existing_id.to_string()
        }
        None => {
            let new_title_id = new_id();
            let (next_pos,): (i64,) = sqlx::query_as(
                "SELECT COALESCE(MAX(position) + 1, 0) FROM tech_titles WHERE deleted_at IS NULL",
            )
            .fetch_one(pool)
            .await
            .map_err(|e| format!("Error calculando posición de título Tech: {}", e))?;

            sqlx::query(
                "INSERT INTO tech_titles (id, name, position, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)",
            )
            .bind(&new_title_id)
            .bind(&name)
            .bind(next_pos)
            .bind(&now)
            .execute(pool)
            .await
            .map_err(|e| format!("Error creando título Tech: {}", e))?;
            new_title_id
        }
    };

    sqlx::query_as::<_, TechTitle>(
        "SELECT id, name, position, created_at, updated_at, deleted_at FROM tech_titles WHERE id = ?1",
    )
    .bind(&id)
    .fetch_one(pool)
    .await
    .map_err(|e| format!("Error leyendo título Tech guardado: {}", e))
}

pub async fn soft_delete_title(pool: &SqlitePool, id: &str) -> Result<Vec<String>, String> {
    let now = now_iso();
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;

    let snippet_ids: Vec<(String,)> = sqlx::query_as(
        r#"
        SELECT s.id
        FROM tech_snippets s
        INNER JOIN tech_subtitles sub ON sub.id = s.subtitle_id
        INNER JOIN tech_categories c ON c.id = sub.category_id
        WHERE c.title_id = ?1 AND s.deleted_at IS NULL
        "#,
    )
    .bind(id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| format!("Error consultando snippets del título Tech: {}", e))?;

    sqlx::query(
        r#"
        UPDATE tech_snippets SET deleted_at = ?1, updated_at = ?1
        WHERE subtitle_id IN (
            SELECT sub.id FROM tech_subtitles sub
            INNER JOIN tech_categories c ON c.id = sub.category_id
            WHERE c.title_id = ?2
        ) AND deleted_at IS NULL
        "#,
    )
    .bind(&now)
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error eliminando snippets del título Tech: {}", e))?;

    sqlx::query(
        r#"
        UPDATE tech_subtitles SET deleted_at = ?1, updated_at = ?1
        WHERE category_id IN (SELECT id FROM tech_categories WHERE title_id = ?2)
          AND deleted_at IS NULL
        "#,
    )
    .bind(&now)
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error eliminando subtítulos del título Tech: {}", e))?;

    sqlx::query(
        "UPDATE tech_categories SET deleted_at = ?1, updated_at = ?1 WHERE title_id = ?2 AND deleted_at IS NULL",
    )
    .bind(&now)
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error eliminando categorías del título Tech: {}", e))?;

    sqlx::query(
        "UPDATE tech_titles SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
    )
    .bind(&now)
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error eliminando título Tech: {}", e))?;

    tx.commit().await.map_err(|e| e.to_string())?;
    Ok(snippet_ids.into_iter().map(|(i,)| i).collect())
}

pub async fn reorder_titles(pool: &SqlitePool, ordered_ids: &[String]) -> Result<(), String> {
    let now = now_iso();
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;
    for (idx, id) in ordered_ids.iter().enumerate() {
        sqlx::query(
            "UPDATE tech_titles SET position = ?1, updated_at = ?2 WHERE id = ?3 AND deleted_at IS NULL",
        )
        .bind(idx as i64)
        .bind(&now)
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Error reordenando títulos Tech: {}", e))?;
    }
    tx.commit().await.map_err(|e| e.to_string())
}

pub async fn save_category(
    pool: &SqlitePool,
    id_opt: Option<&str>,
    input: &TechCategoryInput,
) -> Result<TechCategory, String> {
    input.validate()?;
    let name = input.name.trim().to_string();
    let color = input
        .color
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("blue")
        .to_string();
    let now = now_iso();

    let id = match id_opt {
        Some(existing_id) => {
            let res = sqlx::query(
                "UPDATE tech_categories SET title_id = ?1, name = ?2, color = ?3, updated_at = ?4 WHERE id = ?5 AND deleted_at IS NULL",
            )
            .bind(&input.title_id)
            .bind(&name)
            .bind(&color)
            .bind(&now)
            .bind(existing_id)
            .execute(pool)
            .await
            .map_err(|e| format!("Error actualizando categoría Tech: {}", e))?;
            if res.rows_affected() == 0 {
                return Err(format!("Categoría Tech no encontrada: {}", existing_id));
            }
            existing_id.to_string()
        }
        None => {
            let new_cat_id = new_id();
            let (next_pos,): (i64,) = sqlx::query_as(
                "SELECT COALESCE(MAX(position) + 1, 0) FROM tech_categories WHERE title_id = ?1 AND deleted_at IS NULL",
            )
            .bind(&input.title_id)
            .fetch_one(pool)
            .await
            .map_err(|e| format!("Error calculando posición de categoría: {}", e))?;

            sqlx::query(
                "INSERT INTO tech_categories (id, title_id, name, color, position, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
            )
            .bind(&new_cat_id)
            .bind(&input.title_id)
            .bind(&name)
            .bind(&color)
            .bind(next_pos)
            .bind(&now)
            .execute(pool)
            .await
            .map_err(|e| format!("Error creando categoría Tech: {}", e))?;
            new_cat_id
        }
    };

    sqlx::query_as::<_, TechCategory>(
        "SELECT id, title_id, name, color, position, created_at, updated_at, deleted_at FROM tech_categories WHERE id = ?1",
    )
    .bind(&id)
    .fetch_one(pool)
    .await
    .map_err(|e| format!("Error leyendo categoría Tech guardada: {}", e))
}

pub async fn soft_delete_category(pool: &SqlitePool, id: &str) -> Result<Vec<String>, String> {
    let now = now_iso();
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;

    let snippet_ids: Vec<(String,)> = sqlx::query_as(
        r#"
        SELECT s.id FROM tech_snippets s
        INNER JOIN tech_subtitles sub ON sub.id = s.subtitle_id
        WHERE sub.category_id = ?1 AND s.deleted_at IS NULL
        "#,
    )
    .bind(id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| format!("Error consultando snippets de categoría: {}", e))?;

    sqlx::query(
        r#"
        UPDATE tech_snippets SET deleted_at = ?1, updated_at = ?1
        WHERE subtitle_id IN (SELECT id FROM tech_subtitles WHERE category_id = ?2)
          AND deleted_at IS NULL
        "#,
    )
    .bind(&now)
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error eliminando snippets de categoría: {}", e))?;

    sqlx::query(
        "UPDATE tech_subtitles SET deleted_at = ?1, updated_at = ?1 WHERE category_id = ?2 AND deleted_at IS NULL",
    )
    .bind(&now)
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error eliminando subtítulos de categoría: {}", e))?;

    sqlx::query(
        "UPDATE tech_categories SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
    )
    .bind(&now)
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error eliminando categoría Tech: {}", e))?;

    tx.commit().await.map_err(|e| e.to_string())?;
    Ok(snippet_ids.into_iter().map(|(i,)| i).collect())
}

pub async fn reorder_categories(
    pool: &SqlitePool,
    title_id: &str,
    ordered_ids: &[String],
) -> Result<(), String> {
    let now = now_iso();
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;
    for (idx, id) in ordered_ids.iter().enumerate() {
        sqlx::query(
            "UPDATE tech_categories SET position = ?1, updated_at = ?2 WHERE id = ?3 AND title_id = ?4 AND deleted_at IS NULL",
        )
        .bind(idx as i64)
        .bind(&now)
        .bind(id)
        .bind(title_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Error reordenando categorías Tech: {}", e))?;
    }
    tx.commit().await.map_err(|e| e.to_string())
}
