export type MediaSubtype = "episodic" | "game" | "general";

export type MediaStatus =
  | "none"
  | "pending"
  | "watching"
  | "playing"
  | "completed"
  | "paused"
  | "dropped";

export type MediaSortBy =
  | "position_asc"
  | "updated_desc"
  | "title_asc"
  | "title_desc"
  | "year_desc";

export interface ExternalLink {
  label: string;
  url: string;
}

export interface CustomField {
  key: string;
  value: string;
}

export interface MediaMetadata {
  studio?: string;
  author?: string;
  seasons?: number | string | null;
  episodes?: number | string | null;
  developer?: string;
  platform?: string;
  hours_played?: number | string | null;
  hoursPlayed?: number | string | null;
  progress?: string;
  [key: string]: unknown;
}

export interface MediaTitle {
  id: string;
  name: string;
  position: number;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface MediaCollection {
  id: string;
  title_id: string;
  name: string;
  position: number;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface MediaCollectionNode {
  id: string;
  title_id: string;
  name: string;
  position: number;
  item_count: number;
}

export interface MediaTitleNode {
  id: string;
  name: string;
  position: number;
  item_count: number;
  collections: MediaCollectionNode[];
}

export interface MediaItemDto {
  id: string;
  collection_id: string;
  collection_name: string;
  collection_is_default?: boolean;
  title_id: string;
  title_name: string;
  subtype: MediaSubtype;
  title: string;
  alt_title_en: string | null;
  alt_title_jp: string | null;
  alt_title_romaji: string | null;
  status: MediaStatus;
  release_year: number | null;
  synopsis: string | null;
  notes: string | null;
  attachment_id: string | null;
  cover_path: string | null;
  cover_thumb_path: string | null;
  metadata: MediaMetadata;
  links: ExternalLink[];
  custom_fields: CustomField[];
  tag_ids: string[];
  position: number;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface MediaTitleInput {
  name: string;
}

export interface MediaCollectionInput {
  title_id: string;
  name: string;
}

export interface MediaItemInput {
  collection_id: string | null;
  title_id?: string | null;
  subtype: MediaSubtype;
  title: string;
  alt_title_en: string | null;
  alt_title_jp: string | null;
  alt_title_romaji: string | null;
  status: MediaStatus;
  release_year: number | null;
  synopsis: string | null;
  notes: string | null;
  attachment_id: string | null;
  metadata: MediaMetadata;
  links: ExternalLink[];
  custom_fields: CustomField[];
  tag_ids: string[];
}

export interface MediaListQuery {
  title_id: string | null;
  collection_id: string | null;
  search: string | null;
  subtype: MediaSubtype | null;
  status: MediaStatus | null;
  tag_ids: string[];
  sort_by: MediaSortBy;
  page: number;
  page_size: number;
}
