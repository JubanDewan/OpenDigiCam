//! Struktur parameter efek retro, stempel tanggal, konfigurasi video, pengaturan, dan riwayat.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::frame::ResolutionSpec;

/// Seluruh parameter slider efek visual retro yang diproses di Rust Core.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EffectParams {
    /// Gain eksposur dalam stop (-2.0 ..= 2.0).
    pub exposure: f32,
    /// Pengali kontras terhadap titik tengah 0.5 (0.2 ..= 2.0).
    pub contrast: f32,
    /// Saturasi warna (0.0 = monokrom, 1.0 = normal, 2.0 = jenuh).
    pub saturation: f32,
    /// Keseimbangan hangat/dingin (-1.0 dingin ..= 1.0 hangat).
    pub warmth: f32,
    /// Keseimbangan tint (-1.0 hijau ..= 1.0 magenta).
    pub tint: f32,
    /// Intensitas grain/noise ISO retro (0.0 ..= 1.0).
    pub grain_amount: f32,
    /// Skala blok piksel grain (1.0 ..= 4.0).
    pub grain_size: f32,
    /// Pergeseran kanal R/B chromatic aberration dalam piksel (0.0 ..= 8.0).
    pub chromatic_aberration: f32,
    /// Kekuatan vignette di sudut (0.0 ..= 1.0).
    pub vignette: f32,
    /// Intensitas bloom/halation pada area terang (0.0 ..= 1.0).
    pub bloom: f32,
    /// Negatif = sharpen (-1.0 .. 0.0), Positif = soft blur lensa (0.0 .. 1.0).
    pub softness: f32,
    /// Kuantisasi warna per kanal: 0 = mati, 2..=64 = jumlah tingkat warna per kanal.
    pub color_levels: u8,
    /// Kekuatan ordered Bayer 4x4 dithering saat kuantisasi aktif (0.0 ..= 1.0).
    pub dither_amount: f32,
    /// Efek garis terang vertikal khas sensor CCD lawas (0.0 ..= 1.0).
    pub ccd_smear: f32,
    /// Kualitas kompresi JPEG akhir (10 ..= 100); nilai rendah memunculkan artefak blok retro.
    pub jpeg_quality: u8,
    /// Peta parameter tambahan untuk modul ekstensi masa depan (Tahap 6).
    #[serde(default)]
    pub extra_params: BTreeMap<String, f32>,
}

impl Default for EffectParams {
    fn default() -> Self {
        Self {
            exposure: 0.0,
            contrast: 1.05,
            saturation: 1.0,
            warmth: 0.08,
            tint: 0.0,
            grain_amount: 0.14,
            grain_size: 1.2,
            chromatic_aberration: 0.6,
            vignette: 0.22,
            bloom: 0.15,
            softness: 0.1,
            color_levels: 0,
            dither_amount: 0.0,
            ccd_smear: 0.0,
            jpeg_quality: 72,
            extra_params: BTreeMap::new(),
        }
    }
}

impl EffectParams {
    pub fn validate(&self) -> Result<(), CoreError> {
        check_range("effects.exposure", self.exposure, -2.0, 2.0)?;
        check_range("effects.contrast", self.contrast, 0.2, 2.0)?;
        check_range("effects.saturation", self.saturation, 0.0, 2.0)?;
        check_range("effects.warmth", self.warmth, -1.0, 1.0)?;
        check_range("effects.tint", self.tint, -1.0, 1.0)?;
        check_range("effects.grain_amount", self.grain_amount, 0.0, 1.0)?;
        check_range("effects.grain_size", self.grain_size, 1.0, 4.0)?;
        check_range(
            "effects.chromatic_aberration",
            self.chromatic_aberration,
            0.0,
            8.0,
        )?;
        check_range("effects.vignette", self.vignette, 0.0, 1.0)?;
        check_range("effects.bloom", self.bloom, 0.0, 1.0)?;
        check_range("effects.softness", self.softness, -1.0, 1.0)?;
        if self.color_levels != 0 && !(2..=64).contains(&self.color_levels) {
            return Err(CoreError::invalid_param(
                "effects.color_levels",
                format!(
                    "harus 0 (nonaktif) atau antara 2..=64, diterima {}",
                    self.color_levels
                ),
            ));
        }
        check_range("effects.dither_amount", self.dither_amount, 0.0, 1.0)?;
        check_range("effects.ccd_smear", self.ccd_smear, 0.0, 1.0)?;
        if !(10..=100).contains(&self.jpeg_quality) {
            return Err(CoreError::invalid_param(
                "effects.jpeg_quality",
                format!("harus antara 10..=100, diterima {}", self.jpeg_quality),
            ));
        }
        for (k, v) in &self.extra_params {
            if !v.is_finite() {
                return Err(CoreError::invalid_param(
                    format!("effects.extra_params.{k}"),
                    "nilai harus bilangan riil terbatas (finite)",
                ));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum StampCorner {
    #[default]
    BottomRight,
    BottomLeft,
    TopRight,
    TopLeft,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum StampFormat {
    /// Contoh: `'03 12 13`
    #[default]
    ShortYearYmd,
    /// Contoh: `2003.12.13`
    DotYmd,
    /// Contoh: `13/12/2003 20:44`
    FullDmyTime,
    /// Contoh: `2003-12-13`
    IsoDate,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DateStampConfig {
    pub enabled: bool,
    pub format: StampFormat,
    pub corner: StampCorner,
    /// Warna RGB hex, mis. `"#FF8C1A"`.
    pub color_hex: String,
    /// Pengali ukuran glyph (0.5 ..= 2.5).
    pub scale: f32,
    /// Teks kustom opsional yang menggantikan tanggal otomatis.
    pub custom_text: Option<String>,
}

impl Default for DateStampConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            format: StampFormat::ShortYearYmd,
            corner: StampCorner::BottomRight,
            color_hex: "#FF8C1A".to_string(),
            scale: 1.0,
            custom_text: None,
        }
    }
}

impl DateStampConfig {
    pub fn validate(&self) -> Result<(), CoreError> {
        check_range("date_stamp.scale", self.scale, 0.5, 2.5)?;
        self.parse_color_rgb()?;
        if let Some(ref text) = self.custom_text {
            if text.chars().count() > 32 {
                return Err(CoreError::invalid_param(
                    "date_stamp.custom_text",
                    "panjang teks kustom maksimal 32 karakter",
                ));
            }
        }
        Ok(())
    }

    pub fn parse_color_rgb(&self) -> Result<[u8; 3], CoreError> {
        let hex = self.color_hex.trim().trim_start_matches('#');
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(CoreError::invalid_param(
                "date_stamp.color_hex",
                format!(
                    "format warna harus #RRGGBB, diterima '{}'",
                    self.color_hex
                ),
            ));
        }
        let r = u8::from_str_radix(&hex[0..2], 16)
            .map_err(|_| CoreError::invalid_param("date_stamp.color_hex", "kanal R tidak valid"))?;
        let g = u8::from_str_radix(&hex[2..4], 16)
            .map_err(|_| CoreError::invalid_param("date_stamp.color_hex", "kanal G tidak valid"))?;
        let b = u8::from_str_radix(&hex[4..6], 16)
            .map_err(|_| CoreError::invalid_param("date_stamp.color_hex", "kanal B tidak valid"))?;
        Ok([r, g, b])
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoConfig {
    pub width: u32,
    pub height: u32,
    /// Target frame rate retro (mis. 8, 12, 15, 24, 30 fps).
    pub target_fps: u32,
    /// Target bitrate video dalam kbps (200 ..= 12000).
    pub bitrate_kbps: u32,
    pub record_audio: bool,
}

impl Default for VideoConfig {
    fn default() -> Self {
        Self {
            width: 640,
            height: 480,
            target_fps: 15,
            bitrate_kbps: 1200,
            record_audio: true,
        }
    }
}

impl VideoConfig {
    pub fn validate(&self) -> Result<(), CoreError> {
        if !(128..=1920).contains(&self.width) || self.width % 2 != 0 {
            return Err(CoreError::invalid_param(
                "video.width",
                format!(
                    "harus bilangan genap antara 128..=1920, diterima {}",
                    self.width
                ),
            ));
        }
        if !(128..=1920).contains(&self.height) || self.height % 2 != 0 {
            return Err(CoreError::invalid_param(
                "video.height",
                format!(
                    "harus bilangan genap antara 128..=1920, diterima {}",
                    self.height
                ),
            ));
        }
        if !(4..=60).contains(&self.target_fps) {
            return Err(CoreError::invalid_param(
                "video.target_fps",
                format!("harus antara 4..=60 fps, diterima {}", self.target_fps),
            ));
        }
        if !(200..=12_000).contains(&self.bitrate_kbps) {
            return Err(CoreError::invalid_param(
                "video.bitrate_kbps",
                format!(
                    "harus antara 200..=12000 kbps, diterima {}",
                    self.bitrate_kbps
                ),
            ));
        }
        Ok(())
    }
}

/// Konfigurasi lengkap untuk satu kali render preview, foto, edit galeri, atau sesi video.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct CapturePipelineConfig {
    pub resolution: ResolutionSpec,
    pub effects: EffectParams,
    pub date_stamp: DateStampConfig,
    pub video: VideoConfig,
}

impl CapturePipelineConfig {
    pub fn validate(&self) -> Result<(), CoreError> {
        self.resolution.validate()?;
        self.effects.validate()?;
        self.date_stamp.validate()?;
        self.video.validate()?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CameraFacing {
    #[default]
    Back,
    Front,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FlashMode {
    #[default]
    Off,
    On,
    Auto,
    Torch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum GridMode {
    #[default]
    Off,
    RuleOfThirds,
    GoldenRatio,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomResolutionOption {
    pub label: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppSettings {
    pub active_preset_id: String,
    pub camera_facing: CameraFacing,
    pub flash_mode: FlashMode,
    pub timer_seconds: u8,
    pub grid_mode: GridMode,
    pub shutter_sound_enabled: bool,
    pub custom_resolutions: Vec<CustomResolutionOption>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            active_preset_id: "builtin_vga_2001".to_string(),
            camera_facing: CameraFacing::Back,
            flash_mode: FlashMode::Off,
            timer_seconds: 0,
            grid_mode: GridMode::Off,
            shutter_sound_enabled: true,
            custom_resolutions: vec![
                CustomResolutionOption {
                    label: "0.08 MP (320x240 QVGA)".to_string(),
                    width: 320,
                    height: 240,
                },
                CustomResolutionOption {
                    label: "0.3 MP (640x480 VGA)".to_string(),
                    width: 640,
                    height: 480,
                },
                CustomResolutionOption {
                    label: "0.5 MP (800x600 SVGA)".to_string(),
                    width: 800,
                    height: 600,
                },
                CustomResolutionOption {
                    label: "1.3 MP (1280x960)".to_string(),
                    width: 1280,
                    height: 960,
                },
                CustomResolutionOption {
                    label: "2.0 MP (1600x1200)".to_string(),
                    width: 1600,
                    height: 1200,
                },
                CustomResolutionOption {
                    label: "HD (1280x720)".to_string(),
                    width: 1280,
                    height: 720,
                },
            ],
        }
    }
}

impl AppSettings {
    pub fn validate(&self) -> Result<(), CoreError> {
        if !matches!(self.timer_seconds, 0 | 3 | 5 | 10) {
            return Err(CoreError::invalid_param(
                "settings.timer_seconds",
                format!(
                    "timer harus 0, 3, 5, atau 10 detik, diterima {}",
                    self.timer_seconds
                ),
            ));
        }
        for res in &self.custom_resolutions {
            if res.label.trim().is_empty() {
                return Err(CoreError::invalid_param(
                    "settings.custom_resolutions.label",
                    "label resolusi tidak boleh kosong",
                ));
            }
            if !(64..=4096).contains(&res.width) || !(64..=4096).contains(&res.height) {
                return Err(CoreError::invalid_param(
                    "settings.custom_resolutions",
                    format!("resolusi {}x{} di luar batas 64..=4096", res.width, res.height),
                ));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    Photo,
    Video,
    GalleryEdit,
}

impl MediaKind {
    pub fn as_db_str(self) -> &'static str {
        match self {
            Self::Photo => "photo",
            Self::Video => "video",
            Self::GalleryEdit => "gallery_edit",
        }
    }

    pub fn from_db_str(value: &str) -> Result<Self, CoreError> {
        match value {
            "photo" => Ok(Self::Photo),
            "video" => Ok(Self::Video),
            "gallery_edit" => Ok(Self::GalleryEdit),
            other => Err(CoreError::invalid_param(
                "media_type",
                format!("tipe media tidak dikenal: '{other}'"),
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptureHistoryEntry {
    pub id: String,
    pub media_kind: MediaKind,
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

fn check_range(field: &str, value: f32, min: f32, max: f32) -> Result<(), CoreError> {
    if !value.is_finite() || value < min || value > max {
        return Err(CoreError::invalid_param(
            field,
            format!("harus antara {min}..={max}, diterima {value}"),
        ));
    }
    Ok(())
}
