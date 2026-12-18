//! Crate fitur modular OpenDigiCam.
//! Setiap modul fitur diaktifkan melalui Cargo feature flags dan didaftarkan lewat `FeatureRegistry`.

use std::sync::Arc;

use opendigicam_domain::{
    CapturePipelineConfig, CoreError, FeatureRegistry, PipelineExecutor, RenderContext, RgbaFrame,
};

#[cfg(feature = "date_stamp")]
pub mod date_stamp;
pub mod effects;
#[cfg(feature = "ext_halftone_crt")]
pub mod ext_halftone_crt;
#[cfg(feature = "ext_lut3d")]
pub mod ext_lut3d;
#[cfg(feature = "gallery_editor")]
pub mod gallery_editor;
#[cfg(feature = "presets")]
pub mod presets;
#[cfg(feature = "resolution")]
pub mod resolution;
#[cfg(feature = "video_retro")]
pub mod video_retro;

pub use effects::jpeg_codec::{
    decode_image_bytes, encode_jpeg, suggested_photo_filename, EncodedPhotoOutput,
};
#[cfg(feature = "ext_lut3d")]
pub use ext_lut3d::{Lut3DStatus, Lut3DStore, ParsedLut3D, MODULE_ID_LUT3D};
#[cfg(feature = "gallery_editor")]
pub use gallery_editor::{export_gallery_photo, render_gallery_preview};
#[cfg(feature = "presets")]
pub use presets::{builtin_presets, export_preset_json, import_preset_json};
#[cfg(feature = "video_retro")]
pub use video_retro::{VideoFrameOutput, VideoSessionManager, VideoSessionSummary};

/// Mengembalikan daftar identifier fitur yang aktif pada kompilasi saat ini.
pub fn compiled_feature_ids() -> Vec<String> {
    let mut ids = Vec::new();
    #[cfg(feature = "resolution")]
    ids.push("resolution".to_string());
    #[cfg(feature = "effect_color_grade")]
    ids.push("effect_color_grade".to_string());
    #[cfg(feature = "effect_optical")]
    ids.push("effect_optical".to_string());
    #[cfg(feature = "effect_sensor_retro")]
    ids.push("effect_sensor_retro".to_string());
    #[cfg(feature = "date_stamp")]
    ids.push("date_stamp".to_string());
    #[cfg(feature = "presets")]
    ids.push("presets".to_string());
    #[cfg(feature = "gallery_editor")]
    ids.push("gallery_editor".to_string());
    #[cfg(feature = "video_retro")]
    ids.push("video_retro".to_string());
    #[cfg(feature = "ext_halftone_crt")]
    ids.push("ext_halftone_crt".to_string());
    #[cfg(feature = "ext_lut3d")]
    ids.push("ext_lut3d".to_string());
    ids
}

/// Membangun `FeatureRegistry` dengan seluruh modul yang aktif beserta store 3D LUT bersama.
pub fn build_registry_with_lut(
    #[cfg(feature = "ext_lut3d")] lut_store: Arc<ext_lut3d::Lut3DStore>,
) -> Result<FeatureRegistry, CoreError> {
    let mut registry = FeatureRegistry::new();

    #[cfg(feature = "resolution")]
    registry.register(Arc::new(resolution::ResolutionModule))?;

    #[cfg(feature = "effect_color_grade")]
    registry.register(Arc::new(effects::color_grade::ColorGradeModule))?;

    #[cfg(feature = "effect_optical")]
    registry.register(Arc::new(effects::optical::OpticalModule))?;

    #[cfg(feature = "effect_sensor_retro")]
    registry.register(Arc::new(effects::sensor_retro::SensorRetroModule))?;

    #[cfg(feature = "date_stamp")]
    registry.register(Arc::new(date_stamp::DateStampModule))?;

    #[cfg(feature = "presets")]
    registry.register(Arc::new(presets::PresetsModule))?;

    #[cfg(feature = "gallery_editor")]
    registry.register(Arc::new(gallery_editor::GalleryEditorModule))?;

    #[cfg(feature = "video_retro")]
    registry.register(Arc::new(video_retro::VideoRetroModule))?;

    #[cfg(feature = "ext_halftone_crt")]
    registry.register(Arc::new(ext_halftone_crt::HalftoneCrtModule))?;

    #[cfg(feature = "ext_lut3d")]
    registry.register(Arc::new(ext_lut3d::Lut3DModule::new(lut_store)))?;

    Ok(registry)
}

/// Membangun `FeatureRegistry` default (dengan `Lut3DStore` kosong baru).
pub fn build_default_registry() -> Result<FeatureRegistry, CoreError> {
    #[cfg(feature = "ext_lut3d")]
    {
        build_registry_with_lut(Arc::new(ext_lut3d::Lut3DStore::new()))
    }
    #[cfg(not(feature = "ext_lut3d"))]
    {
        build_registry_with_lut()
    }
}

/// Jalur cepat (sync) untuk frame live preview viewfinder CameraX.
pub fn process_preview_frame(
    pipeline: &PipelineExecutor,
    frame: &RgbaFrame,
    rotation_deg: u16,
    mirror_x: bool,
    config: &CapturePipelineConfig,
    timestamp_secs: i64,
    frame_index: u64,
) -> Result<RgbaFrame, CoreError> {
    config.validate()?;
    #[cfg(feature = "resolution")]
    let mut processed =
        resolution::prepare_frame_resolution(frame, rotation_deg, mirror_x, config.resolution)?;
    #[cfg(not(feature = "resolution"))]
    let mut processed = frame.clone();

    let ctx = RenderContext {
        timestamp_secs,
        frame_index,
        is_preview: true,
        effects: &config.effects,
        date_stamp: &config.date_stamp,
    };
    pipeline.execute(&mut processed, &ctx)?;
    Ok(processed)
}

/// Jalur utama tangkapan foto kamera: decode -> orientasi/resolusi -> seluruh efek -> encode JPEG retro.
pub fn process_photo_bytes(
    pipeline: &PipelineExecutor,
    input_bytes: &[u8],
    rotation_deg: u16,
    mirror_x: bool,
    config: &CapturePipelineConfig,
    timestamp_secs: i64,
) -> Result<EncodedPhotoOutput, CoreError> {
    config.validate()?;
    let decoded = decode_image_bytes(input_bytes)?;
    #[cfg(feature = "resolution")]
    let mut processed =
        resolution::prepare_frame_resolution(&decoded, rotation_deg, mirror_x, config.resolution)?;
    #[cfg(not(feature = "resolution"))]
    let mut processed = decoded;

    let ctx = RenderContext {
        timestamp_secs,
        frame_index: 0,
        is_preview: false,
        effects: &config.effects,
        date_stamp: &config.date_stamp,
    };
    pipeline.execute(&mut processed, &ctx)?;

    let jpeg_bytes = encode_jpeg(&processed, config.effects.jpeg_quality)?;
    Ok(EncodedPhotoOutput {
        jpeg_bytes,
        width: processed.width,
        height: processed.height,
        suggested_file_name: suggested_photo_filename("ODC", timestamp_secs),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use opendigicam_domain::{
        AspectRatio, DateStampConfig, EffectParams, ResizeFilter, ResolutionSpec, StampCorner,
        StampFormat, VideoConfig,
    };

    fn make_gradient_frame(w: u32, h: u32) -> RgbaFrame {
        let mut data = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            for x in 0..w {
                let r = ((x * 255) / w.max(1)) as u8;
                let g = ((y * 255) / h.max(1)) as u8;
                let b = (((x + y) * 127) / (w + h).max(1)) as u8;
                data.extend_from_slice(&[r, g, b, 255]);
            }
        }
        RgbaFrame::new(w, h, data).unwrap()
    }

    #[test]
    fn default_registry_registers_all_modules_in_deterministic_order() {
        let reg = build_default_registry().unwrap();
        let modules = reg.list_modules();
        assert_eq!(modules.len(), 10);
        let pipeline = reg.build_pipeline();
        assert_eq!(
            pipeline.stage_ids(),
            vec![
                "effect_color_grade",
                "ext_lut3d",
                "effect_optical",
                "effect_sensor_retro",
                "ext_halftone_crt",
                "date_stamp"
            ]
        );
    }

    #[test]
    fn resolution_preserves_portrait_orientation_and_square_crop() {
        let landscape = make_gradient_frame(800, 600);
        // Rotasi 90 derajat -> menjadi potret 600x800, target 640x480 4:3 -> 480x640
        let spec_4_3 = ResolutionSpec {
            width: 640,
            height: 480,
            resize_filter: ResizeFilter::Bilinear,
            aspect_ratio: AspectRatio::Ratio4x3,
        };
        let portrait_out =
            resolution::prepare_frame_resolution(&landscape, 90, false, spec_4_3).unwrap();
        assert_eq!((portrait_out.width, portrait_out.height), (480, 640));

        // Aspek rasio 1:1 pada 320x240 -> 240x240 persegi
        let spec_1_1 = ResolutionSpec {
            width: 320,
            height: 240,
            resize_filter: ResizeFilter::Nearest,
            aspect_ratio: AspectRatio::Ratio1x1,
        };
        let square_out =
            resolution::prepare_frame_resolution(&landscape, 0, true, spec_1_1).unwrap();
        assert_eq!((square_out.width, square_out.height), (240, 240));
    }

    #[test]
    fn effects_and_date_stamp_transform_pixels_deterministically() {
        let reg = build_default_registry().unwrap();
        let pipeline = reg.build_pipeline();
        let src = make_gradient_frame(320, 240);

        let config = CapturePipelineConfig {
            resolution: ResolutionSpec {
                width: 320,
                height: 240,
                resize_filter: ResizeFilter::Nearest,
                aspect_ratio: AspectRatio::Ratio4x3,
            },
            effects: EffectParams {
                saturation: 0.0,
                color_levels: 4,
                dither_amount: 0.8,
                grain_amount: 0.25,
                vignette: 0.4,
                ..EffectParams::default()
            },
            date_stamp: DateStampConfig {
                enabled: true,
                format: StampFormat::ShortYearYmd,
                corner: StampCorner::BottomRight,
                color_hex: "#FF8C1A".to_string(),
                scale: 1.0,
                custom_text: Some("'03 12 13".to_string()),
            },
            video: VideoConfig::default(),
        };

        let out_a =
            process_preview_frame(&pipeline, &src, 0, false, &config, 1_700_000_000, 0).unwrap();
        let out_b =
            process_preview_frame(&pipeline, &src, 0, false, &config, 1_700_000_000, 0).unwrap();
        assert_eq!(out_a.data, out_b.data);

        // Karena saturasi 0 + kuantisasi, piksel sudut kiri atas (jauh dari date stamp) harus abu-abu
        let tl = out_a.get_pixel(10, 10);
        assert_eq!(tl[0], tl[1]);
        assert_eq!(tl[1], tl[2]);
        assert_ne!(out_a.data, src.data);
    }

    #[test]
    fn jpeg_quality_controls_compression_size_and_gallery_roundtrip_works() {
        let reg = build_default_registry().unwrap();
        let pipeline = reg.build_pipeline();
        let src = make_gradient_frame(640, 480);
        let input_jpg = encode_jpeg(&src, 95).unwrap();

        let mut low_cfg = CapturePipelineConfig::default();
        low_cfg.effects.jpeg_quality = 20;
        let low_out =
            export_gallery_photo(&pipeline, &input_jpg, 0, &low_cfg, 1_700_000_000).unwrap();

        let mut high_cfg = CapturePipelineConfig::default();
        high_cfg.effects.jpeg_quality = 95;
        let high_out =
            export_gallery_photo(&pipeline, &input_jpg, 0, &high_cfg, 1_700_000_000).unwrap();

        assert!(low_out.jpeg_bytes.len() < high_out.jpeg_bytes.len());
        assert_eq!((low_out.width, low_out.height), (640, 480));
        assert!(low_out.suggested_file_name.starts_with("ODC_EDIT_"));

        let preview =
            render_gallery_preview(&pipeline, &input_jpg, 0, 320, &high_cfg, 1_700_000_000)
                .unwrap();
        assert_eq!(preview.width.max(preview.height), 320);
    }

    #[test]
    fn builtin_presets_validate_and_json_roundtrip_creates_custom_copy() {
        let builtins = builtin_presets();
        assert_eq!(builtins.len(), 6);
        for p in &builtins {
            assert!(p.is_builtin);
            assert!(p.validate().is_ok());
        }
        let json = export_preset_json(&builtins[0]).unwrap();
        let imported = import_preset_json(&json).unwrap();
        assert!(!imported.is_builtin);
        assert_ne!(imported.id, builtins[0].id);
        assert_eq!(imported.name, builtins[0].name);
        assert_eq!(imported.resolution, builtins[0].resolution);
    }

    #[test]
    fn video_session_paces_fps_and_tracks_summary() {
        let reg = build_default_registry().unwrap();
        let pipeline = reg.build_pipeline();
        let manager = VideoSessionManager::new();

        let mut cfg = CapturePipelineConfig::default();
        cfg.video = VideoConfig {
            width: 320,
            height: 240,
            target_fps: 10, // interval 100ms
            bitrate_kbps: 500,
            record_audio: false,
        };

        let session_id = manager.start_session(cfg).unwrap();
        let frame = make_gradient_frame(640, 480);

        // Simulasikan 10 frame kamera 30fps (jarak 33.3ms) -> ~3-4 frame harus lolos pada target 10fps
        let mut encoded_count = 0u64;
        for i in 0..10_i64 {
            let ts_ns = i * 33_333_333;
            let res = manager
                .process_frame(&session_id, &frame, 0, false, ts_ns, 1_700_000_000, &pipeline)
                .unwrap();
            if res.should_encode {
                encoded_count += 1;
                let out_frame = res.frame.unwrap();
                assert_eq!(out_frame.width % 2, 0);
                assert_eq!(out_frame.height % 2, 0);
            }
        }

        assert!(encoded_count >= 3 && encoded_count <= 4);
        let summary = manager.finish_session(&session_id).unwrap();
        assert_eq!(summary.frames_received, 10);
        assert_eq!(summary.frames_encoded, encoded_count);
        assert_eq!(summary.target_fps, 10);
    }

    #[test]
    fn halftone_and_crt_scanline_can_be_toggled_independently() {
        let reg = build_default_registry().unwrap();
        let pipeline = reg.build_pipeline();
        let base = RgbaFrame::filled(128, 96, [120, 140, 160, 255]).unwrap();

        let neutral = EffectParams {
            exposure: 0.0,
            contrast: 1.0,
            saturation: 1.0,
            warmth: 0.0,
            tint: 0.0,
            grain_amount: 0.0,
            grain_size: 1.0,
            chromatic_aberration: 0.0,
            vignette: 0.0,
            bloom: 0.0,
            softness: 0.0,
            color_levels: 0,
            dither_amount: 0.0,
            ccd_smear: 0.0,
            jpeg_quality: 90,
            extra_params: std::collections::BTreeMap::new(),
        };
        let no_stamp = DateStampConfig {
            enabled: false,
            ..DateStampConfig::default()
        };

        // 1. Keduanya OFF -> piksel tidak berubah
        let mut off_frame = base.clone();
        let ctx_off = RenderContext {
            timestamp_secs: 0,
            frame_index: 0,
            is_preview: false,
            effects: &neutral,
            date_stamp: &no_stamp,
        };
        pipeline.execute(&mut off_frame, &ctx_off).unwrap();
        assert_eq!(off_frame.data, base.data);

        // 2. Halftone ON saja -> menghasilkan pola dot berbeda dari warna seragam
        let mut ht_effects = neutral.clone();
        ht_effects
            .extra_params
            .insert(ext_halftone_crt::KEY_HALFTONE_ENABLED.to_string(), 1.0);
        ht_effects
            .extra_params
            .insert(ext_halftone_crt::KEY_HALFTONE_DOT_SIZE.to_string(), 6.0);
        ht_effects
            .extra_params
            .insert(ext_halftone_crt::KEY_HALFTONE_STRENGTH.to_string(), 1.0);
        let mut ht_frame = base.clone();
        let ctx_ht = RenderContext {
            timestamp_secs: 0,
            frame_index: 0,
            is_preview: false,
            effects: &ht_effects,
            date_stamp: &no_stamp,
        };
        pipeline.execute(&mut ht_frame, &ctx_ht).unwrap();
        assert_ne!(ht_frame.data, base.data);

        // 3. CRT Scanline ON saja -> baris gelap & terang bergantian sesuai pitch
        let mut crt_effects = neutral.clone();
        crt_effects
            .extra_params
            .insert(ext_halftone_crt::KEY_CRT_ENABLED.to_string(), 1.0);
        crt_effects.extra_params.insert(
            ext_halftone_crt::KEY_CRT_SCANLINE_INTENSITY.to_string(),
            0.8,
        );
        crt_effects
            .extra_params
            .insert(ext_halftone_crt::KEY_CRT_SCANLINE_PITCH.to_string(), 2.0);
        crt_effects
            .extra_params
            .insert(ext_halftone_crt::KEY_CRT_PHOSPHOR_MASK.to_string(), 0.0);
        crt_effects
            .extra_params
            .insert(ext_halftone_crt::KEY_CRT_CURVATURE.to_string(), 0.0);
        let mut crt_frame = base.clone();
        let ctx_crt = RenderContext {
            timestamp_secs: 0,
            frame_index: 0,
            is_preview: false,
            effects: &crt_effects,
            date_stamp: &no_stamp,
        };
        pipeline.execute(&mut crt_frame, &ctx_crt).unwrap();
        let bright_row = crt_frame.get_pixel(64, 10)[0];
        let dark_row = crt_frame.get_pixel(64, 11)[0];
        assert!(bright_row > dark_row + 30);
    }

    #[test]
    fn lut3d_cube_parses_interpolates_and_toggles_cleanly() {
        // 2x2x2 .cube LUT yang menukar kanal R <-> B (R fastest, lalu G, lalu B)
        let swap_rb_cube = r#"
# Contoh 3D LUT clean-room tukar kanal merah dan biru
TITLE "Swap RB Test"
LUT_3D_SIZE 2
DOMAIN_MIN 0.0 0.0 0.0
DOMAIN_MAX 1.0 1.0 1.0
0.0 0.0 0.0
0.0 0.0 1.0
0.0 1.0 0.0
0.0 1.0 1.0
1.0 0.0 0.0
1.0 0.0 1.0
1.0 1.0 0.0
1.0 1.0 1.0
"#;
        let lut_store = Arc::new(Lut3DStore::new());
        let reg = build_registry_with_lut(Arc::clone(&lut_store)).unwrap();
        let pipeline = reg.build_pipeline();

        let (status, persisted_json) = lut_store.import_cube("fallback.cube", swap_rb_cube).unwrap();
        assert!(status.has_lut);
        assert!(status.enabled);
        assert_eq!(status.title, "Swap RB Test");
        assert_eq!(status.grid_size, 2);

        let neutral = EffectParams {
            exposure: 0.0,
            contrast: 1.0,
            saturation: 1.0,
            warmth: 0.0,
            tint: 0.0,
            grain_amount: 0.0,
            grain_size: 1.0,
            chromatic_aberration: 0.0,
            vignette: 0.0,
            bloom: 0.0,
            softness: 0.0,
            color_levels: 0,
            dither_amount: 0.0,
            ccd_smear: 0.0,
            jpeg_quality: 90,
            extra_params: std::collections::BTreeMap::new(),
        };
        let no_stamp = DateStampConfig {
            enabled: false,
            ..DateStampConfig::default()
        };
        let ctx = RenderContext {
            timestamp_secs: 0,
            frame_index: 0,
            is_preview: false,
            effects: &neutral,
            date_stamp: &no_stamp,
        };

        // Aktif 100%: merah murni [255, 0, 0] menjadi biru murni [0, 0, 255]
        let mut frame = RgbaFrame::filled(4, 4, [255, 0, 0, 255]).unwrap();
        pipeline.execute(&mut frame, &ctx).unwrap();
        assert_eq!(frame.get_pixel(0, 0), [0, 0, 255, 255]);

        // Toggle OFF -> frame tetap [255, 0, 0]
        let (off_status, _) = lut_store.set_enabled(false).unwrap();
        assert!(!off_status.enabled);
        let mut untouched = RgbaFrame::filled(4, 4, [255, 0, 0, 255]).unwrap();
        pipeline.execute(&mut untouched, &ctx).unwrap();
        assert_eq!(untouched.get_pixel(0, 0), [255, 0, 0, 255]);

        // Restore dari JSON persisten tetap mempertahankan LUT
        let restored = Lut3DStore::new();
        restored.restore_from_persisted(true, &persisted_json).unwrap();
        assert_eq!(restored.status().unwrap().title, "Swap RB Test");

        // File 1D LUT ditolak dengan pesan jelas
        assert!(ParsedLut3D::parse_cube("bad", "LUT_1D_SIZE 4\n0 0 0\n").is_err());
    }
}
