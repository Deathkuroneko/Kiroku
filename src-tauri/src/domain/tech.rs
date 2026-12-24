use serde::{Deserialize, Serialize};
use sqlx::FromRow;

pub const VALID_TECH_BLOCK_TYPES: [&str; 2] = ["code", "text"];

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct TechTitle {
    pub id: String,
    pub name: String,
    pub position: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct TechCategory {
    pub id: String,
    pub title_id: String,
    pub name: String,
    pub color: String,
    pub position: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct TechSubtitle {
    pub id: String,
    pub category_id: String,
    pub name: String,
    pub is_primary: bool,
    pub position: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct TechSnippet {
    pub id: String,
    pub subtitle_id: String,
    pub title: String,
    pub description: Option<String>,
    pub is_favorite: bool,
    pub attachment_id: Option<String>,
    pub position: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct TechSnippetBlock {
    pub id: String,
    pub snippet_id: String,
    pub block_type: String,
    pub title: Option<String>,
    pub language: Option<String>,
    pub content: String,
    pub is_collapsed: bool,
    pub position: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechSubtitleNode {
    pub id: String,
    pub category_id: String,
    pub name: String,
    pub is_primary: bool,
    pub position: i64,
    pub snippet_count: i64,
    pub linked_primary_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechCategoryNode {
    pub id: String,
    pub title_id: String,
    pub name: String,
    pub color: String,
    pub position: i64,
    pub snippet_count: i64,
    pub subtitles: Vec<TechSubtitleNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechTitleNode {
    pub id: String,
    pub name: String,
    pub position: i64,
    pub snippet_count: i64,
    pub categories: Vec<TechCategoryNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct TechLinkedSubtitleRef {
    pub id: String,
    pub name: String,
    pub category_name: String,
    pub category_color: String,
    pub title_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct TechSnippetBlockDto {
    pub id: String,
    pub snippet_id: String,
    pub block_type: String,
    pub title: Option<String>,
    pub language: Option<String>,
    pub content: String,
    pub is_collapsed: bool,
    pub position: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechSnippetBlockInput {
    pub id: Option<String>,
    pub block_type: String,
    pub title: Option<String>,
    pub language: Option<String>,
    pub content: String,
    #[serde(default)]
    pub is_collapsed: bool,
    #[serde(default)]
    pub position: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechSnippetDto {
    pub id: String,
    pub subtitle_id: String,
    pub subtitle_name: String,
    pub subtitle_is_primary: bool,
    pub subtitle_is_default: bool,
    pub category_id: String,
    pub category_name: String,
    pub category_color: String,
    pub category_is_default: bool,
    pub title_id: String,
    pub title_name: String,
    pub title: String,
    pub description: Option<String>,
    pub is_favorite: bool,
    pub attachment_id: Option<String>,
    pub cover_path: Option<String>,
    pub cover_thumb_path: Option<String>,
    pub blocks: Vec<TechSnippetBlockDto>,
    pub position: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechTitleInput {
    pub name: String,
}

impl TechTitleInput {
    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("El nombre del título técnico no puede estar vacío".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechCategoryInput {
    pub title_id: String,
    pub name: String,
    pub color: Option<String>,
}

impl TechCategoryInput {
    pub fn validate(&self) -> Result<(), String> {
        if self.title_id.trim().is_empty() {
            return Err("Debe especificarse el título padre de la categoría".into());
        }
        if self.name.trim().is_empty() {
            return Err("El nombre de la categoría no puede estar vacío".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechSubtitleInput {
    pub category_id: String,
    pub name: String,
    pub is_primary: bool,
    #[serde(default)]
    pub linked_primary_ids: Vec<String>,
}

impl TechSubtitleInput {
    pub fn validate(&self) -> Result<(), String> {
        if self.category_id.trim().is_empty() {
            return Err("Debe especificarse la categoría padre del subtítulo".into());
        }
        if self.name.trim().is_empty() {
            return Err("El nombre del subtítulo no puede estar vacío".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechSnippetInput {
    #[serde(default)]
    pub subtitle_id: Option<String>,
    #[serde(default)]
    pub category_id: Option<String>,
    #[serde(default)]
    pub title_id: Option<String>,
    pub title: String,
    pub description: Option<String>,
    #[serde(default)]
    pub is_favorite: bool,
    pub attachment_id: Option<String>,
    #[serde(default)]
    pub blocks: Vec<TechSnippetBlockInput>,
}

impl TechSnippetInput {
    pub fn validate(&self) -> Result<(), String> {
        let has_target = self
            .subtitle_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .is_some()
            || self
                .category_id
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
            return Err("Debe seleccionar una ubicación (título, categoría o subtítulo) para el snippet".into());
        }
        if self.title.trim().is_empty() {
            return Err("El título del snippet es obligatorio".into());
        }
        for block in &self.blocks {
            if !VALID_TECH_BLOCK_TYPES.contains(&block.block_type.as_str()) {
                return Err(format!("Tipo de bloque inválido: '{}'", block.block_type));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechListQuery {
    pub title_id: Option<String>,
    pub category_id: Option<String>,
    pub subtitle_id: Option<String>,
    pub search: Option<String>,
    #[serde(default)]
    pub only_favorites: bool,
    pub sort_by: String,
    pub page: u32,
    pub page_size: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct TechGalleryItem {
    pub snippet_id: String,
    pub snippet_title: String,
    pub description: Option<String>,
    pub subtitle_id: String,
    pub subtitle_name: String,
    pub category_name: String,
    pub category_color: String,
    pub title_name: String,
    pub cover_path: String,
    pub thumb_path: String,
}
