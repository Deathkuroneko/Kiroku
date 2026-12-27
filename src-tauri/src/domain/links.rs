use serde::{Deserialize, Serialize};

use crate::domain::common::PageResponse;
use crate::domain::core::Tag;

pub const DEFAULT_LINK_KIND: &str = "Herramienta";

pub const BASE_LINK_KINDS: [&str; 5] = [
    "Herramienta",
    "Repositorio",
    "Modelos / IA",
    "Documentación",
    "Referencia",
];

pub type TagDto = Tag;
pub type PaginatedLinksDto = PageResponse<LinkItemDto>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkFolderDto {
    pub id: String,
    pub name: String,
    pub color: Option<String>,
    pub sort_order: i64,
    pub active_count: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveLinkFolderInput {
    pub id: Option<String>,
    pub name: String,
    pub color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkItemDto {
    pub id: String,
    pub folder_id: Option<String>,
    pub folder_name: Option<String>,
    pub folder_color: Option<String>,
    pub title: String,
    pub url: String,
    pub notes: String,
    pub kind: String,
    pub is_favorite: bool,
    pub tags: Vec<TagDto>,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveLinkInput {
    pub id: Option<String>,
    pub folder_id: Option<String>,
    pub title: String,
    pub url: String,
    pub notes: Option<String>,
    pub kind: String,
    #[serde(default)]
    pub is_favorite: bool,
    #[serde(default)]
    pub tag_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkFilterQuery {
    pub folder_id: Option<String>,
    #[serde(default)]
    pub uncategorized_only: bool,
    pub kind: Option<String>,
    pub tag_id: Option<String>,
    #[serde(default)]
    pub favorites_only: bool,
    pub search: Option<String>,
    pub sort_by: Option<String>,
    #[serde(default = "default_page")]
    pub page: u32,
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

fn default_page() -> u32 {
    1
}

fn default_page_size() -> u32 {
    24
}

impl Default for LinkFilterQuery {
    fn default() -> Self {
        Self {
            folder_id: None,
            uncategorized_only: false,
            kind: None,
            tag_id: None,
            favorites_only: false,
            search: None,
            sort_by: None,
            page: 1,
            page_size: 24,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkDuplicateMatchDto {
    pub id: String,
    pub title: String,
    pub url: String,
    pub kind: String,
    pub folder_id: Option<String>,
    pub folder_name: Option<String>,
    pub is_in_trash: bool,
}

/// Normalizes a link URL for duplicate detection:
/// - Trims whitespace and ensures `https://` scheme for bare domains.
/// - Lowercases scheme and host (authority).
/// - Strips redundant trailing `/` from the path (keeping root `/` when path is `/` vs normalizing consistently).
/// - Preserves query parameters (e.g. `?v=1` vs `?v=2`) so distinct model/page variants do not collide.
pub fn normalize_link_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    let (scheme, rest) = if let Some(idx) = trimmed.find("://") {
        (trimmed[..idx].to_ascii_lowercase(), &trimmed[idx + 3..])
    } else {
        ("https".to_string(), trimmed)
    };

    // Strip optional fragment (#...) for canonical comparison, keeping query (?...) intact
    let without_frag = match rest.find('#') {
        Some(pos) => &rest[..pos],
        None => rest,
    };

    // Split authority from path/query
    let (authority, path_and_query) = match without_frag.find(['/', '?']) {
        Some(pos) => (&without_frag[..pos], &without_frag[pos..]),
        None => (without_frag, ""),
    };

    let host_lower = authority.to_ascii_lowercase();

    let (path, query) = match path_and_query.find('?') {
        Some(q_pos) => (&path_and_query[..q_pos], Some(&path_and_query[q_pos..])),
        None => (path_and_query, None),
    };

    let clean_path = if path.is_empty() || path == "/" {
        ""
    } else {
        path.trim_end_matches('/')
    };

    let mut out = format!("{}://{}{}", scheme, host_lower, clean_path);
    if let Some(q) = query {
        out.push_str(q);
    }
    out
}

/// Validates a user-provided URL (`http://`, `https://`, or normalizable domain) and returns
/// `(stored_url, url_normalized)`.
pub fn validate_and_normalize_url(raw: &str) -> Result<(String, String), String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("La URL del recurso es obligatoria.".into());
    }
    if trimmed.chars().any(char::is_whitespace) {
        return Err("La URL no puede contener espacios en blanco.".into());
    }

    let stored = if let Some(idx) = trimmed.find("://") {
        let scheme = trimmed[..idx].to_ascii_lowercase();
        if scheme != "http" && scheme != "https" {
            return Err(format!(
                "Esquema de URL no permitido '{}://'. Solo se admiten http:// o https://.",
                scheme
            ));
        }
        format!("{}://{}", scheme, &trimmed[idx + 3..])
    } else {
        // Reject non-http pseudo-schemes like `javascript:alert(1)` or `data:text/html,...`
        let before_slash = trimmed.split(['/', '?']).next().unwrap_or("");
        if let Some(colon_pos) = before_slash.find(':') {
            let after_colon = &before_slash[colon_pos + 1..];
            if after_colon.is_empty() || !after_colon.chars().all(|c| c.is_ascii_digit()) {
                return Err(
                    "URL inválida. Usa un enlace http://, https:// o un dominio válido.".into(),
                );
            }
        }
        let host_only = before_slash.split(':').next().unwrap_or("");
        let looks_valid_host =
            host_only.eq_ignore_ascii_case("localhost") || host_only.contains('.');
        if !looks_valid_host {
            return Err(
                "URL inválida. Ingresa una dirección http://, https:// o un dominio válido (ej. github.com/...)."
                    .into(),
            );
        }
        format!("https://{}", trimmed)
    };

    // Validate non-empty host after scheme://
    let after_scheme = stored.split("://").nth(1).unwrap_or("");
    let authority = after_scheme.split(['/', '?', '#']).next().unwrap_or("");
    let host = authority.split(':').next().unwrap_or("");
    if host.is_empty() || host.starts_with('.') || host.ends_with('.') {
        return Err("La URL debe contener un dominio o host válido.".into());
    }

    let normalized = normalize_link_url(&stored);
    Ok((stored, normalized))
}
