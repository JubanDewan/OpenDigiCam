//! Repositori CRUD preset kamera retro (seeding preset bawaan, simpan, ubah, hapus).

use std::collections::BTreeMap;

use chrono::Utc;
use opendigicam_domain::{
    AspectRatio, CameraPreset, CoreError, DateStampConfig, EffectParams, ResizeFilter,
    ResolutionSpec, VideoConfig,
};
use rusqlite::{params, OptionalExtension, Row};
use uuid::Uuid;

use crate::db::Database;

pub struct PresetRepository<'a> {
    db: &'a Database,
}

impl<'a> PresetRepository<'a> {
    pub fn new(db: &'a Database) -> Self {
        Self { db }
    }

    /// Menyisipkan preset bawaan yang belum ada tanpa menimpa preset kustom pengguna.
    pub fn seed_builtins(&self, presets: &[CameraPreset]) -> Result<(), CoreError> {
        let mut conn = self.db.lock()?;
        let tx = conn
            .transaction()
            .map_err(|err| CoreError::storage(format!("gagal transaksi seed preset: {err}")))?;

        for preset in presets {
            preset.validate()?;
            let effect_json = serialize_json(&preset.effects, "effects")?;
            let stamp_json = serialize_json(&preset.date_stamp, "date_stamp")?;
            let video_json = serialize_json(&preset.video, "video")?;
            let extra_json = serialize_json(&preset.effects.extra_params, "extra_params")?;

            tx.execute(
                r#"
                INSERT OR IGNORE INTO presets (
                    id, name, description, is_builtin,
                    resolution_width, resolution_height, resize_filter, aspect_ratio,
                    effect_params_json, date_stamp_json, video_config_json, extra_params_json,
                    created_at, updated_at
                ) VALUES (?1, ?2, ?3, 1, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
                "#,
                params![
                    preset.id,
                    preset.name,
                    preset.description,
                    preset.resolution.width,
                    preset.resolution.height,
                    preset.resolution.resize_filter.as_db_str(),
                    preset.resolution.aspect_ratio.as_db_str(),
                    effect_json,
                    stamp_json,
                    video_json,
                    extra_json,
                    preset.created_at,
                    preset.updated_at,
                ],
            )
            .map_err(|err| CoreError::storage(format!("gagal seed preset '{}': {err}", preset.id)))?;
        }

        tx.commit()
            .map_err(|err| CoreError::storage(format!("gagal commit seed preset: {err}")))?;
        Ok(())
    }

    pub fn list(&self) -> Result<Vec<CameraPreset>, CoreError> {
        let conn = self.db.lock()?;
        let mut stmt = conn
            .prepare(
                r#"
                SELECT id, name, description, is_builtin,
                       resolution_width, resolution_height, resize_filter, aspect_ratio,
                       effect_params_json, date_stamp_json, video_config_json, extra_params_json,
                       created_at, updated_at
                FROM presets
                ORDER BY is_builtin DESC, updated_at DESC, name ASC
                "#,
            )
            .map_err(|err| CoreError::storage(format!("gagal query list preset: {err}")))?;

        let rows = stmt
            .query_map([], map_preset_row)
            .map_err(|err| CoreError::storage(format!("gagal membaca baris preset: {err}")))?;

        let mut out = Vec::new();
        for row in rows {
            let parsed = row.map_err(|err| {
                CoreError::storage(format!("gagal decode baris preset SQLite: {err}"))
            })??;
            out.push(parsed);
        }
        Ok(out)
    }

    pub fn get(&self, id: &str) -> Result<CameraPreset, CoreError> {
        let conn = self.db.lock()?;
        let mut stmt = conn
            .prepare(
                r#"
                SELECT id, name, description, is_builtin,
                       resolution_width, resolution_height, resize_filter, aspect_ratio,
                       effect_params_json, date_stamp_json, video_config_json, extra_params_json,
                       created_at, updated_at
                FROM presets
                WHERE id = ?1
                "#,
            )
            .map_err(|err| CoreError::storage(format!("gagal prepare get preset: {err}")))?;

        let found = stmt
            .query_row([id], map_preset_row)
            .optional()
            .map_err(|err| CoreError::storage(format!("gagal membaca preset '{id}': {err}")))?;

        match found {
            Some(res) => res,
            None => Err(CoreError::NotFound {
                entity: "preset".to_string(),
                id: id.to_string(),
            }),
        }
    }

    /// Menyimpan preset baru atau memperbarui preset kustom.
    /// Jika `preset.id` kosong atau menunjuk preset bawaan, otomatis dibuatkan salinan kustom baru.
    pub fn save(&self, mut preset: CameraPreset) -> Result<CameraPreset, CoreError> {
        preset.validate()?;
        let now = Utc::now().to_rfc3339();
        let conn = self.db.lock()?;

        let existing_builtin: Option<i64> = if preset.id.trim().is_empty() {
            None
        } else {
            conn.query_row(
                "SELECT is_builtin FROM presets WHERE id = ?1",
                [&preset.id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|err| CoreError::storage(format!("gagal cek preset existing: {err}")))?
        };

        if preset.id.trim().is_empty() || existing_builtin == Some(1) {
            preset.id = format!("custom_{}", Uuid::new_v4());
            preset.is_builtin = false;
            preset.created_at = now.clone();
        } else {
            preset.is_builtin = false;
            if preset.created_at.trim().is_empty() {
                preset.created_at = now.clone();
            }
        }
        preset.updated_at = now;

        let effect_json = serialize_json(&preset.effects, "effects")?;
        let stamp_json = serialize_json(&preset.date_stamp, "date_stamp")?;
        let video_json = serialize_json(&preset.video, "video")?;
        let extra_json = serialize_json(&preset.effects.extra_params, "extra_params")?;

        conn.execute(
            r#"
            INSERT INTO presets (
                id, name, description, is_builtin,
                resolution_width, resolution_height, resize_filter, aspect_ratio,
                effect_params_json, date_stamp_json, video_config_json, extra_params_json,
                created_at, updated_at
            ) VALUES (?1, ?2, ?3, 0, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                description = excluded.description,
                resolution_width = excluded.resolution_width,
                resolution_height = excluded.resolution_height,
                resize_filter = excluded.resize_filter,
                aspect_ratio = excluded.aspect_ratio,
                effect_params_json = excluded.effect_params_json,
                date_stamp_json = excluded.date_stamp_json,
                video_config_json = excluded.video_config_json,
                extra_params_json = excluded.extra_params_json,
                updated_at = excluded.updated_at
            "#,
            params![
                preset.id,
                preset.name,
                preset.description,
                preset.resolution.width,
                preset.resolution.height,
                preset.resolution.resize_filter.as_db_str(),
                preset.resolution.aspect_ratio.as_db_str(),
                effect_json,
                stamp_json,
                video_json,
                extra_json,
                preset.created_at,
                preset.updated_at,
            ],
        )
        .map_err(|err| CoreError::storage(format!("gagal menyimpan preset '{}': {err}", preset.id)))?;

        Ok(preset)
    }

    pub fn delete(&self, id: &str) -> Result<(), CoreError> {
        let conn = self.db.lock()?;
        let is_builtin: Option<i64> = conn
            .query_row("SELECT is_builtin FROM presets WHERE id = ?1", [id], |row| {
                row.get(0)
            })
            .optional()
            .map_err(|err| CoreError::storage(format!("gagal memeriksa preset '{id}': {err}")))?;

        match is_builtin {
            None => Err(CoreError::NotFound {
                entity: "preset".to_string(),
                id: id.to_string(),
            }),
            Some(1) => Err(CoreError::ReadOnlyPreset { id: id.to_string() }),
            Some(_) => {
                conn.execute("DELETE FROM presets WHERE id = ?1", [id])
                    .map_err(|err| {
                        CoreError::storage(format!("gagal menghapus preset '{id}': {err}"))
                    })?;
                Ok(())
            }
        }
    }
}

fn map_preset_row(row: &Row<'_>) -> rusqlite::Result<Result<CameraPreset, CoreError>> {
    let id: String = row.get(0)?;
    let name: String = row.get(1)?;
    let description: String = row.get(2)?;
    let is_builtin: i64 = row.get(3)?;
    let width: u32 = row.get(4)?;
    let height: u32 = row.get(5)?;
    let resize_filter_str: String = row.get(6)?;
    let aspect_ratio_str: String = row.get(7)?;
    let effects_json: String = row.get(8)?;
    let date_stamp_json: String = row.get(9)?;
    let video_json: String = row.get(10)?;
    let extra_json: String = row.get(11)?;
    let created_at: String = row.get(12)?;
    let updated_at: String = row.get(13)?;

    let parsed = (|| -> Result<CameraPreset, CoreError> {
        let resize_filter = ResizeFilter::from_db_str(&resize_filter_str)?;
        let aspect_ratio = AspectRatio::from_db_str(&aspect_ratio_str)?;
        let mut effects: EffectParams = deserialize_json(&effects_json, "effect_params_json")?;
        let extra: BTreeMap<String, f32> = deserialize_json(&extra_json, "extra_params_json")?;
        for (k, v) in extra {
            effects.extra_params.entry(k).or_insert(v);
        }
        let date_stamp: DateStampConfig = deserialize_json(&date_stamp_json, "date_stamp_json")?;
        let video: VideoConfig = deserialize_json(&video_json, "video_config_json")?;

        Ok(CameraPreset {
            id,
            name,
            description,
            is_builtin: is_builtin != 0,
            resolution: ResolutionSpec {
                width,
                height,
                resize_filter,
                aspect_ratio,
            },
            effects,
            date_stamp,
            video,
            created_at,
            updated_at,
        })
    })();

    Ok(parsed)
}

fn serialize_json<T: serde::Serialize>(value: &T, label: &str) -> Result<String, CoreError> {
    serde_json::to_string(value).map_err(|err| CoreError::Serialization {
        reason: format!("gagal serialisasi {label}: {err}"),
    })
}

fn deserialize_json<T: serde::de::DeserializeOwned>(
    raw: &str,
    label: &str,
) -> Result<T, CoreError> {
    serde_json::from_str(raw).map_err(|err| CoreError::Serialization {
        reason: format!("gagal deserialisasi {label}: {err}"),
    })
}
