//! Kontrak pipeline pemrosesan gambar berbasis trait `ImageEffectStage`.

use std::sync::Arc;

use crate::error::CoreError;
use crate::frame::RgbaFrame;
use crate::params::{DateStampConfig, EffectParams};

/// Konteks eksekusi per-frame yang diteruskan ke setiap tahap efek.
#[derive(Debug, Clone)]
pub struct RenderContext<'a> {
    /// Unix timestamp (detik UTC) untuk penanggalan stempel waktu.
    pub timestamp_secs: i64,
    /// Indeks frame untuk seed noise deterministik (0 untuk foto statis, bertambah untuk video).
    pub frame_index: u64,
    /// True saat dirender untuk viewfinder preview cepat.
    pub is_preview: bool,
    pub effects: &'a EffectParams,
    pub date_stamp: &'a DateStampConfig,
}

/// Kontrak modular untuk satu tahap pengolahan piksel dalam pipeline OpenDigiCam.
/// Menambah efek baru cukup mengimplementasikan trait ini dan mendaftarkannya di `FeatureRegistry`.
pub trait ImageEffectStage: Send + Sync {
    fn id(&self) -> &'static str;
    fn display_name(&self) -> &'static str;
    /// Urutan deterministik: 100 Color Grade, 200 Optical, 300 Retro Sensor, 400 Date Stamp, 500+ Ekstensi.
    fn order(&self) -> u16;
    fn is_enabled(&self, ctx: &RenderContext<'_>) -> bool;
    fn apply(&self, frame: &mut RgbaFrame, ctx: &RenderContext<'_>) -> Result<(), CoreError>;
}

/// Eksekutor pipeline yang menjalankan semua `ImageEffectStage` aktif secara berurutan.
#[derive(Clone, Default)]
pub struct PipelineExecutor {
    stages: Vec<Arc<dyn ImageEffectStage>>,
}

impl PipelineExecutor {
    pub fn new(mut stages: Vec<Arc<dyn ImageEffectStage>>) -> Self {
        stages.sort_by_key(|stage| (stage.order(), stage.id()));
        Self { stages }
    }

    pub fn stage_ids(&self) -> Vec<&'static str> {
        self.stages.iter().map(|s| s.id()).collect()
    }

    pub fn execute(&self, frame: &mut RgbaFrame, ctx: &RenderContext<'_>) -> Result<(), CoreError> {
        for stage in &self.stages {
            if stage.is_enabled(ctx) {
                stage.apply(frame, ctx)?;
            }
        }
        Ok(())
    }
}
