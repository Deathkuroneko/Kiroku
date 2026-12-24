import { invoke } from "@tauri-apps/api/core";
import type { PageResponse } from "@/types/common";
import type {
  TechCategory,
  TechCategoryInput,
  TechGalleryItem,
  TechLinkedSubtitleRef,
  TechListQuery,
  TechSnippetDto,
  TechSnippetInput,
  TechSubtitle,
  TechSubtitleInput,
  TechTitle,
  TechTitleInput,
  TechTitleNode,
} from "@/types/tech";

export async function techGetTree(): Promise<TechTitleNode[]> {
  return invoke<TechTitleNode[]>("tech_get_tree");
}

export async function techSaveTitle(
  input: TechTitleInput,
  id?: string | null,
): Promise<TechTitle> {
  return invoke<TechTitle>("tech_save_title", { id: id ?? null, input });
}

export async function techDeleteTitle(id: string): Promise<number> {
  return invoke<number>("tech_delete_title", { id });
}

export async function techReorderTitles(orderedIds: string[]): Promise<void> {
  await invoke<void>("tech_reorder_titles", { orderedIds });
}

export async function techSaveCategory(
  input: TechCategoryInput,
  id?: string | null,
): Promise<TechCategory> {
  return invoke<TechCategory>("tech_save_category", { id: id ?? null, input });
}

export async function techDeleteCategory(id: string): Promise<number> {
  return invoke<number>("tech_delete_category", { id });
}

export async function techReorderCategories(
  titleId: string,
  orderedIds: string[],
): Promise<void> {
  await invoke<void>("tech_reorder_categories", { titleId, orderedIds });
}

export async function techSaveSubtitle(
  input: TechSubtitleInput,
  id?: string | null,
): Promise<TechSubtitle> {
  return invoke<TechSubtitle>("tech_save_subtitle", { id: id ?? null, input });
}

export async function techDeleteSubtitle(id: string): Promise<number> {
  return invoke<number>("tech_delete_subtitle", { id });
}

export async function techReorderSubtitles(
  categoryId: string,
  orderedIds: string[],
): Promise<void> {
  await invoke<void>("tech_reorder_subtitles", { categoryId, orderedIds });
}

export async function techListPrimarySubtitles(): Promise<TechLinkedSubtitleRef[]> {
  return invoke<TechLinkedSubtitleRef[]>("tech_list_primary_subtitles");
}

export async function techGetSubtitleAssociations(
  subtitleId: string,
): Promise<TechLinkedSubtitleRef[]> {
  return invoke<TechLinkedSubtitleRef[]>("tech_get_subtitle_associations", { subtitleId });
}

export async function techListSnippets(
  query: TechListQuery,
): Promise<PageResponse<TechSnippetDto>> {
  return invoke<PageResponse<TechSnippetDto>>("tech_list_snippets", { query });
}

export async function techGetSnippet(id: string): Promise<TechSnippetDto | null> {
  return invoke<TechSnippetDto | null>("tech_get_snippet", { id });
}

export async function techSaveSnippet(
  input: TechSnippetInput,
  id?: string | null,
): Promise<TechSnippetDto> {
  return invoke<TechSnippetDto>("tech_save_snippet", { id: id ?? null, input });
}

export async function techToggleFavorite(id: string): Promise<boolean> {
  return invoke<boolean>("tech_toggle_favorite", { id });
}

export async function techToggleBlockCollapsed(blockId: string): Promise<boolean> {
  return invoke<boolean>("tech_toggle_block_collapsed", { blockId });
}

export async function techSoftDeleteSnippet(id: string): Promise<boolean> {
  return invoke<boolean>("tech_soft_delete_snippet", { id });
}

export async function techListTrash(): Promise<TechSnippetDto[]> {
  return invoke<TechSnippetDto[]>("tech_list_trash");
}

export async function techRestoreSnippet(id: string): Promise<TechSnippetDto | null> {
  return invoke<TechSnippetDto | null>("tech_restore_snippet", { id });
}

export async function techHardDeleteSnippet(id: string): Promise<boolean> {
  return invoke<boolean>("tech_hard_delete_snippet", { id });
}

export async function techEmptyTrash(): Promise<number> {
  return invoke<number>("tech_empty_trash");
}

export async function techListGallery(): Promise<TechGalleryItem[]> {
  return invoke<TechGalleryItem[]>("tech_list_gallery");
}
