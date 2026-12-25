import { invoke } from "@tauri-apps/api/core";
import type { BackupHealthDto, SystemOverviewDto } from "@/types/system";

export interface FileMetadataDto {
  parent_dir: string;
  file_name: string;
  extension: string;
  size_bytes: number;
}

export async function revealInFileManager(path: string): Promise<void> {
  await invoke<void>("reveal_in_file_manager", { path });
}

export async function openAppDataDir(): Promise<void> {
  await invoke<void>("open_app_data_dir");
}

export async function openExternalUrl(url: string): Promise<void> {
  await invoke<void>("open_external_url", { url });
}

export async function inspectFileMetadata(path: string): Promise<FileMetadataDto> {
  return invoke<FileMetadataDto>("inspect_file_metadata", { path });
}

export async function getSystemOverview(includeVault: boolean): Promise<SystemOverviewDto> {
  return invoke<SystemOverviewDto>("system_get_overview", { includeVault });
}

export async function getBackupHealth(): Promise<BackupHealthDto> {
  return invoke<BackupHealthDto>("system_get_backup_health");
}
