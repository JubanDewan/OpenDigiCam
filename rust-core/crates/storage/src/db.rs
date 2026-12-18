//! Pembungkus koneksi SQLite yang aman terhadap multi-thread dengan WAL mode.

use std::path::Path;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use opendigicam_domain::CoreError;
use rusqlite::Connection;

use crate::migrations::run_migrations;

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    /// Membuka atau membuat file SQLite lokal, mengaktifkan WAL mode, dan menjalankan migrasi.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, CoreError> {
        let path_ref = path.as_ref();
        if let Some(parent) = path_ref.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|err| {
                    CoreError::storage(format!(
                        "gagal membuat direktori database '{}': {err}",
                        parent.display()
                    ))
                })?;
            }
        }

        let mut conn = Connection::open(path_ref).map_err(|err| {
            CoreError::storage(format!(
                "gagal membuka SQLite '{}': {err}",
                path_ref.display()
            ))
        })?;
        configure_connection(&mut conn, true)?;
        run_migrations(&mut conn)?;

        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// Membuka database SQLite di memori (digunakan untuk unit & integration test).
    pub fn open_in_memory() -> Result<Self, CoreError> {
        let mut conn = Connection::open_in_memory()
            .map_err(|err| CoreError::storage(format!("gagal membuka SQLite in-memory: {err}")))?;
        configure_connection(&mut conn, false)?;
        run_migrations(&mut conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub fn lock(&self) -> Result<MutexGuard<'_, Connection>, CoreError> {
        self.conn.lock().map_err(|_| CoreError::InternalPanic {
            reason: "mutex koneksi SQLite dalam kondisi poisoned".to_string(),
        })
    }

    pub fn sqlite_version(&self) -> Result<String, CoreError> {
        let conn = self.lock()?;
        conn.query_row("SELECT sqlite_version()", [], |row| row.get(0))
            .map_err(|err| CoreError::storage(format!("gagal membaca sqlite_version: {err}")))
    }
}

fn configure_connection(conn: &mut Connection, enable_wal: bool) -> Result<(), CoreError> {
    conn.busy_timeout(Duration::from_secs(5))
        .map_err(|err| CoreError::storage(format!("gagal mengatur busy_timeout: {err}")))?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")
        .map_err(|err| CoreError::storage(format!("gagal mengaktifkan foreign_keys: {err}")))?;
    if enable_wal {
        conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;")
            .map_err(|err| CoreError::storage(format!("gagal mengaktifkan WAL mode: {err}")))?;
    }
    Ok(())
}
