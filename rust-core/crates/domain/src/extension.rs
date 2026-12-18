//! Desain Extension Point berbasis trait `FeatureModule` dan `FeatureRegistry`.
//! Modul fitur baru di masa depan (Tahap 6) didaftarkan di sini tanpa mengubah inti aplikasi.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::pipeline::{ImageEffectStage, PipelineExecutor};

/// Deskriptor parameter UI dinamis sehingga layar slider Android dapat mengenali kontrol modul baru.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParamSpec {
    pub key: String,
    pub label: String,
    pub group: String,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub default_value: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FeatureModuleInfo {
    pub id: String,
    pub display_name: String,
    pub version: String,
    pub category: String,
    pub enabled: bool,
    pub params: Vec<ParamSpec>,
}

/// Kontrak modul fitur independen yang dapat dipasang atau dilepas melalui Cargo feature flags.
pub trait FeatureModule: Send + Sync {
    fn info(&self) -> FeatureModuleInfo;

    /// Mengembalikan tahap pengolahan gambar bila modul ini berpartisipasi dalam pipeline piksel.
    fn effect_stage(&self) -> Option<Arc<dyn ImageEffectStage>> {
        None
    }
}

/// State persisten sebuah modul ekstensi yang disimpan di SQLite `extension_state`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionStateRecord {
    pub module_id: String,
    pub enabled: bool,
    pub config_json: String,
    pub updated_at: String,
}

/// Registry terpusat untuk semua modul fitur aktif di Rust Core.
#[derive(Default)]
pub struct FeatureRegistry {
    modules: Vec<Arc<dyn FeatureModule>>,
}

impl FeatureRegistry {
    pub fn new() -> Self {
        Self {
            modules: Vec::new(),
        }
    }

    pub fn register(&mut self, module: Arc<dyn FeatureModule>) -> Result<(), CoreError> {
        let new_id = module.info().id;
        if self.modules.iter().any(|existing| existing.info().id == new_id) {
            return Err(CoreError::invalid_param(
                "module.id",
                format!("modul dengan id '{new_id}' sudah terdaftar"),
            ));
        }
        self.modules.push(module);
        Ok(())
    }

    pub fn list_modules(&self) -> Vec<FeatureModuleInfo> {
        self.modules.iter().map(|m| m.info()).collect()
    }

    pub fn build_pipeline(&self) -> PipelineExecutor {
        let stages = self
            .modules
            .iter()
            .filter_map(|m| m.effect_stage())
            .collect();
        PipelineExecutor::new(stages)
    }
}
