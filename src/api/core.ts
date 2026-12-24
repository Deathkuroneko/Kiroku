import { invoke } from "@tauri-apps/api/core";
import type {
  ImportV1Summary,
  StorageRoot,
  StorageRootInput,
  Tag,
  TagInput,
} from "@/types/core";

export async function listStorageRoots(): Promise<StorageRoot[]> {
  return invoke<StorageRoot[]>("list_storage_roots");
}

export async function createStorageRoot(input: StorageRootInput): Promise<StorageRoot> {
  return invoke<StorageRoot>("create_storage_root", { input });
}

export async function updateStorageRoot(
  id: string,
  input: StorageRootInput,
): Promise<StorageRoot> {
  return invoke<StorageRoot>("update_storage_root", { id, input });
}

export async function deleteStorageRoot(id: string): Promise<boolean> {
  return invoke<boolean>("delete_storage_root", { id });
}

export async function listTags(): Promise<Tag[]> {
  return invoke<Tag[]>("list_tags");
}

export async function createTag(input: TagInput): Promise<Tag> {
  return invoke<Tag>("create_tag", { input });
}

export async function updateTag(id: string, input: TagInput): Promise<Tag> {
  return invoke<Tag>("update_tag", { id, input });
}

export async function deleteTag(id: string): Promise<boolean> {
  return invoke<boolean>("delete_tag", { id });
}

export async function getSetting<T = unknown>(key: string): Promise<T | null> {
  return invoke<T | null>("get_setting", { key });
}

export async function setSetting<T = unknown>(key: string, value: T): Promise<void> {
  await invoke<void>("set_setting", { key, value });
}

export async function importLegacyV1(
  jsonPath: string,
  attachmentsDir?: string | null,
  replaceExistingLegacy = true,
): Promise<ImportV1Summary> {
  return invoke<ImportV1Summary>("import_legacy_v1", {
    jsonPath,
    attachmentsDir: attachmentsDir ?? null,
    replaceExistingLegacy,
  });
}

export async function privacyGetPinStatus(): Promise<boolean> {
  return invoke<boolean>("privacy_get_pin_status");
}

export async function privacySetPin(
  currentPin: string | null,
  newPin: string,
): Promise<void> {
  await invoke<void>("privacy_set_pin", {
    currentPin,
    newPin,
  });
}

export async function privacyVerifyPin(pin: string): Promise<boolean> {
  return invoke<boolean>("privacy_verify_pin", { pin });
}

export async function privacyRemovePin(currentPin: string): Promise<void> {
  await invoke<void>("privacy_remove_pin", { currentPin });
}

export async function resetAllLibraryData(confirmationPhrase: string): Promise<number> {
  return invoke<number>("reset_all_library_data", { confirmationPhrase });
}
