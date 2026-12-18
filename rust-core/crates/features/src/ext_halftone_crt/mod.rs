//! Modul Ekstensi: Filter Halftone (dot-screen CMYK/luma retro) & CRT Scanline
//! (garis pindai horizontal, phosphor RGB aperture grille, dan kelengkungan kaca CRT).
//! Dapat diaktifkan & dinonaktifkan secara independen melalui `EffectParams.extra_params`.

use std::sync::Arc;

use opendigicam_domain::{
    CoreError, FeatureModule, FeatureModuleInfo, ImageEffectStage, ParamSpec, RenderContext,
    RgbaFrame,
};

pub const KEY_HALFTONE_ENABLED: &str = "halftone_enabled";
pub const KEY_HALFTONE_DOT_SIZE: &str = "halftone_dot_size";
pub const KEY_HALFTONE_STRENGTH: &str = "halftone_strength";

pub const KEY_CRT_ENABLED: &str = "crt_enabled";
pub const KEY_CRT_SCANLINE_INTENSITY: &str = "crt_scanline_intensity";
pub const KEY_CRT_SCANLINE_PITCH: &str = "crt_scanline_pitch";
pub const KEY_CRT_PHOSPHOR_MASK: &str = "crt_phosphor_mask";
pub const KEY_CRT_CURVATURE: &str = "crt_curvature";

pub struct HalftoneCrtStage;

impl HalftoneCrtStage {
    fn param(ctx: &RenderContext<'_>, key: &str, default: f32) -> f32 {
        ctx.effects
            .extra_params
            .get(key)
            .copied()
            .filter(|v| v.is_finite())
            .unwrap_or(default)
    }

    fn is_halftone_on(ctx: &RenderContext<'_>) -> bool {
        Self::param(ctx, KEY_HALFTONE_ENABLED, 0.0) >= 0.5
            && Self::param(ctx, KEY_HALFTONE_STRENGTH, 0.85) > 1e-3
    }

    fn is_crt_on(ctx: &RenderContext<'_>) -> bool {
        Self::param(ctx, KEY_CRT_ENABLED, 0.0) >= 0.5
    }
}

impl ImageEffectStage for HalftoneCrtStage {
    fn id(&self) -> &'static str {
        "ext_halftone_crt"
    }

    fn display_name(&self) -> &'static str {
        "Halftone & CRT Scanline"
    }

    /// Dijalankan setelah Sensor Retro (300) dan sebelum Date Stamp (400) agar teks stempel tetap tajam.
    fn order(&self) -> u16 {
        340
    }

    fn is_enabled(&self, ctx: &RenderContext<'_>) -> bool {
        Self::is_halftone_on(ctx) || Self::is_crt_on(ctx)
    }

    fn apply(&self, frame: &mut RgbaFrame, ctx: &RenderContext<'_>) -> Result<(), CoreError> {
        if Self::is_halftone_on(ctx) {
            let dot_size = Self::param(ctx, KEY_HALFTONE_DOT_SIZE, 6.0).clamp(3.0, 14.0);
            let strength = Self::param(ctx, KEY_HALFTONE_STRENGTH, 0.85).clamp(0.0, 1.0);
            apply_halftone(frame, dot_size, strength);
        }

        if Self::is_crt_on(ctx) {
            let intensity = Self::param(ctx, KEY_CRT_SCANLINE_INTENSITY, 0.45).clamp(0.0, 1.0);
            let pitch = Self::param(ctx, KEY_CRT_SCANLINE_PITCH, 3.0).clamp(2.0, 6.0);
            let phosphor = Self::param(ctx, KEY_CRT_PHOSPHOR_MASK, 0.25).clamp(0.0, 1.0);
            let curvature = Self::param(ctx, KEY_CRT_CURVATURE, 0.2).clamp(0.0, 1.0);
            apply_crt_scanline(frame, intensity, pitch, phosphor, curvature);
        }

        Ok(())
    }
}

/// Filter Halftone berbasis sel dot melingkar (tinta cetak/koran retro) dengan blending warna orisinal.
fn apply_halftone(frame: &mut RgbaFrame, dot_size: f32, strength: f32) {
    let cell = dot_size.round().max(3.0) as u32;
    let w = frame.width;
    let h = frame.height;
    let src = frame.clone();
    let max_radius = (cell as f32) * 0.56;
    let inv_strength = 1.0 - strength;

    let mut cy = 0u32;
    while cy < h {
        let cell_h = (h - cy).min(cell);
        let mut cx = 0u32;
        while cx < w {
            let cell_w = (w - cx).min(cell);

            // Hitung warna & luminansi rata-rata di dalam sel dot
            let mut sum_r = 0u32;
            let mut sum_g = 0u32;
            let mut sum_b = 0u32;
            let count = (cell_w * cell_h).max(1);

            for dy in 0..cell_h {
                for dx in 0..cell_w {
                    let p = src.get_pixel(cx + dx, cy + dy);
                    sum_r += p[0] as u32;
                    sum_g += p[1] as u32;
                    sum_b += p[2] as u32;
                }
            }

            let avg_r = (sum_r / count) as f32;
            let avg_g = (sum_g / count) as f32;
            let avg_b = (sum_b / count) as f32;
            let luma = (0.2126 * avg_r + 0.7152 * avg_g + 0.0722 * avg_b) / 255.0;

            // Semakin gelap area -> semakin besar radius titik tinta (efek cetak halftone)
            let darkness = (1.0 - luma).clamp(0.0, 1.0);
            let dot_radius = darkness.sqrt() * max_radius;
            let center_x = (cell_w as f32 - 1.0) * 0.5;
            let center_y = (cell_h as f32 - 1.0) * 0.5;

            // Warna kertas hangat halus untuk latar belakang di luar dot
            let paper = [238.0_f32, 232.0_f32, 218.0_f32];
            // Warna tinta mewarisi nuansa warna sel sehingga foto berwarna tetap hidup
            let ink = [avg_r * 0.42, avg_g * 0.42, avg_b * 0.42];

            for dy in 0..cell_h {
                for dx in 0..cell_w {
                    let fx = dx as f32 - center_x;
                    let fy = dy as f32 - center_y;
                    let dist = (fx * fx + fy * fy).sqrt();
                    // Anti-aliasing tepi dot 0.75px agar halus di resolusi rendah maupun tinggi
                    let coverage = ((dot_radius - dist) + 0.5).clamp(0.0, 1.0);
                    let ht_r = paper[0] * (1.0 - coverage) + ink[0] * coverage;
                    let ht_g = paper[1] * (1.0 - coverage) + ink[1] * coverage;
                    let ht_b = paper[2] * (1.0 - coverage) + ink[2] * coverage;

                    let orig = src.get_pixel(cx + dx, cy + dy);
                    let out_r = (orig[0] as f32 * inv_strength + ht_r * strength)
                        .clamp(0.0, 255.0)
                        .round() as u8;
                    let out_g = (orig[1] as f32 * inv_strength + ht_g * strength)
                        .clamp(0.0, 255.0)
                        .round() as u8;
                    let out_b = (orig[2] as f32 * inv_strength + ht_b * strength)
                        .clamp(0.0, 255.0)
                        .round() as u8;

                    frame.set_pixel(cx + dx, cy + dy, [out_r, out_g, out_b, orig[3]]);
                }
            }

            cx += cell;
        }
        cy += cell;
    }
}

/// Filter CRT Scanline: kelengkungan barrel opsional, garis scanline horizontal, dan RGB phosphor aperture grille.
fn apply_crt_scanline(
    frame: &mut RgbaFrame,
    scanline_intensity: f32,
    scanline_pitch: f32,
    phosphor_mask: f32,
    curvature: f32,
) {
    let w = frame.width;
    let h = frame.height;
    let src = if curvature > 1e-3 {
        Some(frame.clone())
    } else {
        None
    };

    let pitch = scanline_pitch.round().max(2.0) as u32;
    let half_w = (w as f32 - 1.0).max(1.0) * 0.5;
    let half_h = (h as f32 - 1.0).max(1.0) * 0.5;
    let curve_k = curvature * 0.16;

    for y in 0..h {
        let ny = (y as f32 - half_h) / half_h;
        // Pola garis scanline sinusoida/langkah sesuai pitch piksel
        let phase = (y % pitch) as f32 / (pitch as f32);
        let wave = if phase >= 0.5 { 1.0 - scanline_intensity * 0.72 } else { 1.0 + scanline_intensity * 0.08 };

        for x in 0..w {
            let nx = (x as f32 - half_w) / half_w;

            let base_px = if let Some(ref s) = src {
                // Barrel distortion khas tabung kaca CRT
                let r2 = nx * nx + ny * ny;
                let factor = 1.0 + curve_k * r2;
                let sx = nx * factor;
                let sy = ny * factor;
                if sx.abs() > 1.0 || sy.abs() > 1.0 {
                    // Bezel hitam di luar tepi kaca tabung CRT
                    [10, 10, 12, 255]
                } else {
                    let px_x = ((sx + 1.0) * half_w).round() as i32;
                    let px_y = ((sy + 1.0) * half_h).round() as i32;
                    s.get_pixel_clamped(px_x, px_y)
                }
            } else {
                frame.get_pixel(x, y)
            };

            // Aperture grille RGB phosphor triad (kolom x % 3 menekankan R, G, atau B)
            let (mr, mg, mb) = if phosphor_mask > 1e-3 {
                let boost = 1.0 + phosphor_mask * 0.22;
                let dim = 1.0 - phosphor_mask * 0.22;
                match x % 3 {
                    0 => (boost, dim, dim),
                    1 => (dim, boost, dim),
                    _ => (dim, dim, boost),
                }
            } else {
                (1.0, 1.0, 1.0)
            };

            let r = (base_px[0] as f32 * wave * mr).clamp(0.0, 255.0).round() as u8;
            let g = (base_px[1] as f32 * wave * mg).clamp(0.0, 255.0).round() as u8;
            let b = (base_px[2] as f32 * wave * mb).clamp(0.0, 255.0).round() as u8;
            frame.set_pixel(x, y, [r, g, b, base_px[3]]);
        }
    }
}

pub struct HalftoneCrtModule;

impl FeatureModule for HalftoneCrtModule {
    fn info(&self) -> FeatureModuleInfo {
        FeatureModuleInfo {
            id: "ext_halftone_crt".to_string(),
            display_name: "Halftone & CRT Scanline".to_string(),
            version: opendigicam_domain::CORE_VERSION.to_string(),
            category: "extension".to_string(),
            enabled: true,
            params: vec![
                ParamSpec {
                    key: KEY_HALFTONE_ENABLED.to_string(),
                    label: "Aktifkan Halftone".to_string(),
                    group: "Halftone".to_string(),
                    min: 0.0,
                    max: 1.0,
                    step: 1.0,
                    default_value: 0.0,
                },
                ParamSpec {
                    key: KEY_HALFTONE_DOT_SIZE.to_string(),
                    label: "Ukuran Dot Halftone".to_string(),
                    group: "Halftone".to_string(),
                    min: 3.0,
                    max: 14.0,
                    step: 1.0,
                    default_value: 6.0,
                },
                ParamSpec {
                    key: KEY_HALFTONE_STRENGTH.to_string(),
                    label: "Kekuatan Halftone".to_string(),
                    group: "Halftone".to_string(),
                    min: 0.0,
                    max: 1.0,
                    step: 0.05,
                    default_value: 0.85,
                },
                ParamSpec {
                    key: KEY_CRT_ENABLED.to_string(),
                    label: "Aktifkan CRT Scanline".to_string(),
                    group: "CRT Scanline".to_string(),
                    min: 0.0,
                    max: 1.0,
                    step: 1.0,
                    default_value: 0.0,
                },
                ParamSpec {
                    key: KEY_CRT_SCANLINE_INTENSITY.to_string(),
                    label: "Intensitas Scanline".to_string(),
                    group: "CRT Scanline".to_string(),
                    min: 0.0,
                    max: 1.0,
                    step: 0.05,
                    default_value: 0.45,
                },
                ParamSpec {
                    key: KEY_CRT_SCANLINE_PITCH.to_string(),
                    label: "Jarak Garis Scanline (px)".to_string(),
                    group: "CRT Scanline".to_string(),
                    min: 2.0,
                    max: 6.0,
                    step: 1.0,
                    default_value: 3.0,
                },
                ParamSpec {
                    key: KEY_CRT_PHOSPHOR_MASK.to_string(),
                    label: "RGB Phosphor Mask".to_string(),
                    group: "CRT Scanline".to_string(),
                    min: 0.0,
                    max: 1.0,
                    step: 0.05,
                    default_value: 0.25,
                },
                ParamSpec {
                    key: KEY_CRT_CURVATURE.to_string(),
                    label: "Kelengkungan Tabung CRT".to_string(),
                    group: "CRT Scanline".to_string(),
                    min: 0.0,
                    max: 1.0,
                    step: 0.05,
                    default_value: 0.2,
                },
            ],
        }
    }

    fn effect_stage(&self) -> Option<Arc<dyn ImageEffectStage>> {
        Some(Arc::new(HalftoneCrtStage))
    }
}
