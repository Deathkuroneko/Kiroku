use std::path::Path;

use chrono::{DateTime, Duration, Utc};
use sqlx::SqlitePool;
use tauri::AppHandle;

use super::bundle_models::{normalize_auto_backup_frequency, AutoBackupCheckResult};
use super::incremental;
use crate::infrastructure::paths::app_data_root;

fn required_interval(frequency: &str) -> Option<Duration> {
    match frequency {
        "daily" => Some(Duration::hours(24)),
        "weekly" => Some(Duration::days(7)),
        "monthly" => Some(Duration::days(30)),
        _ => None,
    }
}

pub fn is_auto_backup_due(
    frequency: &str,
    last_backup_at: Option<&str>,
    now_utc: DateTime<Utc>,
) -> bool {
    let Some(interval) = required_interval(frequency) else {
        return false;
    };

    let Some(raw_last) = last_backup_at.map(str::trim).filter(|s| !s.is_empty()) else {
        return true;
    };

    let Ok(parsed_last) = DateTime::parse_from_rfc3339(raw_last) else {
        return true;
    };

    let elapsed = now_utc.signed_duration_since(parsed_last.with_timezone(&Utc));
    elapsed >= interval
}

pub async fn run_auto_backup_if_due_at(
    pool: &SqlitePool,
    data_dir: &Path,
    now_utc: DateTime<Utc>,
) -> Result<AutoBackupCheckResult, String> {
    let cfg = incremental::get_backup_config(pool).await?;
    let freq = normalize_auto_backup_frequency(&cfg.auto_backup_frequency);
    let trimmed_target = cfg.target_dir.trim();

    if freq == "off" || trimmed_target.is_empty() {
        return Ok(AutoBackupCheckResult {
            status: "disabled".into(),
            report: None,
        });
    }

    let target_path = Path::new(trimmed_target);
    if !target_path.is_dir() {
        return Ok(AutoBackupCheckResult {
            status: "target_unavailable".into(),
            report: None,
        });
    }

    if !is_auto_backup_due(&freq, cfg.last_backup_at.as_deref(), now_utc) {
        return Ok(AutoBackupCheckResult {
            status: "not_due".into(),
            report: None,
        });
    }

    let report = incremental::run_incremental_backup_in_dir(
        pool,
        None,
        data_dir,
        target_path,
        cfg.retention_count,
    )
    .await?;

    Ok(AutoBackupCheckResult {
        status: "executed".into(),
        report: Some(report),
    })
}

pub async fn run_auto_backup_if_due(
    pool: &SqlitePool,
    data_dir: &Path,
) -> Result<AutoBackupCheckResult, String> {
    run_auto_backup_if_due_at(pool, data_dir, Utc::now()).await
}

pub async fn run_auto_backup_if_due_app(
    pool: &SqlitePool,
    app: &AppHandle,
) -> Result<AutoBackupCheckResult, String> {
    let data_dir = app_data_root(app)?;
    run_auto_backup_if_due(pool, &data_dir).await
}
