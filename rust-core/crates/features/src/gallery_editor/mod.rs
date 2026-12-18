//! Modul Editor Galeri: impor foto dari galeri Android -> preview live -> export salinan baru via Rust pipeline.

use opendigicam_domain::{
    CapturePipelineConfig, CoreError, FeatureModule, FeatureModuleInfo, PipelineExecutor,
    RenderContext, RgbaFrame,
};

use crate::effects::jpeg_codec::{
    decode_image_bytes, encode_jpeg, suggested_photo_filename, EncodedPhotoOutput,
};
use crate::resolution::{prepare_frame_resolution, resize_frame};

/// Merender preview cepat untuk foto yang diimpor dari galeri ketika pengguna menggeser slider efek.
pub fn render_gallery_preview(
    pipeline: &PipelineExecutor,
    input_bytes: &[u8],
    rotation_deg: u16,
    max_preview_dim: u32,
    config: &CapturePipelineConfig,
    timestamp_secs: i64,
) -> Result<RgbaFrame, CoreError> {
    config.validate()?;
    let clamped_max = max_preview_dim.clamp(128, 1600);
    let decoded = decode_image_bytes(input_bytes)?;
    let mut frame = prepare_frame_resolution(&decoded, rotation_deg, false, config.resolution)?;

    // Jika resolusi target lebih besar dari batas preview UI, kecilkan sementara agar respons slider instan.
    let longest = frame.width.max(frame.height);
    if longest > clamped_max {
        let scale = (clamped_max as f64) / (longest as f64);
        let pw = ((frame.width as f64) * scale).round().max(64.0) as u32;
        let ph = ((frame.height as f64) * scale).round().max(64.0) as u32;
        frame = resize_frame(&frame, pw, ph, config.resolution.resize_filter)?;
    }

    let ctx = RenderContext {
        timestamp_secs,
        frame_index: 0,
        is_preview: true,
        effects: &config.effects,
        date_stamp: &config.date_stamp,
    };
    pipeline.execute(&mut frame, &ctx)?;
    Ok(frame)
}

/// Memproses dan mengekspor foto galeri pada resolusi target penuh beserta kompresi JPEG retro.
pub fn export_gallery_photo(
    pipeline: &PipelineExecutor,
    input_bytes: &[u8],
    rotation_deg: u16,
    config: &CapturePipelineConfig,
    timestamp_secs: i64,
) -> Result<EncodedPhotoOutput, CoreError> {
    config.validate()?;
    let decoded = decode_image_bytes(input_bytes)?;
    let mut frame = prepare_frame_resolution(&decoded, rotation_deg, false, config.resolution)?;

    let ctx = RenderContext {
        timestamp_secs,
        frame_index: 0,
        is_preview: false,
        effects: &config.effects,
        date_stamp: &config.date_stamp,
    };
    pipeline.execute(&mut frame, &ctx)?;

    let jpeg_bytes = encode_jpeg(&frame, config.effects.jpeg_quality)?;
    Ok(EncodedPhotoOutput {
        jpeg_bytes,
        width: frame.width,
        height: frame.height,
        suggested_file_name: suggested_photo_filename("ODC_EDIT", timestamp_secs),
    })
}

pub struct GalleryEditorModule;

impl FeatureModule for GalleryEditorModule {
    fn info(&self) -> FeatureModuleInfo {
        FeatureModuleInfo {
            id: "gallery_editor".to_string(),
            display_name: "Gallery Retro Editor".to_string(),
            version: opendigicam_domain::CORE_VERSION.to_string(),
            category: "editor".to_string(),
            enabled: true,
            params: Vec::new(),
        }
    }
}
