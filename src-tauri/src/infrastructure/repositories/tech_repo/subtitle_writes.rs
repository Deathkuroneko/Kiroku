use sqlx::SqlitePool;

use crate::domain::common::{new_id, now_iso};
use crate::domain::tech::{TechSubtitle, TechSubtitleInput};

pub async fn save_subtitle(
    pool: &SqlitePool,
    id_opt: Option<&str>,
    input: &TechSubtitleInput,
) -> Result<TechSubtitle, String> {
    input.validate()?;
    let name = input.name.trim().to_string();
    let is_primary_int = if input.is_primary { 1_i64 } else { 0_i64 };
    let now = now_iso();
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;

    let id = match id_opt {
        Some(existing_id) => {
            let res = sqlx::query(
                "UPDATE tech_subtitles SET category_id = ?1, name = ?2, is_primary = ?3, updated_at = ?4 WHERE id = ?5 AND deleted_at IS NULL",
            )
            .bind(&input.category_id)
            .bind(&name)
            .bind(is_primary_int)
            .bind(&now)
            .bind(existing_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Error actualizando subtítulo Tech: {}", e))?;
            if res.rows_affected() == 0 {
                return Err(format!("Subtítulo Tech no encontrado: {}", existing_id));
            }
            existing_id.to_string()
        }
        None => {
            let new_sub_id = new_id();
            let (next_pos,): (i64,) = sqlx::query_as(
                "SELECT COALESCE(MAX(position) + 1, 0) FROM tech_subtitles WHERE category_id = ?1 AND deleted_at IS NULL",
            )
            .bind(&input.category_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(|e| format!("Error calculando posición de subtítulo: {}", e))?;

            sqlx::query(
                "INSERT INTO tech_subtitles (id, category_id, name, is_primary, position, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
            )
            .bind(&new_sub_id)
            .bind(&input.category_id)
            .bind(&name)
            .bind(is_primary_int)
            .bind(next_pos)
            .bind(&now)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Error creando subtítulo Tech: {}", e))?;
            new_sub_id
        }
    };

    sqlx::query("DELETE FROM tech_subtitle_links WHERE secondary_subtitle_id = ?1")
        .bind(&id)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Error limpiando asociaciones de subtítulo: {}", e))?;

    if !input.is_primary {
        for primary_id in &input.linked_primary_ids {
            let trimmed = primary_id.trim();
            if trimmed.is_empty() || trimmed == id {
                continue;
            }
            sqlx::query(
                "INSERT OR IGNORE INTO tech_subtitle_links (secondary_subtitle_id, primary_subtitle_id) VALUES (?1, ?2)",
            )
            .bind(&id)
            .bind(trimmed)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Error creando asociación cruzada: {}", e))?;
        }
    }

    tx.commit().await.map_err(|e| e.to_string())?;

    sqlx::query_as::<_, TechSubtitle>(
        "SELECT id, category_id, name, is_primary, position, created_at, updated_at, deleted_at FROM tech_subtitles WHERE id = ?1",
    )
    .bind(&id)
    .fetch_one(pool)
    .await
    .map_err(|e| format!("Error leyendo subtítulo Tech guardado: {}", e))
}

pub async fn soft_delete_subtitle(pool: &SqlitePool, id: &str) -> Result<Vec<String>, String> {
    let now = now_iso();
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;

    let snippet_ids: Vec<(String,)> = sqlx::query_as(
        "SELECT id FROM tech_snippets WHERE subtitle_id = ?1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| format!("Error consultando snippets del subtítulo: {}", e))?;

    sqlx::query(
        "UPDATE tech_snippets SET deleted_at = ?1, updated_at = ?1 WHERE subtitle_id = ?2 AND deleted_at IS NULL",
    )
    .bind(&now)
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error eliminando snippets del subtítulo: {}", e))?;

    sqlx::query(
        "UPDATE tech_subtitles SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
    )
    .bind(&now)
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Error eliminando subtítulo Tech: {}", e))?;

    tx.commit().await.map_err(|e| e.to_string())?;
    Ok(snippet_ids.into_iter().map(|(i,)| i).collect())
}

pub async fn reorder_subtitles(
    pool: &SqlitePool,
    category_id: &str,
    ordered_ids: &[String],
) -> Result<(), String> {
    let now = now_iso();
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;
    for (idx, id) in ordered_ids.iter().enumerate() {
        sqlx::query(
            "UPDATE tech_subtitles SET position = ?1, updated_at = ?2 WHERE id = ?3 AND category_id = ?4 AND deleted_at IS NULL",
        )
        .bind(idx as i64)
        .bind(&now)
        .bind(id)
        .bind(category_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Error reordenando subtítulos Tech: {}", e))?;
    }
    tx.commit().await.map_err(|e| e.to_string())
}
