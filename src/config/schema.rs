use serde::{Deserialize, Serialize};

pub const CURRENT_SCHEMA_VERSION: u32 = 1;

/// Top-level application configuration stored in `config.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub schema_version: u32,
    pub camera: CameraConfig,
    pub tracking: TrackingConfig,
    pub smoothing: SmoothingConfig,
    pub click: ClickConfig,
    pub appearance: AppearanceConfig,
    pub hotkeys: HotkeysConfig,
    pub general: GeneralConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            camera: CameraConfig::default(),
            tracking: TrackingConfig::default(),
            smoothing: SmoothingConfig::default(),
            click: ClickConfig::default(),
            appearance: AppearanceConfig::default(),
            hotkeys: HotkeysConfig::default(),
            general: GeneralConfig::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CameraConfig {
    pub device_index: u32,
    pub preferred_width: u32,
    pub preferred_height: u32,
    pub target_fps: u32,
    pub adaptive_frame_skip: bool,
}

impl Default for CameraConfig {
    fn default() -> Self {
        Self {
            device_index: 0,
            preferred_width: 640,
            preferred_height: 480,
            target_fps: 30,
            adaptive_frame_skip: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TrackingConfig {
    pub active_profile: String,
    pub ear_threshold: f32,
    pub ear_auto_ratio: f32,
    pub use_auto_ear: bool,
}

impl Default for TrackingConfig {
    fn default() -> Self {
        Self {
            active_profile: "default".to_string(),
            ear_threshold: 0.18,
            ear_auto_ratio: 0.62,
            use_auto_ear: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SmoothingMode {
    OneEuro,
    Ema,
}

impl Default for SmoothingMode {
    fn default() -> Self {
        Self::OneEuro
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SmoothingConfig {
    pub mode: SmoothingMode,
    pub one_euro_min_cutoff: f32,
    pub one_euro_beta: f32,
    pub ema_alpha: f32,
    pub deadzone_px: f32,
}

impl Default for SmoothingConfig {
    fn default() -> Self {
        Self {
            mode: SmoothingMode::OneEuro,
            one_euro_min_cutoff: 0.8,
            one_euro_beta: 0.015,
            ema_alpha: 0.28,
            deadzone_px: 4.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TriggerMode {
    BothEyes,
    LeftWink,
    RightWink,
}

impl Default for TriggerMode {
    fn default() -> Self {
        // D4: both_eyes default
        Self::BothEyes
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClickConfig {
    /// D4: Safe default is false until user explicitly enables blink-to-click.
    pub blink_click_enabled: bool,
    pub trigger_mode: TriggerMode,
    pub blink_hold_ms: u32,
    pub max_hold_ms: u32,
    pub cooldown_ms: u32,
    pub pre_blink_freeze_ms: u32,
}

impl Default for ClickConfig {
    fn default() -> Self {
        Self {
            blink_click_enabled: false,
            trigger_mode: TriggerMode::BothEyes,
            blink_hold_ms: 200,
            max_hold_ms: 1200,
            cooldown_ms: 400,
            pre_blink_freeze_ms: 120,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeKind {
    CyberCrt,
    AmberPhosphor,
    GameboyNight,
}

impl Default for ThemeKind {
    fn default() -> Self {
        Self::CyberCrt
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OverlayMode {
    Reticle,
    PixelCursorOnly,
}

impl Default for OverlayMode {
    fn default() -> Self {
        // D2: Keep OS cursor + reticle overlay
        Self::Reticle
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppearanceConfig {
    pub theme: ThemeKind,
    pub overlay_mode: OverlayMode,
    pub cursor_skin: String,
    pub cursor_scale: u32,
    pub dither_enabled: bool,
    /// Integer scale factor to keep pixel fonts razor-sharp.
    pub ui_scale: u32,
}

impl Default for AppearanceConfig {
    fn default() -> Self {
        Self {
            theme: ThemeKind::CyberCrt,
            overlay_mode: OverlayMode::Reticle,
            cursor_skin: "neon_crosshair".to_string(),
            cursor_scale: 2,
            dither_enabled: true,
            ui_scale: 2,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HotkeysConfig {
    pub toggle_pause: String,
    pub recalibrate: String,
    pub toggle_blink_click: String,
    pub quit: String,
}

impl Default for HotkeysConfig {
    fn default() -> Self {
        Self {
            toggle_pause: "Ctrl+Shift+Space".to_string(),
            recalibrate: "Ctrl+Shift+C".to_string(),
            toggle_blink_click: "Ctrl+Shift+B".to_string(),
            quit: "Ctrl+Shift+Q".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralConfig {
    /// D1: English UI for v1, with future locale field preserved in config.
    pub locale: String,
    pub autostart: bool,
    pub start_minimized: bool,
    pub log_level: String,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            locale: "en".to_string(),
            autostart: false,
            start_minimized: false,
            log_level: "info".to_string(),
        }
    }
}

/// Calibration profiles stored in `calibration.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CalibrationFile {
    pub schema_version: u32,
    pub profiles: Vec<CalibrationProfile>,
}

impl Default for CalibrationFile {
    fn default() -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            profiles: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CalibrationProfile {
    pub name: String,
    pub created_at: String,
    pub screen_width: u32,
    pub screen_height: u32,
    pub mapping_kind: String,
    pub ridge_lambda: f64,
    pub quality_score: f32,
    pub mean_error_px: f32,
    pub baseline_ear_open: f32,
    /// 8 Ridge coefficients for [1, gx, gy, gx^2, gx*gy, gy^2, hx, hy].
    pub coeffs_x: [f64; 8],
    pub coeffs_y: [f64; 8],
    pub points: Vec<CalibrationPointData>,
}

impl Default for CalibrationProfile {
    fn default() -> Self {
        Self {
            name: "default".to_string(),
            created_at: String::new(),
            screen_width: 1920,
            screen_height: 1080,
            mapping_kind: "ridge_quad_headpose".to_string(),
            ridge_lambda: 0.05,
            quality_score: 0.0,
            mean_error_px: 0.0,
            baseline_ear_open: 0.30,
            coeffs_x: [0.5, 1.0, 0.0, 0.0, 0.0, 0.0, 0.2, 0.0],
            coeffs_y: [0.5, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.2],
            points: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CalibrationPointData {
    pub target_norm: [f64; 2],
    pub gaze_vec: [f64; 2],
    pub head_vec: [f64; 2],
    pub ear_open: f32,
    pub sample_count: u32,
    pub mad_spread: f64,
}

impl Default for CalibrationPointData {
    fn default() -> Self {
        Self {
            target_norm: [0.5, 0.5],
            gaze_vec: [0.0, 0.0],
            head_vec: [0.0, 0.0],
            ear_open: 0.30,
            sample_count: 0,
            mad_spread: 0.0,
        }
    }
}

/// Lifetime/session stats stored separately in `stats.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StatsData {
    pub total_sessions: u64,
    pub total_tracking_sec: u64,
    pub total_clicks: u64,
    pub last_avg_fps: f32,
}

impl Default for StatsData {
    fn default() -> Self {
        Self {
            total_sessions: 0,
            total_tracking_sec: 0,
            total_clicks: 0,
            last_avg_fps: 0.0,
        }
    }
}
