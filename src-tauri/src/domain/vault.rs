use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::domain::media::{CustomField, ExternalLink};

pub const VALID_VAULT_EXECUTION_TYPES: [&str; 6] = [
    "installable",
    "portable",
    "emulated",
    "apk",
    "web",
    "other",
];

pub const VALID_VAULT_STORAGE_STATUSES: [&str; 5] = [
    "pc",
    "server",
    "both",
    "deleted",
    "none",
];

pub const VALID_VAULT_STATUSES: [&str; 6] = [
    "pending",
    "seen",
    "playing",
    "completed",
    "paused",
    "dropped",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum VaultExecutionType {
    Installable,
    Portable,
    Emulated,
    Apk,
    Web,
    Other,
}

impl VaultExecutionType {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Installable => "installable",
            Self::Portable => "portable",
            Self::Emulated => "emulated",
            Self::Apk => "apk",
            Self::Web => "web",
            Self::Other => "other",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum VaultStorageStatus {
    Pc,
    Server,
    Both,
    Deleted,
    None,
}

impl VaultStorageStatus {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Pc => "pc",
            Self::Server => "server",
            Self::Both => "both",
            Self::Deleted => "deleted",
            Self::None => "none",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum VaultStatus {
    Pending,
    Seen,
    Playing,
    Completed,
    Paused,
    Dropped,
}

impl VaultStatus {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Seen => "seen",
            Self::Playing => "playing",
            Self::Completed => "completed",
            Self::Paused => "paused",
            Self::Dropped => "dropped",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct VaultItem {
    pub id: String,
    pub title: String,
    pub alt_title_en: Option<String>,
    pub alt_title_jp: Option<String>,
    pub alt_title_romaji: Option<String>,
    pub aliases_text: Option<String>,
    pub status: String,
    pub version_label: Option<String>,
    pub rating: Option<i64>,
    pub description: Option<String>,
    pub notes: Option<String>,
    pub attachment_id: Option<String>,
    pub execution_type: String,
    pub storage_status: String,
    pub storage_root_id: Option<String>,
    pub relative_folder: Option<String>,
    pub file_name: Option<String>,
    pub file_ext: Option<String>,
    pub file_size_bytes: Option<i64>,
    pub links_json: String,
    pub custom_fields_json: String,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultItemDto {
    pub id: String,
    pub title: String,
    pub alt_title_en: Option<String>,
    pub alt_title_jp: Option<String>,
    pub alt_title_romaji: Option<String>,
    pub aliases_text: Option<String>,
    pub status: String,
    pub version_label: Option<String>,
    pub rating: Option<i64>,
    pub description: Option<String>,
    pub notes: Option<String>,
    pub attachment_id: Option<String>,
    pub cover_path: Option<String>,
    pub cover_thumb_path: Option<String>,
    pub execution_type: String,
    pub storage_status: String,
    pub storage_root_id: Option<String>,
    pub storage_root_name: Option<String>,
    pub relative_folder: Option<String>,
    pub file_name: Option<String>,
    pub file_ext: Option<String>,
    pub file_size_bytes: Option<i64>,
    pub links: Vec<ExternalLink>,
    pub custom_fields: Vec<CustomField>,
    pub tag_ids: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultItemInput {
    pub title: String,
    pub alt_title_en: Option<String>,
    pub alt_title_jp: Option<String>,
    pub alt_title_romaji: Option<String>,
    pub aliases_text: Option<String>,
    pub status: String,
    pub version_label: Option<String>,
    pub rating: Option<i64>,
    pub description: Option<String>,
    pub notes: Option<String>,
    pub attachment_id: Option<String>,
    pub execution_type: String,
    pub storage_status: String,
    pub storage_root_id: Option<String>,
    pub relative_folder: Option<String>,
    pub file_name: Option<String>,
    pub file_ext: Option<String>,
    pub file_size_bytes: Option<i64>,
    #[serde(default)]
    pub links: Vec<ExternalLink>,
    #[serde(default)]
    pub custom_fields: Vec<CustomField>,
    #[serde(default)]
    pub tag_ids: Vec<String>,
}

impl VaultItemInput {
    pub fn validate(&self) -> Result<(), String> {
        if self.title.trim().is_empty() {
            return Err("El título del registro en Vault es obligatorio".into());
        }
        if !VALID_VAULT_STATUSES.contains(&self.status.as_str()) {
            return Err(format!("Estado de Vault inválido: '{}'", self.status));
        }
        if !VALID_VAULT_EXECUTION_TYPES.contains(&self.execution_type.as_str()) {
            return Err(format!("Tipo de ejecución inválido: '{}'", self.execution_type));
        }
        if !VALID_VAULT_STORAGE_STATUSES.contains(&self.storage_status.as_str()) {
            return Err(format!("Estado de almacenamiento inválido: '{}'", self.storage_status));
        }
        if let Some(r) = self.rating {
            if !(1..=10).contains(&r) {
                return Err("La puntuación debe estar entre 1 y 10".into());
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultListQuery {
    pub search: Option<String>,
    pub status: Option<String>,
    pub execution_type: Option<String>,
    pub storage_status: Option<String>,
    pub storage_root_id: Option<String>,
    pub file_ext: Option<String>,
    #[serde(default)]
    pub tag_ids: Vec<String>,
    pub sort_by: String,
    pub page: u32,
    pub page_size: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct VaultDuplicateCandidate {
    pub id: String,
    pub title: String,
    pub alt_title_en: Option<String>,
    pub status: String,
    pub thumb_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultBrokenFileReport {
    pub checked_count: u64,
    pub missing_ids: Vec<String>,
}
