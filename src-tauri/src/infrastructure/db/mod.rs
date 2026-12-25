pub mod text_normalizer;

use std::fs;
use std::path::Path;
use std::time::Duration;

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};
use sqlx::SqlitePool;
use tauri::AppHandle;

use crate::infrastructure::paths::app_data_root;

pub const DB_FILE_NAME: &str = "kiroku.db";
pub const PENDING_RESTORE_FILE: &str = "kiroku.db.pending_restore";
pub const PRE_RESTORE_BAK_FILE: &str = "kiroku.db.pre_restore.bak";

#[derive(Clone)]
pub struct DbState {
    pub pool: SqlitePool,
}

/// Initializes a persistent SQLite connection pool in `<app_data_dir>/kiroku.db`
/// with WAL mode, foreign keys enforced, and runs pending SQL migrations.
pub async fn init_db(app: &AppHandle) -> Result<SqlitePool, String> {
    let data_dir = app_data_root(app)?;
    let db_path = data_dir.join(DB_FILE_NAME);
    init_db_at_path(&db_path).await
}

fn rename_with_retry(from: &Path, to: &Path) -> Result<(), std::io::Error> {
    let mut last_err = None;
    for attempt in 0..6 {
        match fs::rename(from, to) {
            Ok(()) => return Ok(()),
            Err(err) => {
                last_err = Some(err);
                if attempt < 5 {
                    std::thread::sleep(Duration::from_millis(30));
                }
            }
        }
    }
    Err(last_err.unwrap())
}

/// Applies a staged snapshot (`kiroku.db.pending_restore`) before opening SQLite,
/// removing residual WAL/SHM files and backing up the previous DB as `kiroku.db.pre_restore.bak`.
pub fn apply_pending_restore_if_present(db_path: &Path) -> Result<bool, String> {
    let Some(parent) = db_path.parent() else {
        return Ok(false);
    };
    let pending_path = parent.join(PENDING_RESTORE_FILE);
    if !pending_path.is_file() {
        return Ok(false);
    }

    let wal_path = parent.join(format!("{}-wal", DB_FILE_NAME));
    let shm_path = parent.join(format!("{}-shm", DB_FILE_NAME));
    let _ = fs::remove_file(&wal_path);
    let _ = fs::remove_file(&shm_path);

    let bak_path = parent.join(PRE_RESTORE_BAK_FILE);
    if db_path.is_file() {
        let _ = fs::remove_file(&bak_path);
        rename_with_retry(db_path, &bak_path).map_err(|e| {
            format!(
                "No se pudo respaldar la base de datos anterior antes de restaurar: {}",
                e
            )
        })?;
    }

    rename_with_retry(&pending_path, db_path)
        .map_err(|e| format!("No se pudo activar la base de datos restaurada: {}", e))?;

    Ok(true)
}

/// Initializes a SQLite pool at a specific filesystem path (useful for CLI/tests).
pub async fn init_db_at_path(db_path: &Path) -> Result<SqlitePool, String> {
    let _ = apply_pending_restore_if_present(db_path)?;

    let options = SqliteConnectOptions::new()
        .filename(db_path)
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
        .busy_timeout(Duration::from_secs(5));

    let pool = SqlitePoolOptions::new()
        .max_connections(8)
        .connect_with(options)
        .await
        .map_err(|e| format!("No se pudo conectar a SQLite en '{}': {}", db_path.display(), e))?;

    run_migrations(&pool).await?;
    Ok(pool)
}

/// Initializes an isolated in-memory SQLite pool with migrations applied (for tests).
pub async fn init_in_memory_db() -> Result<SqlitePool, String> {
    let options = SqliteConnectOptions::new()
        .filename(":memory:")
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(5));

    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .map_err(|e| format!("No se pudo inicializar SQLite en memoria: {}", e))?;

    run_migrations(&pool).await?;
    Ok(pool)
}

pub async fn run_migrations(pool: &SqlitePool) -> Result<(), String> {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .map_err(|e| format!("Error ejecutando migraciones SQLite: {}", e))
}
