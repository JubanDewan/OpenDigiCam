//! Pelindung batas FFI: inisialisasi logger Android, panic guard (`catch_unwind`),
//! dan eksekusi tugas CPU-berat pada thread pool blocking Tokio.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Once;

use crate::types::CoreFfiError;

static LOGGER_INIT: Once = Once::new();

pub fn init_platform_logger() {
    LOGGER_INIT.call_once(|| {
        #[cfg(target_os = "android")]
        {
            android_logger::init_once(
                android_logger::Config::default()
                    .with_max_level(log::LevelFilter::Info)
                    .with_tag("OpenDigiCamCore"),
            );
        }
    });
}

fn extract_panic_message(payload: Box<dyn std::any::Any + Send>) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "panic native tidak diketahui".to_string())
}

/// Menjalankan fungsi sinkron di dalam `catch_unwind` agar panic tidak pernah melintasi FFI.
pub fn guard_ffi<T, F>(f: F) -> Result<T, CoreFfiError>
where
    F: FnOnce() -> Result<T, CoreFfiError>,
{
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(res) => res,
        Err(payload) => Err(CoreFfiError::InternalPanic {
            detail: extract_panic_message(payload),
        }),
    }
}

/// Menjalankan pekerjaan CPU/IO berat secara asinkron di thread pool blocking Tokio dengan panic guard.
pub async fn spawn_guarded_blocking<T, F>(f: F) -> Result<T, CoreFfiError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, CoreFfiError> + Send + 'static,
{
    let handle = tokio::task::spawn_blocking(move || guard_ffi(f));
    match handle.await {
        Ok(inner) => inner,
        Err(join_err) => Err(CoreFfiError::InternalPanic {
            detail: format!("task blocking Tokio gagal: {join_err}"),
        }),
    }
}
