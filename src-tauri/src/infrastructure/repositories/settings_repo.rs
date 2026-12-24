use serde_json::Value;
use sqlx::SqlitePool;

use crate::domain::common::now_iso;

pub async fn get_setting(pool: &SqlitePool, key: &str) -> Result<Option<Value>, String> {
    let row: Option<(String,)> =
        sqlx::query_as("SELECT value_json FROM app_settings WHERE key = ?1")
            .bind(key)
            .fetch_optional(pool)
            .await
            .map_err(|e| format!("Error leyendo configuración '{}': {}", key, e))?;

    match row {
        Some((raw_json,)) => {
            let parsed: Value = serde_json::from_str(&raw_json)
                .map_err(|e| format!("JSON inválido en app_settings['{}']: {}", key, e))?;
            Ok(Some(parsed))
        }
        None => Ok(None),
    }
}

pub async fn set_setting(pool: &SqlitePool, key: &str, value: &Value) -> Result<(), String> {
    if key.trim().is_empty() {
        return Err("La clave de configuración no puede estar vacía".into());
    }

    let raw_json = serde_json::to_string(value)
        .map_err(|e| format!("Error serializando valor de configuración: {}", e))?;
    let now = now_iso();

    sqlx::query(
        r#"
        INSERT INTO app_settings (key, value_json, updated_at)
        VALUES (?1, ?2, ?3)
        ON CONFLICT(key) DO UPDATE SET
            value_json = excluded.value_json,
            updated_at = excluded.updated_at
        "#,
    )
    .bind(key.trim())
    .bind(&raw_json)
    .bind(&now)
    .execute(pool)
    .await
    .map_err(|e| format!("Error guardando configuración '{}': {}", key, e))?;

    Ok(())
}

pub async fn delete_setting(pool: &SqlitePool, key: &str) -> Result<bool, String> {
    let res = sqlx::query("DELETE FROM app_settings WHERE key = ?1")
        .bind(key.trim())
        .execute(pool)
        .await
        .map_err(|e| format!("Error eliminando configuración '{}': {}", key, e))?;

    Ok(res.rows_affected() > 0)
}
