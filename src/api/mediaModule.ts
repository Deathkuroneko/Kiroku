import { invoke } from "@tauri-apps/api/core";
import type { PageResponse } from "@/types/common";
import type {
  MediaCollection,
  MediaCollectionInput,
  MediaItemDto,
  MediaItemInput,
  MediaListQuery,
  MediaTitle,
  MediaTitleInput,
  MediaTitleNode,
} from "@/types/media";

export async function mediaGetTree(): Promise<MediaTitleNode[]> {
  return invoke<MediaTitleNode[]>("media_get_tree");
}

export async function mediaSaveTitle(
  input: MediaTitleInput,
  id?: string | null,
): Promise<MediaTitle> {
  return invoke<MediaTitle>("media_save_title", { id: id ?? null, input });
}

export async function mediaDeleteTitle(id: string): Promise<number> {
  return invoke<number>("media_delete_title", { id });
}

export async function mediaReorderTitles(orderedIds: string[]): Promise<void> {
  await invoke<void>("media_reorder_titles", { orderedIds });
}

export async function mediaSaveCollection(
  input: MediaCollectionInput,
  id?: string | null,
): Promise<MediaCollection> {
  return invoke<MediaCollection>("media_save_collection", { id: id ?? null, input });
}

export async function mediaDeleteCollection(id: string): Promise<number> {
  return invoke<number>("media_delete_collection", { id });
}

export async function mediaReorderCollections(
  titleId: string,
  orderedIds: string[],
): Promise<void> {
  await invoke<void>("media_reorder_collections", { titleId, orderedIds });
}

export async function mediaListItems(
  query: MediaListQuery,
): Promise<PageResponse<MediaItemDto>> {
  return invoke<PageResponse<MediaItemDto>>("media_list_items", { query });
}

export async function mediaGetItem(id: string): Promise<MediaItemDto | null> {
  return invoke<MediaItemDto | null>("media_get_item", { id });
}

export async function mediaSaveItem(
  input: MediaItemInput,
  id?: string | null,
): Promise<MediaItemDto> {
  return invoke<MediaItemDto>("media_save_item", { id: id ?? null, input });
}

export async function mediaSoftDeleteItem(id: string): Promise<boolean> {
  return invoke<boolean>("media_soft_delete_item", { id });
}

export async function mediaListTrash(): Promise<MediaItemDto[]> {
  return invoke<MediaItemDto[]>("media_list_trash");
}

export async function mediaRestoreItem(
  id: string,
  targetCollectionId?: string | null,
): Promise<MediaItemDto | null> {
  return invoke<MediaItemDto | null>("media_restore_item", {
    id,
    targetCollectionId: targetCollectionId ?? null,
  });
}

export async function mediaHardDeleteItem(id: string): Promise<boolean> {
  return invoke<boolean>("media_hard_delete_item", { id });
}

export async function mediaEmptyTrash(): Promise<number> {
  return invoke<number>("media_empty_trash");
}
