export interface BackupProgressPayload {
  stage: string;
  percent: number;
}

export interface BackupConfig {
  target_dir: string;
  retention_count: number;
  last_backup_at: string | null;
  last_snapshot_path: string | null;
}

export interface IncrementalBackupReport {
  snapshot_path: string;
  snapshot_size_bytes: number;
  attachments_copied: number;
  attachments_skipped: number;
  old_snapshots_pruned: number;
  completed_at: string;
}

export interface RestoreStageReport {
  staged: boolean;
  attachments_restored: number;
}

export type BundleScope = "all" | "tech" | "media" | "vault" | "custom";
export type BundleImportStrategy = "skip" | "overwrite";

export interface BundleExportRequest {
  scope: BundleScope;
  include_vault: boolean;
  include_images: boolean;
  tech_snippet_ids: string[];
  media_item_ids: string[];
  vault_item_ids: string[];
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
  tags_imported: number;
  roots_imported: number;
  attachments_restored: number;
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
}
