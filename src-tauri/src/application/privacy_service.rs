use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;

use crate::domain::common::new_id;
use crate::infrastructure::repositories::settings_repo;

pub const VAULT_PIN_SETTING_KEY: &str = "vault_pin";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredVaultPin {
    salt: String,
    hash: String,
}

fn validate_pin_format(pin: &str) -> Result<(), String> {
    if pin.len() < 4 || pin.len() > 8 || !pin.bytes().all(|b| b.is_ascii_digit()) {
        return Err("El PIN debe tener entre 4 y 8 dígitos numéricos.".into());
    }
    Ok(())
}

fn hash_pin(salt: &str, pin: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(salt.as_bytes());
    hasher.update(pin.as_bytes());
    hex::encode(hasher.finalize())
}

fn constant_time_eq(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0_u8;
    for (&x, &y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

async fn load_stored_pin(pool: &SqlitePool) -> Result<Option<StoredVaultPin>, String> {
    let Some(val) = settings_repo::get_setting(pool, VAULT_PIN_SETTING_KEY).await? else {
        return Ok(None);
    };
    let parsed: StoredVaultPin = serde_json::from_value(val)
        .map_err(|e| format!("Formato de PIN almacenado inválido: {}", e))?;
    Ok(Some(parsed))
}

pub async fn get_pin_status(pool: &SqlitePool) -> Result<bool, String> {
    Ok(load_stored_pin(pool).await?.is_some())
}

pub async fn verify_pin(pool: &SqlitePool, pin: &str) -> Result<bool, String> {
    let Some(stored) = load_stored_pin(pool).await? else {
        return Ok(false);
    };
    let candidate = hash_pin(&stored.salt, pin);
    Ok(constant_time_eq(&stored.hash, &candidate))
}

pub async fn set_pin(
    pool: &SqlitePool,
    current_pin: Option<&str>,
    new_pin: &str,
) -> Result<(), String> {
    validate_pin_format(new_pin)?;

    if load_stored_pin(pool).await?.is_some() {
        let Some(curr) = current_pin else {
            return Err("Debes introducir el PIN actual para cambiarlo.".into());
        };
        if !verify_pin(pool, curr).await? {
            return Err("El PIN actual es incorrecto.".into());
        }
    }

    let salt = new_id();
    let hash = hash_pin(&salt, new_pin);
    let value = serde_json::to_value(StoredVaultPin { salt, hash })
        .map_err(|e| format!("Error serializando PIN: {}", e))?;

    settings_repo::set_setting(pool, VAULT_PIN_SETTING_KEY, &value).await
}

pub async fn remove_pin(pool: &SqlitePool, current_pin: &str) -> Result<(), String> {
    if load_stored_pin(pool).await?.is_none() {
        return Ok(());
    }
    if !verify_pin(pool, current_pin).await? {
        return Err("El PIN actual es incorrecto.".into());
    }
    let _ = settings_repo::delete_setting(pool, VAULT_PIN_SETTING_KEY).await?;
    Ok(())
}
