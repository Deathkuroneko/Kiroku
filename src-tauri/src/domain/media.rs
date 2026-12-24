use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::FromRow;

pub const VALID_MEDIA_SUBTYPES: [&str; 3] = ["episodic", "game", "general"];

pub const VALID_MEDIA_STATUSES: [&str; 7] = [
    "none",
    "pending",
    "watching",
    "playing",
    "completed",
    "paused",
    "dropped",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalLink {
    pub label: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomField {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct MediaTitle {
    pub id: String,
    pub name: String,
    pub position: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct MediaCollection {
    pub id: String,
    pub title_id: String,
    pub name: String,
    pub position: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct MediaItem {
    pub id: String,
    pub collection_id: String,
    pub subtype: String,
    pub title: String,
    pub alt_title_en: Option<String>,
    pub alt_title_jp: Option<String>,
    pub alt_title_romaji: Option<String>,
    pub status: String,
    pub release_year: Option<i64>,
    pub synopsis: Option<String>,
    pub notes: Option<String>,
    pub attachment_id: Option<String>,
    pub metadata_json: String,
    pub links_json: String,
    pub custom_fields_json: String,
    pub position: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaCollectionNode {
    pub id: String,
    pub title_id: String,
    pub name: String,
    pub position: i64,
    pub item_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaTitleNode {
    pub id: String,
    pub name: String,
    pub position: i64,
    pub item_count: i64,
    pub collections: Vec<MediaCollectionNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaItemDto {
    pub id: String,
    pub collection_id: String,
    pub collection_name: String,
    pub collection_is_default: bool,
    pub title_id: String,
    pub title_name: String,
    pub subtype: String,
    pub title: String,
    pub alt_title_en: Option<String>,
    pub alt_title_jp: Option<String>,
    pub alt_title_romaji: Option<String>,
    pub status: String,
    pub release_year: Option<i64>,
    pub synopsis: Option<String>,
    pub notes: Option<String>,
    pub attachment_id: Option<String>,
    pub cover_path: Option<String>,
    pub cover_thumb_path: Option<String>,
    pub metadata: Value,
    pub links: Vec<ExternalLink>,
    pub custom_fields: Vec<CustomField>,
    pub tag_ids: Vec<String>,
    pub position: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaTitleInput {
    pub name: String,
}

impl MediaTitleInput {
    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("El nombre del título Media no puede estar vacío".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaCollectionInput {
    pub title_id: String,
    pub name: String,
}

impl MediaCollectionInput {
    pub fn validate(&self) -> Result<(), String> {
        if self.title_id.trim().is_empty() {
            return Err("Debe indicarse el título padre de la colección".into());
        }
        if self.name.trim().is_empty() {
            return Err("El nombre de la colección no puede estar vacío".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaItemInput {
    #[serde(default)]
    pub collection_id: Option<String>,
    #[serde(default)]
    pub title_id: Option<String>,
    pub subtype: String,
    pub title: String,
    pub alt_title_en: Option<String>,
    pub alt_title_jp: Option<String>,
    pub alt_title_romaji: Option<String>,
    pub status: String,
    pub release_year: Option<i64>,
    pub synopsis: Option<String>,
    pub notes: Option<String>,
    pub attachment_id: Option<String>,
    #[serde(default = "default_metadata_object")]
    pub metadata: Value,
    #[serde(default)]
    pub links: Vec<ExternalLink>,
    #[serde(default)]
    pub custom_fields: Vec<CustomField>,
    #[serde(default)]
    pub tag_ids: Vec<String>,
}

fn default_metadata_object() -> Value {
    Value::Object(serde_json::Map::new())
}

impl MediaItemInput {
    pub fn validate(&self) -> Result<(), String> {
        let has_target = self
            .collection_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .is_some()
            || self
                .title_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .is_some();

        if !has_target {
            return Err("Debe seleccionar un título o colección para la ficha Media".into());
        }
        if self.title.trim().is_empty() {
            return Err("El título de la ficha Media es obligatorio".into());
        }
        if !VALID_MEDIA_SUBTYPES.contains(&self.subtype.as_str()) {
            return Err(format!("Subtipo de Media inválido: '{}'", self.subtype));
        }
        if !VALID_MEDIA_STATUSES.contains(&self.status.as_str()) {
            return Err(format!("Estado de Media inválido: '{}'", self.status));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaListQuery {
    pub title_id: Option<String>,
    pub collection_id: Option<String>,
    pub search: Option<String>,
    pub subtype: Option<String>,
    pub status: Option<String>,
    #[serde(default)]
    pub tag_ids: Vec<String>,
    pub sort_by: String,
    pub page: u32,
    pub page_size: u32,
}
