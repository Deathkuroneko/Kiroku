import type { PageResponse } from "@/types/common";
import type { Tag } from "@/types/core";

export type LinkSortBy = "recent" | "title_asc" | "favorites_first";

export interface LinkFolderDto {
  id: string;
  name: string;
  color: string | null;
  sort_order: number;
  active_count: number;
  created_at: string;
  updated_at: string;
}

export interface SaveLinkFolderInput {
  id?: string | null;
  name: string;
  color?: string | null;
}

export interface LinkItemDto {
  id: string;
  folder_id: string | null;
  folder_name: string | null;
  folder_color: string | null;
  title: string;
  url: string;
  notes: string;
  kind: string;
  is_favorite: boolean;
  tags: Tag[];
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface SaveLinkInput {
  id?: string | null;
  folder_id?: string | null;
  title: string;
  url: string;
  notes?: string | null;
  kind: string;
  is_favorite: boolean;
  tag_ids: string[];
}

export interface LinkFilterQuery {
  folder_id?: string | null;
  uncategorized_only: boolean;
  kind?: string | null;
  tag_id?: string | null;
  favorites_only: boolean;
  search?: string | null;
  sort_by?: LinkSortBy | null;
  page: number;
  page_size: number;
}

export interface LinkDuplicateMatchDto {
  id: string;
  title: string;
  url: string;
  kind: string;
  folder_id: string | null;
  folder_name: string | null;
  is_in_trash: boolean;
}

export type PaginatedLinksDto = PageResponse<LinkItemDto>;
