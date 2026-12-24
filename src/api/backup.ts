import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  BackupConfig,
  BackupProgressPayload,
  BundleExportReport,
  BundleExportRequest,
  BundleImportReport,
  BundleImportStrategy,
  BundleManifest,
  IncrementalBackupReport,
  RestoreStageReport,
  SelectableItemsResponse,
} from "@/types/backup";

export async function backupGetConfig(): Promise<BackupConfig> {
  return invoke<BackupConfig>("backup_get_config");
}

export async function backupSaveConfig(config: BackupConfig): Promise<BackupConfig> {
  return invoke<BackupConfig>("backup_save_config", { config });
}

export async function backupRunIncremental(
  targetDir: string,
  retentionCount: number,
): Promise<IncrementalBackupReport> {
  return invoke<IncrementalBackupReport>("backup_run_incremental", {
    targetDir,
    retentionCount,
  });
}

export async function backupStageRestore(
  snapshotDbPath: string,
  attachmentsSourceDir?: string | null,
): Promise<RestoreStageReport> {
  return invoke<RestoreStageReport>("backup_stage_restore", {
    snapshotDbPath,
    attachmentsSourceDir: attachmentsSourceDir ?? null,
  });
}

export async function appRestart(): Promise<void> {
  await invoke<void>("app_restart");
}

export async function bundleExport(
  request: BundleExportRequest,
): Promise<BundleExportReport> {
  return invoke<BundleExportReport>("bundle_export", { request });
}

export async function bundleInspect(bundlePath: string): Promise<BundleManifest> {
  return invoke<BundleManifest>("bundle_inspect", { bundlePath });
}

export async function bundleImport(
  bundlePath: string,
  strategy: BundleImportStrategy,
): Promise<BundleImportReport> {
  return invoke<BundleImportReport>("bundle_import", { bundlePath, strategy });
}

export async function bundleListSelectableItems(
  includeVault: boolean,
): Promise<SelectableItemsResponse> {
  return invoke<SelectableItemsResponse>("bundle_list_selectable_items", { includeVault });
}

export async function onBackupProgress(
  handler: (payload: BackupProgressPayload) => void,
): Promise<UnlistenFn> {
  return listen<BackupProgressPayload>("backup-progress", (event) => {
    handler(event.payload);
  });
}
