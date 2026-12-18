//! Modul Video Retro: manajemen sesi perekaman, FPS pacer deterministik (8..60 fps),
//! penyelarasan dimensi genap H.264, dan pemrosesan efek retro per-frame di Rust.

use std::collections::HashMap;
use std::sync::Mutex;

use opendigicam_domain::{
    CapturePipelineConfig, CoreError, Dimensions, FeatureModule, FeatureModuleInfo, ParamSpec,
    PipelineExecutor, RenderContext, ResolutionSpec, RgbaFrame,
};
use uuid::Uuid;

use crate::resolution::{
    compute_target_dimensions, crop_to_aspect_ratio, ensure_even_dimensions, orient_frame,
    resize_frame,
};

#[derive(Debug, Clone)]
pub struct VideoFrameOutput {
    pub should_encode: bool,
    pub presentation_time_us: i64,
    pub frame: Option<RgbaFrame>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoSessionSummary {
    pub session_id: String,
    pub frames_received: u64,
    pub frames_encoded: u64,
    pub duration_ms: u64,
    pub width: u32,
    pub height: u32,
    pub target_fps: u32,
}

struct ActiveVideoSession {
    config: CapturePipelineConfig,
    target_interval_ns: i64,
    started_ns: Option<i64>,
    last_emitted_ns: Option<i64>,
    last_seen_ns: i64,
    frames_received: u64,
    frames_encoded: u64,
    output_dims: Option<Dimensions>,
}

/// Pengelola sesi video retro yang aman terhadap multi-thread untuk CameraX -> MediaCodec.
#[derive(Default)]
pub struct VideoSessionManager {
    sessions: Mutex<HashMap<String, ActiveVideoSession>>,
}

impl VideoSessionManager {
    pub fn new() -> Self {
        Self {
            sessions: Mutex::new(HashMap::new()),
        }
    }

    pub fn start_session(&self, config: CapturePipelineConfig) -> Result<String, CoreError> {
        config.validate()?;
        let session_id = format!("vid_{}", Uuid::new_v4());
        let target_interval_ns = (1_000_000_000_i64) / (config.video.target_fps as i64);

        let session = ActiveVideoSession {
            config,
            target_interval_ns,
            started_ns: None,
            last_emitted_ns: None,
            last_seen_ns: 0,
            frames_received: 0,
            frames_encoded: 0,
            output_dims: None,
        };

        let mut guard = self
            .sessions
            .lock()
            .map_err(|_| CoreError::InternalPanic {
                reason: "mutex sesi video dalam kondisi poisoned".to_string(),
            })?;
        guard.insert(session_id.clone(), session);
        Ok(session_id)
    }

    /// Mengevaluasi FPS pacer dan memproses frame video jika tiba waktunya di-encode ke MediaCodec.
    #[allow(clippy::too_many_arguments)]
    pub fn process_frame(
        &self,
        session_id: &str,
        frame: &RgbaFrame,
        rotation_deg: u16,
        mirror_x: bool,
        timestamp_ns: i64,
        wall_timestamp_secs: i64,
        pipeline: &PipelineExecutor,
    ) -> Result<VideoFrameOutput, CoreError> {
        // Ambil konfigurasi & keputusan pacing di bawah kunci singkat, lalu proses piksel tanpa menahan mutex.
        let (config, frame_index, pts_us, locked_dims) = {
            let mut guard = self
                .sessions
                .lock()
                .map_err(|_| CoreError::InternalPanic {
                    reason: "mutex sesi video dalam kondisi poisoned".to_string(),
                })?;

            let session = guard
                .get_mut(session_id)
                .ok_or_else(|| CoreError::SessionNotFound {
                    session_id: session_id.to_string(),
                })?;

            session.frames_received += 1;
            session.last_seen_ns = timestamp_ns;

            let start_ns = match session.started_ns {
                Some(s) => s,
                None => {
                    session.started_ns = Some(timestamp_ns);
                    timestamp_ns
                }
            };

            if let Some(last_ns) = session.last_emitted_ns {
                // Izinkan toleransi 10% agar jitter kamera tidak menjatuhkan frame tepat waktu.
                let min_step = (session.target_interval_ns * 9) / 10;
                if timestamp_ns - last_ns < min_step {
                    return Ok(VideoFrameOutput {
                        should_encode: false,
                        presentation_time_us: 0,
                        frame: None,
                    });
                }
            }

            let idx = session.frames_encoded;
            session.last_emitted_ns = Some(timestamp_ns);
            session.frames_encoded += 1;
            let pts_us = ((timestamp_ns - start_ns).max(0)) / 1_000;
            (session.config.clone(), idx, pts_us, session.output_dims)
        };

        let video_res = ResolutionSpec {
            width: config.video.width,
            height: config.video.height,
            resize_filter: config.resolution.resize_filter,
            aspect_ratio: config.resolution.aspect_ratio,
        };

        let oriented = orient_frame(frame, rotation_deg, mirror_x)?;
        let cropped = crop_to_aspect_ratio(&oriented, video_res.aspect_ratio)?;
        let target = locked_dims.unwrap_or_else(|| {
            ensure_even_dimensions(compute_target_dimensions(
                cropped.width,
                cropped.height,
                video_res,
            ))
        });

        let mut processed = resize_frame(
            &cropped,
            target.width,
            target.height,
            video_res.resize_filter,
        )?;

        let ctx = RenderContext {
            timestamp_secs: wall_timestamp_secs,
            frame_index,
            is_preview: true,
            effects: &config.effects,
            date_stamp: &config.date_stamp,
        };
        pipeline.execute(&mut processed, &ctx)?;

        // Kunci dimensi output pada frame pertama agar MediaCodec tidak pernah menerima perubahan resolusi di tengah rekaman.
        if locked_dims.is_none() {
            if let Ok(mut guard) = self.sessions.lock() {
                if let Some(session) = guard.get_mut(session_id) {
                    session.output_dims = Some(target);
                }
            }
        }

        Ok(VideoFrameOutput {
            should_encode: true,
            presentation_time_us: pts_us,
            frame: Some(processed),
        })
    }

    pub fn finish_session(&self, session_id: &str) -> Result<VideoSessionSummary, CoreError> {
        let mut guard = self
            .sessions
            .lock()
            .map_err(|_| CoreError::InternalPanic {
                reason: "mutex sesi video dalam kondisi poisoned".to_string(),
            })?;

        let session = guard
            .remove(session_id)
            .ok_or_else(|| CoreError::SessionNotFound {
                session_id: session_id.to_string(),
            })?;

        let duration_ms = match session.started_ns {
            Some(start) if session.last_seen_ns >= start => {
                ((session.last_seen_ns - start) / 1_000_000) as u64
            }
            _ => 0,
        };

        let dims = session.output_dims.unwrap_or(Dimensions {
            width: session.config.video.width,
            height: session.config.video.height,
        });

        Ok(VideoSessionSummary {
            session_id: session_id.to_string(),
            frames_received: session.frames_received,
            frames_encoded: session.frames_encoded,
            duration_ms,
            width: dims.width,
            height: dims.height,
            target_fps: session.config.video.target_fps,
        })
    }
}

pub struct VideoRetroModule;

impl FeatureModule for VideoRetroModule {
    fn info(&self) -> FeatureModuleInfo {
        FeatureModuleInfo {
            id: "video_retro".to_string(),
            display_name: "Retro Video Recorder Engine".to_string(),
            version: opendigicam_domain::CORE_VERSION.to_string(),
            category: "video".to_string(),
            enabled: true,
            params: vec![
                ParamSpec {
                    key: "video.target_fps".to_string(),
                    label: "Target FPS".to_string(),
                    group: "Video".to_string(),
                    min: 8.0,
                    max: 30.0,
                    step: 1.0,
                    default_value: 15.0,
                },
                ParamSpec {
                    key: "video.bitrate_kbps".to_string(),
                    label: "Bitrate (kbps)".to_string(),
                    group: "Video".to_string(),
                    min: 200.0,
                    max: 6000.0,
                    step: 100.0,
                    default_value: 1200.0,
                },
            ],
        }
    }
}
