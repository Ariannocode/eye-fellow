use std::fs;
use std::path::Path;

use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::EnvFilter;

/// Keeps the background log writer alive; drop on application exit to flush logs.
pub struct LogGuard {
    _worker_guard: WorkerGuard,
}

/// Initializes daily-rotating local file logging under `log_dir`.
pub fn init_logging(log_dir: &Path, level: &str) -> Result<LogGuard, std::io::Error> {
    fs::create_dir_all(log_dir)?;

    let file_appender = tracing_appender::rolling::daily(log_dir, "eye_follower.log");
    let (non_blocking, worker_guard) = tracing_appender::non_blocking(file_appender);

    let directive = format!("eye_follower={level},warn");
    let env_filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(directive));

    let _ = tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_writer(non_blocking)
        .with_ansi(false)
        .with_target(true)
        .try_init();

    Ok(LogGuard {
        _worker_guard: worker_guard,
    })
}
