use std::fmt;

use windows::core::HSTRING;
use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE};
use windows::Win32::System::Threading::CreateMutexW;

const DEFAULT_MUTEX_NAME: &str = "Local\\EyeFollower_SingleInstance_Mutex";

#[derive(Debug)]
pub enum SingleInstanceError {
    AlreadyRunning,
    Win32(windows::core::Error),
}

impl fmt::Display for SingleInstanceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyRunning => write!(f, "Another instance of Eye Follower is already running"),
            Self::Win32(err) => write!(f, "Failed to create single-instance mutex: {err}"),
        }
    }
}

impl std::error::Error for SingleInstanceError {}

/// RAII guard owning the Win32 named mutex for single-instance enforcement.
pub struct SingleInstanceGuard {
    handle: HANDLE,
}

impl SingleInstanceGuard {
    /// Acquires the default application-wide single-instance mutex.
    pub fn acquire() -> Result<Self, SingleInstanceError> {
        Self::acquire_named(DEFAULT_MUTEX_NAME)
    }

    /// Acquires a named Win32 mutex; returns `AlreadyRunning` if it already existed.
    pub fn acquire_named(name: &str) -> Result<Self, SingleInstanceError> {
        let wide_name = HSTRING::from(name);
        let handle = unsafe { CreateMutexW(None, false, &wide_name) }
            .map_err(SingleInstanceError::Win32)?;

        let last_err = unsafe { GetLastError() };
        if last_err == ERROR_ALREADY_EXISTS {
            unsafe {
                let _ = CloseHandle(handle);
            }
            return Err(SingleInstanceError::AlreadyRunning);
        }

        Ok(Self { handle })
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        if !self.handle.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.handle);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn single_instance_mutex_blocks_second_and_releases_on_drop() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let mutex_name = format!(
            "Local\\EyeFollower_Test_Mutex_{}_{nanos}",
            std::process::id()
        );

        let first = SingleInstanceGuard::acquire_named(&mutex_name)
            .expect("first acquisition should succeed");

        let second = SingleInstanceGuard::acquire_named(&mutex_name);
        assert!(
            matches!(second, Err(SingleInstanceError::AlreadyRunning)),
            "second acquisition while first is alive must fail with AlreadyRunning"
        );

        drop(first);

        let third = SingleInstanceGuard::acquire_named(&mutex_name)
            .expect("acquisition after drop should succeed");
        drop(third);
    }
}
