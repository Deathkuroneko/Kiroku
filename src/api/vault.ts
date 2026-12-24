import { invoke } from "@tauri-apps/api/core";
import type { PageResponse } from "@/types/common";
import type {
  VaultBrokenFileReport,
  VaultDuplicateCandidate,
  VaultItemDto,
  VaultItemInput,
  VaultListQuery,
} from "@/types/vault";

export async function vaultList(
  query: VaultListQuery,
): Promise<PageResponse<VaultItemDto>> {
  return invoke<PageResponse<VaultItemDto>>("vault_list", { query });
}

export async function vaultGet(id: string): Promise<VaultItemDto | null> {
  return invoke<VaultItemDto | null>("vault_get", { id });
}

export async function vaultSave(
  input: VaultItemInput,
  id?: string | null,
): Promise<VaultItemDto> {
  return invoke<VaultItemDto>("vault_save", {
    id: id ?? null,
    input,
  });
}

export async function vaultSoftDelete(id: string): Promise<boolean> {
  return invoke<boolean>("vault_soft_delete", { id });
}

export async function vaultListTrash(): Promise<VaultItemDto[]> {
  return invoke<VaultItemDto[]>("vault_list_trash");
}

export async function vaultRestore(id: string): Promise<VaultItemDto | null> {
  return invoke<VaultItemDto | null>("vault_restore", { id });
}

export async function vaultHardDelete(id: string): Promise<boolean> {
  return invoke<boolean>("vault_hard_delete", { id });
}

export async function vaultEmptyTrash(): Promise<number> {
  return invoke<number>("vault_empty_trash");
}

export async function vaultCheckDuplicates(
  titleQuery: string,
  excludeId?: string | null,
): Promise<VaultDuplicateCandidate[]> {
  return invoke<VaultDuplicateCandidate[]>("vault_check_duplicates", {
    titleQuery,
    excludeId: excludeId ?? null,
  });
}

export async function vaultListExtensions(): Promise<string[]> {
  return invoke<string[]>("vault_list_extensions");
}

export async function vaultVerifyLocalFiles(): Promise<VaultBrokenFileReport> {
  return invoke<VaultBrokenFileReport>("vault_verify_local_files");
}
