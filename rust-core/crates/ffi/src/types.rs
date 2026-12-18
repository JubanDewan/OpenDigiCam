//! Definisi tipe data UniFFI (`Record`, `Enum`, `Error`) dan konversi lossless ke/dari `opendigicam-domain`.

use std::collections::BTreeMap;

use opendigicam_domain::{
    AppSettings, AspectRatio, CameraFacing, CameraPreset, CaptureHistoryEntry,
    CapturePipelineConfig, CoreError, CustomResolutionOption, DateStampConfig, EffectParams,
    ExtensionStateRecord, FeatureModuleInfo, FlashMode, GridMode, MediaKind, ParamSpec,
    ResizeFilter, ResolutionSpec, StampCorner, StampFormat, VideoConfig,
};

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum CoreFfiError {
    #[error("Parameter tidak valid: {detail}")]
    InvalidParameter { detail: String },
    #[error("Frame tidak valid: {detail}")]
    InvalidFrame { detail: String },
    #[error("Kesalahan codec gambar: {detail}")]
    ImageCodec { detail: String },
    #[error("Kesalahan database lokal: {detail}")]
    Storage { detail: String },
    #[error("Data tidak ditemukan: {detail}")]
    NotFound { detail: String },
    #[error("Preset bawaan tidak dapat dihapus: {detail}")]
    ReadOnlyPreset { detail: String },
    #[error("Sesi video tidak ditemukan: {detail}")]
    SessionNotFound { detail: String },
    #[error("Kesalahan serialisasi: {detail}")]
    Serialization { detail: String },
    #[error("Kesalahan internal native: {detail}")]
    InternalPanic { detail: String },
}

impl From<CoreError> for CoreFfiError {
    fn from(err: CoreError) -> Self {
        match err {
            CoreError::InvalidParameter { .. } => Self::InvalidParameter {
                detail: err.to_string(),
            },
            CoreError::InvalidFrame { .. } => Self::InvalidFrame {
                detail: err.to_string(),
            },
            CoreError::ImageCodec { .. } => Self::ImageCodec {
                detail: err.to_string(),
            },
            CoreError::Storage { .. } => Self::Storage {
                detail: err.to_string(),
            },
            CoreError::NotFound { .. } => Self::NotFound {
                detail: err.to_string(),
            },
            CoreError::ReadOnlyPreset { .. } => Self::ReadOnlyPreset {
                detail: err.to_string(),
            },
            CoreError::SessionNotFound { .. } => Self::SessionNotFound {
                detail: err.to_string(),
            },
            CoreError::Serialization { .. } => Self::Serialization {
                detail: err.to_string(),
            },
            CoreError::InternalPanic { .. } => Self::InternalPanic {
                detail: err.to_string(),
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FfiAspectRatio {
    FourThree,
    Square,
    SixteenNine,
}

impl From<FfiAspectRatio> for AspectRatio {
    fn from(v: FfiAspectRatio) -> Self {
        match v {
            FfiAspectRatio::FourThree => Self::Ratio4x3,
            FfiAspectRatio::Square => Self::Ratio1x1,
            FfiAspectRatio::SixteenNine => Self::Ratio16x9,
        }
    }
}

impl From<AspectRatio> for FfiAspectRatio {
    fn from(v: AspectRatio) -> Self {
        match v {
            AspectRatio::Ratio4x3 => Self::FourThree,
            AspectRatio::Ratio1x1 => Self::Square,
            AspectRatio::Ratio16x9 => Self::SixteenNine,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FfiResizeFilter {
    Nearest,
    Bilinear,
    Lanczos,
}

impl From<FfiResizeFilter> for ResizeFilter {
    fn from(v: FfiResizeFilter) -> Self {
        match v {
            FfiResizeFilter::Nearest => Self::Nearest,
            FfiResizeFilter::Bilinear => Self::Bilinear,
            FfiResizeFilter::Lanczos => Self::Lanczos,
        }
    }
}

impl From<ResizeFilter> for FfiResizeFilter {
    fn from(v: ResizeFilter) -> Self {
        match v {
            ResizeFilter::Nearest => Self::Nearest,
            ResizeFilter::Bilinear => Self::Bilinear,
            ResizeFilter::Lanczos => Self::Lanczos,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FfiStampCorner {
    BottomRight,
    BottomLeft,
    TopRight,
    TopLeft,
}

impl From<FfiStampCorner> for StampCorner {
    fn from(v: FfiStampCorner) -> Self {
        match v {
            FfiStampCorner::BottomRight => Self::BottomRight,
            FfiStampCorner::BottomLeft => Self::BottomLeft,
            FfiStampCorner::TopRight => Self::TopRight,
            FfiStampCorner::TopLeft => Self::TopLeft,
        }
    }
}

impl From<StampCorner> for FfiStampCorner {
    fn from(v: StampCorner) -> Self {
        match v {
            StampCorner::BottomRight => Self::BottomRight,
            StampCorner::BottomLeft => Self::BottomLeft,
            StampCorner::TopRight => Self::TopRight,
            StampCorner::TopLeft => Self::TopLeft,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FfiStampFormat {
    ShortYearYmd,
    DotYmd,
    FullDmyTime,
    IsoDate,
}

impl From<FfiStampFormat> for StampFormat {
    fn from(v: FfiStampFormat) -> Self {
        match v {
            FfiStampFormat::ShortYearYmd => Self::ShortYearYmd,
            FfiStampFormat::DotYmd => Self::DotYmd,
            FfiStampFormat::FullDmyTime => Self::FullDmyTime,
            FfiStampFormat::IsoDate => Self::IsoDate,
        }
    }
}

impl From<StampFormat> for FfiStampFormat {
    fn from(v: StampFormat) -> Self {
        match v {
            StampFormat::ShortYearYmd => Self::ShortYearYmd,
            StampFormat::DotYmd => Self::DotYmd,
            StampFormat::FullDmyTime => Self::FullDmyTime,
            StampFormat::IsoDate => Self::IsoDate,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FfiCameraFacing {
    Back,
    Front,
}

impl From<FfiCameraFacing> for CameraFacing {
    fn from(v: FfiCameraFacing) -> Self {
        match v {
            FfiCameraFacing::Back => Self::Back,
            FfiCameraFacing::Front => Self::Front,
        }
    }
}

impl From<CameraFacing> for FfiCameraFacing {
    fn from(v: CameraFacing) -> Self {
        match v {
            CameraFacing::Back => Self::Back,
            CameraFacing::Front => Self::Front,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FfiFlashMode {
    Off,
    On,
    Auto,
    Torch,
}

impl From<FfiFlashMode> for FlashMode {
    fn from(v: FfiFlashMode) -> Self {
        match v {
            FfiFlashMode::Off => Self::Off,
            FfiFlashMode::On => Self::On,
            FfiFlashMode::Auto => Self::Auto,
            FfiFlashMode::Torch => Self::Torch,
        }
    }
}

impl From<FlashMode> for FfiFlashMode {
    fn from(v: FlashMode) -> Self {
        match v {
            FlashMode::Off => Self::Off,
            FlashMode::On => Self::On,
            FlashMode::Auto => Self::Auto,
            FlashMode::Torch => Self::Torch,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FfiGridMode {
    Off,
    RuleOfThirds,
    GoldenRatio,
}

impl From<FfiGridMode> for GridMode {
    fn from(v: FfiGridMode) -> Self {
        match v {
            FfiGridMode::Off => Self::Off,
            FfiGridMode::RuleOfThirds => Self::RuleOfThirds,
            FfiGridMode::GoldenRatio => Self::GoldenRatio,
        }
    }
}

impl From<GridMode> for FfiGridMode {
    fn from(v: GridMode) -> Self {
        match v {
            GridMode::Off => Self::Off,
            GridMode::RuleOfThirds => Self::RuleOfThirds,
            GridMode::GoldenRatio => Self::GoldenRatio,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FfiMediaKind {
    Photo,
    Video,
    GalleryEdit,
}

impl From<FfiMediaKind> for MediaKind {
    fn from(v: FfiMediaKind) -> Self {
        match v {
            FfiMediaKind::Photo => Self::Photo,
            FfiMediaKind::Video => Self::Video,
            FfiMediaKind::GalleryEdit => Self::GalleryEdit,
        }
    }
}

impl From<MediaKind> for FfiMediaKind {
    fn from(v: MediaKind) -> Self {
        match v {
            MediaKind::Photo => Self::Photo,
            MediaKind::Video => Self::Video,
            MediaKind::GalleryEdit => Self::GalleryEdit,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiResolutionSpec {
    pub width: u32,
    pub height: u32,
    pub resize_filter: FfiResizeFilter,
    pub aspect_ratio: FfiAspectRatio,
}

impl From<FfiResolutionSpec> for ResolutionSpec {
    fn from(v: FfiResolutionSpec) -> Self {
        Self {
            width: v.width,
            height: v.height,
            resize_filter: v.resize_filter.into(),
            aspect_ratio: v.aspect_ratio.into(),
        }
    }
}

impl From<ResolutionSpec> for FfiResolutionSpec {
    fn from(v: ResolutionSpec) -> Self {
        Self {
            width: v.width,
            height: v.height,
            resize_filter: v.resize_filter.into(),
            aspect_ratio: v.aspect_ratio.into(),
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiEffectParams {
    pub exposure: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub warmth: f32,
    pub tint: f32,
    pub grain_amount: f32,
    pub grain_size: f32,
    pub chromatic_aberration: f32,
    pub vignette: f32,
    pub bloom: f32,
    pub softness: f32,
    pub color_levels: u8,
    pub dither_amount: f32,
    pub ccd_smear: f32,
    pub jpeg_quality: u8,
    pub extra_params_json: String,
}

impl TryFrom<FfiEffectParams> for EffectParams {
    type Error = CoreFfiError;

    fn try_from(v: FfiEffectParams) -> Result<Self, Self::Error> {
        let extra_params: BTreeMap<String, f32> = if v.extra_params_json.trim().is_empty() {
            BTreeMap::new()
        } else {
            serde_json::from_str(&v.extra_params_json).map_err(|err| {
                CoreFfiError::Serialization {
                    detail: format!("extra_params_json tidak valid: {err}"),
                }
            })?
        };
        Ok(Self {
            exposure: v.exposure,
            contrast: v.contrast,
            saturation: v.saturation,
            warmth: v.warmth,
            tint: v.tint,
            grain_amount: v.grain_amount,
            grain_size: v.grain_size,
            chromatic_aberration: v.chromatic_aberration,
            vignette: v.vignette,
            bloom: v.bloom,
            softness: v.softness,
            color_levels: v.color_levels,
            dither_amount: v.dither_amount,
            ccd_smear: v.ccd_smear,
            jpeg_quality: v.jpeg_quality,
            extra_params,
        })
    }
}

impl From<EffectParams> for FfiEffectParams {
    fn from(v: EffectParams) -> Self {
        let extra_params_json =
            serde_json::to_string(&v.extra_params).unwrap_or_else(|_| "{}".to_string());
        Self {
            exposure: v.exposure,
            contrast: v.contrast,
            saturation: v.saturation,
            warmth: v.warmth,
            tint: v.tint,
            grain_amount: v.grain_amount,
            grain_size: v.grain_size,
            chromatic_aberration: v.chromatic_aberration,
            vignette: v.vignette,
            bloom: v.bloom,
            softness: v.softness,
            color_levels: v.color_levels,
            dither_amount: v.dither_amount,
            ccd_smear: v.ccd_smear,
            jpeg_quality: v.jpeg_quality,
            extra_params_json,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiDateStampConfig {
    pub enabled: bool,
    pub format: FfiStampFormat,
    pub corner: FfiStampCorner,
    pub color_hex: String,
    pub scale: f32,
    pub custom_text: Option<String>,
}

impl From<FfiDateStampConfig> for DateStampConfig {
    fn from(v: FfiDateStampConfig) -> Self {
        Self {
            enabled: v.enabled,
            format: v.format.into(),
            corner: v.corner.into(),
            color_hex: v.color_hex,
            scale: v.scale,
            custom_text: v.custom_text,
        }
    }
}

impl From<DateStampConfig> for FfiDateStampConfig {
    fn from(v: DateStampConfig) -> Self {
        Self {
            enabled: v.enabled,
            format: v.format.into(),
            corner: v.corner.into(),
            color_hex: v.color_hex,
            scale: v.scale,
            custom_text: v.custom_text,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiVideoConfig {
    pub width: u32,
    pub height: u32,
    pub target_fps: u32,
    pub bitrate_kbps: u32,
    pub record_audio: bool,
}

impl From<FfiVideoConfig> for VideoConfig {
    fn from(v: FfiVideoConfig) -> Self {
        Self {
            width: v.width,
            height: v.height,
            target_fps: v.target_fps,
            bitrate_kbps: v.bitrate_kbps,
            record_audio: v.record_audio,
        }
    }
}

impl From<VideoConfig> for FfiVideoConfig {
    fn from(v: VideoConfig) -> Self {
        Self {
            width: v.width,
            height: v.height,
            target_fps: v.target_fps,
            bitrate_kbps: v.bitrate_kbps,
            record_audio: v.record_audio,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiCapturePipelineConfig {
    pub resolution: FfiResolutionSpec,
    pub effects: FfiEffectParams,
    pub date_stamp: FfiDateStampConfig,
    pub video: FfiVideoConfig,
}

impl TryFrom<FfiCapturePipelineConfig> for CapturePipelineConfig {
    type Error = CoreFfiError;

    fn try_from(v: FfiCapturePipelineConfig) -> Result<Self, Self::Error> {
        Ok(Self {
            resolution: v.resolution.into(),
            effects: v.effects.try_into()?,
            date_stamp: v.date_stamp.into(),
            video: v.video.into(),
        })
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiCameraPreset {
    pub id: String,
    pub name: String,
    pub description: String,
    pub is_builtin: bool,
    pub resolution: FfiResolutionSpec,
    pub effects: FfiEffectParams,
    pub date_stamp: FfiDateStampConfig,
    pub video: FfiVideoConfig,
    pub created_at: String,
    pub updated_at: String,
}

impl TryFrom<FfiCameraPreset> for CameraPreset {
    type Error = CoreFfiError;

    fn try_from(v: FfiCameraPreset) -> Result<Self, Self::Error> {
        Ok(Self {
            id: v.id,
            name: v.name,
            description: v.description,
            is_builtin: v.is_builtin,
            resolution: v.resolution.into(),
            effects: v.effects.try_into()?,
            date_stamp: v.date_stamp.into(),
            video: v.video.into(),
            created_at: v.created_at,
            updated_at: v.updated_at,
        })
    }
}

impl From<CameraPreset> for FfiCameraPreset {
    fn from(v: CameraPreset) -> Self {
        Self {
            id: v.id,
            name: v.name,
            description: v.description,
            is_builtin: v.is_builtin,
            resolution: v.resolution.into(),
            effects: v.effects.into(),
            date_stamp: v.date_stamp.into(),
            video: v.video.into(),
            created_at: v.created_at,
            updated_at: v.updated_at,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiCustomResolutionOption {
    pub label: String,
    pub width: u32,
    pub height: u32,
}

impl From<FfiCustomResolutionOption> for CustomResolutionOption {
    fn from(v: FfiCustomResolutionOption) -> Self {
        Self {
            label: v.label,
            width: v.width,
            height: v.height,
        }
    }
}

impl From<CustomResolutionOption> for FfiCustomResolutionOption {
    fn from(v: CustomResolutionOption) -> Self {
        Self {
            label: v.label,
            width: v.width,
            height: v.height,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiAppSettings {
    pub active_preset_id: String,
    pub camera_facing: FfiCameraFacing,
    pub flash_mode: FfiFlashMode,
    pub timer_seconds: u8,
    pub grid_mode: FfiGridMode,
    pub shutter_sound_enabled: bool,
    pub custom_resolutions: Vec<FfiCustomResolutionOption>,
}

impl From<FfiAppSettings> for AppSettings {
    fn from(v: FfiAppSettings) -> Self {
        Self {
            active_preset_id: v.active_preset_id,
            camera_facing: v.camera_facing.into(),
            flash_mode: v.flash_mode.into(),
            timer_seconds: v.timer_seconds,
            grid_mode: v.grid_mode.into(),
            shutter_sound_enabled: v.shutter_sound_enabled,
            custom_resolutions: v.custom_resolutions.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<AppSettings> for FfiAppSettings {
    fn from(v: AppSettings) -> Self {
        Self {
            active_preset_id: v.active_preset_id,
            camera_facing: v.camera_facing.into(),
            flash_mode: v.flash_mode.into(),
            timer_seconds: v.timer_seconds,
            grid_mode: v.grid_mode.into(),
            shutter_sound_enabled: v.shutter_sound_enabled,
            custom_resolutions: v.custom_resolutions.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiCaptureHistoryEntry {
    pub id: String,
    pub media_kind: FfiMediaKind,
    pub media_uri: String,
    pub file_name: String,
    pub preset_id: Option<String>,
    pub preset_name: String,
    pub width: u32,
    pub height: u32,
    pub duration_ms: Option<u64>,
    pub file_size_bytes: u64,
    pub created_at: String,
}

impl From<FfiCaptureHistoryEntry> for CaptureHistoryEntry {
    fn from(v: FfiCaptureHistoryEntry) -> Self {
        Self {
            id: v.id,
            media_kind: v.media_kind.into(),
            media_uri: v.media_uri,
            file_name: v.file_name,
            preset_id: v.preset_id,
            preset_name: v.preset_name,
            width: v.width,
            height: v.height,
            duration_ms: v.duration_ms,
            file_size_bytes: v.file_size_bytes,
            created_at: v.created_at,
        }
    }
}

impl From<CaptureHistoryEntry> for FfiCaptureHistoryEntry {
    fn from(v: CaptureHistoryEntry) -> Self {
        Self {
            id: v.id,
            media_kind: v.media_kind.into(),
            media_uri: v.media_uri,
            file_name: v.file_name,
            preset_id: v.preset_id,
            preset_name: v.preset_name,
            width: v.width,
            height: v.height,
            duration_ms: v.duration_ms,
            file_size_bytes: v.file_size_bytes,
            created_at: v.created_at,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiParamSpec {
    pub key: String,
    pub label: String,
    pub group: String,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub default_value: f32,
}

impl From<ParamSpec> for FfiParamSpec {
    fn from(v: ParamSpec) -> Self {
        Self {
            key: v.key,
            label: v.label,
            group: v.group,
            min: v.min,
            max: v.max,
            step: v.step,
            default_value: v.default_value,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiFeatureModuleInfo {
    pub id: String,
    pub display_name: String,
    pub version: String,
    pub category: String,
    pub enabled: bool,
    pub params: Vec<FfiParamSpec>,
}

impl From<FeatureModuleInfo> for FfiFeatureModuleInfo {
    fn from(v: FeatureModuleInfo) -> Self {
        Self {
            id: v.id,
            display_name: v.display_name,
            version: v.version,
            category: v.category,
            enabled: v.enabled,
            params: v.params.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiExtensionStateRecord {
    pub module_id: String,
    pub enabled: bool,
    pub config_json: String,
    pub updated_at: String,
}

impl From<ExtensionStateRecord> for FfiExtensionStateRecord {
    fn from(v: ExtensionStateRecord) -> Self {
        Self {
            module_id: v.module_id,
            enabled: v.enabled,
            config_json: v.config_json,
            updated_at: v.updated_at,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct CoreHealthReport {
    pub core_version: String,
    pub sqlite_version: String,
    pub compiled_features: Vec<String>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiProcessedFrame {
    pub rgba_bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiEncodedPhoto {
    pub jpeg_bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub suggested_file_name: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiVideoFrameResult {
    pub should_encode: bool,
    pub presentation_time_us: i64,
    pub frame: Option<FfiProcessedFrame>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiVideoSessionSummary {
    pub session_id: String,
    pub frames_received: u64,
    pub frames_encoded: u64,
    pub duration_ms: u64,
    pub width: u32,
    pub height: u32,
    pub target_fps: u32,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiLut3DStatus {
    pub has_lut: bool,
    pub enabled: bool,
    pub title: String,
    pub grid_size: u32,
    pub strength: f32,
}

impl From<opendigicam_features::Lut3DStatus> for FfiLut3DStatus {
    fn from(v: opendigicam_features::Lut3DStatus) -> Self {
        Self {
            has_lut: v.has_lut,
            enabled: v.enabled,
            title: v.title,
            grid_size: v.grid_size,
            strength: v.strength,
        }
    }
}
