import type { AutoBackupFrequency } from "./backup";

export interface ModuleCountDto {
  active: number;
  trash: number;
}

export interface StorageBucketDto {
  key: "tech" | "media" | "vault" | string;
  label: string;
  bytes: number;
  files: number;
}

export interface RecentActivityItemDto {
  module: "tech" | "media" | "vault" | "links" | "notes";
  entity_id: string;
  title: string;
  context_label: string;
  updated_at: string;
  thumb_path: string | null;
}

export interface QuickFavoriteDto {
  snippet_id: string;
  title: string;
  context_label: string;
  updated_at: string;
  thumb_path: string | null;
}

export interface BackupHealthDto {
  target_dir: string | null;
  last_backup_at: string | null;
  retention_count: number;
  snapshot_count: number | null;
  target_accessible: boolean;
  auto_backup_frequency: AutoBackupFrequency;
}

export interface SystemOverviewDto {
  db_bytes: number;
  total_attachments_bytes: number;
  total_attachments_files: number;
  storage_buckets: StorageBucketDto[];
  tech_counts: ModuleCountDto;
  media_counts: ModuleCountDto;
  links_counts: ModuleCountDto;
  notes_counts: ModuleCountDto;
  vault_counts: ModuleCountDto | null;
  total_tags: number;
  total_storage_roots: number;
  recent_items: RecentActivityItemDto[];
  tech_favorites: QuickFavoriteDto[];
  backup_health: BackupHealthDto;
}
