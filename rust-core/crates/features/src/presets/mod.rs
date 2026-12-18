//! Katalog 6 preset kamera jadul orisinal + ekspor/impor JSON preset portabel.

use std::collections::BTreeMap;

use chrono::Utc;
use opendigicam_domain::{
    AspectRatio, CameraPreset, CoreError, DateStampConfig, EffectParams, FeatureModule,
    FeatureModuleInfo, PortablePresetEnvelope, ResizeFilter, ResolutionSpec, StampCorner,
    StampFormat, VideoConfig, PRESET_SCHEMA_VERSION,
};
use uuid::Uuid;

const SEED_TIMESTAMP: &str = "2026-01-01T00:00:00Z";

/// Menghasilkan 6 preset bawaan OpenDigiCam yang orisinal dan 100% gratis lokal.
pub fn builtin_presets() -> Vec<CameraPreset> {
    vec![
        CameraPreset {
            id: "builtin_vga_2001".to_string(),
            name: "2001 VGA 0.3MP".to_string(),
            description: "Kamera digital saku 640x480 klasik dengan warna hangat, grain halus, dan kompresi JPEG era awal 2000-an.".to_string(),
            is_builtin: true,
            resolution: ResolutionSpec {
                width: 640,
                height: 480,
                resize_filter: ResizeFilter::Bilinear,
                aspect_ratio: AspectRatio::Ratio4x3,
            },
            effects: EffectParams {
                exposure: 0.05,
                contrast: 1.08,
                saturation: 0.94,
                warmth: 0.14,
                tint: 0.02,
                grain_amount: 0.16,
                grain_size: 1.25,
                chromatic_aberration: 0.8,
                vignette: 0.24,
                bloom: 0.18,
                softness: 0.14,
                color_levels: 0,
                dither_amount: 0.0,
                ccd_smear: 0.12,
                jpeg_quality: 58,
                extra_params: BTreeMap::new(),
            },
            date_stamp: DateStampConfig {
                enabled: true,
                format: StampFormat::ShortYearYmd,
                corner: StampCorner::BottomRight,
                color_hex: "#FF8C1A".to_string(),
                scale: 1.0,
                custom_text: None,
            },
            video: VideoConfig {
                width: 640,
                height: 480,
                target_fps: 15,
                bitrate_kbps: 900,
                record_audio: true,
            },
            created_at: SEED_TIMESTAMP.to_string(),
            updated_at: SEED_TIMESTAMP.to_string(),
        },
        CameraPreset {
            id: "builtin_flip_2004".to_string(),
            name: "2004 Flip Phone".to_string(),
            description: "Sensor ponsel lipat QVGA 320x240 dengan piksel tegas (Nearest), noise agresif, dither 16-level, dan video 12 fps.".to_string(),
            is_builtin: true,
            resolution: ResolutionSpec {
                width: 320,
                height: 240,
                resize_filter: ResizeFilter::Nearest,
                aspect_ratio: AspectRatio::Ratio4x3,
            },
            effects: EffectParams {
                exposure: 0.0,
                contrast: 1.18,
                saturation: 0.88,
                warmth: -0.06,
                tint: 0.08,
                grain_amount: 0.32,
                grain_size: 1.0,
                chromatic_aberration: 1.8,
                vignette: 0.34,
                bloom: 0.22,
                softness: 0.0,
                color_levels: 16,
                dither_amount: 0.55,
                ccd_smear: 0.2,
                jpeg_quality: 35,
                extra_params: BTreeMap::new(),
            },
            date_stamp: DateStampConfig {
                enabled: true,
                format: StampFormat::DotYmd,
                corner: StampCorner::BottomRight,
                color_hex: "#FFB347".to_string(),
                scale: 1.0,
                custom_text: None,
            },
            video: VideoConfig {
                width: 320,
                height: 240,
                target_fps: 12,
                bitrate_kbps: 450,
                record_audio: true,
            },
            created_at: SEED_TIMESTAMP.to_string(),
            updated_at: SEED_TIMESTAMP.to_string(),
        },
        CameraPreset {
            id: "builtin_ccd_cyber".to_string(),
            name: "CCD Cyber 1.3MP".to_string(),
            description: "Karakter kamera CCD 1.3 MP tajam bernuansa sejuk cyan-magenta dengan bloom cerah dan CCD vertical smear.".to_string(),
            is_builtin: true,
            resolution: ResolutionSpec {
                width: 1280,
                height: 960,
                resize_filter: ResizeFilter::Bilinear,
                aspect_ratio: AspectRatio::Ratio4x3,
            },
            effects: EffectParams {
                exposure: 0.1,
                contrast: 1.22,
                saturation: 1.18,
                warmth: -0.22,
                tint: 0.14,
                grain_amount: 0.12,
                grain_size: 1.5,
                chromatic_aberration: 1.2,
                vignette: 0.18,
                bloom: 0.38,
                softness: -0.25,
                color_levels: 0,
                dither_amount: 0.0,
                ccd_smear: 0.42,
                jpeg_quality: 76,
                extra_params: BTreeMap::new(),
            },
            date_stamp: DateStampConfig {
                enabled: true,
                format: StampFormat::FullDmyTime,
                corner: StampCorner::BottomRight,
                color_hex: "#72F2EB".to_string(),
                scale: 0.9,
                custom_text: None,
            },
            video: VideoConfig {
                width: 640,
                height: 480,
                target_fps: 24,
                bitrate_kbps: 1800,
                record_audio: true,
            },
            created_at: SEED_TIMESTAMP.to_string(),
            updated_at: SEED_TIMESTAMP.to_string(),
        },
        CameraPreset {
            id: "builtin_toycam_warm".to_string(),
            name: "ToyCam Warm 1:1".to_string(),
            description: "Kamera mainan format persegi 1:1 dengan lensa lembut, vignette dalam, dan rona keemasan nostalgia.".to_string(),
            is_builtin: true,
            resolution: ResolutionSpec {
                width: 640,
                height: 640,
                resize_filter: ResizeFilter::Bilinear,
                aspect_ratio: AspectRatio::Ratio1x1,
            },
            effects: EffectParams {
                exposure: 0.08,
                contrast: 1.14,
                saturation: 1.26,
                warmth: 0.34,
                tint: -0.05,
                grain_amount: 0.24,
                grain_size: 1.5,
                chromatic_aberration: 2.2,
                vignette: 0.56,
                bloom: 0.32,
                softness: 0.35,
                color_levels: 0,
                dither_amount: 0.0,
                ccd_smear: 0.0,
                jpeg_quality: 64,
                extra_params: BTreeMap::new(),
            },
            date_stamp: DateStampConfig {
                enabled: true,
                format: StampFormat::ShortYearYmd,
                corner: StampCorner::BottomLeft,
                color_hex: "#FFD166".to_string(),
                scale: 1.0,
                custom_text: None,
            },
            video: VideoConfig {
                width: 480,
                height: 480,
                target_fps: 15,
                bitrate_kbps: 1000,
                record_audio: true,
            },
            created_at: SEED_TIMESTAMP.to_string(),
            updated_at: SEED_TIMESTAMP.to_string(),
        },
        CameraPreset {
            id: "builtin_pocket_mono".to_string(),
            name: "Pocket Mono Dither".to_string(),
            description: "Estetika kamera konsol genggam monokrom 4-level Bayer dither beresolusi 320x240 dengan stempel hijau fosfor.".to_string(),
            is_builtin: true,
            resolution: ResolutionSpec {
                width: 320,
                height: 240,
                resize_filter: ResizeFilter::Nearest,
                aspect_ratio: AspectRatio::Ratio4x3,
            },
            effects: EffectParams {
                exposure: 0.05,
                contrast: 1.42,
                saturation: 0.0,
                warmth: 0.0,
                tint: -0.18,
                grain_amount: 0.15,
                grain_size: 1.0,
                chromatic_aberration: 0.0,
                vignette: 0.28,
                bloom: 0.0,
                softness: -0.2,
                color_levels: 4,
                dither_amount: 0.9,
                ccd_smear: 0.0,
                jpeg_quality: 75,
                extra_params: BTreeMap::new(),
            },
            date_stamp: DateStampConfig {
                enabled: true,
                format: StampFormat::IsoDate,
                corner: StampCorner::BottomRight,
                color_hex: "#7CFF6B".to_string(),
                scale: 1.0,
                custom_text: None,
            },
            video: VideoConfig {
                width: 320,
                height: 240,
                target_fps: 10,
                bitrate_kbps: 400,
                record_audio: true,
            },
            created_at: SEED_TIMESTAMP.to_string(),
            updated_at: SEED_TIMESTAMP.to_string(),
        },
        CameraPreset {
            id: "builtin_y2k_night".to_string(),
            name: "Y2K Night Flash".to_string(),
            description: "Tampilan kamera flash malam tahun 2000: kontras tegas, ISO grain kasar, halation kuat, dan stempel merah LED.".to_string(),
            is_builtin: true,
            resolution: ResolutionSpec {
                width: 800,
                height: 600,
                resize_filter: ResizeFilter::Bilinear,
                aspect_ratio: AspectRatio::Ratio4x3,
            },
            effects: EffectParams {
                exposure: 0.22,
                contrast: 1.3,
                saturation: 1.08,
                warmth: -0.1,
                tint: 0.06,
                grain_amount: 0.42,
                grain_size: 1.75,
                chromatic_aberration: 1.4,
                vignette: 0.44,
                bloom: 0.52,
                softness: 0.12,
                color_levels: 0,
                dither_amount: 0.0,
                ccd_smear: 0.35,
                jpeg_quality: 52,
                extra_params: BTreeMap::new(),
            },
            date_stamp: DateStampConfig {
                enabled: true,
                format: StampFormat::ShortYearYmd,
                corner: StampCorner::BottomRight,
                color_hex: "#FF3B30".to_string(),
                scale: 1.1,
                custom_text: None,
            },
            video: VideoConfig {
                width: 640,
                height: 480,
                target_fps: 15,
                bitrate_kbps: 1100,
                record_audio: true,
            },
            created_at: SEED_TIMESTAMP.to_string(),
            updated_at: SEED_TIMESTAMP.to_string(),
        },
    ]
}

/// Mengekspor preset menjadi JSON portabel yang rapi untuk dibagikan atau dicadangkan.
pub fn export_preset_json(preset: &CameraPreset) -> Result<String, CoreError> {
    preset.validate()?;
    let envelope = PortablePresetEnvelope {
        schema_version: PRESET_SCHEMA_VERSION,
        app: "OpenDigiCam".to_string(),
        name: preset.name.clone(),
        description: preset.description.clone(),
        resolution: preset.resolution,
        effects: preset.effects.clone(),
        date_stamp: preset.date_stamp.clone(),
        video: preset.video,
    };
    serde_json::to_string_pretty(&envelope).map_err(|err| CoreError::Serialization {
        reason: format!("gagal ekspor preset ke JSON: {err}"),
    })
}

/// Mengimpor preset dari JSON portabel, memvalidasi semua field, dan menetapkan ID baru sebagai preset kustom.
pub fn import_preset_json(json: &str) -> Result<CameraPreset, CoreError> {
    let envelope: PortablePresetEnvelope =
        serde_json::from_str(json).map_err(|err| CoreError::Serialization {
            reason: format!("JSON preset tidak valid: {err}"),
        })?;
    if envelope.schema_version != PRESET_SCHEMA_VERSION {
        return Err(CoreError::invalid_param(
            "schema_version",
            format!(
                "versi skema preset {} tidak didukung (didukung: {PRESET_SCHEMA_VERSION})",
                envelope.schema_version
            ),
        ));
    }

    let now = Utc::now().to_rfc3339();
    let preset = CameraPreset {
        id: format!("custom_{}", Uuid::new_v4()),
        name: envelope.name,
        description: envelope.description,
        is_builtin: false,
        resolution: envelope.resolution,
        effects: envelope.effects,
        date_stamp: envelope.date_stamp,
        video: envelope.video,
        created_at: now.clone(),
        updated_at: now,
    };
    preset.validate()?;
    Ok(preset)
}

pub struct PresetsModule;

impl FeatureModule for PresetsModule {
    fn info(&self) -> FeatureModuleInfo {
        FeatureModuleInfo {
            id: "presets".to_string(),
            display_name: "Vintage Camera Presets".to_string(),
            version: opendigicam_domain::CORE_VERSION.to_string(),
            category: "presets".to_string(),
            enabled: true,
            params: Vec::new(),
        }
    }
}
