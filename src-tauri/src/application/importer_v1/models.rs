use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportV1Summary {
    pub tags_imported: u64,
    pub tech_snippets_imported: u64,
    pub media_items_imported: u64,
    pub images_linked: u64,
    pub warnings: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum LegacyRoot {
    V2(LegacyDatabaseV2),
    V1Array(Vec<LegacyTitle>),
}

#[derive(Debug, Deserialize)]
pub struct LegacyDatabaseV2 {
    #[serde(default)]
    pub titles: Vec<LegacyTitle>,
    #[serde(default)]
    pub tags: Vec<LegacyTag>,
}

#[derive(Debug, Deserialize)]
pub struct LegacyTag {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(alias = "label", default)]
    pub name: String,
    #[serde(default)]
    pub color: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LegacyTitle {
    #[serde(alias = "title", default)]
    pub name: String,
    #[serde(rename = "type", default)]
    pub title_type: Option<String>,
    #[serde(default)]
    pub categories: Vec<LegacyCategory>,
    #[serde(alias = "subtitles", default)]
    pub subcategories: Vec<LegacySubtitle>,
    #[serde(default)]
    pub collections: Vec<LegacyCollection>,
}

#[derive(Debug, Deserialize)]
pub struct LegacyCategory {
    #[serde(alias = "title", default)]
    pub name: String,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(alias = "subcategories", default)]
    pub subtitles: Vec<LegacySubtitle>,
}

#[derive(Debug, Deserialize)]
pub struct LegacySubtitle {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(alias = "title", default)]
    pub name: String,
    #[serde(alias = "isPrimary", alias = "is_primary", default)]
    pub is_primary: Option<bool>,
    #[serde(rename = "type", default)]
    pub subtitle_type: Option<String>,
    #[serde(
        alias = "linkedSubtitles",
        alias = "linked_subtitles",
        alias = "associations",
        alias = "primaryIds",
        default
    )]
    pub linked_ids: Vec<String>,
    #[serde(default)]
    pub snippets: Vec<LegacySnippet>,
}

#[derive(Debug, Deserialize)]
pub struct LegacySnippet {
    #[serde(alias = "name", default)]
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(alias = "favorite", alias = "isFavorite", alias = "is_favorite", default)]
    pub is_favorite: bool,
    #[serde(
        alias = "cover",
        alias = "coverImage",
        alias = "cover_image",
        alias = "coverPath",
        alias = "cover_path",
        alias = "imagePath",
        alias = "image_path",
        default
    )]
    pub image: Option<String>,
    #[serde(alias = "thumb", alias = "thumbPath", alias = "thumb_path", default)]
    pub thumbnail: Option<String>,
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub blocks: Vec<LegacySnippetBlock>,
}

#[derive(Debug, Deserialize)]
pub struct LegacySnippetBlock {
    #[serde(rename = "type", alias = "blockType", default)]
    pub block_type: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(alias = "code", default)]
    pub content: String,
    #[serde(alias = "collapsed", alias = "isCollapsed", alias = "is_collapsed", default)]
    pub is_collapsed: bool,
}

#[derive(Debug, Deserialize)]
pub struct LegacyCollection {
    #[serde(alias = "title", default)]
    pub name: String,
    #[serde(alias = "items", default)]
    pub cards: Vec<LegacyMediaCard>,
}

#[derive(Debug, Deserialize)]
pub struct LegacyMediaCard {
    #[serde(alias = "type", default)]
    pub subtype: Option<String>,
    #[serde(alias = "name", default)]
    pub title: String,
    #[serde(alias = "altTitle", alias = "alt_title", default)]
    pub alt_title: Option<String>,
    #[serde(default)]
    pub alt_title_en: Option<String>,
    #[serde(default)]
    pub alt_title_jp: Option<String>,
    #[serde(default)]
    pub alt_title_romaji: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(alias = "releaseYear", alias = "release_year", default)]
    pub year: Option<Value>,
    #[serde(default)]
    pub synopsis: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(
        alias = "cover",
        alias = "coverImage",
        alias = "cover_image",
        alias = "coverPath",
        alias = "cover_path",
        alias = "imagePath",
        alias = "image_path",
        default
    )]
    pub image: Option<String>,
    #[serde(alias = "thumb", alias = "thumbPath", alias = "thumb_path", default)]
    pub thumbnail: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub links: Vec<LegacyLink>,
    #[serde(alias = "customFields", alias = "custom_fields", default)]
    pub custom_fields: Vec<LegacyCustomField>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Deserialize)]
pub struct LegacyLink {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub url: String,
}

#[derive(Debug, Deserialize)]
pub struct LegacyCustomField {
    #[serde(alias = "label", default)]
    pub key: String,
    #[serde(default)]
    pub value: Value,
}

pub fn normalize_media_subtype(raw: Option<&str>) -> &'static str {
    match raw.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("episodic" | "episodico" | "anime" | "series" | "serie") => "episodic",
        Some("game" | "juego") => "game",
        _ => "general",
    }
}

pub fn normalize_media_status(raw: Option<&str>) -> String {
    match raw.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        None | Some("" | "none" | "sin estado") => "none".into(),
        Some("pending" | "pendiente") => "pending".into(),
        Some("watching" | "viendo") => "watching".into(),
        Some("playing" | "jugando") => "playing".into(),
        Some("completed" | "completado") => "completed".into(),
        Some("paused" | "en pausa") => "paused".into(),
        Some("dropped" | "abandonado") => "dropped".into(),
        Some(other) => other.to_string(),
    }
}

pub fn parse_year_value(value: Option<&Value>) -> Option<i64> {
    match value? {
        Value::Number(n) => n.as_i64(),
        Value::String(s) => s.trim().parse::<i64>().ok(),
        _ => None,
    }
}
