use serde::{Deserialize, Serialize};
use sqlx::FromRow;

pub const VALID_LOCATION_TYPES: [&str; 3] = ["pc", "server", "external"];

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Attachment {
    pub id: String,
    pub sha256_hash: String,
    pub category: String,
    pub relative_path: String,
    pub thumb_path: String,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub size_bytes: Option<i64>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttachmentUpsertInput {
    pub sha256_hash: String,
    pub category: String,
    pub relative_path: String,
    pub thumb_path: String,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub size_bytes: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct StorageRoot {
    pub id: String,
    pub name: String,
    pub location_type: String,
    pub path_windows: Option<String>,
    pub path_linux: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageRootInput {
    pub name: String,
    pub location_type: String,
    pub path_windows: Option<String>,
    pub path_linux: Option<String>,
    pub notes: Option<String>,
}

impl StorageRootInput {
    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("El nombre de la raíz de almacenamiento no puede estar vacío".into());
        }
        if !VALID_LOCATION_TYPES.contains(&self.location_type.as_str()) {
            return Err(format!(
                "Tipo de ubicación inválido '{}'. Permitidos: pc, server, external.",
                self.location_type
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Tag {
    pub id: String,
    pub color: String,
    pub name_es: String,
    pub name_en: Option<String>,
    pub name_jp: Option<String>,
    pub name_romaji: Option<String>,
    pub aliases_text: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagInput {
    pub color: Option<String>,
    pub name_es: String,
    pub name_en: Option<String>,
    pub name_jp: Option<String>,
    pub name_romaji: Option<String>,
    pub aliases_text: Option<String>,
}

impl TagInput {
    pub fn validate(&self) -> Result<(), String> {
        if self.name_es.trim().is_empty() {
            return Err("El nombre en español del tag (name_es) es obligatorio".into());
        }
        Ok(())
    }
}
