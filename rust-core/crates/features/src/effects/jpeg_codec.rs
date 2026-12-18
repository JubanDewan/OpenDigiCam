//! Codec gambar pure-Rust: decode JPEG/PNG/WebP dan encode JPEG dengan kontrol kualitas retro (10..=100).

use chrono::{DateTime, Local, Utc};
use image::codecs::jpeg::JpegEncoder;
use image::ExtendedColorType;
use opendigicam_domain::{CoreError, RgbaFrame};

#[derive(Debug, Clone)]
pub struct EncodedPhotoOutput {
    pub jpeg_bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub suggested_file_name: String,
}

/// Mendekode byte JPEG/PNG/WebP menjadi `RgbaFrame` tervalidasi.
pub fn decode_image_bytes(bytes: &[u8]) -> Result<RgbaFrame, CoreError> {
    if bytes.is_empty() {
        return Err(CoreError::image_codec("buffer input gambar kosong"));
    }
    let dynamic = image::load_from_memory(bytes)
        .map_err(|err| CoreError::image_codec(format!("gagal decode gambar: {err}")))?;
    let rgba = dynamic.to_rgba8();
    let (w, h) = rgba.dimensions();
    RgbaFrame::new(w, h, rgba.into_raw())
}

/// Meng-encode `RgbaFrame` ke JPEG dengan kualitas terkontrol (10..=100).
pub fn encode_jpeg(frame: &RgbaFrame, quality: u8) -> Result<Vec<u8>, CoreError> {
    let clamped_q = quality.clamp(10, 100);
    let rgb_len = (frame.width as usize) * (frame.height as usize) * 3;
    let mut rgb = Vec::with_capacity(rgb_len);
    for px in frame.data.chunks_exact(4) {
        rgb.push(px[0]);
        rgb.push(px[1]);
        rgb.push(px[2]);
    }

    let mut out = Vec::with_capacity(rgb_len / 4);
    let mut encoder = JpegEncoder::new_with_quality(&mut out, clamped_q);
    encoder
        .encode(&rgb, frame.width, frame.height, ExtendedColorType::Rgb8)
        .map_err(|err| CoreError::image_codec(format!("gagal encode JPEG: {err}")))?;
    Ok(out)
}

/// Menghasilkan nama file standar OpenDigiCam berdasarkan timestamp.
pub fn suggested_photo_filename(prefix: &str, timestamp_secs: i64) -> String {
    let dt = DateTime::<Utc>::from_timestamp(timestamp_secs, 0)
        .map(|u| u.with_timezone(&Local))
        .unwrap_or_else(Local::now);
    format!("{prefix}_{}.jpg", dt.format("%Y%m%d_%H%M%S"))
}
