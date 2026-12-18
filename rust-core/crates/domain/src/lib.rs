//! Lapisan domain OpenDigiCam: model data, error terstruktur, trait pipeline, extension point, dan pixel font orisinal.

pub mod error;
pub mod extension;
pub mod frame;
pub mod params;
pub mod pipeline;
pub mod pixel_font;
pub mod preset;

pub const CORE_VERSION: &str = env!("CARGO_PKG_VERSION");

pub use error::CoreError;
pub use extension::{
    ExtensionStateRecord, FeatureModule, FeatureModuleInfo, FeatureRegistry, ParamSpec,
};
pub use frame::{
    AspectRatio, Dimensions, ResizeFilter, ResolutionSpec, RgbaFrame, MAX_RESOLUTION_DIM,
    MIN_RESOLUTION_DIM,
};
pub use params::{
    AppSettings, CameraFacing, CaptureHistoryEntry, CapturePipelineConfig, CustomResolutionOption,
    DateStampConfig, EffectParams, FlashMode, GridMode, MediaKind, StampCorner, StampFormat,
    VideoConfig,
};
pub use pipeline::{ImageEffectStage, PipelineExecutor, RenderContext};
pub use preset::{CameraPreset, PortablePresetEnvelope, PRESET_SCHEMA_VERSION};

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    struct DummyStage {
        id: &'static str,
        order: u16,
        delta: u8,
    }

    impl ImageEffectStage for DummyStage {
        fn id(&self) -> &'static str {
            self.id
        }

        fn display_name(&self) -> &'static str {
            self.id
        }

        fn order(&self) -> u16 {
            self.order
        }

        fn is_enabled(&self, _ctx: &RenderContext<'_>) -> bool {
            true
        }

        fn apply(&self, frame: &mut RgbaFrame, _ctx: &RenderContext<'_>) -> Result<(), CoreError> {
            for px in frame.data.chunks_exact_mut(4) {
                px[0] = px[0].saturating_add(self.delta);
            }
            Ok(())
        }
    }

    struct DummyModule {
        stage: Arc<DummyStage>,
    }

    impl FeatureModule for DummyModule {
        fn info(&self) -> FeatureModuleInfo {
            FeatureModuleInfo {
                id: self.stage.id.to_string(),
                display_name: self.stage.id.to_string(),
                version: "1.0.0".to_string(),
                category: "test".to_string(),
                enabled: true,
                params: Vec::new(),
            }
        }

        fn effect_stage(&self) -> Option<Arc<dyn ImageEffectStage>> {
            Some(self.stage.clone())
        }
    }

    #[test]
    fn rgba_frame_validates_buffer_length() {
        assert!(RgbaFrame::new(2, 2, vec![0u8; 16]).is_ok());
        assert!(RgbaFrame::new(2, 2, vec![0u8; 15]).is_err());
        assert!(RgbaFrame::new(0, 2, vec![]).is_err());
    }

    #[test]
    fn params_and_hex_color_validation_work() {
        let valid = CapturePipelineConfig::default();
        assert!(valid.validate().is_ok());

        let mut bad_effects = EffectParams::default();
        bad_effects.jpeg_quality = 5;
        assert!(bad_effects.validate().is_err());

        let mut bad_stamp = DateStampConfig::default();
        bad_stamp.color_hex = "ZZZ".to_string();
        assert!(bad_stamp.validate().is_err());

        let good_stamp = DateStampConfig {
            color_hex: "#FF8C1A".to_string(),
            ..DateStampConfig::default()
        };
        assert_eq!(good_stamp.parse_color_rgb().unwrap(), [0xFF, 0x8C, 0x1A]);
    }

    #[test]
    fn feature_registry_sorts_stages_and_rejects_duplicate_ids() {
        let mut reg = FeatureRegistry::new();
        reg.register(Arc::new(DummyModule {
            stage: Arc::new(DummyStage {
                id: "second",
                order: 200,
                delta: 10,
            }),
        }))
        .unwrap();
        reg.register(Arc::new(DummyModule {
            stage: Arc::new(DummyStage {
                id: "first",
                order: 100,
                delta: 5,
            }),
        }))
        .unwrap();

        let duplicate = reg.register(Arc::new(DummyModule {
            stage: Arc::new(DummyStage {
                id: "first",
                order: 300,
                delta: 1,
            }),
        }));
        assert!(duplicate.is_err());

        let executor = reg.build_pipeline();
        assert_eq!(executor.stage_ids(), vec!["first", "second"]);

        let mut frame = RgbaFrame::filled(2, 2, [0, 0, 0, 255]).unwrap();
        let effects = EffectParams::default();
        let stamp = DateStampConfig::default();
        let ctx = RenderContext {
            timestamp_secs: 0,
            frame_index: 0,
            is_preview: false,
            effects: &effects,
            date_stamp: &stamp,
        };
        executor.execute(&mut frame, &ctx).unwrap();
        assert_eq!(frame.get_pixel(0, 0), [15, 0, 0, 255]);
    }

    #[test]
    fn pixel_font_measures_and_renders_digits() {
        assert_eq!(pixel_font::measure_text_cells("'03 12 13"), (53, 7));
        let zero = pixel_font::glyph_5x7('0');
        assert_eq!(zero[0], 0b01110);
        assert_eq!(zero[6], 0b01110);
    }
}
