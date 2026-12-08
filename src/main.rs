mod app_events;
mod config;
mod infra;

use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};

use crate::config::ConfigStore;
use crate::infra::{init_logging, SingleInstanceError, SingleInstanceGuard};

fn enable_per_monitor_v2_dpi() {
    // Manifest also declares PerMonitorV2; calling this early guarantees DPI awareness
    // even when launched from contexts that ignore embedded manifests.
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

fn main() {
    enable_per_monitor_v2_dpi();

    let _instance_guard = match SingleInstanceGuard::acquire() {
        Ok(guard) => guard,
        Err(SingleInstanceError::AlreadyRunning) => {
            eprintln!("Eye Follower is already running.");
            return;
        }
        Err(err) => {
            eprintln!("Single-instance check failed: {err}");
            std::process::exit(1);
        }
    };

    let store = match ConfigStore::resolve_default() {
        Ok(store) => store,
        Err(err) => {
            eprintln!("Failed to resolve configuration directory: {err}");
            std::process::exit(1);
        }
    };

    let config_outcome = match store.load_config() {
        Ok(outcome) => outcome,
        Err(err) => {
            eprintln!("Failed to load configuration: {err}");
            std::process::exit(1);
        }
    };

    let _log_guard = match init_logging(&store.logs_dir(), &config_outcome.value.general.log_level)
    {
        Ok(guard) => guard,
        Err(err) => {
            eprintln!("Failed to initialize logging: {err}");
            std::process::exit(1);
        }
    };

    tracing::info!(
        config_dir = %store.base_dir().display(),
        recovered_corrupt = config_outcome.recovered_from_corrupt,
        created_default = config_outcome.created_default,
        locale = %config_outcome.value.general.locale,
        blink_click_enabled = config_outcome.value.click.blink_click_enabled,
        "Eye Follower Phase 1 bootstrap complete"
    );

    // Phase 5 will mount the eframe UI, tray icon, global hotkeys, and worker threads.
    let _bus = app_events::EventBus::new();
}
