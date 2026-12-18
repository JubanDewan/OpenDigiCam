//! Migrasi skema SQLite berversi dan idempoten untuk OpenDigiCam.

use chrono::Utc;
use opendigicam_domain::CoreError;
use rusqlite::Connection;

const MIGRATION_V1_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS schema_migrations (
    version     INTEGER PRIMARY KEY,
    applied_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS presets (
    id                 TEXT PRIMARY KEY,
    name               TEXT NOT NULL,
    description        TEXT NOT NULL DEFAULT '',
    is_builtin         INTEGER NOT NULL DEFAULT 0,
    resolution_width   INTEGER NOT NULL,
    resolution_height  INTEGER NOT NULL,
    resize_filter      TEXT NOT NULL DEFAULT 'bilinear',
    aspect_ratio       TEXT NOT NULL DEFAULT 'ratio_4_3',
    effect_params_json TEXT NOT NULL,
    date_stamp_json    TEXT NOT NULL,
    video_config_json  TEXT NOT NULL,
    extra_params_json  TEXT NOT NULL DEFAULT '{}',
    created_at         TEXT NOT NULL,
    updated_at         TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS app_settings (
    key        TEXT PRIMARY KEY,
    value_json TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS capture_history (
    id              TEXT PRIMARY KEY,
    media_type      TEXT NOT NULL,
    media_uri       TEXT NOT NULL,
    file_name       TEXT NOT NULL,
    preset_id       TEXT,
    preset_name     TEXT NOT NULL,
    width           INTEGER NOT NULL,
    height          INTEGER NOT NULL,
    duration_ms     INTEGER,
    file_size_bytes INTEGER NOT NULL DEFAULT 0,
    created_at      TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_capture_history_created_at
    ON capture_history(created_at DESC);

CREATE TABLE IF NOT EXISTS extension_state (
    module_id   TEXT PRIMARY KEY,
    enabled     INTEGER NOT NULL DEFAULT 1,
    config_json TEXT NOT NULL DEFAULT '{}',
    updated_at  TEXT NOT NULL
);
"#;

pub fn run_migrations(conn: &mut Connection) -> Result<(), CoreError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL);",
    )
    .map_err(|err| CoreError::storage(format!("gagal membuat tabel migrasi: {err}")))?;

    let current_version: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |row| row.get(0),
        )
        .map_err(|err| CoreError::storage(format!("gagal membaca versi migrasi: {err}")))?;

    if current_version < 1 {
        let tx = conn
            .transaction()
            .map_err(|err| CoreError::storage(format!("gagal memulai transaksi migrasi v1: {err}")))?;
        tx.execute_batch(MIGRATION_V1_SQL)
            .map_err(|err| CoreError::storage(format!("gagal menerapkan migrasi v1: {err}")))?;
        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (1, ?1)",
            [Utc::now().to_rfc3339()],
        )
        .map_err(|err| CoreError::storage(format!("gagal mencatat migrasi v1: {err}")))?;
        tx.commit()
            .map_err(|err| CoreError::storage(format!("gagal commit migrasi v1: {err}")))?;
    }

    Ok(())
}
