use std::fmt;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use directories::ProjectDirs;
use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::config::schema::{AppConfig, CalibrationFile, StatsData};
use crate::config::validation::{validate_calibration_profile, validate_config, ValidationError};

const CONFIG_FILE_NAME: &str = "config.toml";
const CALIBRATION_FILE_NAME: &str = "calibration.toml";
const STATS_FILE_NAME: &str = "stats.toml";

#[derive(Debug)]
pub enum StoreError {
    Io(io::Error),
    Serialize(toml::ser::Error),
    Validation(Vec<ValidationError>),
    NoAppDataDir,
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "I/O error: {e}"),
            Self::Serialize(e) => write!(f, "TOML serialization error: {e}"),
            Self::Validation(errs) => {
                let joined: Vec<String> = errs.iter().map(|e| e.to_string()).collect();
                write!(f, "Validation failed: {}", joined.join("; "))
            }
            Self::NoAppDataDir => write!(f, "Could not resolve AppData directory"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<io::Error> for StoreError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<toml::ser::Error> for StoreError {
    fn from(value: toml::ser::Error) -> Self {
        Self::Serialize(value)
    }
}

/// Outcome of loading a TOML file, indicating whether corrupt recovery occurred.
#[derive(Debug, Clone)]
pub struct LoadOutcome<T> {
    pub value: T,
    pub recovered_from_corrupt: bool,
    pub created_default: bool,
}

/// Manages atomic persistence of `config.toml`, `calibration.toml`, and `stats.toml`.
#[derive(Debug, Clone)]
pub struct ConfigStore {
    base_dir: PathBuf,
}

impl ConfigStore {
    /// Resolves `%APPDATA%\EyeFollower` (or portable `./data` if `portable.flag` exists next to exe).
    pub fn resolve_default() -> Result<Self, StoreError> {
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                if exe_dir.join("portable.flag").exists() {
                    return Ok(Self::with_dir(exe_dir.join("data")));
                }
            }
        }

        let dirs = ProjectDirs::from("", "", "EyeFollower").ok_or(StoreError::NoAppDataDir)?;
        Ok(Self::with_dir(dirs.config_dir().to_path_buf()))
    }

    /// Creates a store rooted at an explicit directory (useful for tests and portable mode).
    pub fn with_dir(base_dir: PathBuf) -> Self {
        Self { base_dir }
    }

    pub fn base_dir(&self) -> &Path {
        &self.base_dir
    }

    pub fn logs_dir(&self) -> PathBuf {
        self.base_dir.join("logs")
    }

    pub fn config_path(&self) -> PathBuf {
        self.base_dir.join(CONFIG_FILE_NAME)
    }

    pub fn calibration_path(&self) -> PathBuf {
        self.base_dir.join(CALIBRATION_FILE_NAME)
    }

    pub fn stats_path(&self) -> PathBuf {
        self.base_dir.join(STATS_FILE_NAME)
    }

    pub fn load_config(&self) -> Result<LoadOutcome<AppConfig>, StoreError> {
        let mut outcome = self.load_or_recover::<AppConfig>(&self.config_path())?;
        if validate_config(&outcome.value).is_err() {
            backup_corrupt_file(&self.config_path())?;
            let default_cfg = AppConfig::default();
            self.save_config(&default_cfg)?;
            outcome.value = default_cfg;
            outcome.recovered_from_corrupt = true;
        }
        Ok(outcome)
    }

    pub fn save_config(&self, cfg: &AppConfig) -> Result<(), StoreError> {
        validate_config(cfg).map_err(StoreError::Validation)?;
        let content = toml::to_string_pretty(cfg)?;
        write_atomic(&self.config_path(), &content)?;
        Ok(())
    }

    pub fn load_calibration(&self) -> Result<LoadOutcome<CalibrationFile>, StoreError> {
        self.load_or_recover::<CalibrationFile>(&self.calibration_path())
    }

    pub fn save_calibration(&self, cal: &CalibrationFile) -> Result<(), StoreError> {
        for profile in &cal.profiles {
            validate_calibration_profile(profile).map_err(StoreError::Validation)?;
        }
        let content = toml::to_string_pretty(cal)?;
        write_atomic(&self.calibration_path(), &content)?;
        Ok(())
    }

    pub fn load_stats(&self) -> Result<LoadOutcome<StatsData>, StoreError> {
        self.load_or_recover::<StatsData>(&self.stats_path())
    }

    pub fn save_stats(&self, stats: &StatsData) -> Result<(), StoreError> {
        let content = toml::to_string_pretty(stats)?;
        write_atomic(&self.stats_path(), &content)?;
        Ok(())
    }

    fn load_or_recover<T>(&self, path: &Path) -> Result<LoadOutcome<T>, StoreError>
    where
        T: DeserializeOwned + Serialize + Default,
    {
        fs::create_dir_all(&self.base_dir)?;

        if !path.exists() {
            let default_val = T::default();
            let content = toml::to_string_pretty(&default_val)?;
            write_atomic(path, &content)?;
            return Ok(LoadOutcome {
                value: default_val,
                recovered_from_corrupt: false,
                created_default: true,
            });
        }

        let raw = fs::read_to_string(path)?;
        match toml::from_str::<T>(&raw) {
            Ok(parsed) => Ok(LoadOutcome {
                value: parsed,
                recovered_from_corrupt: false,
                created_default: false,
            }),
            Err(err) => {
                tracing::warn!(
                    path = %path.display(),
                    error = %err,
                    "Corrupt TOML detected; backing up to .corrupt.bak and regenerating defaults"
                );
                backup_corrupt_file(path)?;
                let default_val = T::default();
                let content = toml::to_string_pretty(&default_val)?;
                write_atomic(path, &content)?;
                Ok(LoadOutcome {
                    value: default_val,
                    recovered_from_corrupt: true,
                    created_default: false,
                })
            }
        }
    }
}

fn backup_corrupt_file(path: &Path) -> io::Result<()> {
    let mut bak_os = path.as_os_str().to_os_string();
    bak_os.push(".corrupt.bak");
    let bak_path = PathBuf::from(bak_os);
    if bak_path.exists() {
        fs::remove_file(&bak_path)?;
    }
    fs::rename(path, &bak_path)?;
    Ok(())
}

/// Writes `content` atomically: `<file>.tmp` -> `write_all` -> `sync_all` -> `rename`.
pub fn write_atomic(path: &Path, content: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut tmp_os = path.as_os_str().to_os_string();
    tmp_os.push(".tmp");
    let tmp_path = PathBuf::from(tmp_os);

    {
        let mut file = File::create(&tmp_path)?;
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
    }

    fs::rename(&tmp_path, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::schema::{CalibrationPointData, CalibrationProfile};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "eye_follower_test_{label}_{}_{nanos}",
            std::process::id()
        ))
    }

    #[test]
    fn creates_default_config_and_leaves_no_tmp() {
        let dir = unique_temp_dir("default_cfg");
        let store = ConfigStore::with_dir(dir.clone());

        let outcome = store.load_config().expect("load_config");
        assert!(outcome.created_default);
        assert!(!outcome.recovered_from_corrupt);
        assert_eq!(outcome.value, AppConfig::default());
        assert!(store.config_path().exists());

        let tmp_path = PathBuf::from(format!("{}.tmp", store.config_path().display()));
        assert!(!tmp_path.exists(), "temporary file should be renamed away");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn recovers_corrupt_toml_with_bak_file() {
        let dir = unique_temp_dir("corrupt_toml");
        fs::create_dir_all(&dir).expect("create temp dir");
        let store = ConfigStore::with_dir(dir.clone());

        let garbage = "this is not valid toml = = = [[[";
        fs::write(store.config_path(), garbage).expect("write corrupt file");

        let outcome = store.load_config().expect("recover from corrupt");
        assert!(outcome.recovered_from_corrupt);
        assert_eq!(outcome.value, AppConfig::default());

        let bak_path = PathBuf::from(format!("{}.corrupt.bak", store.config_path().display()));
        assert!(bak_path.exists(), "corrupt backup should exist");
        let bak_contents = fs::read_to_string(&bak_path).expect("read bak");
        assert_eq!(bak_contents, garbage);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn calibration_profile_round_trip() {
        let dir = unique_temp_dir("cal_roundtrip");
        let store = ConfigStore::with_dir(dir.clone());

        let profile = CalibrationProfile {
            name: "desk_monitor".to_string(),
            created_at: "2026-12-08T14:00:00Z".to_string(),
            screen_width: 2560,
            screen_height: 1440,
            mapping_kind: "ridge_quad_headpose".to_string(),
            ridge_lambda: 0.05,
            quality_score: 92.5,
            mean_error_px: 16.4,
            baseline_ear_open: 0.31,
            coeffs_x: [0.51, 1.12, -0.04, 0.02, -0.01, 0.03, 0.19, -0.02],
            coeffs_y: [0.49, 0.03, 1.08, -0.02, 0.01, 0.04, -0.03, 0.21],
            points: vec![CalibrationPointData {
                target_norm: [0.1, 0.1],
                gaze_vec: [-0.14, -0.11],
                head_vec: [-0.03, -0.02],
                ear_open: 0.31,
                sample_count: 25,
                mad_spread: 0.007,
            }],
        };

        let file = CalibrationFile {
            schema_version: 1,
            profiles: vec![profile],
        };

        store.save_calibration(&file).expect("save_calibration");
        let loaded = store.load_calibration().expect("load_calibration");
        assert!(!loaded.recovered_from_corrupt);
        assert_eq!(loaded.value, file);

        let _ = fs::remove_dir_all(&dir);
    }
}
