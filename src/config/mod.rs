pub mod schema;
pub mod store;
pub mod validation;

pub use schema::{
    AppConfig, AppearanceConfig, CalibrationFile, CalibrationPointData, CalibrationProfile,
    CameraConfig, ClickConfig, GeneralConfig, HotkeysConfig, OverlayMode, SmoothingConfig,
    SmoothingMode, StatsData, ThemeKind, TrackingConfig, TriggerMode,
};
pub use store::{ConfigStore, LoadOutcome, StoreError};
pub use validation::{validate_calibration_profile, validate_config, ValidationError};
