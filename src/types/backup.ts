export type AutoBackupFrequency = "off" | "daily" | "weekly" | "monthly";
export type AutoBackupCheckStatus = "executed" | "not_due" | "disabled" | "target_unavailable";

export interface BackupProgressPayload {
  stage: string;
  percent: number;
}

export interface BackupConfig {
  target_dir: string;
  retention_count: number;
  last_backup_at: string | null;
  last_snapshot_path: string | null;
  auto_backup_frequency: AutoBackupFrequency;
}

export interface IncrementalBackupReport {
  snapshot_path: string;
  snapshot_size_bytes: number;
  attachments_copied: number;
  attachments_skipped: number;
  old_snapshots_pruned: number;
  completed_at: string;
}

export interface AutoBackupCheckResult {
  status: AutoBackupCheckStatus;
  report: IncrementalBackupReport | null;
}

export interface RestoreStageReport {
  staged: boolean;
  attachments_restored: number;
}

export type BundleScope = "all" | "tech" | "media" | "vault" | "links" | "notes" | "custom";
export type BundleImportStrategy = "skip" | "overwrite";

export interface BundleExportRequest {
  scope: BundleScope;
  include_vault: boolean;
  include_images: boolean;
  tech_snippet_ids: string[];
  media_item_ids: string[];
  vault_item_ids: string[];
  link_ids?: string[];
  note_ids?: string[];
  output_path: string;
}

export interface BundleCounts {
  tech_titles: number;
  tech_categories: number;
  tech_subtitles: number;
  tech_snippets: number;
  media_titles: number;
  media_collections: number;
  media_items: number;
  vault_items: number;
  link_folders?: number;
  links?: number;
  note_topics?: number;
  note_subtopics?: number;
  notes?: number;
  tags: number;
  storage_roots: number;
  attachments: number;
}

export interface BundleManifest {
  format_version: number;
  app: string;
  exported_at: string;
  scope: BundleScope;
  includes_vault: boolean;
  includes_images: boolean;
  counts: BundleCounts;
}

export interface BundleExportReport {
  output_path: string;
  file_size_bytes: number;
  images_packed: number;
  manifest: BundleManifest;
}

export interface BundleImportReport {
  tech_imported: number;
  tech_skipped: number;
  media_imported: number;
  media_skipped: number;
  vault_imported: number;
  vault_skipped: number;
  links_imported?: number;
  links_skipped?: number;
  notes_imported?: number;
  notes_skipped?: number;
  tags_imported: number;
  roots_imported: number;
  attachments_restored: number;
  moved_to_trash: number;
  skipped_locally_deleted: number;
}

export type BundleMissingStatus = "deleted_in_source" | "local_only";

export interface BundleMissingLocalItem {
  module: "tech" | "media" | "vault" | "links" | "notes";
  entity_id: string;
  title: string;
  context_label: string;
  updated_at: string;
  status: BundleMissingStatus;
  source_deleted_at: string | null;
}

export interface BundleIncomingDeletedItem {
  module: "tech" | "media" | "vault" | "links" | "notes";
  entity_id: string;
  title: string;
  context_label: string;
  local_deleted_at: string;
  bundle_updated_at: string | null;
}

export interface BundleImportPreview {
  manifest: BundleManifest;
  reconciliation_supported: boolean;
  covered_modules: string[];
  missing_local_items: BundleMissingLocalItem[];
  deleted_in_source_count: number;
  local_only_count: number;
  new_items_count: number;
  incoming_locally_deleted: BundleIncomingDeletedItem[];
}

export interface BundleDiscardRef {
  module: "tech" | "media" | "vault" | "links" | "notes";
  entity_id: string;
}

export interface SelectableItemSummary {
  id: string;
  title: string;
  context_path: string;
  tags: string[];
}

export interface SelectableItemsResponse {
  tech: SelectableItemSummary[];
  media: SelectableItemSummary[];
  vault: SelectableItemSummary[];
  links?: SelectableItemSummary[];
  notes?: SelectableItemSummary[];
}
