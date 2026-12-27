export type SearchModule = "tech" | "media" | "vault" | "links" | "notes";

export type SearchEntityType = "tech_snippet" | "media_item" | "vault_item" | "link" | "note";

export interface SearchHit {
  entity_type: SearchEntityType;
  entity_id: string;
  module: SearchModule;
  title_display: string;
  thumb_path: string;
  tags_preview: string;
  context_label?: string | null;
}

export interface QuickSearchRequest {
  query: string;
  module_filter?: SearchModule | null;
  include_vault: boolean;
}

export interface PaginatedSearchRequest {
  query: string;
  module_filter?: SearchModule | null;
  include_vault: boolean;
  page: number;
  page_size: number;
}
