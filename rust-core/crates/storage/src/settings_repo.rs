//! Repositori pengaturan aplikasi (`app_settings`) di SQLite lokal.

use chrono::Utc;
use opendigicam_domain::{AppSettings, CoreError};
use rusqlite::{params, OptionalExtension};

use crate::db::Database;

const SETTINGS_ROOT_KEY: &str = "app_settings_v1";

pub struct SettingsRepository<'a> {
    db: &'a Database,
}

impl<'a> SettingsRepository<'a> {
    pub fn new(db: &'a Database) -> Self {
        Self { db }
    }

    pub fn get(&self) -> Result<AppSettings, CoreError> {
        let conn = self.db.lock()?;
        let raw: Option<String> = conn
            .query_row(
                "SELECT value_json FROM app_settings WHERE key = ?1",
                [SETTINGS_ROOT_KEY],
                |row| row.get(0),
            )
            .optional()
            .map_err(|err| CoreError::storage(format!("gagal membaca app_settings: {err}")))?;

        match raw {
            Some(json) => serde_json::from_str(&json).map_err(|err| CoreError::Serialization {
                reason: format!("JSON app_settings rusak: {err}"),
            }),
            None => Ok(AppSettings::default()),
        }
    }

    pub fn update(&self, settings: &AppSettings) -> Result<AppSettings, CoreError> {
        settings.validate()?;
        let json = serde_json::to_string(settings).map_err(|err| CoreError::Serialization {
            reason: format!("gagal serialisasi app_settings: {err}"),
        })?;
        let now = Utc::now().to_rfc3339();
        let conn = self.db.lock()?;
        conn.execute(
            r#"
            INSERT INTO app_settings (key, value_json, updated_at)
            VALUES (?1, ?2, ?3)
            ON CONFLICT(key) DO UPDATE SET
                value_json = excluded.value_json,
                updated_at = excluded.updated_at
            "#,
            params![SETTINGS_ROOT_KEY, json, now],
        )
        .map_err(|err| CoreError::storage(format!("gagal menyimpan app_settings: {err}")))?;
        Ok(settings.clone())
    }
}
