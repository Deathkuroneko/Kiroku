use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SearchHit {
    pub entity_type: String,
    pub entity_id: String,
    pub module: String,
    pub title_display: String,
    pub thumb_path: String,
    pub tags_preview: String,
    #[serde(default)]
    #[sqlx(default)]
    pub context_label: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchIndexEntry {
    pub entity_type: String,
    pub entity_id: String,
    pub module: String,
    pub title_display: String,
    pub thumb_path: String,
    pub tags_preview: String,
    pub searchable_text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickSearchRequest {
    pub query: String,
    pub module_filter: Option<String>,
    pub include_vault: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedSearchRequest {
    pub query: String,
    pub module_filter: Option<String>,
    pub include_vault: bool,
    pub page: u32,
    pub page_size: u32,
}
