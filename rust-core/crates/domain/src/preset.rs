//! Model preset kamera retro (bawaan & kustom) beserta format ekspor/impor JSON portabel.

use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::frame::ResolutionSpec;
use crate::params::{CapturePipelineConfig, DateStampConfig, EffectParams, VideoConfig};

pub const PRESET_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CameraPreset {
    pub id: String,
    pub name: String,
    pub description: String,
    pub is_builtin: bool,
    pub resolution: ResolutionSpec,
    pub effects: EffectParams,
    pub date_stamp: DateStampConfig,
    pub video: VideoConfig,
    pub created_at: String,
    pub updated_at: String,
}

impl CameraPreset {
    pub fn validate(&self) -> Result<(), CoreError> {
        if self.name.trim().is_empty() {
            return Err(CoreError::invalid_param(
                "preset.name",
                "nama preset tidak boleh kosong",
            ));
        }
        if self.name.chars().count() > 64 {
            return Err(CoreError::invalid_param(
                "preset.name",
                "nama preset maksimal 64 karakter",
            ));
        }
        self.resolution.validate()?;
        self.effects.validate()?;
        self.date_stamp.validate()?;
        self.video.validate()?;
        Ok(())
    }

    pub fn to_pipeline_config(&self) -> CapturePipelineConfig {
        CapturePipelineConfig {
            resolution: self.resolution,
            effects: self.effects.clone(),
            date_stamp: self.date_stamp.clone(),
            video: self.video,
        }
    }
}

/// Format JSON portabel untuk berbagi atau mencadangkan preset kustom antar perangkat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PortablePresetEnvelope {
    pub schema_version: u32,
    pub app: String,
    pub name: String,
    pub description: String,
    pub resolution: ResolutionSpec,
    pub effects: EffectParams,
    pub date_stamp: DateStampConfig,
    pub video: VideoConfig,
}
