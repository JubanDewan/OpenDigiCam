//! Lapisan penyimpanan lokal SQLite (`rusqlite`) untuk OpenDigiCam.

pub mod db;
pub mod history_repo;
pub mod migrations;
pub mod preset_repo;
pub mod settings_repo;

use std::path::Path;

use opendigicam_domain::{
    AppSettings, CameraPreset, CaptureHistoryEntry, CoreError, ExtensionStateRecord,
};

pub use db::Database;
pub use history_repo::HistoryRepository;
pub use preset_repo::PresetRepository;
pub use settings_repo::SettingsRepository;

/// Memverifikasi bahwa engine SQLite terbundel siap dan mengembalikan versinya.
pub fn verify_sqlite_engine() -> Result<String, CoreError> {
    let db = Database::open_in_memory()?;
    db.sqlite_version()
}

/// Fasad penyimpanan terpadu untuk preset, pengaturan, riwayat tangkapan, dan state ekstensi.
pub struct StorageService {
    db: Database,
}

impl StorageService {
    pub fn open(path: impl AsRef<Path>, builtin_presets: &[CameraPreset]) -> Result<Self, CoreError> {
        let db = Database::open(path)?;
        let svc = Self { db };
        PresetRepository::new(&svc.db).seed_builtins(builtin_presets)?;
        Ok(svc)
    }

    pub fn open_in_memory(builtin_presets: &[CameraPreset]) -> Result<Self, CoreError> {
        let db = Database::open_in_memory()?;
        let svc = Self { db };
        PresetRepository::new(&svc.db).seed_builtins(builtin_presets)?;
        Ok(svc)
    }

    pub fn sqlite_version(&self) -> Result<String, CoreError> {
        self.db.sqlite_version()
    }

    pub fn list_presets(&self) -> Result<Vec<CameraPreset>, CoreError> {
        PresetRepository::new(&self.db).list()
    }

    pub fn get_preset(&self, id: &str) -> Result<CameraPreset, CoreError> {
        PresetRepository::new(&self.db).get(id)
    }

    pub fn save_preset(&self, preset: CameraPreset) -> Result<CameraPreset, CoreError> {
        PresetRepository::new(&self.db).save(preset)
    }

    pub fn delete_preset(&self, id: &str) -> Result<(), CoreError> {
        PresetRepository::new(&self.db).delete(id)
    }

    pub fn get_settings(&self) -> Result<AppSettings, CoreError> {
        SettingsRepository::new(&self.db).get()
    }

    pub fn update_settings(&self, settings: &AppSettings) -> Result<AppSettings, CoreError> {
        SettingsRepository::new(&self.db).update(settings)
    }

    pub fn record_capture(&self, entry: CaptureHistoryEntry) -> Result<CaptureHistoryEntry, CoreError> {
        HistoryRepository::new(&self.db).record(entry)
    }

    pub fn list_captures(&self, limit: u32, offset: u32) -> Result<Vec<CaptureHistoryEntry>, CoreError> {
        HistoryRepository::new(&self.db).list(limit, offset)
    }

    pub fn delete_capture_record(&self, id: &str) -> Result<(), CoreError> {
        HistoryRepository::new(&self.db).delete(id)
    }

    pub fn get_extension_state(
        &self,
        module_id: &str,
    ) -> Result<Option<ExtensionStateRecord>, CoreError> {
        HistoryRepository::new(&self.db).get_extension_state(module_id)
    }

    pub fn set_extension_state(
        &self,
        module_id: &str,
        enabled: bool,
        config_json: &str,
    ) -> Result<ExtensionStateRecord, CoreError> {
        HistoryRepository::new(&self.db).set_extension_state(module_id, enabled, config_json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use opendigicam_domain::{
        DateStampConfig, EffectParams, FlashMode, GridMode, MediaKind, ResolutionSpec, VideoConfig,
    };

    fn sample_builtin() -> CameraPreset {
        CameraPreset {
            id: "builtin_test".to_string(),
            name: "Builtin Retro".to_string(),
            description: "Preset bawaan untuk uji penyimpanan".to_string(),
            is_builtin: true,
            resolution: ResolutionSpec::default(),
            effects: EffectParams::default(),
            date_stamp: DateStampConfig::default(),
            video: VideoConfig::default(),
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
        }
    }

    #[test]
    fn storage_seeds_builtins_protects_them_and_crud_custom_presets() {
        let storage = StorageService::open_in_memory(&[sample_builtin()]).unwrap();
        assert!(!storage.sqlite_version().unwrap().is_empty());

        let initial = storage.list_presets().unwrap();
        assert_eq!(initial.len(), 1);
        assert!(initial[0].is_builtin);

        // Tidak boleh menghapus preset bawaan
        let del_err = storage.delete_preset("builtin_test");
        assert!(matches!(del_err, Err(CoreError::ReadOnlyPreset { .. })));

        // Menyimpan modifikasi dari preset bawaan otomatis membuat salinan kustom
        let mut custom = initial[0].clone();
        custom.name = "My Custom VGA".to_string();
        custom.effects.grain_amount = 0.55;
        let saved = storage.save_preset(custom).unwrap();
        assert!(!saved.is_builtin);
        assert_ne!(saved.id, "builtin_test");

        // Update preset kustom yang sama mempertahankan ID-nya
        let mut edited = saved.clone();
        edited.name = "My Custom VGA v2".to_string();
        let updated = storage.save_preset(edited).unwrap();
        assert_eq!(updated.id, saved.id);
        assert_eq!(storage.get_preset(&saved.id).unwrap().name, "My Custom VGA v2");

        // Hapus preset kustom berhasil
        storage.delete_preset(&saved.id).unwrap();
        assert_eq!(storage.list_presets().unwrap().len(), 1);
    }

    #[test]
    fn settings_history_and_extension_state_roundtrip() {
        let storage = StorageService::open_in_memory(&[sample_builtin()]).unwrap();

        let mut settings = storage.get_settings().unwrap();
        settings.flash_mode = FlashMode::Auto;
        settings.grid_mode = GridMode::RuleOfThirds;
        settings.timer_seconds = 3;
        storage.update_settings(&settings).unwrap();

        let loaded = storage.get_settings().unwrap();
        assert_eq!(loaded.flash_mode, FlashMode::Auto);
        assert_eq!(loaded.grid_mode, GridMode::RuleOfThirds);
        assert_eq!(loaded.timer_seconds, 3);

        let entry = CaptureHistoryEntry {
            id: String::new(),
            media_kind: MediaKind::Photo,
            media_uri: "content://media/external/images/media/42".to_string(),
            file_name: "ODC_20261213_210000.jpg".to_string(),
            preset_id: Some("builtin_test".to_string()),
            preset_name: "Builtin Retro".to_string(),
            width: 640,
            height: 480,
            duration_ms: None,
            file_size_bytes: 54_321,
            created_at: String::new(),
        };
        let recorded = storage.record_capture(entry).unwrap();
        let list = storage.list_captures(20, 0).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, recorded.id);
        storage.delete_capture_record(&recorded.id).unwrap();
        assert!(storage.list_captures(20, 0).unwrap().is_empty());

        let ext = storage
            .set_extension_state("ext_halftone", true, r#"{"dot_size":3}"#)
            .unwrap();
        assert!(ext.enabled);
        let read_ext = storage.get_extension_state("ext_halftone").unwrap().unwrap();
        assert_eq!(read_ext.config_json, r#"{"dot_size":3}"#);
    }
}
