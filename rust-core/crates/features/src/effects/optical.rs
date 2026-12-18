//! Tahap Efek 200: Karakter Optik Lensa Jadul (Softness/Sharpen, Bloom/Halation, Chromatic Aberration, Vignette).

use std::sync::Arc;

use opendigicam_domain::{
    CoreError, FeatureModule, FeatureModuleInfo, ImageEffectStage, ParamSpec, RenderContext,
    RgbaFrame,
};

pub struct OpticalStage;

impl ImageEffectStage for OpticalStage {
    fn id(&self) -> &'static str {
        "effect_optical"
    }

    fn display_name(&self) -> &'static str {
        "Optical Lens Effects"
    }

    fn order(&self) -> u16 {
        200
    }

    fn is_enabled(&self, ctx: &RenderContext<'_>) -> bool {
        let e = ctx.effects;
        e.softness.abs() > 1e-4
            || e.bloom > 1e-4
            || e.chromatic_aberration > 1e-4
            || e.vignette > 1e-4
    }

    fn apply(&self, frame: &mut RgbaFrame, ctx: &RenderContext<'_>) -> Result<(), CoreError> {
        let e = ctx.effects;

        if e.softness.abs() > 1e-4 {
            apply_softness_or_sharpen(frame, e.softness);
        }

        if e.bloom > 1e-4 {
            apply_bloom(frame, e.bloom, ctx.is_preview);
        }

        if e.chromatic_aberration > 1e-4 {
            apply_chromatic_aberration(frame, e.chromatic_aberration);
        }

        if e.vignette > 1e-4 {
            apply_vignette(frame, e.vignette);
        }

        Ok(())
    }
}

/// Separable horizontal + vertical box blur pada buffer RGBA untuk softness, sharpen, dan bloom.
fn box_blur_rgba(src: &[u8], width: usize, height: usize, radius: usize) -> Vec<u8> {
    if radius == 0 || width == 0 || height == 0 {
        return src.to_vec();
    }
    let mut horiz = vec![0u8; src.len()];
    let mut out = vec![0u8; src.len()];
    let window = (radius * 2 + 1) as u32;

    // Pass horizontal dengan sliding window O(W*H)
    for y in 0..height {
        let row_base = y * width * 4;
        let mut sum_r: u32 = 0;
        let mut sum_g: u32 = 0;
        let mut sum_b: u32 = 0;

        for offset in -(radius as isize)..=(radius as isize) {
            let sx = offset.clamp(0, (width as isize) - 1) as usize;
            let idx = row_base + sx * 4;
            sum_r += src[idx] as u32;
            sum_g += src[idx + 1] as u32;
            sum_b += src[idx + 2] as u32;
        }

        for x in 0..width {
            let dst = row_base + x * 4;
            horiz[dst] = (sum_r / window) as u8;
            horiz[dst + 1] = (sum_g / window) as u8;
            horiz[dst + 2] = (sum_b / window) as u8;
            horiz[dst + 3] = src[dst + 3];

            let remove_x = (x as isize - radius as isize).clamp(0, (width as isize) - 1) as usize;
            let add_x = (x as isize + radius as isize + 1).clamp(0, (width as isize) - 1) as usize;
            let rem_idx = row_base + remove_x * 4;
            let add_idx = row_base + add_x * 4;

            sum_r = sum_r + src[add_idx] as u32 - src[rem_idx] as u32;
            sum_g = sum_g + src[add_idx + 1] as u32 - src[rem_idx + 1] as u32;
            sum_b = sum_b + src[add_idx + 2] as u32 - src[rem_idx + 2] as u32;
        }
    }

    // Pass vertikal dengan sliding window O(W*H)
    for x in 0..width {
        let mut sum_r: u32 = 0;
        let mut sum_g: u32 = 0;
        let mut sum_b: u32 = 0;

        for offset in -(radius as isize)..=(radius as isize) {
            let sy = offset.clamp(0, (height as isize) - 1) as usize;
            let idx = (sy * width + x) * 4;
            sum_r += horiz[idx] as u32;
            sum_g += horiz[idx + 1] as u32;
            sum_b += horiz[idx + 2] as u32;
        }

        for y in 0..height {
            let dst = (y * width + x) * 4;
            out[dst] = (sum_r / window) as u8;
            out[dst + 1] = (sum_g / window) as u8;
            out[dst + 2] = (sum_b / window) as u8;
            out[dst + 3] = horiz[dst + 3];

            let remove_y = (y as isize - radius as isize).clamp(0, (height as isize) - 1) as usize;
            let add_y = (y as isize + radius as isize + 1).clamp(0, (height as isize) - 1) as usize;
            let rem_idx = (remove_y * width + x) * 4;
            let add_idx = (add_y * width + x) * 4;

            sum_r = sum_r + horiz[add_idx] as u32 - horiz[rem_idx] as u32;
            sum_g = sum_g + horiz[add_idx + 1] as u32 - horiz[rem_idx + 1] as u32;
            sum_b = sum_b + horiz[add_idx + 2] as u32 - horiz[rem_idx + 2] as u32;
        }
    }

    out
}

fn apply_softness_or_sharpen(frame: &mut RgbaFrame, softness: f32) {
    let w = frame.width as usize;
    let h = frame.height as usize;
    let radius = if softness > 0.5 { 2 } else { 1 };
    let blurred = box_blur_rgba(&frame.data, w, h, radius);

    if softness > 0.0 {
        let mix = softness.clamp(0.0, 1.0);
        let inv = 1.0 - mix;
        for (px, bpx) in frame.data.chunks_exact_mut(4).zip(blurred.chunks_exact(4)) {
            px[0] = (px[0] as f32 * inv + bpx[0] as f32 * mix).round() as u8;
            px[1] = (px[1] as f32 * inv + bpx[1] as f32 * mix).round() as u8;
            px[2] = (px[2] as f32 * inv + bpx[2] as f32 * mix).round() as u8;
        }
    } else {
        // Unsharp mask saat softness bernilai negatif
        let amount = (-softness).clamp(0.0, 1.0) * 1.4;
        for (px, bpx) in frame.data.chunks_exact_mut(4).zip(blurred.chunks_exact(4)) {
            for c in 0..3 {
                let orig = px[c] as f32;
                let blur = bpx[c] as f32;
                let sharp = orig + (orig - blur) * amount;
                px[c] = sharp.clamp(0.0, 255.0).round() as u8;
            }
        }
    }
}

fn apply_bloom(frame: &mut RgbaFrame, amount: f32, is_preview: bool) {
    let w = frame.width as usize;
    let h = frame.height as usize;
    let mut highlights = vec![0u8; frame.data.len()];
    const THRESHOLD: f32 = 184.0; // ~72% luminansi

    for (src, dst) in frame.data.chunks_exact(4).zip(highlights.chunks_exact_mut(4)) {
        let luma = 0.2126 * src[0] as f32 + 0.7152 * src[1] as f32 + 0.0722 * src[2] as f32;
        if luma > THRESHOLD {
            let factor = ((luma - THRESHOLD) / (255.0 - THRESHOLD)).clamp(0.0, 1.0);
            dst[0] = (src[0] as f32 * factor).round() as u8;
            dst[1] = (src[1] as f32 * factor).round() as u8;
            dst[2] = (src[2] as f32 * factor).round() as u8;
            dst[3] = 255;
        }
    }

    let base_radius = ((w.min(h) as f32) * 0.015).round() as usize;
    let radius = base_radius.clamp(2, if is_preview { 6 } else { 12 });
    let glow_pass1 = box_blur_rgba(&highlights, w, h, radius);
    let glow = if is_preview {
        glow_pass1
    } else {
        box_blur_rgba(&glow_pass1, w, h, radius)
    };

    let strength = amount * 0.85;
    for (px, gpx) in frame.data.chunks_exact_mut(4).zip(glow.chunks_exact(4)) {
        // Sentuhan halation sedikit hangat khas lensa plastik/digicam lama
        let r = px[0] as f32 + gpx[0] as f32 * strength * 1.06;
        let g = px[1] as f32 + gpx[1] as f32 * strength;
        let b = px[2] as f32 + gpx[2] as f32 * strength * 0.94;
        px[0] = r.min(255.0).round() as u8;
        px[1] = g.min(255.0).round() as u8;
        px[2] = b.min(255.0).round() as u8;
    }
}

fn apply_chromatic_aberration(frame: &mut RgbaFrame, shift_px: f32) {
    let w = frame.width as i32;
    let h = frame.height as i32;
    let src = frame.clone();
    let cx = (w as f32 - 1.0) * 0.5;
    let cy = (h as f32 - 1.0) * 0.5;
    let inv_cx = if cx > 0.0 { 1.0 / cx } else { 0.0 };
    let inv_cy = if cy > 0.0 { 1.0 / cy } else { 0.0 };

    for y in 0..h {
        let ny = (y as f32 - cy) * inv_cy;
        for x in 0..w {
            let nx = (x as f32 - cx) * inv_cx;
            // Pergeseran radial proporsional terhadap jarak dari pusat optik lensa
            let dx_r = (nx * shift_px).round() as i32;
            let dy_r = (ny * shift_px * 0.5).round() as i32;
            let dx_b = (-nx * shift_px).round() as i32;
            let dy_b = (-ny * shift_px * 0.5).round() as i32;

            let r = src.get_pixel_clamped(x + dx_r, y + dy_r)[0];
            let g_px = src.get_pixel(x as u32, y as u32);
            let b = src.get_pixel_clamped(x + dx_b, y + dy_b)[2];

            frame.set_pixel(x as u32, y as u32, [r, g_px[1], b, g_px[3]]);
        }
    }
}

fn apply_vignette(frame: &mut RgbaFrame, strength: f32) {
    let w = frame.width as f32;
    let h = frame.height as f32;
    let cx = (w - 1.0) * 0.5;
    let cy = (h - 1.0) * 0.5;
    let inv_cx = if cx > 0.0 { 1.0 / cx } else { 0.0 };
    let inv_cy = if cy > 0.0 { 1.0 / cy } else { 0.0 };

    for y in 0..frame.height {
        let ny = (y as f32 - cy) * inv_cy;
        let ny2 = ny * ny;
        for x in 0..frame.width {
            let nx = (x as f32 - cx) * inv_cx;
            let dist2 = (nx * nx + ny2) * 0.5; // 0 di tengah, ~1 di sudut
            let falloff = (1.0 - strength * 0.78 * dist2 * dist2).clamp(0.15, 1.0);
            let idx = frame.pixel_index(x, y);
            frame.data[idx] = (frame.data[idx] as f32 * falloff).round() as u8;
            frame.data[idx + 1] = (frame.data[idx + 1] as f32 * falloff).round() as u8;
            frame.data[idx + 2] = (frame.data[idx + 2] as f32 * falloff).round() as u8;
        }
    }
}

pub struct OpticalModule;

impl FeatureModule for OpticalModule {
    fn info(&self) -> FeatureModuleInfo {
        FeatureModuleInfo {
            id: "effect_optical".to_string(),
            display_name: "Optical Lens Effects".to_string(),
            version: opendigicam_domain::CORE_VERSION.to_string(),
            category: "effect".to_string(),
            enabled: true,
            params: vec![
                ParamSpec {
                    key: "softness".to_string(),
                    label: "Softness / Sharpen".to_string(),
                    group: "Optik".to_string(),
                    min: -1.0,
                    max: 1.0,
                    step: 0.05,
                    default_value: 0.1,
                },
                ParamSpec {
                    key: "bloom".to_string(),
                    label: "Bloom / Halation".to_string(),
                    group: "Optik".to_string(),
                    min: 0.0,
                    max: 1.0,
                    step: 0.05,
                    default_value: 0.15,
                },
                ParamSpec {
                    key: "chromatic_aberration".to_string(),
                    label: "Chromatic Aberration".to_string(),
                    group: "Optik".to_string(),
                    min: 0.0,
                    max: 8.0,
                    step: 0.2,
                    default_value: 0.6,
                },
                ParamSpec {
                    key: "vignette".to_string(),
                    label: "Vignette".to_string(),
                    group: "Optik".to_string(),
                    min: 0.0,
                    max: 1.0,
                    step: 0.05,
                    default_value: 0.22,
                },
            ],
        }
    }

    fn effect_stage(&self) -> Option<Arc<dyn ImageEffectStage>> {
        Some(Arc::new(OpticalStage))
    }
}
