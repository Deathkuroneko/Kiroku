use std::fs;
use std::path::{Path, PathBuf};

use chrono::{Duration, Utc};
use serde_json::json;

use kiroku_lib::application::backups::bundle_models::BackupConfig;
use kiroku_lib::application::backups::{auto_backup, incremental};
use kiroku_lib::application::system_overview_service;
use kiroku_lib::domain::common::new_id;
use kiroku_lib::infrastructure::db::{init_db_at_path, DB_FILE_NAME};
use kiroku_lib::infrastructure::repositories::settings_repo;

struct TempDir(PathBuf);

impl TempDir {
    fn new(prefix: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "kiroku_auto_bkp_{}_{}_{}",
            prefix,
            std::process::id(),
            new_id()
        ));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[tokio::test]
async fn test_backup_config_legacy_json_defaults_frequency_to_off_and_validates() {
    let app_dir = TempDir::new("legacy_cfg");
    let pool = init_db_at_path(&app_dir.path().join(DB_FILE_NAME))
        .await
        .unwrap();

    // Legacy JSON saved by v2.0–v2.3 without `auto_backup_frequency`
    let legacy_json = json!({
        "target_dir": "C:/Backups/Kiroku",
        "retention_count": 7,
        "last_backup_at": null,
        "last_snapshot_path": null
    });
    settings_repo::set_setting(&pool, incremental::BACKUP_CONFIG_SETTING_KEY, &legacy_json)
        .await
        .unwrap();

    let loaded = incremental::get_backup_config(&pool).await.unwrap();
    assert_eq!(loaded.target_dir, "C:/Backups/Kiroku");
    assert_eq!(loaded.retention_count, 7);
    assert_eq!(loaded.auto_backup_frequency, "off");

    // Invalid frequency falls back safely to "off"
    let saved = incremental::save_backup_config(
        &pool,
        BackupConfig {
            target_dir: "C:/Backups/Kiroku".into(),
            retention_count: 5,
            last_backup_at: None,
            last_snapshot_path: None,
            auto_backup_frequency: "every_minute".into(),
        },
    )
    .await
    .unwrap();
    assert_eq!(saved.auto_backup_frequency, "off");

    // BackupHealthDto exposes auto_backup_frequency
    let health = system_overview_service::get_backup_health(&pool).await.unwrap();
    assert_eq!(health.auto_backup_frequency, "off");
}

#[tokio::test]
async fn test_auto_backup_disabled_and_target_unavailable() {
    let app_dir = TempDir::new("disabled_unavail");
    let target_dir = TempDir::new("disabled_target");
    let pool = init_db_at_path(&app_dir.path().join(DB_FILE_NAME))
        .await
        .unwrap();

    // 1. Frequency "off" -> "disabled"
    incremental::save_backup_config(
        &pool,
        BackupConfig {
            target_dir: target_dir.path().to_string_lossy().to_string(),
            retention_count: 5,
            last_backup_at: None,
            last_snapshot_path: None,
            auto_backup_frequency: "off".into(),
        },
    )
    .await
    .unwrap();

    let res_off = auto_backup::run_auto_backup_if_due(&pool, app_dir.path())
        .await
        .unwrap();
    assert_eq!(res_off.status, "disabled");
    assert!(res_off.report.is_none());

    // 2. Disconnected / nonexistent target directory -> "target_unavailable" without Err
    let missing_path = app_dir.path().join("disconnected_external_drive_xyz");
    incremental::save_backup_config(
        &pool,
        BackupConfig {
            target_dir: missing_path.to_string_lossy().to_string(),
            retention_count: 5,
            last_backup_at: None,
            last_snapshot_path: None,
            auto_backup_frequency: "daily".into(),
        },
    )
    .await
    .unwrap();

    let res_unavail = auto_backup::run_auto_backup_if_due(&pool, app_dir.path())
        .await
        .unwrap();
    assert_eq!(res_unavail.status, "target_unavailable");
    assert!(res_unavail.report.is_none());
}

#[tokio::test]
async fn test_auto_backup_daily_weekly_monthly_thresholds_and_execution() {
    let app_dir = TempDir::new("thresholds_app");
    let target_dir = TempDir::new("thresholds_target");
    let pool = init_db_at_path(&app_dir.path().join(DB_FILE_NAME))
        .await
        .unwrap();
    let now = Utc::now();

    // Daily with recent backup (2h ago) -> "not_due"
    let two_hours_ago = (now - Duration::hours(2)).to_rfc3339();
    incremental::save_backup_config(
        &pool,
        BackupConfig {
            target_dir: target_dir.path().to_string_lossy().to_string(),
            retention_count: 5,
            last_backup_at: Some(two_hours_ago),
            last_snapshot_path: None,
            auto_backup_frequency: "daily".into(),
        },
    )
    .await
    .unwrap();

    let res_recent = auto_backup::run_auto_backup_if_due_at(&pool, app_dir.path(), now)
        .await
        .unwrap();
    assert_eq!(res_recent.status, "not_due");
    assert!(res_recent.report.is_none());

    // Weekly with 6 days ago -> "not_due"; 8 days ago -> due
    let six_days_ago = (now - Duration::days(6)).to_rfc3339();
    let eight_days_ago = (now - Duration::days(8)).to_rfc3339();
    assert!(!auto_backup::is_auto_backup_due("weekly", Some(&six_days_ago), now));
    assert!(auto_backup::is_auto_backup_due("weekly", Some(&eight_days_ago), now));

    // Monthly with 29 days ago -> "not_due"; 31 days ago -> due
    let twenty_nine_days_ago = (now - Duration::days(29)).to_rfc3339();
    let thirty_one_days_ago = (now - Duration::days(31)).to_rfc3339();
    assert!(!auto_backup::is_auto_backup_due("monthly", Some(&twenty_nine_days_ago), now));
    assert!(auto_backup::is_auto_backup_due("monthly", Some(&thirty_one_days_ago), now));

    // Daily with 25h ago -> "executed", creates snapshot .db, updates last_backup_at & preserves frequency
    let twenty_five_hours_ago = (now - Duration::hours(25)).to_rfc3339();
    incremental::save_backup_config(
        &pool,
        BackupConfig {
            target_dir: target_dir.path().to_string_lossy().to_string(),
            retention_count: 5,
            last_backup_at: Some(twenty_five_hours_ago.clone()),
            last_snapshot_path: None,
            auto_backup_frequency: "daily".into(),
        },
    )
    .await
    .unwrap();

    let res_exec = auto_backup::run_auto_backup_if_due_at(&pool, app_dir.path(), now)
        .await
        .unwrap();
    assert_eq!(res_exec.status, "executed");
    let report = res_exec.report.expect("report must be present on executed");
    assert!(Path::new(&report.snapshot_path).is_file());
    assert!(report.snapshot_size_bytes > 0);

    let updated_cfg = incremental::get_backup_config(&pool).await.unwrap();
    assert_eq!(updated_cfg.auto_backup_frequency, "daily");
    assert_ne!(updated_cfg.last_backup_at.as_deref(), Some(twenty_five_hours_ago.as_str()));
    assert_eq!(
        updated_cfg.last_snapshot_path.as_deref(),
        Some(report.snapshot_path.as_str())
    );

    let health = system_overview_service::get_backup_health(&pool).await.unwrap();
    assert_eq!(health.auto_backup_frequency, "daily");
    assert_eq!(health.snapshot_count, Some(1));
}
