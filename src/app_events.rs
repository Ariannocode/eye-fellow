use crossbeam_channel::{Receiver, Sender};

use crate::config::{AppConfig, CalibrationProfile, OverlayMode, StatsData};

/// Commands sent from UI / Tray / Hotkeys (Thread T1) to Worker (T3) and Capture (T2).
#[derive(Debug, Clone)]
pub enum AppCommand {
    SetTrackingEnabled(bool),
    TogglePause,
    SetBlinkClickEnabled(bool),
    ToggleBlinkClick,
    UpdateConfig(Box<AppConfig>),
    UpdateCalibration(Box<CalibrationProfile>),
    StartCalibration,
    CancelCalibration,
    SelectCamera(u32),
    Shutdown,
}

/// High-level tracking state reported to UI and Overlay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackingStatus {
    Idle,
    Paused,
    Tracking,
    NoFace,
    Calibrating,
    CameraError,
}

/// Categorized webcam errors for user-facing recovery (including Windows privacy modal).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CameraErrorKind {
    PermissionDenied,
    DeviceDisconnected,
    DeviceBusy,
    NotFound,
    OpenFailed(String),
}

/// Telemetry and lifecycle events sent from Worker (T3) / Capture (T2) to UI (T1).
#[derive(Debug, Clone)]
pub enum TelemetryEvent {
    TrackingStateChanged(TrackingStatus),
    GazeSample {
        norm_x: f32,
        norm_y: f32,
        ear_left: f32,
        ear_right: f32,
        face_detected: bool,
        fps: f32,
    },
    CalibrationProgress {
        point_index: usize,
        total_points: usize,
        collected_frames: usize,
        target_frames: usize,
    },
    CalibrationCompleted(Box<CalibrationProfile>),
    CalibrationFailed(String),
    ClickTriggered {
        x: i32,
        y: i32,
    },
    CameraError(CameraErrorKind),
    StatsSnapshot(StatsData),
}

/// Visual state for the lightweight Win32 layered overlay (Thread T4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayStatus {
    Tracking,
    Paused,
    NoFace,
    PreBlinkFreeze,
    Armed,
    Cooldown,
}

/// Render packet sent from Worker (T3) to Overlay Pump (T4).
#[derive(Debug, Clone)]
pub struct OverlayState {
    pub visible: bool,
    pub x: i32,
    pub y: i32,
    pub status: OverlayStatus,
    pub blink_charge: f32,
    pub cursor_skin: String,
    pub cursor_scale: u32,
    pub overlay_mode: OverlayMode,
}

impl Default for OverlayState {
    fn default() -> Self {
        Self {
            visible: false,
            x: 0,
            y: 0,
            status: OverlayStatus::Paused,
            blink_charge: 0.0,
            cursor_skin: "neon_crosshair".to_string(),
            cursor_scale: 2,
            overlay_mode: OverlayMode::Reticle,
        }
    }
}

/// Bounded inter-thread channels connecting T1 (UI), T3 (Worker), and T4 (Overlay).
#[derive(Debug, Clone)]
pub struct EventBus {
    pub cmd_tx: Sender<AppCommand>,
    pub cmd_rx: Receiver<AppCommand>,
    pub telemetry_tx: Sender<TelemetryEvent>,
    pub telemetry_rx: Receiver<TelemetryEvent>,
    pub overlay_tx: Sender<OverlayState>,
    pub overlay_rx: Receiver<OverlayState>,
}

impl EventBus {
    pub fn new() -> Self {
        let (cmd_tx, cmd_rx) = crossbeam_channel::bounded(64);
        let (telemetry_tx, telemetry_rx) = crossbeam_channel::bounded(128);
        let (overlay_tx, overlay_rx) = crossbeam_channel::bounded(1);
        Self {
            cmd_tx,
            cmd_rx,
            telemetry_tx,
            telemetry_rx,
            overlay_tx,
            overlay_rx,
        }
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}
