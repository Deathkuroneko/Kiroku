use serde::{Deserialize, Serialize};
use sqlx::FromRow;

pub const BACKUP_PROGRESS_EVENT: &str = "backup-progress";
pub const BUNDLE_FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupProgressPayload {
    pub stage: String,
    pub percent: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupConfig {
    #[serde(default)]
    pub target_dir: String,
    #[serde(default = "default_retention")]
    pub retention_count: u32,
    #[serde(default)]
    pub last_backup_at: Option<String>,
    #[serde(default)]
    pub last_snapshot_path: Option<String>,
    #[serde(default = "default_auto_backup_frequency")]
    pub auto_backup_frequency: String,
}

fn default_retention() -> u32 {
    10
}

pub fn default_auto_backup_frequency() -> String {
    "off".to_string()
}

pub fn normalize_auto_backup_frequency(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "daily" => "daily".to_string(),
        "weekly" => "weekly".to_string(),
        "monthly" => "monthly".to_string(),
        _ => "off".to_string(),
    }
}

impl Default for BackupConfig {
    fn default() -> Self {
        Self {
            target_dir: String::new(),
            retention_count: default_retention(),
            last_backup_at: None,
            last_snapshot_path: None,
            auto_backup_frequency: default_auto_backup_frequency(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoBackupCheckResult {
    pub status: String,
    pub report: Option<IncrementalBackupReport>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncrementalBackupReport {
    pub snapshot_path: String,
    pub snapshot_size_bytes: u64,
    pub attachments_copied: u64,
    pub attachments_skipped: u64,
    pub old_snapshots_pruned: u64,
    pub completed_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestoreStageReport {
    pub staged: bool,
    pub attachments_restored: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BundleScope {
    All,
    Tech,
    Media,
    Vault,
    Links,
    Notes,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BundleImportStrategy {
    Skip,
    Overwrite,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BundleExportRequest {
    pub scope: BundleScope,
    #[serde(default)]
    pub include_vault: bool,
    #[serde(default = "default_true")]
    pub include_images: bool,
    #[serde(default)]
    pub tech_snippet_ids: Vec<String>,
    #[serde(default)]
    pub media_item_ids: Vec<String>,
    #[serde(default)]
    pub vault_item_ids: Vec<String>,
    #[serde(default)]
    pub link_ids: Vec<String>,
    #[serde(default)]
    pub note_ids: Vec<String>,
    pub output_path: String,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BundleCounts {
    pub tech_titles: u64,
    pub tech_categories: u64,
    pub tech_subtitles: u64,
    pub tech_snippets: u64,
    pub media_titles: u64,
    pub media_collections: u64,
    pub media_items: u64,
    pub vault_items: u64,
    #[serde(default)]
    pub link_folders: u64,
    #[serde(default)]
    pub links: u64,
    #[serde(default)]
    pub note_topics: u64,
    #[serde(default)]
    pub note_subtopics: u64,
    #[serde(default)]
    pub notes: u64,
    pub tags: u64,
    pub storage_roots: u64,
    pub attachments: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BundleManifest {
    pub format_version: u32,
    pub app: String,
    pub exported_at: String,
    pub scope: BundleScope,
    pub includes_vault: bool,
    pub includes_images: bool,
    pub counts: BundleCounts,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BundleExportReport {
    pub output_path: String,
    pub file_size_bytes: u64,
    pub images_packed: u64,
    pub manifest: BundleManifest,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BundleImportReport {
    pub tech_imported: u64,
    pub tech_skipped: u64,
    pub media_imported: u64,
    pub media_skipped: u64,
    pub vault_imported: u64,
    pub vault_skipped: u64,
    #[serde(default)]
    pub links_imported: u64,
    #[serde(default)]
    pub links_skipped: u64,
    #[serde(default)]
    pub notes_imported: u64,
    #[serde(default)]
    pub notes_skipped: u64,
    pub tags_imported: u64,
    pub roots_imported: u64,
    pub attachments_restored: u64,
    #[serde(default)]
    pub moved_to_trash: u64,
    #[serde(default)]
    pub skipped_locally_deleted: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BundleTombstone {
    pub entity_id: String,
    pub module: String,
    pub deleted_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BundleMissingLocalItem {
    pub module: String,
    pub entity_id: String,
    pub title: String,
    pub context_label: String,
    pub updated_at: String,
    pub status: String,
    pub source_deleted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BundleIncomingDeletedItem {
    pub module: String,
    pub entity_id: String,
    pub title: String,
    pub context_label: String,
    pub local_deleted_at: String,
    pub bundle_updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BundleImportPreview {
    pub manifest: BundleManifest,
    pub reconciliation_supported: bool,
    pub covered_modules: Vec<String>,
    pub missing_local_items: Vec<BundleMissingLocalItem>,
    pub deleted_in_source_count: u64,
    pub local_only_count: u64,
    pub new_items_count: u64,
    pub incoming_locally_deleted: Vec<BundleIncomingDeletedItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BundleDiscardRef {
    pub module: String,
    pub entity_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectableItemSummary {
    pub id: String,
    pub title: String,
    pub context_path: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SelectableItemsResponse {
    pub tech: Vec<SelectableItemSummary>,
    pub media: Vec<SelectableItemSummary>,
    pub vault: Vec<SelectableItemSummary>,
    #[serde(default)]
    pub links: Vec<SelectableItemSummary>,
    #[serde(default)]
    pub notes: Vec<SelectableItemSummary>,
}

// ==========================================
// Raw Serializable SQLite Table Rows for data.json
// ==========================================

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BundleAttachmentRow {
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

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BundleStorageRootRow {
    pub id: String,
    pub name: String,
    pub location_type: String,
    pub path_windows: Option<String>,
    pub path_linux: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BundleTagRow {
    pub id: String,
    pub color: String,
    pub name_es: String,
    pub name_en: Option<String>,
    pub name_jp: Option<String>,
    pub name_romaji: Option<String>,
    pub aliases_text: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BundleTechTitleRow {
    pub id: String,
    pub name: String,
    pub position: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BundleTechCategoryRow {
    pub id: String,
    pub title_id: String,
    pub name: String,
    pub color: String,
    pub position: i64,
    #[serde(default)]
    pub is_system_default: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BundleTechSubtitleRow {
    pub id: String,
    pub category_id: String,
    pub name: String,
    pub is_primary: i64,
    pub position: i64,
    #[serde(default)]
    pub is_system_default: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BundleTechSubtitleLinkRow {
    pub secondary_subtitle_id: String,
    pub primary_subtitle_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BundleTechSnippetRow {
    pub id: String,
    pub subtitle_id: String,
    pub title: String,
    pub description: Option<String>,
    pub is_favorite: i64,
    pub attachment_id: Option<String>,
    pub position: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BundleTechBlockRow {
    pub id: String,
    pub snippet_id: String,
    pub block_type: String,
    pub title: Option<String>,
    pub language: Option<String>,
    pub content: String,
    pub is_collapsed: i64,
    pub position: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BundleMediaTitleRow {
    pub id: String,
    pub name: String,
    pub position: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BundleMediaCollectionRow {
    pub id: String,
    pub title_id: String,
    pub name: String,
    pub position: i64,
    #[serde(default)]
    pub is_system_default: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BundleMediaItemRow {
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
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BundleMediaItemTagRow {
    pub item_id: String,
    pub tag_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BundleVaultItemRow {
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
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BundleVaultItemTagRow {
    pub item_id: String,
    pub tag_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BundleLinkFolderRow {
    pub id: String,
    pub name: String,
    pub color: Option<String>,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BundleLinkRow {
    pub id: String,
    pub folder_id: Option<String>,
    pub title: String,
    pub url: String,
    pub url_normalized: String,
    pub notes: String,
    pub kind: String,
    pub is_favorite: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BundleLinkTagRow {
    pub link_id: String,
    pub tag_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BundleNoteTopicRow {
    pub id: String,
    pub name: String,
    pub color: Option<String>,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BundleNoteSubtopicRow {
    pub id: String,
    pub topic_id: String,
    pub name: String,
    #[serde(default)]
    pub is_system_default: i64,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BundleNoteRow {
    pub id: String,
    pub subtopic_id: Option<String>,
    pub title: String,
    pub content: String,
    pub is_favorite: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BundleNoteTagRow {
    pub note_id: String,
    pub tag_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BundleNoteAttachmentRow {
    pub id: String,
    pub note_id: String,
    pub file_path: String,
    pub thumb_path: String,
    pub sha256: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BundlePayload {
    #[serde(default)]
    pub attachments: Vec<BundleAttachmentRow>,
    #[serde(default)]
    pub storage_roots: Vec<BundleStorageRootRow>,
    #[serde(default)]
    pub tags: Vec<BundleTagRow>,
    #[serde(default)]
    pub tech_titles: Vec<BundleTechTitleRow>,
    #[serde(default)]
    pub tech_categories: Vec<BundleTechCategoryRow>,
    #[serde(default)]
    pub tech_subtitles: Vec<BundleTechSubtitleRow>,
    #[serde(default)]
    pub tech_subtitle_links: Vec<BundleTechSubtitleLinkRow>,
    #[serde(default)]
    pub tech_snippets: Vec<BundleTechSnippetRow>,
    #[serde(default)]
    pub tech_snippet_blocks: Vec<BundleTechBlockRow>,
    #[serde(default)]
    pub media_titles: Vec<BundleMediaTitleRow>,
    #[serde(default)]
    pub media_collections: Vec<BundleMediaCollectionRow>,
    #[serde(default)]
    pub media_items: Vec<BundleMediaItemRow>,
    #[serde(default)]
    pub media_item_tags: Vec<BundleMediaItemTagRow>,
    #[serde(default)]
    pub vault_items: Vec<BundleVaultItemRow>,
    #[serde(default)]
    pub vault_item_tags: Vec<BundleVaultItemTagRow>,
    #[serde(default)]
    pub link_folders: Vec<BundleLinkFolderRow>,
    #[serde(default)]
    pub links: Vec<BundleLinkRow>,
    #[serde(default)]
    pub link_tags: Vec<BundleLinkTagRow>,
    #[serde(default)]
    pub note_topics: Vec<BundleNoteTopicRow>,
    #[serde(default)]
    pub note_subtopics: Vec<BundleNoteSubtopicRow>,
    #[serde(default)]
    pub notes: Vec<BundleNoteRow>,
    #[serde(default)]
    pub note_tags: Vec<BundleNoteTagRow>,
    #[serde(default)]
    pub note_attachments: Vec<BundleNoteAttachmentRow>,
    #[serde(default)]
    pub tombstones: Vec<BundleTombstone>,
}
