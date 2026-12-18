//! Kumpulan tahap efek visual dan codec gambar untuk OpenDigiCam.

#[cfg(feature = "effect_color_grade")]
pub mod color_grade;
pub mod jpeg_codec;
#[cfg(feature = "effect_optical")]
pub mod optical;
#[cfg(feature = "effect_sensor_retro")]
pub mod sensor_retro;
