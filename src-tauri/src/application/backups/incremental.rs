use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use chrono::Local;
use sqlx::SqlitePool;
use tauri::{AppHandle, Emitter};

use super::bundle_models::{
    normalize_auto_backup_frequency, BackupConfig, BackupProgressPayload, IncrementalBackupReport,
    RestoreStageReport, BACKUP_PROGRESS_EVENT,
};
use crate::domain::common::now_iso;
use crate::infrastructure::db::PENDING_RESTORE_FILE;
use crate::infrastructure::paths::{app_data_root, AttachmentCategory, ATTACHMENTS_DIR, THUMB_DIR};
use crate::infrastructure::repositories::settings_repo;

pub const BACKUP_CONFIG_SETTING_KEY: &str = "backup_config";
const SQLITE_HEADER_MAGIC: &[u8; 16] = b"SQLite format 3\0";

pub fn emit_backup_progress(app: Option<&AppHandle>, stage: &str, percent: u8) {
    if let Some(handle) = app {
        let _ = handle.emit(
            BACKUP_PROGRESS_EVENT,
            BackupProgressPayload {
                stage: stage.to_string(),
                percent: percent.min(100),
            },
        );
    }
}

pub async fn get_backup_config(pool: &SqlitePool) -> Result<BackupConfig, String> {
    let Some(val) = settings_repo::get_setting(pool, BACKUP_CONFIG_SETTING_KEY).await? else {
        return Ok(BackupConfig::default());
    };
    let mut cfg: BackupConfig = serde_json::from_value(val).unwrap_or_default();
    cfg.auto_backup_frequency = normalize_auto_backup_frequency(&cfg.auto_backup_frequency);
    Ok(cfg)
}

pub async fn save_backup_config(
    pool: &SqlitePool,
    mut config: BackupConfig,
) -> Result<BackupConfig, String> {
    config.target_dir = config.target_dir.trim().to_string();
    config.retention_count = config.retention_count.max(1);
    config.auto_backup_frequency = normalize_auto_backup_frequency(&config.auto_backup_frequency);
    let val = serde_json::to_value(&config)
        .map_err(|e| format!("Error serializando configuración de respaldo: {}", e))?;
    settings_repo::set_setting(pool, BACKUP_CONFIG_SETTING_KEY, &val).await?;
    Ok(config)
}

fn ensure_backup_dirs(target_dir: &Path) -> Result<PathBuf, String> {
    let snapshots_dir = target_dir.join("snapshots");
    fs::create_dir_all(&snapshots_dir)
        .map_err(|e| format!("No se pudo crear carpeta de snapshots: {}", e))?;

    for cat in AttachmentCategory::ALL {
        let thumb_dir = target_dir
            .join(ATTACHMENTS_DIR)
            .join(cat.as_str())
            .join(THUMB_DIR);
        fs::create_dir_all(&thumb_dir)
            .map_err(|e| format!("No se pudo crear carpeta de adjuntos de respaldo: {}", e))?;
    }
    Ok(snapshots_dir)
}

fn next_snapshot_path(snapshots_dir: &Path) -> PathBuf {
    let base_stamp = Local::now().format("%Y-%m-%d_%H-%M-%S").to_string();
    let candidate = snapshots_dir.join(format!("kiroku_{}.db", base_stamp));
    if !candidate.exists() {
        return candidate;
    }
    for idx in 1..=999 {
        let numbered = snapshots_dir.join(format!("kiroku_{}_{:03}.db", base_stamp, idx));
        if !numbered.exists() {
            return numbered;
        }
    }
    snapshots_dir.join(format!("kiroku_{}_{}.db", base_stamp, Local::now().timestamp_millis()))
}

fn sync_avif_dir_incremental(src_root: &Path, dst_root: &Path) -> Result<(u64, u64), String> {
    let mut copied = 0_u64;
    let mut skipped = 0_u64;

    for cat in AttachmentCategory::ALL {
        let rel_folders = [
            PathBuf::from(cat.as_str()),
            PathBuf::from(cat.as_str()).join(THUMB_DIR),
        ];

        for rel in rel_folders {
            let src_dir = src_root.join(&rel);
            let Ok(entries) = fs::read_dir(&src_dir) else {
                continue;
            };
            let dst_dir = dst_root.join(&rel);
            fs::create_dir_all(&dst_dir)
                .map_err(|e| format!("Error creando carpeta destino '{}': {}", dst_dir.display(), e))?;

            for entry in entries.flatten() {
                let src_path = entry.path();
                if !src_path.is_file() {
                    continue;
                }
                let is_avif = src_path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case("avif"))
                    .unwrap_or(false);
                if !is_avif {
                    continue;
                }
                let Some(file_name) = src_path.file_name() else {
                    continue;
                };
                let dst_path = dst_dir.join(file_name);
                if dst_path.is_file() {
                    skipped += 1;
                } else {
                    fs::copy(&src_path, &dst_path).map_err(|e| {
                        format!(
                            "Error copiando adjunto '{}' -> '{}': {}",
                            src_path.display(),
                            dst_path.display(),
                            e
                        )
                    })?;
                    copied += 1;
                }
            }
        }
    }

    Ok((copied, skipped))
}

fn prune_old_snapshots(snapshots_dir: &Path, keep: usize) -> u64 {
    let Ok(entries) = fs::read_dir(snapshots_dir) else {
        return 0;
    };

    let mut files: Vec<(String, PathBuf)> = entries
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if !p.is_file() {
                return None;
            }
            let name = p.file_name()?.to_string_lossy().to_string();
            if name.starts_with("kiroku_") && name.ends_with(".db") {
                Some((name, p))
            } else {
                None
            }
        })
        .collect();

    // Lexicographic descending order matches newest timestamp first.
    files.sort_by(|a, b| b.0.cmp(&a.0));

    let mut pruned = 0_u64;
    for (_, old_path) in files.into_iter().skip(keep) {
        if fs::remove_file(old_path).is_ok() {
            pruned += 1;
        }
    }
    pruned
}

pub async fn run_incremental_backup_in_dir(
    pool: &SqlitePool,
    app: Option<&AppHandle>,
    data_dir: &Path,
    target_dir: &Path,
    retention_count: u32,
) -> Result<IncrementalBackupReport, String> {
    if target_dir.as_os_str().is_empty() {
        return Err("Debes seleccionar una carpeta destino para el respaldo.".into());
    }
    let keep = retention_count.max(1);

    emit_backup_progress(app, "Preparando carpetas de respaldo...", 10);
    let snapshots_dir = ensure_backup_dirs(target_dir)?;
    let snapshot_path = next_snapshot_path(&snapshots_dir);
    let snapshot_str = snapshot_path.to_string_lossy().to_string();

    emit_backup_progress(app, "Generando snapshot íntegro de SQLite (VACUUM INTO)...", 30);
    sqlx::query("VACUUM INTO ?1")
        .bind(&snapshot_str)
        .execute(pool)
        .await
        .map_err(|e| format!("Error creando snapshot SQLite: {}", e))?;

    let snapshot_size_bytes = fs::metadata(&snapshot_path).map(|m| m.len()).unwrap_or(0);

    emit_backup_progress(app, "Copiando adjuntos AVIF nuevos (incremental)...", 65);
    let src_attachments = data_dir.join(ATTACHMENTS_DIR);
    let dst_attachments = target_dir.join(ATTACHMENTS_DIR);
    let (attachments_copied, attachments_skipped) =
        sync_avif_dir_incremental(&src_attachments, &dst_attachments)?;

    emit_backup_progress(app, "Aplicando política de retención...", 88);
    let old_snapshots_pruned = prune_old_snapshots(&snapshots_dir, keep as usize);

    let existing_cfg = get_backup_config(pool).await.unwrap_or_default();
    let completed_at = now_iso();
    let updated_cfg = BackupConfig {
        target_dir: target_dir.to_string_lossy().to_string(),
        retention_count: keep,
        last_backup_at: Some(completed_at.clone()),
        last_snapshot_path: Some(snapshot_str.clone()),
        auto_backup_frequency: existing_cfg.auto_backup_frequency,
    };
    let _ = save_backup_config(pool, updated_cfg).await?;

    emit_backup_progress(app, "Respaldo incremental completado", 100);
    Ok(IncrementalBackupReport {
        snapshot_path: snapshot_str,
        snapshot_size_bytes,
        attachments_copied,
        attachments_skipped,
        old_snapshots_pruned,
        completed_at,
    })
}

pub async fn run_incremental_backup(
    pool: &SqlitePool,
    app: &AppHandle,
    target_dir: String,
    retention_count: u32,
) -> Result<IncrementalBackupReport, String> {
    let data_dir = app_data_root(app)?;
    run_incremental_backup_in_dir(
        pool,
        Some(app),
        &data_dir,
        Path::new(target_dir.trim()),
        retention_count,
    )
    .await
}

fn validate_sqlite_file(path: &Path) -> Result<(), String> {
    if !path.is_file() {
        return Err(format!("Archivo de snapshot no encontrado: '{}'", path.display()));
    }
    let mut file = File::open(path)
        .map_err(|e| format!("No se pudo abrir el snapshot '{}': {}", path.display(), e))?;
    let mut header = [0_u8; 16];
    file.read_exact(&mut header)
        .map_err(|_| "El archivo seleccionado no es una base de datos SQLite válida.".to_string())?;
    if &header != SQLITE_HEADER_MAGIC {
        return Err("El archivo seleccionado no tiene una cabecera SQLite válida.".into());
    }
    Ok(())
}

pub fn stage_snapshot_restore_in_dir(
    data_dir: &Path,
    snapshot_db_path: &Path,
    attachments_source_dir: Option<&Path>,
) -> Result<RestoreStageReport, String> {
    validate_sqlite_file(snapshot_db_path)?;

    fs::create_dir_all(data_dir)
        .map_err(|e| format!("No se pudo asegurar directorio de datos: {}", e))?;

    let tmp_path = data_dir.join(format!("{}.tmp", PENDING_RESTORE_FILE));
    let pending_path = data_dir.join(PENDING_RESTORE_FILE);

    fs::copy(snapshot_db_path, &tmp_path)
        .map_err(|e| format!("Error copiando snapshot para restauración: {}", e))?;
    let _ = fs::remove_file(&pending_path);
    fs::rename(&tmp_path, &pending_path)
        .map_err(|e| format!("Error preparando archivo pending_restore: {}", e))?;

    let inferred_attachments = snapshot_db_path
        .parent()
        .and_then(|p| p.parent())
        .map(|grandparent| grandparent.join(ATTACHMENTS_DIR))
        .filter(|p| p.is_dir());

    let effective_src = attachments_source_dir
        .filter(|p| p.is_dir())
        .map(Path::to_path_buf)
        .or(inferred_attachments);

    let attachments_restored = if let Some(src_dir) = effective_src {
        let dst_dir = data_dir.join(ATTACHMENTS_DIR);
        let (copied, _) = sync_avif_dir_incremental(&src_dir, &dst_dir)?;
        copied
    } else {
        0
    };

    Ok(RestoreStageReport {
        staged: true,
        attachments_restored,
    })
}

pub fn stage_snapshot_restore(
    app: &AppHandle,
    snapshot_db_path: String,
    attachments_source_dir: Option<String>,
) -> Result<RestoreStageReport, String> {
    let data_dir = app_data_root(app)?;
    let att_dir_opt = attachments_source_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(Path::new);
    stage_snapshot_restore_in_dir(&data_dir, Path::new(snapshot_db_path.trim()), att_dir_opt)
}
