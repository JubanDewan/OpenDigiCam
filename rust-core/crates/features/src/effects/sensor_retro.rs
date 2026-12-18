//! Tahap Efek 300: Sensor Retro (CCD Vertical Smear, ISO Grain Deterministik, Kuantisasi Warna + Bayer 4x4 Dither).

use std::sync::Arc;

use opendigicam_domain::{
    CoreError, FeatureModule, FeatureModuleInfo, ImageEffectStage, ParamSpec, RenderContext,
    RgbaFrame,
};

const BAYER_4X4: [[f32; 4]; 4] = [
    [0.0 / 16.0, 8.0 / 16.0, 2.0 / 16.0, 10.0 / 16.0],
    [12.0 / 16.0, 4.0 / 16.0, 14.0 / 16.0, 6.0 / 16.0],
    [3.0 / 16.0, 11.0 / 16.0, 1.0 / 16.0, 9.0 / 16.0],
    [15.0 / 16.0, 7.0 / 16.0, 13.0 / 16.0, 5.0 / 16.0],
];

pub struct SensorRetroStage;

impl ImageEffectStage for SensorRetroStage {
    fn id(&self) -> &'static str {
        "effect_sensor_retro"
    }

    fn display_name(&self) -> &'static str {
        "Retro Sensor & Dither"
    }

    fn order(&self) -> u16 {
        300
    }

    fn is_enabled(&self, ctx: &RenderContext<'_>) -> bool {
        let e = ctx.effects;
        e.ccd_smear > 1e-4 || e.grain_amount > 1e-4 || e.color_levels >= 2
    }

    fn apply(&self, frame: &mut RgbaFrame, ctx: &RenderContext<'_>) -> Result<(), CoreError> {
        let e = ctx.effects;

        if e.ccd_smear > 1e-4 {
            apply_ccd_vertical_smear(frame, e.ccd_smear);
        }

        if e.grain_amount > 1e-4 {
            apply_iso_grain(frame, e.grain_amount, e.grain_size, ctx.frame_index);
        }

        if e.color_levels >= 2 {
            apply_quantize_and_bayer_dither(frame, e.color_levels, e.dither_amount);
        }

        Ok(())
    }
}

/// Efek smear vertikal khas sensor CCD kamera digital awal 2000-an saat terkena cahaya sangat terang.
fn apply_ccd_vertical_smear(frame: &mut RgbaFrame, strength: f32) {
    let w = frame.width as usize;
    let h = frame.height as usize;
    let mut col_energy = vec![0.0_f32; w];

    for y in 0..h {
        let row_base = y * w * 4;
        for x in 0..w {
            let idx = row_base + x * 4;
            let luma = 0.2126 * frame.data[idx] as f32
                + 0.7152 * frame.data[idx + 1] as f32
                + 0.0722 * frame.data[idx + 2] as f32;
            if luma > 240.0 {
                col_energy[x] += (luma - 240.0) / 15.0;
            }
        }
    }

    let norm_h = (h as f32 * 0.06).max(1.0);
    for x in 0..w {
        let energy = (col_energy[x] / norm_h).clamp(0.0, 1.0) * strength;
        if energy <= 0.005 {
            continue;
        }
        // Warna smear CCD cenderung putih-keunguan tipis
        let add_r = energy * 85.0;
        let add_g = energy * 76.0;
        let add_b = energy * 96.0;
        for y in 0..h {
            let idx = (y * w + x) * 4;
            frame.data[idx] = (frame.data[idx] as f32 + add_r).min(255.0).round() as u8;
            frame.data[idx + 1] = (frame.data[idx + 1] as f32 + add_g).min(255.0).round() as u8;
            frame.data[idx + 2] = (frame.data[idx + 2] as f32 + add_b).min(255.0).round() as u8;
        }
    }
}

#[inline]
fn hash_noise_unit(x: u32, y: u32, frame_index: u64) -> f32 {
    let mut s = ((x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
        ^ ((y as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9))
        ^ (frame_index.wrapping_add(1).wrapping_mul(0x94D0_49BB_1331_11EB));
    s ^= s >> 30;
    s = s.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    s ^= s >> 27;
    s = s.wrapping_mul(0x94D0_49BB_1331_11EB);
    s ^= s >> 31;
    // Konversi ke rentang [-1.0, 1.0]
    let unit = ((s >> 40) as f32) / ((1u32 << 24) as f32);
    unit * 2.0 - 1.0
}

fn apply_iso_grain(frame: &mut RgbaFrame, amount: f32, grain_size: f32, frame_index: u64) {
    let inv_size = 1.0 / grain_size.clamp(1.0, 4.0);
    let max_delta = amount * 58.0;

    for y in 0..frame.height {
        let gy = ((y as f32) * inv_size) as u32;
        for x in 0..frame.width {
            let gx = ((x as f32) * inv_size) as u32;
            let n = hash_noise_unit(gx, gy, frame_index);
            let idx = frame.pixel_index(x, y);

            // Bobot midtone agar noise tampak organik seperti sensor ISO tinggi
            let luma = (0.299 * frame.data[idx] as f32
                + 0.587 * frame.data[idx + 1] as f32
                + 0.114 * frame.data[idx + 2] as f32)
                / 255.0;
            let weight = 0.55 + 0.45 * (1.0 - (2.0 * luma - 1.0).abs());
            let delta = n * max_delta * weight;

            // Sedikit variasi kromatik noise khas sensor CMOS/CCD kecil
            let chroma_n = hash_noise_unit(gx ^ 0x55AA, gy ^ 0xAA55, frame_index) * max_delta * 0.22;

            frame.data[idx] = (frame.data[idx] as f32 + delta + chroma_n)
                .clamp(0.0, 255.0)
                .round() as u8;
            frame.data[idx + 1] = (frame.data[idx + 1] as f32 + delta)
                .clamp(0.0, 255.0)
                .round() as u8;
            frame.data[idx + 2] = (frame.data[idx + 2] as f32 + delta - chroma_n)
                .clamp(0.0, 255.0)
                .round() as u8;
        }
    }
}

fn apply_quantize_and_bayer_dither(frame: &mut RgbaFrame, levels: u8, dither_amount: f32) {
    let steps = (levels.clamp(2, 64) - 1) as f32;
    let inv_steps = 1.0 / steps;

    for y in 0..frame.height {
        let by = (y & 3) as usize;
        for x in 0..frame.width {
            let bx = (x & 3) as usize;
            let threshold = (BAYER_4X4[by][bx] - 0.5) * dither_amount * inv_steps;
            let idx = frame.pixel_index(x, y);

            for c in 0..3 {
                let v = (frame.data[idx + c] as f32 / 255.0 + threshold).clamp(0.0, 1.0);
                let q = (v * steps).round() * inv_steps;
                frame.data[idx + c] = (q * 255.0).round() as u8;
            }
        }
    }
}

pub struct SensorRetroModule;

impl FeatureModule for SensorRetroModule {
    fn info(&self) -> FeatureModuleInfo {
        FeatureModuleInfo {
            id: "effect_sensor_retro".to_string(),
            display_name: "Retro Sensor & Dither".to_string(),
            version: opendigicam_domain::CORE_VERSION.to_string(),
            category: "effect".to_string(),
            enabled: true,
            params: vec![
                ParamSpec {
                    key: "grain_amount".to_string(),
                    label: "ISO Grain".to_string(),
                    group: "Sensor Retro".to_string(),
                    min: 0.0,
                    max: 1.0,
                    step: 0.05,
                    default_value: 0.14,
                },
                ParamSpec {
                    key: "grain_size".to_string(),
                    label: "Grain Size".to_string(),
                    group: "Sensor Retro".to_string(),
                    min: 1.0,
                    max: 4.0,
                    step: 0.25,
                    default_value: 1.2,
                },
                ParamSpec {
                    key: "color_levels".to_string(),
                    label: "Color Levels (0=Off)".to_string(),
                    group: "Sensor Retro".to_string(),
                    min: 0.0,
                    max: 64.0,
                    step: 1.0,
                    default_value: 0.0,
                },
                ParamSpec {
                    key: "dither_amount".to_string(),
                    label: "Bayer Dither".to_string(),
                    group: "Sensor Retro".to_string(),
                    min: 0.0,
                    max: 1.0,
                    step: 0.05,
                    default_value: 0.0,
                },
                ParamSpec {
                    key: "ccd_smear".to_string(),
                    label: "CCD Vertical Smear".to_string(),
                    group: "Sensor Retro".to_string(),
                    min: 0.0,
                    max: 1.0,
                    step: 0.05,
                    default_value: 0.0,
                },
                ParamSpec {
                    key: "jpeg_quality".to_string(),
                    label: "JPEG Quality".to_string(),
                    group: "Sensor Retro".to_string(),
                    min: 10.0,
                    max: 100.0,
                    step: 1.0,
                    default_value: 72.0,
                },
            ],
        }
    }

    fn effect_stage(&self) -> Option<Arc<dyn ImageEffectStage>> {
        Some(Arc::new(SensorRetroStage))
    }
}
