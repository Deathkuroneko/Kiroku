import { invoke } from "@tauri-apps/api/core";
import type { PageResponse } from "@/types/common";
import type {
  PaginatedSearchRequest,
  QuickSearchRequest,
  SearchHit,
} from "@/types/search";

export async function searchQuickTop5(
  request: QuickSearchRequest,
): Promise<SearchHit[]> {
  return invoke<SearchHit[]>("search_quick_top5", { request });
}

export async function searchPaginated(
  request: PaginatedSearchRequest,
): Promise<PageResponse<SearchHit>> {
  return invoke<PageResponse<SearchHit>>("search_paginated", { request });
}
