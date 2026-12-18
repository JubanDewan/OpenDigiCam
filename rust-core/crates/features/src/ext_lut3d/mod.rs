//! Modul Ekstensi: Impor & Eksekusi 3D LUT berformat standar Adobe `.cube`.
//! Mendukung parsing murni di Rust (`LUT_3D_SIZE` 2..=65, `TITLE`, `DOMAIN_MIN`, `DOMAIN_MAX`),
//! interpolasi trilinear RGB, toggle aktif/nonaktif instan, slider kekuatan, dan persistensi SQLite `extension_state`.

use std::sync::{Arc, RwLock};

use opendigicam_domain::{
    CoreError, FeatureModule, FeatureModuleInfo, ImageEffectStage, ParamSpec, RenderContext,
    RgbaFrame,
};
use serde::{Deserialize, Serialize};

pub const MODULE_ID_LUT3D: &str = "ext_lut3d";
pub const MAX_LUT_GRID_SIZE: usize = 65;

/// Representasi 3D LUT `.cube` yang telah diparsing dan siap diinterpolasi.
#[derive(Debug, Clone)]
pub struct ParsedLut3D {
    pub title: String,
    pub size: usize,
    pub domain_min: [f32; 3],
    pub domain_max: [f32; 3],
    /// Urutan standar Adobe .cube: R tercepat, lalu G, lalu B -> index = r + g*N + b*N*N.
    pub table: Vec<[f32; 3]>,
}

impl ParsedLut3D {
    /// Memparsing isi teks file `.cube` standar menjadi 3D LUT tervalidasi.
    pub fn parse_cube(fallback_title: &str, cube_text: &str) -> Result<Self, CoreError> {
        let mut title: Option<String> = None;
        let mut size: Option<usize> = None;
        let mut domain_min = [0.0_f32, 0.0, 0.0];
        let mut domain_max = [1.0_f32, 1.0, 1.0];
        let mut table: Vec<[f32; 3]> = Vec::new();

        for (line_idx, raw_line) in cube_text.lines().enumerate() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            if line.starts_with("TITLE") {
                let rest = line["TITLE".len()..].trim().trim_matches('"').trim();
                if !rest.is_empty() {
                    title = Some(rest.to_string());
                }
                continue;
            }

            if line.starts_with("LUT_1D_SIZE") {
                return Err(CoreError::invalid_param(
                    "lut.cube",
                    "file .cube ini adalah 1D LUT; OpenDigiCam mendukung 3D LUT (LUT_3D_SIZE)",
                ));
            }

            if line.starts_with("LUT_3D_SIZE") {
                let val_str = line["LUT_3D_SIZE".len()..].trim();
                let n: usize = val_str.parse().map_err(|_| {
                    CoreError::invalid_param(
                        "lut.cube",
                        format!("LUT_3D_SIZE tidak valid pada baris {}", line_idx + 1),
                    )
                })?;
                if !(2..=MAX_LUT_GRID_SIZE).contains(&n) {
                    return Err(CoreError::invalid_param(
                        "lut.cube",
                        format!("LUT_3D_SIZE harus antara 2..={MAX_LUT_GRID_SIZE}, diterima {n}"),
                    ));
                }
                size = Some(n);
                table.reserve(n * n * n);
                continue;
            }

            if line.starts_with("DOMAIN_MIN") {
                domain_min = parse_rgb_triple(&line["DOMAIN_MIN".len()..], line_idx + 1)?;
                continue;
            }

            if line.starts_with("DOMAIN_MAX") {
                domain_max = parse_rgb_triple(&line["DOMAIN_MAX".len()..], line_idx + 1)?;
                continue;
            }

            // Abaikan metadata non-kritis lain (mis. LUT_3D_INPUT_RANGE) bila ada
            let first_char = line.chars().next().unwrap_or(' ');
            if first_char.is_ascii_alphabetic() {
                continue;
            }

            table.push(parse_rgb_triple(line, line_idx + 1)?);
        }

        let n = size.ok_or_else(|| {
            CoreError::invalid_param("lut.cube", "header LUT_3D_SIZE tidak ditemukan dalam file .cube")
        })?;
        let expected = n * n * n;
        if table.len() != expected {
            return Err(CoreError::invalid_param(
                "lut.cube",
                format!(
                    "jumlah entri warna .cube tidak cocok: diharapkan {expected} ({n}^3), ditemukan {}",
                    table.len()
                ),
            ));
        }

        for c in 0..3 {
            if (domain_max[c] - domain_min[c]).abs() < 1e-6 {
                return Err(CoreError::invalid_param(
                    "lut.cube",
                    "DOMAIN_MIN dan DOMAIN_MAX tidak boleh identik",
                ));
            }
        }

        let clean_fallback = fallback_title.trim();
        let resolved_title = title.unwrap_or_else(|| {
            if clean_fallback.is_empty() {
                format!("Custom 3D LUT ({n}x{n}x{n})")
            } else {
                clean_fallback.to_string()
            }
        });

        Ok(Self {
            title: resolved_title,
            size: n,
            domain_min,
            domain_max,
            table,
        })
    }

    #[inline]
    fn sample_grid(&self, r: usize, g: usize, b: usize) -> [f32; 3] {
        let n = self.size;
        self.table[r + g * n + b * n * n]
    }

    /// Interpolasi trilinear pada kubus 3D LUT untuk piksel RGB ternormalisasi `[0.0..=1.0]`.
    #[inline]
    pub fn evaluate(&self, rgb: [f32; 3]) -> [f32; 3] {
        let max_idx = (self.size - 1) as f32;
        let nr = ((rgb[0] - self.domain_min[0]) / (self.domain_max[0] - self.domain_min[0]))
            .clamp(0.0, 1.0)
            * max_idx;
        let ng = ((rgb[1] - self.domain_min[1]) / (self.domain_max[1] - self.domain_min[1]))
            .clamp(0.0, 1.0)
            * max_idx;
        let nb = ((rgb[2] - self.domain_min[2]) / (self.domain_max[2] - self.domain_min[2]))
            .clamp(0.0, 1.0)
            * max_idx;

        let r0 = (nr.floor() as usize).min(self.size - 1);
        let g0 = (ng.floor() as usize).min(self.size - 1);
        let b0 = (nb.floor() as usize).min(self.size - 1);
        let r1 = (r0 + 1).min(self.size - 1);
        let g1 = (g0 + 1).min(self.size - 1);
        let b1 = (b0 + 1).min(self.size - 1);

        let fr = nr - (r0 as f32);
        let fg = ng - (g0 as f32);
        let fb = nb - (b0 as f32);

        let c000 = self.sample_grid(r0, g0, b0);
        let c100 = self.sample_grid(r1, g0, b0);
        let c010 = self.sample_grid(r0, g1, b0);
        let c110 = self.sample_grid(r1, g1, b0);
        let c001 = self.sample_grid(r0, g0, b1);
        let c101 = self.sample_grid(r1, g0, b1);
        let c011 = self.sample_grid(r0, g1, b1);
        let c111 = self.sample_grid(r1, g1, b1);

        let mut out = [0.0_f32; 3];
        for ch in 0..3 {
            let c00 = c000[ch] + (c100[ch] - c000[ch]) * fr;
            let c10 = c010[ch] + (c110[ch] - c010[ch]) * fr;
            let c01 = c001[ch] + (c101[ch] - c001[ch]) * fr;
            let c11 = c011[ch] + (c111[ch] - c011[ch]) * fr;

            let c0 = c00 + (c10 - c00) * fg;
            let c1 = c01 + (c11 - c01) * fg;

            out[ch] = (c0 + (c1 - c0) * fb).clamp(0.0, 1.0);
        }
        out
    }
}

fn parse_rgb_triple(slice: &str, line_num: usize) -> Result<[f32; 3], CoreError> {
    let mut parts = slice.split_whitespace();
    let r = parse_component(parts.next(), line_num)?;
    let g = parse_component(parts.next(), line_num)?;
    let b = parse_component(parts.next(), line_num)?;
    Ok([r, g, b])
}

fn parse_component(token: Option<&str>, line_num: usize) -> Result<f32, CoreError> {
    let raw = token.ok_or_else(|| {
        CoreError::invalid_param(
            "lut.cube",
            format!("baris {line_num} tidak memiliki 3 nilai float RGB"),
        )
    })?;
    let val: f32 = raw.parse().map_err(|_| {
        CoreError::invalid_param(
            "lut.cube",
            format!("nilai float tidak valid '{raw}' pada baris {line_num}"),
        )
    })?;
    if !val.is_finite() {
        return Err(CoreError::invalid_param(
            "lut.cube",
            format!("nilai NaN/Infinity tidak diperbolehkan pada baris {line_num}"),
        ));
    }
    Ok(val)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Lut3DStatus {
    pub has_lut: bool,
    pub enabled: bool,
    pub title: String,
    pub grid_size: u32,
    pub strength: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedLut3DConfig {
    pub title: String,
    pub strength: f32,
    pub cube_text: String,
}

struct Lut3DState {
    enabled: bool,
    strength: f32,
    parsed: Option<ParsedLut3D>,
    raw_cube_text: Option<String>,
}

impl Default for Lut3DState {
    fn default() -> Self {
        Self {
            enabled: false,
            strength: 1.0,
            parsed: None,
            raw_cube_text: None,
        }
    }
}

/// Penyimpanan in-memory thread-safe untuk 3D LUT `.cube` aktif, dibagikan ke `Lut3DStage`.
pub struct Lut3DStore {
    inner: RwLock<Lut3DState>,
}

impl Default for Lut3DStore {
    fn default() -> Self {
        Self::new()
    }
}

impl Lut3DStore {
    pub fn new() -> Self {
        Self {
            inner: RwLock::new(Lut3DState::default()),
        }
    }

    pub fn import_cube(
        &self,
        name: &str,
        cube_text: &str,
    ) -> Result<(Lut3DStatus, String), CoreError> {
        let parsed = ParsedLut3D::parse_cube(name, cube_text)?;
        let title = parsed.title.clone();
        let mut guard = self.inner.write().map_err(|_| CoreError::InternalPanic {
            reason: "RwLock Lut3DStore poisoned".to_string(),
        })?;
        guard.enabled = true;
        guard.parsed = Some(parsed);
        guard.raw_cube_text = Some(cube_text.to_string());
        let strength = guard.strength;

        let persisted = PersistedLut3DConfig {
            title,
            strength,
            cube_text: cube_text.to_string(),
        };
        let config_json = serde_json::to_string(&persisted).map_err(|err| {
            CoreError::Serialization {
                reason: format!("gagal serialisasi state 3D LUT: {err}"),
            }
        })?;
        Ok((Self::status_from_state(&guard), config_json))
    }

    pub fn restore_from_persisted(&self, enabled: bool, config_json: &str) -> Result<(), CoreError> {
        let persisted: PersistedLut3DConfig =
            serde_json::from_str(config_json).map_err(|err| CoreError::Serialization {
                reason: format!("config_json 3D LUT tidak valid: {err}"),
            })?;
        if persisted.cube_text.trim().is_empty() {
            return Ok(());
        }
        let parsed = ParsedLut3D::parse_cube(&persisted.title, &persisted.cube_text)?;
        let mut guard = self.inner.write().map_err(|_| CoreError::InternalPanic {
            reason: "RwLock Lut3DStore poisoned".to_string(),
        })?;
        guard.enabled = enabled;
        guard.strength = persisted.strength.clamp(0.0, 1.0);
        guard.parsed = Some(parsed);
        guard.raw_cube_text = Some(persisted.cube_text);
        Ok(())
    }

    pub fn set_enabled(&self, enabled: bool) -> Result<(Lut3DStatus, Option<String>), CoreError> {
        let mut guard = self.inner.write().map_err(|_| CoreError::InternalPanic {
            reason: "RwLock Lut3DStore poisoned".to_string(),
        })?;
        guard.enabled = enabled && guard.parsed.is_some();
        let config_json = Self::serialize_persisted_state(&guard)?;
        Ok((Self::status_from_state(&guard), config_json))
    }

    pub fn set_strength(&self, strength: f32) -> Result<(Lut3DStatus, Option<String>), CoreError> {
        if !strength.is_finite() || !(0.0..=1.0).contains(&strength) {
            return Err(CoreError::invalid_param(
                "lut.strength",
                format!("harus antara 0.0..=1.0, diterima {strength}"),
            ));
        }
        let mut guard = self.inner.write().map_err(|_| CoreError::InternalPanic {
            reason: "RwLock Lut3DStore poisoned".to_string(),
        })?;
        guard.strength = strength;
        let config_json = Self::serialize_persisted_state(&guard)?;
        Ok((Self::status_from_state(&guard), config_json))
    }

    pub fn clear(&self) -> Result<Lut3DStatus, CoreError> {
        let mut guard = self.inner.write().map_err(|_| CoreError::InternalPanic {
            reason: "RwLock Lut3DStore poisoned".to_string(),
        })?;
        guard.enabled = false;
        guard.parsed = None;
        guard.raw_cube_text = None;
        Ok(Self::status_from_state(&guard))
    }

    pub fn status(&self) -> Result<Lut3DStatus, CoreError> {
        let guard = self.inner.read().map_err(|_| CoreError::InternalPanic {
            reason: "RwLock Lut3DStore poisoned".to_string(),
        })?;
        Ok(Self::status_from_state(&guard))
    }

    fn status_from_state(state: &Lut3DState) -> Lut3DStatus {
        match &state.parsed {
            Some(lut) => Lut3DStatus {
                has_lut: true,
                enabled: state.enabled,
                title: lut.title.clone(),
                grid_size: lut.size as u32,
                strength: state.strength,
            },
            None => Lut3DStatus {
                has_lut: false,
                enabled: false,
                title: String::new(),
                grid_size: 0,
                strength: state.strength,
            },
        }
    }

    fn serialize_persisted_state(state: &Lut3DState) -> Result<Option<String>, CoreError> {
        match (&state.parsed, &state.raw_cube_text) {
            (Some(lut), Some(raw)) => {
                let cfg = PersistedLut3DConfig {
                    title: lut.title.clone(),
                    strength: state.strength,
                    cube_text: raw.clone(),
                };
                let json = serde_json::to_string(&cfg).map_err(|err| CoreError::Serialization {
                    reason: format!("gagal serialisasi state 3D LUT: {err}"),
                })?;
                Ok(Some(json))
            }
            _ => Ok(None),
        }
    }
}

pub struct Lut3DStage {
    store: Arc<Lut3DStore>,
}

impl Lut3DStage {
    pub fn new(store: Arc<Lut3DStore>) -> Self {
        Self { store }
    }
}

impl ImageEffectStage for Lut3DStage {
    fn id(&self) -> &'static str {
        MODULE_ID_LUT3D
    }

    fn display_name(&self) -> &'static str {
        "3D LUT (.cube)"
    }

    /// Dijalankan setelah Color Grading (100) dan sebelum efek Optik (200) / Grain (300).
    fn order(&self) -> u16 {
        150
    }

    fn is_enabled(&self, _ctx: &RenderContext<'_>) -> bool {
        self.store
            .inner
            .read()
            .map(|s| s.enabled && s.parsed.is_some() && s.strength > 1e-4)
            .unwrap_or(false)
    }

    fn apply(&self, frame: &mut RgbaFrame, _ctx: &RenderContext<'_>) -> Result<(), CoreError> {
        let guard = self
            .store
            .inner
            .read()
            .map_err(|_| CoreError::InternalPanic {
                reason: "RwLock Lut3DStore poisoned".to_string(),
            })?;
        let Some(ref lut) = guard.parsed else {
            return Ok(());
        };
        if !guard.enabled || guard.strength <= 1e-4 {
            return Ok(());
        }
        let strength = guard.strength.clamp(0.0, 1.0);
        let inv = 1.0 - strength;

        for px in frame.data.chunks_exact_mut(4) {
            let r_in = px[0] as f32 / 255.0;
            let g_in = px[1] as f32 / 255.0;
            let b_in = px[2] as f32 / 255.0;
            let mapped = lut.evaluate([r_in, g_in, b_in]);

            px[0] = ((r_in * inv + mapped[0] * strength).clamp(0.0, 1.0) * 255.0).round() as u8;
            px[1] = ((g_in * inv + mapped[1] * strength).clamp(0.0, 1.0) * 255.0).round() as u8;
            px[2] = ((b_in * inv + mapped[2] * strength).clamp(0.0, 1.0) * 255.0).round() as u8;
        }
        Ok(())
    }
}

pub struct Lut3DModule {
    store: Arc<Lut3DStore>,
}

impl Lut3DModule {
    pub fn new(store: Arc<Lut3DStore>) -> Self {
        Self { store }
    }
}

impl FeatureModule for Lut3DModule {
    fn info(&self) -> FeatureModuleInfo {
        FeatureModuleInfo {
            id: MODULE_ID_LUT3D.to_string(),
            display_name: "3D LUT (.cube)".to_string(),
            version: opendigicam_domain::CORE_VERSION.to_string(),
            category: "extension_lut".to_string(),
            enabled: true,
            params: vec![ParamSpec {
                key: "lut3d_strength".to_string(),
                label: "Kekuatan 3D LUT".to_string(),
                group: "3D LUT".to_string(),
                min: 0.0,
                max: 1.0,
                step: 0.05,
                default_value: 1.0,
            }],
        }
    }

    fn effect_stage(&self) -> Option<Arc<dyn ImageEffectStage>> {
        Some(Arc::new(Lut3DStage::new(Arc::clone(&self.store))))
    }
}
