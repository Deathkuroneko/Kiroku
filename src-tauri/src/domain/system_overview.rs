use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ModuleCountDto {
    pub active: i64,
    pub trash: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageBucketDto {
    pub key: String,
    pub label: String,
    pub bytes: u64,
    pub files: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentActivityItemDto {
    pub module: String,
    pub entity_id: String,
    pub title: String,
    pub context_label: String,
    pub updated_at: String,
    pub thumb_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickFavoriteDto {
    pub snippet_id: String,
    pub title: String,
    pub context_label: String,
    pub updated_at: String,
    pub thumb_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupHealthDto {
    pub target_dir: Option<String>,
    pub last_backup_at: Option<String>,
    pub retention_count: u32,
    pub snapshot_count: Option<u64>,
    pub target_accessible: bool,
    pub auto_backup_frequency: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemOverviewDto {
    pub db_bytes: u64,
    pub total_attachments_bytes: u64,
    pub total_attachments_files: u64,
    pub storage_buckets: Vec<StorageBucketDto>,
    pub tech_counts: ModuleCountDto,
    pub media_counts: ModuleCountDto,
    pub links_counts: ModuleCountDto,
    pub notes_counts: ModuleCountDto,
    pub vault_counts: Option<ModuleCountDto>,
    pub total_tags: i64,
    pub total_storage_roots: i64,
    pub recent_items: Vec<RecentActivityItemDto>,
    pub tech_favorites: Vec<QuickFavoriteDto>,
    pub backup_health: BackupHealthDto,
}
