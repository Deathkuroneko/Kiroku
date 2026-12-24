export type TechBlockType = "code" | "text";

export type TechSortBy =
  | "position_asc"
  | "updated_desc"
  | "title_asc"
  | "title_desc"
  | "favorites_first";

export interface TechTitle {
  id: string;
  name: string;
  position: number;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface TechCategory {
  id: string;
  title_id: string;
  name: string;
  color: string;
  position: number;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface TechSubtitle {
  id: string;
  category_id: string;
  name: string;
  is_primary: boolean;
  position: number;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface TechSubtitleNode {
  id: string;
  category_id: string;
  name: string;
  is_primary: boolean;
  position: number;
  snippet_count: number;
  linked_primary_ids: string[];
}

export interface TechCategoryNode {
  id: string;
  title_id: string;
  name: string;
  color: string;
  position: number;
  snippet_count: number;
  subtitles: TechSubtitleNode[];
}

export interface TechTitleNode {
  id: string;
  name: string;
  position: number;
  snippet_count: number;
  categories: TechCategoryNode[];
}

export interface TechLinkedSubtitleRef {
  id: string;
  name: string;
  category_name: string;
  category_color: string;
  title_name: string;
}

export interface TechSnippetBlockDto {
  id: string;
  snippet_id: string;
  block_type: TechBlockType;
  title: string | null;
  language: string | null;
  content: string;
  is_collapsed: boolean;
  position: number;
}

export interface TechSnippetBlockInput {
  id?: string | null;
  block_type: TechBlockType;
  title: string | null;
  language: string | null;
  content: string;
  is_collapsed: boolean;
  position: number;
}

export interface TechSnippetDto {
  id: string;
  subtitle_id: string;
  subtitle_name: string;
  subtitle_is_primary: boolean;
  subtitle_is_default?: boolean;
  category_id: string;
  category_name: string;
  category_color: string;
  category_is_default?: boolean;
  title_id: string;
  title_name: string;
  title: string;
  description: string | null;
  is_favorite: boolean;
  attachment_id: string | null;
  cover_path: string | null;
  cover_thumb_path: string | null;
  blocks: TechSnippetBlockDto[];
  position: number;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface TechTitleInput {
  name: string;
}

export interface TechCategoryInput {
  title_id: string;
  name: string;
  color?: string | null;
}

export interface TechSubtitleInput {
  category_id: string;
  name: string;
  is_primary: boolean;
  linked_primary_ids: string[];
}

export interface TechSnippetInput {
  subtitle_id: string | null;
  category_id?: string | null;
  title_id?: string | null;
  title: string;
  description: string | null;
  is_favorite: boolean;
  attachment_id: string | null;
  blocks: TechSnippetBlockInput[];
}

export interface TechListQuery {
  title_id: string | null;
  category_id: string | null;
  subtitle_id: string | null;
  search: string | null;
  only_favorites: boolean;
  sort_by: TechSortBy;
  page: number;
  page_size: number;
}

export interface TechGalleryItem {
  snippet_id: string;
  snippet_title: string;
  description: string | null;
  subtitle_id: string;
  subtitle_name: string;
  category_name: string;
  category_color: string;
  title_name: string;
  cover_path: string;
  thumb_path: string;
}
