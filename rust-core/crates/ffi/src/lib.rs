//! Antarmuka publik UniFFI (`libopendigicam_core.so`) untuk aplikasi Android OpenDigiCam.
//! Seluruh pemanggilan melewati panic guard, mendukung operasi sync fast-path (preview/video)
//! dan async Tokio (export foto, editor galeri).

pub mod runtime;
pub mod types;

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use chrono::Utc;
use opendigicam_domain::{CapturePipelineConfig, FeatureRegistry, PipelineExecutor, RgbaFrame};
use opendigicam_features::{
    build_registry_with_lut, builtin_presets, export_gallery_photo, export_preset_json,
    import_preset_json, process_photo_bytes, process_preview_frame, render_gallery_preview,
    Lut3DStore, VideoSessionManager, MODULE_ID_LUT3D,
};
use opendigicam_storage::StorageService;

use crate::runtime::{guard_ffi, init_platform_logger, spawn_guarded_blocking};
use crate::types::{
    CoreFfiError, CoreHealthReport, FfiAppSettings, FfiCameraPreset, FfiCaptureHistoryEntry,
    FfiCapturePipelineConfig, FfiEncodedPhoto, FfiExtensionStateRecord, FfiFeatureModuleInfo,
    FfiLut3DStatus, FfiProcessedFrame, FfiVideoFrameResult, FfiVideoSessionSummary,
};

uniffi::setup_scaffolding!();

/// Memeriksa kesehatan dasar runtime Rust Core + SQLite tanpa membuka file database permanen.
#[uniffi::export]
pub fn core_health_check() -> Result<CoreHealthReport, CoreFfiError> {
    init_platform_logger();
    guard_ffi(|| {
        let sqlite_version = opendigicam_storage::verify_sqlite_engine()?;
        Ok(CoreHealthReport {
            core_version: opendigicam_domain::CORE_VERSION.to_string(),
            sqlite_version,
            compiled_features: opendigicam_features::compiled_feature_ids(),
        })
    })
}

/// Objek inti OpenDigiCam yang hidup sepanjang siklus aplikasi Android (`OpenDigiCamApp`).
#[derive(uniffi::Object)]
pub struct OpenDigiCamCore {
    storage: StorageService,
    registry: FeatureRegistry,
    pipeline: Arc<PipelineExecutor>,
    lut_store: Arc<Lut3DStore>,
    video_sessions: VideoSessionManager,
    preview_frame_counter: AtomicU64,
}

#[uniffi::export(async_runtime = "tokio")]
impl OpenDigiCamCore {
    /// Membuka database SQLite lokal, menjalankan migrasi, seeding 6 preset bawaan, dan memuat `FeatureRegistry`.
    #[uniffi::constructor]
    pub fn new(db_path: String) -> Result<Arc<Self>, CoreFfiError> {
        init_platform_logger();
        guard_ffi(move || {
            let builtins = builtin_presets();
            let storage = if db_path == ":memory:" {
                StorageService::open_in_memory(&builtins)?
            } else {
                StorageService::open(&db_path, &builtins)?
            };
            let lut_store = Arc::new(Lut3DStore::new());
            if let Ok(Some(saved_lut)) = storage.get_extension_state(MODULE_ID_LUT3D) {
                let _ = lut_store.restore_from_persisted(saved_lut.enabled, &saved_lut.config_json);
            }
            let registry = build_registry_with_lut(Arc::clone(&lut_store))?;
            let pipeline = Arc::new(registry.build_pipeline());
            Ok(Arc::new(Self {
                storage,
                registry,
                pipeline,
                lut_store,
                video_sessions: VideoSessionManager::new(),
                preview_frame_counter: AtomicU64::new(0),
            }))
        })
    }

    pub fn health_report(&self) -> Result<CoreHealthReport, CoreFfiError> {
        guard_ffi(|| {
            Ok(CoreHealthReport {
                core_version: opendigicam_domain::CORE_VERSION.to_string(),
                sqlite_version: self.storage.sqlite_version()?,
                compiled_features: opendigicam_features::compiled_feature_ids(),
            })
        })
    }

    /// Jalur cepat sinkron untuk frame viewfinder CameraX real-time (dipanggil dari analyzer background thread).
    #[allow(clippy::too_many_arguments)]
    pub fn process_preview_frame(
        &self,
        rgba_bytes: Vec<u8>,
        src_width: u32,
        src_height: u32,
        rotation_deg: u16,
        mirror_x: bool,
        config: FfiCapturePipelineConfig,
    ) -> Result<FfiProcessedFrame, CoreFfiError> {
        guard_ffi(move || {
            let domain_cfg: CapturePipelineConfig = config.try_into()?;
            let frame = RgbaFrame::new(src_width, src_height, rgba_bytes)?;
            let frame_index = self.preview_frame_counter.fetch_add(1, Ordering::Relaxed);
            let now_secs = Utc::now().timestamp();
            let processed = process_preview_frame(
                &self.pipeline,
                &frame,
                rotation_deg,
                mirror_x,
                &domain_cfg,
                now_secs,
                frame_index,
            )?;
            Ok(FfiProcessedFrame {
                rgba_bytes: processed.data,
                width: processed.width,
                height: processed.height,
            })
        })
    }

    /// Memproses foto tangkapan kamera secara asinkron di thread pool Tokio -> menghasilkan JPEG retro siap simpan.
    pub async fn process_photo_bytes(
        &self,
        input_bytes: Vec<u8>,
        rotation_deg: u16,
        mirror_x: bool,
        config: FfiCapturePipelineConfig,
    ) -> Result<FfiEncodedPhoto, CoreFfiError> {
        let pipeline = Arc::clone(&self.pipeline);
        let domain_cfg: CapturePipelineConfig = config.try_into()?;
        spawn_guarded_blocking(move || {
            let now_secs = Utc::now().timestamp();
            let output = process_photo_bytes(
                &pipeline,
                &input_bytes,
                rotation_deg,
                mirror_x,
                &domain_cfg,
                now_secs,
            )?;
            Ok(FfiEncodedPhoto {
                jpeg_bytes: output.jpeg_bytes,
                width: output.width,
                height: output.height,
                suggested_file_name: output.suggested_file_name,
            })
        })
        .await
    }

    /// Merender preview cepat untuk foto impor galeri ketika slider efek digeser.
    pub async fn render_gallery_preview(
        &self,
        input_bytes: Vec<u8>,
        rotation_deg: u16,
        max_preview_dim: u32,
        config: FfiCapturePipelineConfig,
    ) -> Result<FfiProcessedFrame, CoreFfiError> {
        let pipeline = Arc::clone(&self.pipeline);
        let domain_cfg: CapturePipelineConfig = config.try_into()?;
        spawn_guarded_blocking(move || {
            let now_secs = Utc::now().timestamp();
            let frame = render_gallery_preview(
                &pipeline,
                &input_bytes,
                rotation_deg,
                max_preview_dim,
                &domain_cfg,
                now_secs,
            )?;
            Ok(FfiProcessedFrame {
                rgba_bytes: frame.data,
                width: frame.width,
                height: frame.height,
            })
        })
        .await
    }

    /// Mengekspor foto galeri pada resolusi target & kualitas JPEG penuh secara asinkron.
    pub async fn export_gallery_photo(
        &self,
        input_bytes: Vec<u8>,
        rotation_deg: u16,
        config: FfiCapturePipelineConfig,
    ) -> Result<FfiEncodedPhoto, CoreFfiError> {
        let pipeline = Arc::clone(&self.pipeline);
        let domain_cfg: CapturePipelineConfig = config.try_into()?;
        spawn_guarded_blocking(move || {
            let now_secs = Utc::now().timestamp();
            let output = export_gallery_photo(
                &pipeline,
                &input_bytes,
                rotation_deg,
                &domain_cfg,
                now_secs,
            )?;
            Ok(FfiEncodedPhoto {
                jpeg_bytes: output.jpeg_bytes,
                width: output.width,
                height: output.height,
                suggested_file_name: output.suggested_file_name,
            })
        })
        .await
    }

    /// Memulai sesi perekaman video retro (FPS pacer + dimensi genap H.264) dan mengembalikan `session_id`.
    pub fn start_video_session(
        &self,
        config: FfiCapturePipelineConfig,
    ) -> Result<String, CoreFfiError> {
        guard_ffi(move || {
            let domain_cfg: CapturePipelineConfig = config.try_into()?;
            Ok(self.video_sessions.start_session(domain_cfg)?)
        })
    }

    /// Memproses satu frame kamera dalam sesi perekaman video retro.
    #[allow(clippy::too_many_arguments)]
    pub fn process_video_frame(
        &self,
        session_id: String,
        rgba_bytes: Vec<u8>,
        src_width: u32,
        src_height: u32,
        rotation_deg: u16,
        mirror_x: bool,
        timestamp_ns: i64,
    ) -> Result<FfiVideoFrameResult, CoreFfiError> {
        guard_ffi(move || {
            let frame = RgbaFrame::new(src_width, src_height, rgba_bytes)?;
            let wall_secs = Utc::now().timestamp();
            let output = self.video_sessions.process_frame(
                &session_id,
                &frame,
                rotation_deg,
                mirror_x,
                timestamp_ns,
                wall_secs,
                &self.pipeline,
            )?;
            Ok(FfiVideoFrameResult {
                should_encode: output.should_encode,
                presentation_time_us: output.presentation_time_us,
                frame: output.frame.map(|f| FfiProcessedFrame {
                    rgba_bytes: f.data,
                    width: f.width,
                    height: f.height,
                }),
            })
        })
    }

    /// Menutup sesi perekaman video retro dan mengembalikan statistik akhir.
    pub fn finish_video_session(
        &self,
        session_id: String,
    ) -> Result<FfiVideoSessionSummary, CoreFfiError> {
        guard_ffi(move || {
            let summary = self.video_sessions.finish_session(&session_id)?;
            Ok(FfiVideoSessionSummary {
                session_id: summary.session_id,
                frames_received: summary.frames_received,
                frames_encoded: summary.frames_encoded,
                duration_ms: summary.duration_ms,
                width: summary.width,
                height: summary.height,
                target_fps: summary.target_fps,
            })
        })
    }

    // --- Manajemen Preset ---

    pub fn list_presets(&self) -> Result<Vec<FfiCameraPreset>, CoreFfiError> {
        guard_ffi(|| {
            Ok(self
                .storage
                .list_presets()?
                .into_iter()
                .map(Into::into)
                .collect())
        })
    }

    pub fn get_preset(&self, id: String) -> Result<FfiCameraPreset, CoreFfiError> {
        guard_ffi(move || Ok(self.storage.get_preset(&id)?.into()))
    }

    pub fn save_preset(&self, preset: FfiCameraPreset) -> Result<FfiCameraPreset, CoreFfiError> {
        guard_ffi(move || {
            let domain_preset = preset.try_into()?;
            Ok(self.storage.save_preset(domain_preset)?.into())
        })
    }

    pub fn delete_preset(&self, id: String) -> Result<(), CoreFfiError> {
        guard_ffi(move || {
            self.storage.delete_preset(&id)?;
            Ok(())
        })
    }

    pub fn export_preset_json(&self, id: String) -> Result<String, CoreFfiError> {
        guard_ffi(move || {
            let preset = self.storage.get_preset(&id)?;
            Ok(export_preset_json(&preset)?)
        })
    }

    pub fn import_preset_json(&self, json: String) -> Result<FfiCameraPreset, CoreFfiError> {
        guard_ffi(move || {
            let imported = import_preset_json(&json)?;
            let saved = self.storage.save_preset(imported)?;
            Ok(saved.into())
        })
    }

    // --- Pengaturan & Riwayat ---

    pub fn get_settings(&self) -> Result<FfiAppSettings, CoreFfiError> {
        guard_ffi(|| Ok(self.storage.get_settings()?.into()))
    }

    pub fn update_settings(&self, settings: FfiAppSettings) -> Result<FfiAppSettings, CoreFfiError> {
        guard_ffi(move || {
            let domain_settings = settings.into();
            Ok(self.storage.update_settings(&domain_settings)?.into())
        })
    }

    pub fn record_capture(
        &self,
        entry: FfiCaptureHistoryEntry,
    ) -> Result<FfiCaptureHistoryEntry, CoreFfiError> {
        guard_ffi(move || Ok(self.storage.record_capture(entry.into())?.into()))
    }

    pub fn list_captures(
        &self,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<FfiCaptureHistoryEntry>, CoreFfiError> {
        guard_ffi(move || {
            Ok(self
                .storage
                .list_captures(limit, offset)?
                .into_iter()
                .map(Into::into)
                .collect())
        })
    }

    pub fn delete_capture_record(&self, id: String) -> Result<(), CoreFfiError> {
        guard_ffi(move || {
            self.storage.delete_capture_record(&id)?;
            Ok(())
        })
    }

    // --- Extension Point Discovery & Persistence ---

    pub fn list_registered_modules(&self) -> Result<Vec<FfiFeatureModuleInfo>, CoreFfiError> {
        guard_ffi(|| {
            Ok(self
                .registry
                .list_modules()
                .into_iter()
                .map(Into::into)
                .collect())
        })
    }

    pub fn get_extension_config(
        &self,
        module_id: String,
    ) -> Result<Option<FfiExtensionStateRecord>, CoreFfiError> {
        guard_ffi(move || {
            Ok(self
                .storage
                .get_extension_state(&module_id)?
                .map(Into::into))
        })
    }

    pub fn set_extension_config(
        &self,
        module_id: String,
        enabled: bool,
        config_json: String,
    ) -> Result<FfiExtensionStateRecord, CoreFfiError> {
        guard_ffi(move || {
            Ok(self
                .storage
                .set_extension_state(&module_id, enabled, &config_json)?
                .into())
        })
    }

    // --- Ekstensi 3D LUT (.cube) ---

    pub fn import_lut_cube(
        &self,
        name: String,
        cube_text: String,
    ) -> Result<FfiLut3DStatus, CoreFfiError> {
        guard_ffi(move || {
            let (status, persisted_json) = self.lut_store.import_cube(&name, &cube_text)?;
            self.storage
                .set_extension_state(MODULE_ID_LUT3D, status.enabled, &persisted_json)?;
            Ok(status.into())
        })
    }

    pub fn set_lut_enabled(&self, enabled: bool) -> Result<FfiLut3DStatus, CoreFfiError> {
        guard_ffi(move || {
            let (status, maybe_json) = self.lut_store.set_enabled(enabled)?;
            if let Some(json) = maybe_json {
                self.storage
                    .set_extension_state(MODULE_ID_LUT3D, status.enabled, &json)?;
            }
            Ok(status.into())
        })
    }

    pub fn set_lut_strength(&self, strength: f32) -> Result<FfiLut3DStatus, CoreFfiError> {
        guard_ffi(move || {
            let (status, maybe_json) = self.lut_store.set_strength(strength)?;
            if let Some(json) = maybe_json {
                self.storage
                    .set_extension_state(MODULE_ID_LUT3D, status.enabled, &json)?;
            }
            Ok(status.into())
        })
    }

    pub fn clear_lut(&self) -> Result<FfiLut3DStatus, CoreFfiError> {
        guard_ffi(|| {
            let status = self.lut_store.clear()?;
            self.storage
                .set_extension_state(MODULE_ID_LUT3D, false, "{}")?;
            Ok(status.into())
        })
    }

    pub fn get_lut_status(&self) -> Result<FfiLut3DStatus, CoreFfiError> {
        guard_ffi(|| Ok(self.lut_store.status()?.into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::FfiMediaKind;
    use opendigicam_features::encode_jpeg;

    fn make_sample_rgba(w: u32, h: u32) -> Vec<u8> {
        let mut data = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            for x in 0..w {
                data.extend_from_slice(&[(x % 255) as u8, (y % 255) as u8, 128, 255]);
            }
        }
        data
    }

    #[tokio::test]
    async fn full_core_end_to_end_workflow() {
        let report = core_health_check().unwrap();
        assert!(!report.sqlite_version.is_empty());
        assert!(report.compiled_features.len() >= 8);

        let core = OpenDigiCamCore::new(":memory:".to_string()).unwrap();

        // 1. Preset bawaan otomatis ter-seed (6 preset)
        let presets = core.list_presets().unwrap();
        assert_eq!(presets.len(), 6);
        let first = presets[0].clone();

        // 2. Export & import JSON preset
        let exported = core.export_preset_json(first.id.clone()).unwrap();
        let imported = core.import_preset_json(exported).unwrap();
        assert!(!imported.is_builtin);
        assert_eq!(core.list_presets().unwrap().len(), 7);

        let cfg = FfiCapturePipelineConfig {
            resolution: first.resolution.clone(),
            effects: first.effects.clone(),
            date_stamp: first.date_stamp.clone(),
            video: first.video.clone(),
        };

        // 3. Preview frame sync fast-path
        let raw_rgba = make_sample_rgba(320, 240);
        let preview = core
            .process_preview_frame(raw_rgba.clone(), 320, 240, 0, false, cfg.clone())
            .unwrap();
        assert_eq!(preview.rgba_bytes.len(), (preview.width * preview.height * 4) as usize);

        // 4. Async photo & gallery editor export
        let sample_frame = RgbaFrame::new(320, 240, raw_rgba.clone()).unwrap();
        let input_jpg = encode_jpeg(&sample_frame, 90).unwrap();

        let photo = core
            .process_photo_bytes(input_jpg.clone(), 0, false, cfg.clone())
            .await
            .unwrap();
        assert!(!photo.jpeg_bytes.is_empty());
        assert!(photo.suggested_file_name.starts_with("ODC_"));

        let gal_preview = core
            .render_gallery_preview(input_jpg.clone(), 0, 240, cfg.clone())
            .await
            .unwrap();
        assert!(gal_preview.width.max(gal_preview.height) <= 240);

        let gal_export = core
            .export_gallery_photo(input_jpg, 0, cfg.clone())
            .await
            .unwrap();
        assert!(!gal_export.jpeg_bytes.is_empty());

        // 5. Video retro session
        let sid = core.start_video_session(cfg).unwrap();
        let vres = core
            .process_video_frame(sid.clone(), raw_rgba, 320, 240, 0, false, 1_000_000_000)
            .unwrap();
        assert!(vres.should_encode);
        assert!(vres.frame.is_some());
        let summary = core.finish_video_session(sid).unwrap();
        assert_eq!(summary.frames_encoded, 1);

        // 6. Capture history & extension modules
        let saved_cap = core
            .record_capture(FfiCaptureHistoryEntry {
                id: String::new(),
                media_kind: FfiMediaKind::Photo,
                media_uri: "content://media/external/images/media/101".to_string(),
                file_name: photo.suggested_file_name,
                preset_id: Some(first.id),
                preset_name: first.name,
                width: photo.width,
                height: photo.height,
                duration_ms: None,
                file_size_bytes: photo.jpeg_bytes.len() as u64,
                created_at: String::new(),
            })
            .unwrap();
        assert_eq!(core.list_captures(10, 0).unwrap().len(), 1);
        core.delete_capture_record(saved_cap.id).unwrap();

        let modules = core.list_registered_modules().unwrap();
        assert_eq!(modules.len(), 10);
        core.set_extension_config("future_lut".to_string(), true, r#"{"strength":0.8}"#.to_string())
            .unwrap();
        assert!(core
            .get_extension_config("future_lut".to_string())
            .unwrap()
            .is_some());

        // 7. Ekstensi 3D LUT .cube (impor, toggle off/on, strength, clear)
        let cube = "TITLE \"FFI Test\"\nLUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";
        let lut_st = core
            .import_lut_cube("test.cube".to_string(), cube.to_string())
            .unwrap();
        assert!(lut_st.has_lut && lut_st.enabled && lut_st.grid_size == 2);
        assert!(!core.set_lut_enabled(false).unwrap().enabled);
        assert!((core.set_lut_strength(0.6).unwrap().strength - 0.6).abs() < 1e-4);
        assert!(!core.clear_lut().unwrap().has_lut);
    }
}
