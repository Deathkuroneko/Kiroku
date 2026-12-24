import type { CustomField, ExternalLink } from "@/types/media";

export type VaultExecutionType =
  | "installable"
  | "portable"
  | "emulated"
  | "apk"
  | "web"
  | "other";

export type VaultStorageStatus = "pc" | "server" | "both" | "deleted" | "none";

export type VaultStatus =
  | "pending"
  | "seen"
  | "playing"
  | "completed"
  | "paused"
  | "dropped";

export type VaultSortBy =
  | "updated_desc"
  | "updated_asc"
  | "title_asc"
  | "title_desc"
  | "rating_desc"
  | "size_desc";

export interface VaultItemDto {
  id: string;
  title: string;
  alt_title_en: string | null;
  alt_title_jp: string | null;
  alt_title_romaji: string | null;
  aliases_text: string | null;
  status: VaultStatus;
  version_label: string | null;
  rating: number | null;
  description: string | null;
  notes: string | null;
  attachment_id: string | null;
  cover_path: string | null;
  cover_thumb_path: string | null;
  execution_type: VaultExecutionType;
  storage_status: VaultStorageStatus;
  storage_root_id: string | null;
  storage_root_name: string | null;
  relative_folder: string | null;
  file_name: string | null;
  file_ext: string | null;
  file_size_bytes: number | null;
  links: ExternalLink[];
  custom_fields: CustomField[];
  tag_ids: string[];
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface VaultItemInput {
  title: string;
  alt_title_en: string | null;
  alt_title_jp: string | null;
  alt_title_romaji: string | null;
  aliases_text: string | null;
  status: VaultStatus;
  version_label: string | null;
  rating: number | null;
  description: string | null;
  notes: string | null;
  attachment_id: string | null;
  execution_type: VaultExecutionType;
  storage_status: VaultStorageStatus;
  storage_root_id: string | null;
  relative_folder: string | null;
  file_name: string | null;
  file_ext: string | null;
  file_size_bytes: number | null;
  links: ExternalLink[];
  custom_fields: CustomField[];
  tag_ids: string[];
}

export interface VaultListQuery {
  search: string | null;
  status: VaultStatus | null;
  execution_type: VaultExecutionType | null;
  storage_status: VaultStorageStatus | null;
  storage_root_id: string | null;
  file_ext: string | null;
  tag_ids: string[];
  sort_by: VaultSortBy;
  page: number;
  page_size: number;
}

export interface VaultDuplicateCandidate {
  id: string;
  title: string;
  alt_title_en: string | null;
  status: VaultStatus;
  thumb_path: string | null;
}

export interface VaultBrokenFileReport {
  checked_count: number;
  missing_ids: string[];
}
