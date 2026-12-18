//! Tahap Efek 100: Color Grading (Exposure, Contrast, Warmth, Tint, Saturation).

use std::sync::Arc;

use opendigicam_domain::{
    CoreError, FeatureModule, FeatureModuleInfo, ImageEffectStage, ParamSpec, RenderContext,
    RgbaFrame,
};

pub struct ColorGradeStage;

impl ImageEffectStage for ColorGradeStage {
    fn id(&self) -> &'static str {
        "effect_color_grade"
    }

    fn display_name(&self) -> &'static str {
        "Color Grading"
    }

    fn order(&self) -> u16 {
        100
    }

    fn is_enabled(&self, ctx: &RenderContext<'_>) -> bool {
        let e = ctx.effects;
        e.exposure.abs() > 1e-4
            || (e.contrast - 1.0).abs() > 1e-4
            || (e.saturation - 1.0).abs() > 1e-4
            || e.warmth.abs() > 1e-4
            || e.tint.abs() > 1e-4
    }

    fn apply(&self, frame: &mut RgbaFrame, ctx: &RenderContext<'_>) -> Result<(), CoreError> {
        let e = ctx.effects;
        let exposure_gain = 2.0_f32.powf(e.exposure);
        let contrast = e.contrast;
        let saturation = e.saturation;
        let warmth = e.warmth;
        let tint = e.tint;

        let r_wb = 1.0 + warmth * 0.22 + tint * 0.08;
        let g_wb = 1.0 - tint * 0.16;
        let b_wb = 1.0 - warmth * 0.22 + tint * 0.08;

        for px in frame.data.chunks_exact_mut(4) {
            let mut r = (px[0] as f32 / 255.0) * exposure_gain * r_wb;
            let mut g = (px[1] as f32 / 255.0) * exposure_gain * g_wb;
            let mut b = (px[2] as f32 / 255.0) * exposure_gain * b_wb;

            // Kontras di sekitar titik tengah 0.5
            r = (r - 0.5) * contrast + 0.5;
            g = (g - 0.5) * contrast + 0.5;
            b = (b - 0.5) * contrast + 0.5;

            // Saturasi berbasis luminansi Rec.709
            let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            r = luma + (r - luma) * saturation;
            g = luma + (g - luma) * saturation;
            b = luma + (b - luma) * saturation;

            px[0] = (r.clamp(0.0, 1.0) * 255.0).round() as u8;
            px[1] = (g.clamp(0.0, 1.0) * 255.0).round() as u8;
            px[2] = (b.clamp(0.0, 1.0) * 255.0).round() as u8;
        }

        Ok(())
    }
}

pub struct ColorGradeModule;

impl FeatureModule for ColorGradeModule {
    fn info(&self) -> FeatureModuleInfo {
        FeatureModuleInfo {
            id: "effect_color_grade".to_string(),
            display_name: "Color Grading".to_string(),
            version: opendigicam_domain::CORE_VERSION.to_string(),
            category: "effect".to_string(),
            enabled: true,
            params: vec![
                ParamSpec {
                    key: "exposure".to_string(),
                    label: "Exposure".to_string(),
                    group: "Warna".to_string(),
                    min: -2.0,
                    max: 2.0,
                    step: 0.05,
                    default_value: 0.0,
                },
                ParamSpec {
                    key: "contrast".to_string(),
                    label: "Contrast".to_string(),
                    group: "Warna".to_string(),
                    min: 0.2,
                    max: 2.0,
                    step: 0.05,
                    default_value: 1.05,
                },
                ParamSpec {
                    key: "saturation".to_string(),
                    label: "Saturation".to_string(),
                    group: "Warna".to_string(),
                    min: 0.0,
                    max: 2.0,
                    step: 0.05,
                    default_value: 1.0,
                },
                ParamSpec {
                    key: "warmth".to_string(),
                    label: "Warmth".to_string(),
                    group: "Warna".to_string(),
                    min: -1.0,
                    max: 1.0,
                    step: 0.05,
                    default_value: 0.08,
                },
                ParamSpec {
                    key: "tint".to_string(),
                    label: "Tint".to_string(),
                    group: "Warna".to_string(),
                    min: -1.0,
                    max: 1.0,
                    step: 0.05,
                    default_value: 0.0,
                },
            ],
        }
    }

    fn effect_stage(&self) -> Option<Arc<dyn ImageEffectStage>> {
        Some(Arc::new(ColorGradeStage))
    }
}
