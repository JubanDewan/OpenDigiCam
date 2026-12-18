//! Error terstruktur domain untuk seluruh workspace OpenDigiCam.

use thiserror::Error;

/// Error utama yang dihasilkan seluruh lapisan Rust Core dan dipetakan ke FFI.
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("Parameter tidak valid ({field}): {reason}")]
    InvalidParameter { field: String, reason: String },

    #[error("Buffer frame tidak valid: {reason}")]
    InvalidFrame { reason: String },

    #[error("Gagal memproses codec gambar: {reason}")]
    ImageCodec { reason: String },

    #[error("Kesalahan penyimpanan SQLite: {reason}")]
    Storage { reason: String },

    #[error("Data tidak ditemukan ({entity}): {id}")]
    NotFound { entity: String, id: String },

    #[error("Preset bawaan '{id}' tidak dapat dihapus; duplikasikan menjadi preset kustom terlebih dahulu")]
    ReadOnlyPreset { id: String },

    #[error("Sesi video '{session_id}' tidak ditemukan atau sudah selesai")]
    SessionNotFound { session_id: String },

    #[error("Gagal serialisasi/deserialisasi data: {reason}")]
    Serialization { reason: String },

    #[error("Kesalahan internal native (panic tertangkap): {reason}")]
    InternalPanic { reason: String },
}

impl CoreError {
    pub fn invalid_param(field: impl Into<String>, reason: impl Into<String>) -> Self {
        Self::InvalidParameter {
            field: field.into(),
            reason: reason.into(),
        }
    }

    pub fn invalid_frame(reason: impl Into<String>) -> Self {
        Self::InvalidFrame {
            reason: reason.into(),
        }
    }

    pub fn image_codec(reason: impl Into<String>) -> Self {
        Self::ImageCodec {
            reason: reason.into(),
        }
    }

    pub fn storage(reason: impl Into<String>) -> Self {
        Self::Storage {
            reason: reason.into(),
        }
    }
}
