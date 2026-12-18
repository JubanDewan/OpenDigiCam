//! Repositori riwayat tangkapan media (`capture_history`) dan state ekstensi (`extension_state`).

use chrono::Utc;
use opendigicam_domain::{CaptureHistoryEntry, CoreError, ExtensionStateRecord, MediaKind};
use rusqlite::{params, OptionalExtension};
use uuid::Uuid;

use crate::db::Database;

pub struct HistoryRepository<'a> {
    db: &'a Database,
}

impl<'a> HistoryRepository<'a> {
    pub fn new(db: &'a Database) -> Self {
        Self { db }
    }

    pub fn record(&self, mut entry: CaptureHistoryEntry) -> Result<CaptureHistoryEntry, CoreError> {
        if entry.media_uri.trim().is_empty() {
            return Err(CoreError::invalid_param(
                "capture.media_uri",
                "URI MediaStore tidak boleh kosong",
            ));
        }
        if entry.file_name.trim().is_empty() {
            return Err(CoreError::invalid_param(
                "capture.file_name",
                "nama file tidak boleh kosong",
            ));
        }
        if entry.id.trim().is_empty() {
            entry.id = format!("cap_{}", Uuid::new_v4());
        }
        if entry.created_at.trim().is_empty() {
            entry.created_at = Utc::now().to_rfc3339();
        }

        let conn = self.db.lock()?;
        conn.execute(
            r#"
            INSERT INTO capture_history (
                id, media_type, media_uri, file_name, preset_id, preset_name,
                width, height, duration_ms, file_size_bytes, created_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
            "#,
            params![
                entry.id,
                entry.media_kind.as_db_str(),
                entry.media_uri,
                entry.file_name,
                entry.preset_id,
                entry.preset_name,
                entry.width,
                entry.height,
                entry.duration_ms.map(|d| d as i64),
                entry.file_size_bytes as i64,
                entry.created_at,
            ],
        )
        .map_err(|err| CoreError::storage(format!("gagal mencatat riwayat tangkapan: {err}")))?;

        Ok(entry)
    }

    pub fn list(&self, limit: u32, offset: u32) -> Result<Vec<CaptureHistoryEntry>, CoreError> {
        let clamped_limit = limit.clamp(1, 200) as i64;
        let conn = self.db.lock()?;
        let mut stmt = conn
            .prepare(
                r#"
                SELECT id, media_type, media_uri, file_name, preset_id, preset_name,
                       width, height, duration_ms, file_size_bytes, created_at
                FROM capture_history
                ORDER BY created_at DESC
                LIMIT ?1 OFFSET ?2
                "#,
            )
            .map_err(|err| CoreError::storage(format!("gagal query capture_history: {err}")))?;

        let rows = stmt
            .query_map(params![clamped_limit, offset as i64], |row| {
                let id: String = row.get(0)?;
                let media_type: String = row.get(1)?;
                let media_uri: String = row.get(2)?;
                let file_name: String = row.get(3)?;
                let preset_id: Option<String> = row.get(4)?;
                let preset_name: String = row.get(5)?;
                let width: u32 = row.get(6)?;
                let height: u32 = row.get(7)?;
                let duration_ms: Option<i64> = row.get(8)?;
                let file_size_bytes: i64 = row.get(9)?;
                let created_at: String = row.get(10)?;

                Ok(MediaKind::from_db_str(&media_type).map(|media_kind| CaptureHistoryEntry {
                    id,
                    media_kind,
                    media_uri,
                    file_name,
                    preset_id,
                    preset_name,
                    width,
                    height,
                    duration_ms: duration_ms.map(|v| v.max(0) as u64),
                    file_size_bytes: file_size_bytes.max(0) as u64,
                    created_at,
                }))
            })
            .map_err(|err| CoreError::storage(format!("gagal membaca capture_history: {err}")))?;

        let mut out = Vec::new();
        for r in rows {
            let entry = r.map_err(|err| {
                CoreError::storage(format!("gagal decode baris capture_history: {err}"))
            })??;
            out.push(entry);
        }
        Ok(out)
    }

    pub fn delete(&self, id: &str) -> Result<(), CoreError> {
        let conn = self.db.lock()?;
        let affected = conn
            .execute("DELETE FROM capture_history WHERE id = ?1", [id])
            .map_err(|err| CoreError::storage(format!("gagal menghapus riwayat '{id}': {err}")))?;
        if affected == 0 {
            return Err(CoreError::NotFound {
                entity: "capture_history".to_string(),
                id: id.to_string(),
            });
        }
        Ok(())
    }

    pub fn get_extension_state(
        &self,
        module_id: &str,
    ) -> Result<Option<ExtensionStateRecord>, CoreError> {
        let conn = self.db.lock()?;
        conn.query_row(
            "SELECT module_id, enabled, config_json, updated_at FROM extension_state WHERE module_id = ?1",
            [module_id],
            |row| {
                Ok(ExtensionStateRecord {
                    module_id: row.get(0)?,
                    enabled: row.get::<_, i64>(1)? != 0,
                    config_json: row.get(2)?,
                    updated_at: row.get(3)?,
                })
            },
        )
        .optional()
        .map_err(|err| CoreError::storage(format!("gagal membaca extension_state '{module_id}': {err}")))
    }

    pub fn set_extension_state(
        &self,
        module_id: &str,
        enabled: bool,
        config_json: &str,
    ) -> Result<ExtensionStateRecord, CoreError> {
        if module_id.trim().is_empty() {
            return Err(CoreError::invalid_param(
                "module_id",
                "module_id tidak boleh kosong",
            ));
        }
        // Validasi bahwa config_json adalah JSON valid sebelum disimpan
        let _: serde_json::Value =
            serde_json::from_str(config_json).map_err(|err| CoreError::Serialization {
                reason: format!("config_json ekstensi tidak valid: {err}"),
            })?;

        let now = Utc::now().to_rfc3339();
        let conn = self.db.lock()?;
        conn.execute(
            r#"
            INSERT INTO extension_state (module_id, enabled, config_json, updated_at)
            VALUES (?1, ?2, ?3, ?4)
            ON CONFLICT(module_id) DO UPDATE SET
                enabled = excluded.enabled,
                config_json = excluded.config_json,
                updated_at = excluded.updated_at
            "#,
            params![module_id, if enabled { 1 } else { 0 }, config_json, now],
        )
        .map_err(|err| CoreError::storage(format!("gagal menyimpan extension_state '{module_id}': {err}")))?;

        Ok(ExtensionStateRecord {
            module_id: module_id.to_string(),
            enabled,
            config_json: config_json.to_string(),
            updated_at: now,
        })
    }
}
