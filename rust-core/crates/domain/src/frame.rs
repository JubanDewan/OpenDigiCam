//! Representasi frame RGBA8888, dimensi, aspek rasio, dan algoritma resize.

use serde::{Deserialize, Serialize};

use crate::error::CoreError;

pub const MIN_RESOLUTION_DIM: u32 = 64;
pub const MAX_RESOLUTION_DIM: u32 = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dimensions {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AspectRatio {
    #[default]
    Ratio4x3,
    Ratio1x1,
    Ratio16x9,
}

impl AspectRatio {
    pub fn as_db_str(self) -> &'static str {
        match self {
            Self::Ratio4x3 => "ratio_4_3",
            Self::Ratio1x1 => "ratio_1_1",
            Self::Ratio16x9 => "ratio_16_9",
        }
    }

    pub fn from_db_str(value: &str) -> Result<Self, CoreError> {
        match value {
            "ratio_4_3" => Ok(Self::Ratio4x3),
            "ratio_1_1" => Ok(Self::Ratio1x1),
            "ratio_16_9" => Ok(Self::Ratio16x9),
            other => Err(CoreError::invalid_param(
                "aspect_ratio",
                format!("nilai tidak dikenal: '{other}'"),
            )),
        }
    }

    /// Rasio sisi panjang / sisi pendek (selalu >= 1.0).
    pub fn long_to_short(self) -> (u32, u32) {
        match self {
            Self::Ratio4x3 => (4, 3),
            Self::Ratio1x1 => (1, 1),
            Self::Ratio16x9 => (16, 9),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ResizeFilter {
    Nearest,
    #[default]
    Bilinear,
    Lanczos,
}

impl ResizeFilter {
    pub fn as_db_str(self) -> &'static str {
        match self {
            Self::Nearest => "nearest",
            Self::Bilinear => "bilinear",
            Self::Lanczos => "lanczos",
        }
    }

    pub fn from_db_str(value: &str) -> Result<Self, CoreError> {
        match value {
            "nearest" => Ok(Self::Nearest),
            "bilinear" => Ok(Self::Bilinear),
            "lanczos" => Ok(Self::Lanczos),
            other => Err(CoreError::invalid_param(
                "resize_filter",
                format!("nilai tidak dikenal: '{other}'"),
            )),
        }
    }
}

/// Spesifikasi resolusi target kamera / editor galeri.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolutionSpec {
    pub width: u32,
    pub height: u32,
    pub resize_filter: ResizeFilter,
    pub aspect_ratio: AspectRatio,
}

impl Default for ResolutionSpec {
    fn default() -> Self {
        // Default klasik 0.3 MP VGA
        Self {
            width: 640,
            height: 480,
            resize_filter: ResizeFilter::Bilinear,
            aspect_ratio: AspectRatio::Ratio4x3,
        }
    }
}

impl ResolutionSpec {
    pub fn validate(&self) -> Result<(), CoreError> {
        if !(MIN_RESOLUTION_DIM..=MAX_RESOLUTION_DIM).contains(&self.width) {
            return Err(CoreError::invalid_param(
                "resolution.width",
                format!(
                    "harus antara {MIN_RESOLUTION_DIM} dan {MAX_RESOLUTION_DIM}, diterima {}",
                    self.width
                ),
            ));
        }
        if !(MIN_RESOLUTION_DIM..=MAX_RESOLUTION_DIM).contains(&self.height) {
            return Err(CoreError::invalid_param(
                "resolution.height",
                format!(
                    "harus antara {MIN_RESOLUTION_DIM} dan {MAX_RESOLUTION_DIM}, diterima {}",
                    self.height
                ),
            ));
        }
        Ok(())
    }
}

/// Buffer gambar RGBA8888 (4 byte per piksel, row-major) tervalidasi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbaFrame {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

impl RgbaFrame {
    pub fn new(width: u32, height: u32, data: Vec<u8>) -> Result<Self, CoreError> {
        if width == 0 || height == 0 {
            return Err(CoreError::invalid_frame(
                "width dan height frame harus lebih besar dari 0",
            ));
        }
        let expected = (width as usize)
            .checked_mul(height as usize)
            .and_then(|px| px.checked_mul(4))
            .ok_or_else(|| CoreError::invalid_frame("dimensi frame melebihi batas ukuran memori"))?;

        if data.len() != expected {
            return Err(CoreError::invalid_frame(format!(
                "panjang buffer RGBA tidak cocok: diharapkan {expected} byte ({width}x{height}x4), diterima {} byte",
                data.len()
            )));
        }

        Ok(Self {
            width,
            height,
            data,
        })
    }

    pub fn filled(width: u32, height: u32, rgba: [u8; 4]) -> Result<Self, CoreError> {
        if width == 0 || height == 0 {
            return Err(CoreError::invalid_frame(
                "width dan height frame harus lebih besar dari 0",
            ));
        }
        let pixels = (width as usize)
            .checked_mul(height as usize)
            .ok_or_else(|| CoreError::invalid_frame("dimensi frame overflow"))?;
        let mut data = Vec::with_capacity(pixels * 4);
        for _ in 0..pixels {
            data.extend_from_slice(&rgba);
        }
        Ok(Self {
            width,
            height,
            data,
        })
    }

    #[inline]
    pub fn pixel_index(&self, x: u32, y: u32) -> usize {
        ((y as usize) * (self.width as usize) + (x as usize)) * 4
    }

    #[inline]
    pub fn get_pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let idx = self.pixel_index(x, y);
        [
            self.data[idx],
            self.data[idx + 1],
            self.data[idx + 2],
            self.data[idx + 3],
        ]
    }

    #[inline]
    pub fn get_pixel_clamped(&self, x: i32, y: i32) -> [u8; 4] {
        let cx = x.clamp(0, (self.width as i32) - 1) as u32;
        let cy = y.clamp(0, (self.height as i32) - 1) as u32;
        self.get_pixel(cx, cy)
    }

    #[inline]
    pub fn set_pixel(&mut self, x: u32, y: u32, rgba: [u8; 4]) {
        if x < self.width && y < self.height {
            let idx = self.pixel_index(x, y);
            self.data[idx] = rgba[0];
            self.data[idx + 1] = rgba[1];
            self.data[idx + 2] = rgba[2];
            self.data[idx + 3] = rgba[3];
        }
    }
}
