use std::path::Path;

use tauri::{AppHandle, State};

use crate::application::backups::bundle_models::{
    AutoBackupCheckResult, BackupConfig, BundleDiscardRef, BundleExportReport,
    BundleExportRequest, BundleImportPreview, BundleImportReport, BundleImportStrategy,
    BundleManifest, IncrementalBackupReport, RestoreStageReport, SelectableItemsResponse,
};
use crate::application::backups::{
    auto_backup, bundle_export, bundle_import, bundle_reconcile, incremental, selectable,
};
use crate::infrastructure::db::DbState;

#[tauri::command]
pub async fn backup_get_config(db: State<'_, DbState>) -> Result<BackupConfig, String> {
    incremental::get_backup_config(&db.pool).await
}

#[tauri::command]
pub async fn backup_save_config(
    db: State<'_, DbState>,
    config: BackupConfig,
) -> Result<BackupConfig, String> {
    incremental::save_backup_config(&db.pool, config).await
}

#[tauri::command]
pub async fn backup_run_incremental(
    app: AppHandle,
    db: State<'_, DbState>,
    target_dir: String,
    retention_count: u32,
) -> Result<IncrementalBackupReport, String> {
    incremental::run_incremental_backup(&db.pool, &app, target_dir, retention_count).await
}

#[tauri::command]
pub async fn backup_run_auto_if_due(
    app: AppHandle,
    db: State<'_, DbState>,
) -> Result<AutoBackupCheckResult, String> {
    auto_backup::run_auto_backup_if_due_app(&db.pool, &app).await
}

#[tauri::command]
pub async fn backup_stage_restore(
    app: AppHandle,
    snapshot_db_path: String,
    attachments_source_dir: Option<String>,
) -> Result<RestoreStageReport, String> {
    incremental::stage_snapshot_restore(&app, snapshot_db_path, attachments_source_dir)
}

#[tauri::command]
pub fn app_restart(app: AppHandle) {
    app.restart();
}

#[tauri::command]
pub async fn bundle_export(
    app: AppHandle,
    db: State<'_, DbState>,
    request: BundleExportRequest,
) -> Result<BundleExportReport, String> {
    bundle_export::export_dsbundle(&db.pool, &app, &request).await
}

#[tauri::command]
pub async fn bundle_inspect(bundle_path: String) -> Result<BundleManifest, String> {
    bundle_import::inspect_dsbundle(Path::new(bundle_path.trim()))
}

#[tauri::command]
pub async fn bundle_preview_import(
    db: State<'_, DbState>,
    bundle_path: String,
    include_vault: bool,
) -> Result<BundleImportPreview, String> {
    bundle_reconcile::preview_dsbundle_import(&db.pool, Path::new(bundle_path.trim()), include_vault)
        .await
}

#[tauri::command]
pub async fn bundle_import(
    app: AppHandle,
    db: State<'_, DbState>,
    bundle_path: String,
    strategy: BundleImportStrategy,
    discard_items: Option<Vec<BundleDiscardRef>>,
    skip_incoming_items: Option<Vec<BundleDiscardRef>>,
    include_vault: Option<bool>,
) -> Result<BundleImportReport, String> {
    let discards = discard_items.unwrap_or_default();
    let skips = skip_incoming_items.unwrap_or_default();
    let allow_vault = include_vault.unwrap_or(false);
    bundle_import::import_dsbundle(
        &db.pool,
        &app,
        Path::new(bundle_path.trim()),
        strategy,
        &discards,
        &skips,
        allow_vault,
    )
    .await
}

#[tauri::command]
pub async fn bundle_list_selectable_items(
    db: State<'_, DbState>,
    include_vault: bool,
) -> Result<SelectableItemsResponse, String> {
    selectable::list_selectable_items(&db.pool, include_vault).await
}
