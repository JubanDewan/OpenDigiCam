//! Tahap Efek 400: Date/Time Stamp Retro Kustom berbasis bitmap font 5x7 orisinal.

use std::sync::Arc;

use chrono::{DateTime, Local, Utc};
use opendigicam_domain::pixel_font::{glyph_5x7, measure_text_cells, GLYPH_HEIGHT, GLYPH_SPACING, GLYPH_WIDTH};
use opendigicam_domain::{
    CoreError, DateStampConfig, FeatureModule, FeatureModuleInfo, ImageEffectStage, ParamSpec,
    RenderContext, RgbaFrame, StampCorner, StampFormat,
};

pub struct DateStampStage;

impl ImageEffectStage for DateStampStage {
    fn id(&self) -> &'static str {
        "date_stamp"
    }

    fn display_name(&self) -> &'static str {
        "Retro Date Stamp"
    }

    fn order(&self) -> u16 {
        400
    }

    fn is_enabled(&self, ctx: &RenderContext<'_>) -> bool {
        ctx.date_stamp.enabled
    }

    fn apply(&self, frame: &mut RgbaFrame, ctx: &RenderContext<'_>) -> Result<(), CoreError> {
        render_date_stamp(frame, ctx.date_stamp, ctx.timestamp_secs)
    }
}

pub fn format_stamp_text(config: &DateStampConfig, timestamp_secs: i64) -> String {
    if let Some(ref custom) = config.custom_text {
        let trimmed = custom.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }

    let dt = DateTime::<Utc>::from_timestamp(timestamp_secs, 0)
        .map(|u| u.with_timezone(&Local))
        .unwrap_or_else(Local::now);

    match config.format {
        StampFormat::ShortYearYmd => dt.format("'%y %m %d").to_string(),
        StampFormat::DotYmd => dt.format("%Y.%m.%d").to_string(),
        StampFormat::FullDmyTime => dt.format("%d/%m/%Y %H:%M").to_string(),
        StampFormat::IsoDate => dt.format("%Y-%m-%d").to_string(),
    }
}

pub fn render_date_stamp(
    frame: &mut RgbaFrame,
    config: &DateStampConfig,
    timestamp_secs: i64,
) -> Result<(), CoreError> {
    if !config.enabled {
        return Ok(());
    }
    let rgb = config.parse_color_rgb()?;
    let text = format_stamp_text(config, timestamp_secs);
    if text.is_empty() {
        return Ok(());
    }

    let (cells_w, cells_h) = measure_text_cells(&text);
    // Skala proporsional terhadap tinggi frame sehingga terbaca rapi di QVGA (240p) hingga HD (1200p+)
    let base_scale = ((frame.height as f32) / 170.0) * config.scale.clamp(0.5, 2.5);
    let mut px_scale = base_scale.round().max(1.0) as u32;

    // Pastikan teks tidak pernah melebihi 86% lebar frame
    while px_scale > 1 && cells_w * px_scale > (frame.width * 86) / 100 {
        px_scale -= 1;
    }

    let text_w = cells_w * px_scale;
    let text_h = cells_h * px_scale;
    let margin_x = ((frame.width as f32) * 0.045).round().max(6.0) as u32;
    let margin_y = ((frame.height as f32) * 0.045).round().max(6.0) as u32;

    let origin_x = match config.corner {
        StampCorner::TopLeft | StampCorner::BottomLeft => margin_x.min(frame.width.saturating_sub(text_w)),
        StampCorner::TopRight | StampCorner::BottomRight => frame
            .width
            .saturating_sub(text_w)
            .saturating_sub(margin_x),
    };
    let origin_y = match config.corner {
        StampCorner::TopLeft | StampCorner::TopRight => margin_y.min(frame.height.saturating_sub(text_h)),
        StampCorner::BottomLeft | StampCorner::BottomRight => frame
            .height
            .saturating_sub(text_h)
            .saturating_sub(margin_y),
    };

    // Pass 1: bayangan gelap tipis + halo fosfor LED retro di sekeliling glyph
    let mut cursor_cell_x = 0u32;
    for ch in text.chars() {
        let rows = glyph_5x7(ch);
        for (row_idx, &row_bits) in rows.iter().enumerate() {
            for col_idx in 0..GLYPH_WIDTH {
                let bit = (row_bits >> (GLYPH_WIDTH - 1 - col_idx)) & 1;
                if bit == 0 {
                    continue;
                }
                let base_x = origin_x + (cursor_cell_x + col_idx) * px_scale;
                let base_y = origin_y + (row_idx as u32) * px_scale;

                // Drop shadow kanan-bawah 1 blok tipis agar terbaca di latar terang
                draw_block_blend(
                    frame,
                    base_x + px_scale.min(2),
                    base_y + px_scale.min(2),
                    px_scale,
                    [0, 0, 0],
                    0.52,
                );

                // Halo fosfor lembut 1px di sekeliling karakter
                let halo = px_scale.max(1);
                draw_block_blend(
                    frame,
                    base_x.saturating_sub(1),
                    base_y.saturating_sub(1),
                    halo + 2,
                    rgb,
                    0.22,
                );
            }
        }
        cursor_cell_x += GLYPH_WIDTH + GLYPH_SPACING;
    }

    // Pass 2: inti karakter LED tajam
    let core_rgb = [
        rgb[0].saturating_add(24),
        rgb[1].saturating_add(18),
        rgb[2].saturating_add(10),
    ];
    cursor_cell_x = 0;
    for ch in text.chars() {
        let rows = glyph_5x7(ch);
        for (row_idx, &row_bits) in rows.iter().enumerate() {
            for col_idx in 0..GLYPH_WIDTH {
                let bit = (row_bits >> (GLYPH_WIDTH - 1 - col_idx)) & 1;
                if bit == 0 {
                    continue;
                }
                let base_x = origin_x + (cursor_cell_x + col_idx) * px_scale;
                let base_y = origin_y + (row_idx as u32) * px_scale;
                draw_block_blend(frame, base_x, base_y, px_scale, core_rgb, 0.94);
            }
        }
        cursor_cell_x += GLYPH_WIDTH + GLYPH_SPACING;
    }

    let _ = GLYPH_HEIGHT;
    Ok(())
}

fn draw_block_blend(
    frame: &mut RgbaFrame,
    x: u32,
    y: u32,
    size: u32,
    rgb: [u8; 3],
    alpha: f32,
) {
    let inv = 1.0 - alpha;
    let max_x = (x + size).min(frame.width);
    let max_y = (y + size).min(frame.height);
    for py in y..max_y {
        for px in x..max_x {
            let idx = frame.pixel_index(px, py);
            frame.data[idx] = (frame.data[idx] as f32 * inv + rgb[0] as f32 * alpha).round() as u8;
            frame.data[idx + 1] =
                (frame.data[idx + 1] as f32 * inv + rgb[1] as f32 * alpha).round() as u8;
            frame.data[idx + 2] =
                (frame.data[idx + 2] as f32 * inv + rgb[2] as f32 * alpha).round() as u8;
        }
    }
}

pub struct DateStampModule;

impl FeatureModule for DateStampModule {
    fn info(&self) -> FeatureModuleInfo {
        FeatureModuleInfo {
            id: "date_stamp".to_string(),
            display_name: "Retro Date Stamp".to_string(),
            version: opendigicam_domain::CORE_VERSION.to_string(),
            category: "overlay".to_string(),
            enabled: true,
            params: vec![ParamSpec {
                key: "date_stamp.scale".to_string(),
                label: "Ukuran Stempel".to_string(),
                group: "Date Stamp".to_string(),
                min: 0.5,
                max: 2.5,
                step: 0.1,
                default_value: 1.0,
            }],
        }
    }

    fn effect_stage(&self) -> Option<Arc<dyn ImageEffectStage>> {
        Some(Arc::new(DateStampStage))
    }
}
