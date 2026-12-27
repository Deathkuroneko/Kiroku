import { invoke } from "@tauri-apps/api/core";
import type {
  LinkDuplicateMatchDto,
  LinkFilterQuery,
  LinkFolderDto,
  LinkItemDto,
  PaginatedLinksDto,
  SaveLinkFolderInput,
  SaveLinkInput,
} from "@/types/links";

export async function linksListFolders(): Promise<LinkFolderDto[]> {
  return invoke<LinkFolderDto[]>("links_list_folders");
}

export async function linksSaveFolder(input: SaveLinkFolderInput): Promise<LinkFolderDto> {
  return invoke<LinkFolderDto>("links_save_folder", { input });
}

export async function linksDeleteFolder(id: string): Promise<number> {
  return invoke<number>("links_delete_folder", { id });
}

export async function linksList(query: LinkFilterQuery): Promise<PaginatedLinksDto> {
  return invoke<PaginatedLinksDto>("links_list", { query });
}

export async function linksGetById(id: string): Promise<LinkItemDto | null> {
  return invoke<LinkItemDto | null>("links_get_by_id", { id });
}

export async function linksSave(input: SaveLinkInput): Promise<LinkItemDto> {
  return invoke<LinkItemDto>("links_save", { input });
}

export async function linksToggleFavorite(id: string): Promise<LinkItemDto | null> {
  return invoke<LinkItemDto | null>("links_toggle_favorite", { id });
}

export async function linksCheckDuplicateUrl(
  url: string,
  excludeId?: string | null,
): Promise<LinkDuplicateMatchDto[]> {
  return invoke<LinkDuplicateMatchDto[]>("links_check_duplicate_url", {
    url,
    excludeId: excludeId ?? null,
  });
}

export async function linksListKinds(): Promise<string[]> {
  return invoke<string[]>("links_list_kinds");
}

export async function linksSoftDelete(id: string): Promise<boolean> {
  return invoke<boolean>("links_soft_delete", { id });
}

export async function linksRestore(id: string): Promise<LinkItemDto | null> {
  return invoke<LinkItemDto | null>("links_restore", { id });
}

export async function linksHardDelete(id: string): Promise<boolean> {
  return invoke<boolean>("links_hard_delete", { id });
}

export async function linksListTrash(): Promise<LinkItemDto[]> {
  return invoke<LinkItemDto[]>("links_list_trash");
}

export async function linksEmptyTrash(): Promise<number> {
  return invoke<number>("links_empty_trash");
}
