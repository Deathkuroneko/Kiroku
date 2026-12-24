use sqlx::SqlitePool;

use super::placement::resolve_target_subtitle_tx;
use super::queries::get_snippet_by_id;
use crate::domain::common::{new_id, now_iso};
use crate::domain::tech::{TechSnippetDto, TechSnippetInput};

pub async fn save_snippet(
    pool: &SqlitePool,
    id_opt: Option<&str>,
    input: &TechSnippetInput,
) -> Result<TechSnippetDto, String> {
    input.validate()?;
    let now = now_iso();
    let title = input.title.trim().to_string();
    let fav_int = if input.is_favorite { 1_i64 } else { 0_i64 };

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Error iniciando transacción de snippet Tech: {}", e))?;

    let target_subtitle_id = resolve_target_subtitle_tx(
        &mut tx,
        input.title_id.as_deref(),
        input.category_id.as_deref(),
        input.subtitle_id.as_deref(),
        &now,
    )
    .await?;

    let snippet_id = match id_opt {
        Some(existing_id) => {
            let res = sqlx::query(
                r#"
                UPDATE tech_snippets
                SET subtitle_id = ?1, title = ?2, description = ?3,
                    is_favorite = ?4, attachment_id = ?5, updated_at = ?6
                WHERE id = ?7 AND deleted_at IS NULL
                "#,
            )
            .bind(&target_subtitle_id)
            .bind(&title)
            .bind(&input.description)
            .bind(fav_int)
            .bind(&input.attachment_id)
            .bind(&now)
            .bind(existing_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Error actualizando snippet Tech: {}", e))?;
            if res.rows_affected() == 0 {
                return Err(format!("Snippet Tech no encontrado: {}", existing_id));
            }
            existing_id.to_string()
        }
        None => {
            let new_snip_id = new_id();
            let (next_pos,): (i64,) = sqlx::query_as(
                "SELECT COALESCE(MAX(position) + 1, 0) FROM tech_snippets WHERE subtitle_id = ?1 AND deleted_at IS NULL",
            )
            .bind(&target_subtitle_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(|e| format!("Error calculando posición de snippet Tech: {}", e))?;

            sqlx::query(
                r#"
                INSERT INTO tech_snippets (
                    id, subtitle_id, title, description, is_favorite,
                    attachment_id, position, created_at, updated_at
                )
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8)
                "#,
            )
            .bind(&new_snip_id)
            .bind(&target_subtitle_id)
            .bind(&title)
            .bind(&input.description)
            .bind(fav_int)
            .bind(&input.attachment_id)
            .bind(next_pos)
            .bind(&now)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Error creando snippet Tech: {}", e))?;
            new_snip_id
        }
    };

    sqlx::query("DELETE FROM tech_snippet_blocks WHERE snippet_id = ?1")
        .bind(&snippet_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Error reemplazando bloques de snippet: {}", e))?;

    for (idx, block) in input.blocks.iter().enumerate() {
        let block_id = block
            .id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .unwrap_or_else(new_id);
        sqlx::query(
            r#"
            INSERT INTO tech_snippet_blocks (
                id, snippet_id, block_type, title, language, content, is_collapsed, position
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
            "#,
        )
        .bind(&block_id)
        .bind(&snippet_id)
        .bind(&block.block_type)
        .bind(&block.title)
        .bind(&block.language)
        .bind(&block.content)
        .bind(if block.is_collapsed { 1_i64 } else { 0_i64 })
        .bind(idx as i64)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Error guardando bloque de snippet: {}", e))?;
    }

    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando transacción de snippet Tech: {}", e))?;

    get_snippet_by_id(pool, &snippet_id)
        .await?
        .ok_or_else(|| "Snippet Tech no encontrado tras guardar".into())
}

pub async fn toggle_favorite(pool: &SqlitePool, id: &str) -> Result<bool, String> {
    let now = now_iso();
    let row: Option<(i64,)> = sqlx::query_as(
        "SELECT is_favorite FROM tech_snippets WHERE id = ?1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .map_err(|e| format!("Error leyendo favorito del snippet: {}", e))?;

    let Some((current,)) = row else {
        return Err(format!("Snippet Tech no encontrado: {}", id));
    };
    let next = if current == 0 { 1_i64 } else { 0_i64 };

    sqlx::query("UPDATE tech_snippets SET is_favorite = ?1, updated_at = ?2 WHERE id = ?3")
        .bind(next)
        .bind(&now)
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| format!("Error actualizando favorito: {}", e))?;

    Ok(next == 1)
}

pub async fn toggle_block_collapsed(pool: &SqlitePool, block_id: &str) -> Result<bool, String> {
    let row: Option<(i64,)> =
        sqlx::query_as("SELECT is_collapsed FROM tech_snippet_blocks WHERE id = ?1")
            .bind(block_id)
            .fetch_optional(pool)
            .await
            .map_err(|e| format!("Error leyendo estado del bloque: {}", e))?;

    let Some((current,)) = row else {
        return Err(format!("Bloque no encontrado: {}", block_id));
    };
    let next = if current == 0 { 1_i64 } else { 0_i64 };

    sqlx::query("UPDATE tech_snippet_blocks SET is_collapsed = ?1 WHERE id = ?2")
        .bind(next)
        .bind(block_id)
        .execute(pool)
        .await
        .map_err(|e| format!("Error actualizando colapso del bloque: {}", e))?;

    Ok(next == 1)
}

pub async fn soft_delete_snippet(pool: &SqlitePool, id: &str) -> Result<bool, String> {
    let now = now_iso();
    let res = sqlx::query(
        "UPDATE tech_snippets SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
    )
    .bind(&now)
    .bind(id)
    .execute(pool)
    .await
    .map_err(|e| format!("Error moviendo snippet a papelera: {}", e))?;
    Ok(res.rows_affected() > 0)
}

/// Restores a trashed Tech snippet and automatically restores any soft-deleted ancestors
/// (subtitle, category, title) so the snippet is immediately reachable in the tree.
pub async fn restore_snippet(pool: &SqlitePool, id: &str) -> Result<Option<TechSnippetDto>, String> {
    let now = now_iso();
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;

    let ancestors: Option<(String, String, String)> = sqlx::query_as(
        r#"
        SELECT s.subtitle_id, sub.category_id, c.title_id
        FROM tech_snippets s
        INNER JOIN tech_subtitles sub ON sub.id = s.subtitle_id
        INNER JOIN tech_categories c ON c.id = sub.category_id
        WHERE s.id = ?1 AND s.deleted_at IS NOT NULL
        "#,
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| format!("Error consultando ancestros del snippet: {}", e))?;

    let Some((sub_id, cat_id, title_id)) = ancestors else {
        return Ok(None);
    };

    sqlx::query("UPDATE tech_titles SET deleted_at = NULL, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NOT NULL")
        .bind(&now)
        .bind(&title_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
    sqlx::query("UPDATE tech_categories SET deleted_at = NULL, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NOT NULL")
        .bind(&now)
        .bind(&cat_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
    sqlx::query("UPDATE tech_subtitles SET deleted_at = NULL, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NOT NULL")
        .bind(&now)
        .bind(&sub_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
    sqlx::query("UPDATE tech_snippets SET deleted_at = NULL, updated_at = ?1 WHERE id = ?2")
        .bind(&now)
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;

    tx.commit().await.map_err(|e| e.to_string())?;
    get_snippet_by_id(pool, id).await
}

pub async fn hard_delete_snippet(pool: &SqlitePool, id: &str) -> Result<bool, String> {
    let res = sqlx::query("DELETE FROM tech_snippets WHERE id = ?1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| format!("Error eliminando definitivamente snippet Tech: {}", e))?;
    Ok(res.rows_affected() > 0)
}
