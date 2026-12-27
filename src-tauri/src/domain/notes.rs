use serde::{Deserialize, Serialize};

use crate::domain::core::Tag;

pub const DEFAULT_NOTE_TITLE: &str = "Sin título";
pub const SYSTEM_DIRECT_SUBTOPIC_NAME: &str = "__direct__";

pub type TagDto = Tag;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteSubtopicDto {
    pub id: String,
    pub topic_id: String,
    pub name: String,
    pub is_system_default: bool,
    pub sort_order: i64,
    pub active_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteTopicTreeDto {
    pub id: String,
    pub name: String,
    pub color: Option<String>,
    pub sort_order: i64,
    pub default_subtopic_id: Option<String>,
    pub direct_count: i64,
    pub total_count: i64,
    pub subtopics: Vec<NoteSubtopicDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotesTreeResponseDto {
    pub topics: Vec<NoteTopicTreeDto>,
    pub total_active: i64,
    pub uncategorized_count: i64,
    pub trash_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveNoteTopicInput {
    pub id: Option<String>,
    pub name: String,
    pub color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveNoteSubtopicInput {
    pub id: Option<String>,
    pub topic_id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteAttachmentDto {
    pub id: String,
    pub note_id: Option<String>,
    pub file_path: String,
    pub thumb_path: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteSummaryDto {
    pub id: String,
    pub topic_id: Option<String>,
    pub topic_name: Option<String>,
    pub topic_color: Option<String>,
    pub subtopic_id: Option<String>,
    pub subtopic_name: Option<String>,
    pub is_direct_in_topic: bool,
    pub title: String,
    pub excerpt: String,
    pub is_favorite: bool,
    pub attachments_count: i64,
    pub tags: Vec<TagDto>,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteDetailDto {
    pub id: String,
    pub topic_id: Option<String>,
    pub topic_name: Option<String>,
    pub topic_color: Option<String>,
    pub subtopic_id: Option<String>,
    pub subtopic_name: Option<String>,
    pub is_direct_in_topic: bool,
    pub title: String,
    pub content: String,
    pub is_favorite: bool,
    pub attachments: Vec<NoteAttachmentDto>,
    pub tags: Vec<TagDto>,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveNoteInput {
    pub id: Option<String>,
    pub topic_id: Option<String>,
    pub subtopic_id: Option<String>,
    pub title: String,
    pub content: String,
    #[serde(default)]
    pub is_favorite: bool,
    #[serde(default)]
    pub tag_ids: Vec<String>,
    #[serde(default)]
    pub attachment_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteFilterQuery {
    pub topic_id: Option<String>,
    pub subtopic_id: Option<String>,
    #[serde(default)]
    pub direct_only: bool,
    #[serde(default)]
    pub uncategorized_only: bool,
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

impl Default for NoteFilterQuery {
    fn default() -> Self {
        Self {
            topic_id: None,
            subtopic_id: None,
            direct_only: false,
            uncategorized_only: false,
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
pub struct PaginatedNotesDto {
    pub items: Vec<NoteSummaryDto>,
    pub total: i64,
    pub page: u32,
    pub page_size: u32,
    pub total_pages: u32,
}

impl PaginatedNotesDto {
    pub fn new(items: Vec<NoteSummaryDto>, total: i64, page: u32, page_size: u32) -> Self {
        let safe_total = total.max(0) as u64;
        let safe_size = page_size.max(1) as u64;
        let total_pages = if safe_total == 0 {
            0
        } else {
            safe_total.div_ceil(safe_size) as u32
        };
        Self {
            items,
            total: total.max(0),
            page: page.max(1),
            page_size: page_size.max(1),
            total_pages,
        }
    }
}

/// Produces a clean ~180-character plain-text excerpt from Markdown/plain note content.
pub fn build_note_excerpt(content: &str, max_chars: usize) -> String {
    let mut cleaned = String::with_capacity(content.len().min(max_chars * 2));
    let mut in_code_fence = false;

    for raw_line in content.lines() {
        let trimmed = raw_line.trim();
        if trimmed.starts_with("```") {
            in_code_fence = !in_code_fence;
            continue;
        }
        if trimmed.is_empty() {
            continue;
        }

        // Skip pure markdown image embeds `![alt](path)`
        if trimmed.starts_with("![") && trimmed.ends_with(')') {
            continue;
        }

        let stripped = if in_code_fence {
            trimmed
        } else {
            trimmed
                .trim_start_matches('#')
                .trim_start_matches('>')
                .trim_start_matches(['-', '*', '+'])
                .trim()
        };

        for ch in stripped.chars() {
            if matches!(ch, '*' | '_' | '`' | '~') {
                continue;
            }
            cleaned.push(ch);
        }
        cleaned.push(' ');
        if cleaned.chars().count() > max_chars + 24 {
            break;
        }
    }

    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.chars().count() <= max_chars {
        collapsed
    } else {
        let truncated: String = collapsed.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{}…", truncated.trim_end())
    }
}
