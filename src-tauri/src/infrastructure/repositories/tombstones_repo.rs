use serde::{Deserialize, Serialize};
use sqlx::{Executor, FromRow, QueryBuilder, Sqlite, SqlitePool};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DeletionTombstone {
    pub entity_id: String,
    pub module: String,
    pub deleted_at: String,
}

pub async fn record_tombstone<'e, E>(
    executor: E,
    module: &str,
    entity_id: &str,
    deleted_at: &str,
) -> Result<(), String>
where
    E: Executor<'e, Database = Sqlite>,
{
    let id = entity_id.trim();
    if id.is_empty() {
        return Ok(());
    }
    sqlx::query(
        r#"
        INSERT INTO deletion_tombstones (entity_id, module, deleted_at)
        VALUES (?1, ?2, ?3)
        ON CONFLICT(module, entity_id) DO UPDATE SET
            deleted_at = excluded.deleted_at
        "#,
    )
    .bind(id)
    .bind(module)
    .bind(deleted_at)
    .execute(executor)
    .await
    .map_err(|e| format!("Error registrando lápida ({}:{}): {}", module, id, e))?;
    Ok(())
}

pub async fn record_tombstones_batch(
    pool: &SqlitePool,
    module: &str,
    entity_ids: &[String],
    deleted_at: &str,
) -> Result<(), String> {
    if entity_ids.is_empty() {
        return Ok(());
    }
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Error iniciando transacción de lápidas: {}", e))?;
    for id in entity_ids {
        record_tombstone(&mut *tx, module, id, deleted_at).await?;
    }
    tx.commit()
        .await
        .map_err(|e| format!("Error confirmando lápidas: {}", e))?;
    Ok(())
}

pub async fn clear_tombstone<'e, E>(
    executor: E,
    module: &str,
    entity_id: &str,
) -> Result<(), String>
where
    E: Executor<'e, Database = Sqlite>,
{
    let id = entity_id.trim();
    if id.is_empty() {
        return Ok(());
    }
    sqlx::query("DELETE FROM deletion_tombstones WHERE module = ?1 AND entity_id = ?2")
        .bind(module)
        .bind(id)
        .execute(executor)
        .await
        .map_err(|e| format!("Error limpiando lápida ({}:{}): {}", module, id, e))?;
    Ok(())
}

pub async fn list_tombstones_for_modules(
    pool: &SqlitePool,
    modules: &[&str],
) -> Result<Vec<DeletionTombstone>, String> {
    if modules.is_empty() {
        return Ok(Vec::new());
    }
    let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        "SELECT entity_id, module, deleted_at FROM deletion_tombstones WHERE module IN (",
    );
    let mut sep = qb.separated(", ");
    for m in modules {
        sep.push_bind(*m);
    }
    sep.push_unseparated(") ORDER BY deleted_at DESC");

    qb.build_query_as::<DeletionTombstone>()
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error listando lápidas: {}", e))
}
