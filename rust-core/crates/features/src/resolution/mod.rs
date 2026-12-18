//! Modul fitur Resolusi Kustom: rotasi orientasi sensor, mirror kamera depan,
//! crop aspek rasio (4:3 / 1:1 / 16:9), dan downscale (Nearest / Bilinear / Lanczos).

use image::imageops::{resize, FilterType};
use image::RgbaImage;
use opendigicam_domain::{
    AspectRatio, CoreError, Dimensions, FeatureModule, FeatureModuleInfo, ParamSpec, ResizeFilter,
    ResolutionSpec, RgbaFrame,
};

pub struct ResolutionModule;

impl FeatureModule for ResolutionModule {
    fn info(&self) -> FeatureModuleInfo {
        FeatureModuleInfo {
            id: "resolution".to_string(),
            display_name: "Custom Camera Resolution".to_string(),
            version: opendigicam_domain::CORE_VERSION.to_string(),
            category: "geometry".to_string(),
            enabled: true,
            params: vec![
                ParamSpec {
                    key: "resolution.width".to_string(),
                    label: "Lebar Target (px)".to_string(),
                    group: "Resolusi".to_string(),
                    min: 64.0,
                    max: 4096.0,
                    step: 16.0,
                    default_value: 640.0,
                },
                ParamSpec {
                    key: "resolution.height".to_string(),
                    label: "Tinggi Target (px)".to_string(),
                    group: "Resolusi".to_string(),
                    min: 64.0,
                    max: 4096.0,
                    step: 16.0,
                    default_value: 480.0,
                },
            ],
        }
    }
}

/// Memutar frame sebesar 0/90/180/270 derajat searah jarum jam dan mencerminkan horizontal bila diminta.
pub fn orient_frame(
    frame: &RgbaFrame,
    rotation_deg: u16,
    mirror_x: bool,
) -> Result<RgbaFrame, CoreError> {
    let norm = rotation_deg % 360;
    if !matches!(norm, 0 | 90 | 180 | 270) {
        return Err(CoreError::invalid_param(
            "rotation_deg",
            format!("rotasi harus kelipatan 90 (0/90/180/270), diterima {rotation_deg}"),
        ));
    }

    if norm == 0 && !mirror_x {
        return Ok(frame.clone());
    }

    let (out_w, out_h) = match norm {
        90 | 270 => (frame.height, frame.width),
        _ => (frame.width, frame.height),
    };

    let mut out = vec![0u8; (out_w as usize) * (out_h as usize) * 4];
    let src_w = frame.width as usize;
    let src_h = frame.height as usize;
    let dst_w = out_w as usize;
    let dst_h = out_h as usize;

    for sy in 0..src_h {
        for sx in 0..src_w {
            let (mut dx, dy) = match norm {
                0 => (sx, sy),
                90 => (dst_w - 1 - sy, sx),
                180 => (dst_w - 1 - sx, dst_h - 1 - sy),
                270 => (sy, dst_h - 1 - sx),
                _ => unreachable!(),
            };
            if mirror_x {
                dx = dst_w - 1 - dx;
            }
            let src_idx = (sy * src_w + sx) * 4;
            let dst_idx = (dy * dst_w + dx) * 4;
            out[dst_idx..dst_idx + 4].copy_from_slice(&frame.data[src_idx..src_idx + 4]);
        }
    }

    RgbaFrame::new(out_w, out_h, out)
}

/// Memotong area tengah frame agar sesuai aspek rasio target, dengan tetap mempertahankan orientasi potret/lanskap.
pub fn crop_to_aspect_ratio(
    frame: &RgbaFrame,
    aspect_ratio: AspectRatio,
) -> Result<RgbaFrame, CoreError> {
    let (long_r, short_r) = aspect_ratio.long_to_short();
    let is_portrait = frame.height > frame.width;
    let (target_num, target_den) = if is_portrait {
        (short_r as f64, long_r as f64)
    } else {
        (long_r as f64, short_r as f64)
    };
    let target_ratio = target_num / target_den;
    let current_ratio = (frame.width as f64) / (frame.height as f64);

    if (current_ratio - target_ratio).abs() < 0.005 {
        return Ok(frame.clone());
    }

    let (crop_w, crop_h) = if current_ratio > target_ratio {
        let new_w = ((frame.height as f64) * target_ratio).round().max(1.0) as u32;
        (new_w.min(frame.width), frame.height)
    } else {
        let new_h = ((frame.width as f64) / target_ratio).round().max(1.0) as u32;
        (frame.width, new_h.min(frame.height))
    };

    let offset_x = (frame.width - crop_w) / 2;
    let offset_y = (frame.height - crop_h) / 2;

    let mut out = vec![0u8; (crop_w as usize) * (crop_h as usize) * 4];
    let src_stride = (frame.width as usize) * 4;
    let dst_stride = (crop_w as usize) * 4;
    let x_byte = (offset_x as usize) * 4;

    for row in 0..(crop_h as usize) {
        let src_start = ((offset_y as usize) + row) * src_stride + x_byte;
        let dst_start = row * dst_stride;
        out[dst_start..dst_start + dst_stride]
            .copy_from_slice(&frame.data[src_start..src_start + dst_stride]);
    }

    RgbaFrame::new(crop_w, crop_h, out)
}

/// Menghitung dimensi output aktual berdasarkan orientasi frame terpotong, aspek rasio, dan spesifikasi resolusi.
pub fn compute_target_dimensions(
    cropped_w: u32,
    cropped_h: u32,
    spec: ResolutionSpec,
) -> Dimensions {
    let long_edge = spec.width.max(spec.height);
    let short_edge = spec.width.min(spec.height);
    let is_portrait = cropped_h > cropped_w;

    match spec.aspect_ratio {
        AspectRatio::Ratio1x1 => {
            let side = short_edge.max(64);
            Dimensions {
                width: side,
                height: side,
            }
        }
        AspectRatio::Ratio4x3 | AspectRatio::Ratio16x9 => {
            let (ar_long, ar_short) = spec.aspect_ratio.long_to_short();
            // Jika input custom WxH sudah hampir cocok dengan aspek rasio yang dipilih, gunakan persis.
            let spec_ratio = (long_edge as f64) / (short_edge as f64);
            let target_ratio = (ar_long as f64) / (ar_short as f64);
            let (final_long, final_short) = if (spec_ratio - target_ratio).abs() < 0.03 {
                (long_edge, short_edge)
            } else {
                let computed_short = ((long_edge as f64) * (ar_short as f64) / (ar_long as f64))
                    .round()
                    .max(64.0) as u32;
                (long_edge, computed_short)
            };

            if is_portrait {
                Dimensions {
                    width: final_short,
                    height: final_long,
                }
            } else {
                Dimensions {
                    width: final_long,
                    height: final_short,
                }
            }
        }
    }
}

/// Mengubah ukuran frame RGBA menggunakan filter yang dipilih (Nearest / Bilinear / Lanczos).
pub fn resize_frame(
    frame: &RgbaFrame,
    target_w: u32,
    target_h: u32,
    filter: ResizeFilter,
) -> Result<RgbaFrame, CoreError> {
    if frame.width == target_w && frame.height == target_h {
        return Ok(frame.clone());
    }
    let img = RgbaImage::from_raw(frame.width, frame.height, frame.data.clone())
        .ok_or_else(|| CoreError::invalid_frame("gagal membangun RgbaImage untuk resize"))?;

    let filter_type = match filter {
        ResizeFilter::Nearest => FilterType::Nearest,
        ResizeFilter::Bilinear => FilterType::Triangle,
        ResizeFilter::Lanczos => FilterType::Lanczos3,
    };

    let resized = resize(&img, target_w, target_h, filter_type);
    RgbaFrame::new(target_w, target_h, resized.into_raw())
}

/// Menjalankan seluruh tahap geometri: orientasi -> crop aspek rasio -> custom resolusi.
pub fn prepare_frame_resolution(
    frame: &RgbaFrame,
    rotation_deg: u16,
    mirror_x: bool,
    spec: ResolutionSpec,
) -> Result<RgbaFrame, CoreError> {
    spec.validate()?;
    let oriented = orient_frame(frame, rotation_deg, mirror_x)?;
    let cropped = crop_to_aspect_ratio(&oriented, spec.aspect_ratio)?;
    let target = compute_target_dimensions(cropped.width, cropped.height, spec);
    resize_frame(&cropped, target.width, target.height, spec.resize_filter)
}

/// Mengubah dimensi ke bilangan genap (wajib untuk hardware encoder H.264 MediaCodec Android).
pub fn ensure_even_dimensions(dims: Dimensions) -> Dimensions {
    Dimensions {
        width: (dims.width & !1).max(64),
        height: (dims.height & !1).max(64),
    }
}
