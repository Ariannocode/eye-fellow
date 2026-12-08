use std::fmt;

use crate::config::schema::{AppConfig, CalibrationProfile};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationError {
    pub field: &'static str,
    pub message: String,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.field, self.message)
    }
}

impl std::error::Error for ValidationError {}

fn check_range_f32(
    errors: &mut Vec<ValidationError>,
    field: &'static str,
    value: f32,
    min: f32,
    max: f32,
) {
    if !value.is_finite() || value < min || value > max {
        errors.push(ValidationError {
            field,
            message: format!("must be finite and in [{min}, {max}], got {value}"),
        });
    }
}

fn check_range_u32(
    errors: &mut Vec<ValidationError>,
    field: &'static str,
    value: u32,
    min: u32,
    max: u32,
) {
    if value < min || value > max {
        errors.push(ValidationError {
            field,
            message: format!("must be in [{min}, {max}], got {value}"),
        });
    }
}

/// Validates all user-configurable ranges before saving or applying to runtime threads.
pub fn validate_config(cfg: &AppConfig) -> Result<(), Vec<ValidationError>> {
    let mut errors = Vec::new();

    if cfg.schema_version == 0 {
        errors.push(ValidationError {
            field: "schema_version",
            message: "must be >= 1".to_string(),
        });
    }

    // Camera
    check_range_u32(
        &mut errors,
        "camera.preferred_width",
        cfg.camera.preferred_width,
        160,
        3840,
    );
    check_range_u32(
        &mut errors,
        "camera.preferred_height",
        cfg.camera.preferred_height,
        120,
        2160,
    );
    check_range_u32(&mut errors, "camera.target_fps", cfg.camera.target_fps, 5, 120);

    // Tracking
    if cfg.tracking.active_profile.trim().is_empty() {
        errors.push(ValidationError {
            field: "tracking.active_profile",
            message: "must not be empty".to_string(),
        });
    }
    check_range_f32(
        &mut errors,
        "tracking.ear_threshold",
        cfg.tracking.ear_threshold,
        0.05,
        0.45,
    );
    check_range_f32(
        &mut errors,
        "tracking.ear_auto_ratio",
        cfg.tracking.ear_auto_ratio,
        0.30,
        0.90,
    );

    // Smoothing
    check_range_f32(
        &mut errors,
        "smoothing.one_euro_min_cutoff",
        cfg.smoothing.one_euro_min_cutoff,
        0.05,
        10.0,
    );
    check_range_f32(
        &mut errors,
        "smoothing.one_euro_beta",
        cfg.smoothing.one_euro_beta,
        0.0,
        1.0,
    );
    check_range_f32(
        &mut errors,
        "smoothing.ema_alpha",
        cfg.smoothing.ema_alpha,
        0.01,
        1.0,
    );
    check_range_f32(
        &mut errors,
        "smoothing.deadzone_px",
        cfg.smoothing.deadzone_px,
        0.0,
        50.0,
    );

    // Click engine
    check_range_u32(
        &mut errors,
        "click.blink_hold_ms",
        cfg.click.blink_hold_ms,
        50,
        1000,
    );
    check_range_u32(
        &mut errors,
        "click.max_hold_ms",
        cfg.click.max_hold_ms,
        150,
        5000,
    );
    if cfg.click.max_hold_ms <= cfg.click.blink_hold_ms {
        errors.push(ValidationError {
            field: "click.max_hold_ms",
            message: format!(
                "must be strictly greater than click.blink_hold_ms ({})",
                cfg.click.blink_hold_ms
            ),
        });
    }
    check_range_u32(
        &mut errors,
        "click.cooldown_ms",
        cfg.click.cooldown_ms,
        100,
        3000,
    );
    check_range_u32(
        &mut errors,
        "click.pre_blink_freeze_ms",
        cfg.click.pre_blink_freeze_ms,
        0,
        500,
    );

    // Appearance
    if cfg.appearance.cursor_skin.trim().is_empty() {
        errors.push(ValidationError {
            field: "appearance.cursor_skin",
            message: "must not be empty".to_string(),
        });
    }
    check_range_u32(
        &mut errors,
        "appearance.cursor_scale",
        cfg.appearance.cursor_scale,
        1,
        6,
    );
    check_range_u32(&mut errors, "appearance.ui_scale", cfg.appearance.ui_scale, 1, 4);

    // General
    if cfg.general.locale.trim().is_empty() {
        errors.push(ValidationError {
            field: "general.locale",
            message: "must not be empty".to_string(),
        });
    }
    let level = cfg.general.log_level.to_ascii_lowercase();
    if !matches!(
        level.as_str(),
        "trace" | "debug" | "info" | "warn" | "error"
    ) {
        errors.push(ValidationError {
            field: "general.log_level",
            message: format!(
                "must be one of trace|debug|info|warn|error, got '{}'",
                cfg.general.log_level
            ),
        });
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Validates a calibration profile before saving or loading into the gaze mapper.
pub fn validate_calibration_profile(
    profile: &CalibrationProfile,
) -> Result<(), Vec<ValidationError>> {
    let mut errors = Vec::new();

    if profile.name.trim().is_empty() {
        errors.push(ValidationError {
            field: "profile.name",
            message: "must not be empty".to_string(),
        });
    }
    if profile.screen_width == 0 || profile.screen_height == 0 {
        errors.push(ValidationError {
            field: "profile.screen_dimensions",
            message: "screen_width and screen_height must be > 0".to_string(),
        });
    }
    if !profile.ridge_lambda.is_finite() || profile.ridge_lambda < 0.0 {
        errors.push(ValidationError {
            field: "profile.ridge_lambda",
            message: "must be finite and >= 0.0".to_string(),
        });
    }
    if !profile.coeffs_x.iter().all(|v| v.is_finite()) {
        errors.push(ValidationError {
            field: "profile.coeffs_x",
            message: "all coefficients must be finite".to_string(),
        });
    }
    if !profile.coeffs_y.iter().all(|v| v.is_finite()) {
        errors.push(ValidationError {
            field: "profile.coeffs_y",
            message: "all coefficients must be finite".to_string(),
        });
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_valid() {
        let cfg = AppConfig::default();
        assert!(validate_config(&cfg).is_ok());
    }

    #[test]
    fn rejects_invalid_ranges() {
        let mut cfg = AppConfig::default();
        cfg.tracking.ear_threshold = 0.95;
        cfg.click.blink_hold_ms = 500;
        cfg.click.max_hold_ms = 400;
        cfg.appearance.ui_scale = 0;
        cfg.general.log_level = "verbose".to_string();

        let errs = validate_config(&cfg).expect_err("expected validation errors");
        let fields: Vec<&str> = errs.iter().map(|e| e.field).collect();
        assert!(fields.contains(&"tracking.ear_threshold"));
        assert!(fields.contains(&"click.max_hold_ms"));
        assert!(fields.contains(&"appearance.ui_scale"));
        assert!(fields.contains(&"general.log_level"));
    }

    #[test]
    fn rejects_non_finite_calibration_coeffs() {
        let mut profile = CalibrationProfile::default();
        profile.coeffs_x[3] = f64::NAN;
        profile.screen_width = 0;

        let errs = validate_calibration_profile(&profile).expect_err("expected errors");
        let fields: Vec<&str> = errs.iter().map(|e| e.field).collect();
        assert!(fields.contains(&"profile.coeffs_x"));
        assert!(fields.contains(&"profile.screen_dimensions"));
    }
}
