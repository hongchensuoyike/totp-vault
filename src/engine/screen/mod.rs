//! Automatic whole-desktop capture for "scan the QR code shown anywhere on this desktop".
//!
//! There is no area picker: the user presses one button and the app captures, searches the
//! whole image for a QR code and fills the form. The caller keeps this window on screen for
//! the first attempt (the code is often beside it) and only minimizes it for a second attempt
//! when the first shot found nothing, because then the window may be covering the code.
//!
//! This is a desktop-only feature: [`supported`] is false on Android/iOS, and the scan screen
//! hides the entry there. Every backend blocks (portal round trip, `screencapture`, PowerShell),
//! so callers run [`capture`] on a worker thread — never in `view`, `poll` or a UI handler.
//!
//! | target | backend |
//! | --- | --- |
//! | Linux | XDG portal `Screenshot` (Wayland and X11), with local tools as fallback |
//! | macOS | the built-in `/usr/sbin/screencapture` |
//! | Windows | whole desktop through Windows PowerShell (`CopyFromScreen`) |
//!
//! No unsafe code and no extra system libraries: each backend is the platform's own capture
//! facility. A denial, a missing portal, a slow desktop and a broken tool all fail closed with
//! one of the few [`Error`] variants the UI knows how to explain.

use std::path::{Path, PathBuf};
use std::time::Duration;

/// Refuse a screenshot bigger than this before reading it into memory. A 5K PNG of a desktop
/// is a few MiB; this is an order of magnitude above that and still bounds the allocation.
pub const MAX_SHOT_BYTES: u64 = 48 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// This target has no capture backend compiled in.
    #[allow(dead_code)]
    Unsupported,
    /// No portal / screencapture / PowerShell answered.
    Unavailable,
    /// The user refused the screen-recording permission, or the portal was cancelled.
    /// Only the XDG portal reports this; the other backends fold a refusal into a failure.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    Denied,
    /// The backend did not answer in time; the caller can try again.
    /// Only the portal call has its own deadline; the tool backends kill and report failure.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    Timeout,
    /// The backend ran but produced no readable image.
    Failed,
    /// The backend produced an empty or oversized file.
    Empty,
}

impl Error {
    pub fn i18n_key(self) -> &'static str {
        match self {
            Error::Denied => "scan.screen_denied",
            Error::Timeout => "scan.screen_timeout",
            Error::Unsupported | Error::Unavailable | Error::Failed | Error::Empty => {
                "scan.screen_failed"
            }
        }
    }
}

/// Whether this build can offer a screen capture. The scan screen uses this to hide the
/// entry entirely on phones and tablets, where reading the device's own display makes no sense.
pub const fn supported() -> bool {
    cfg!(any(
        target_os = "linux",
        target_os = "windows",
        target_os = "macos"
    ))
}

/// Capture every display into PNG bytes. Blocking; call from a worker thread.
pub fn capture() -> Result<Vec<u8>, Error> {
    platform::capture()
}

fn temp_path() -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    static SEQ: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "totp-vault-screen-{}-{nanos}-{seq}.png",
        std::process::id()
    ))
}

/// Read the shot back, refusing empty/oversized files, and remove the temporary file.
fn read_shot(path: &Path) -> Result<Vec<u8>, Error> {
    let result = read_shot_inner(path);
    let _ = std::fs::remove_file(path);
    result
}

fn read_shot_inner(path: &Path) -> Result<Vec<u8>, Error> {
    let size = std::fs::metadata(path).map_err(|_| Error::Failed)?.len();
    if size == 0 || size > MAX_SHOT_BYTES {
        return Err(Error::Empty);
    }
    std::fs::read(path).map_err(|_| Error::Failed)
}

/// How a capture command ended. A missing program falls through to the next fallback; a
/// program that ran but failed is reported rather than silently retried as success.
enum Ran {
    SpawnFailed,
    Exited(bool),
}

/// Wait for a capture command, killing it if it hangs. A broken tool must not hold the worker
/// forever.
fn run(mut cmd: std::process::Command, timeout: Duration) -> Ran {
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    let Ok(mut child) = cmd.spawn() else {
        return Ran::SpawnFailed;
    };
    let deadline = std::time::Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ran::Exited(status.success()),
            Ok(None) if std::time::Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                return Ran::Exited(false);
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(25)),
            Err(_) => return Ran::Exited(false),
        }
    }
}

// ---- Platform backends ----------------------------------------------------------------

mod platform;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_keys_are_stable() {
        assert_eq!(Error::Denied.i18n_key(), "scan.screen_denied");
        assert_eq!(Error::Timeout.i18n_key(), "scan.screen_timeout");
        assert_eq!(Error::Unavailable.i18n_key(), "scan.screen_failed");
        assert_eq!(Error::Empty.i18n_key(), "scan.screen_failed");
    }

    /// Writing and reading a shot is bounded and always removes the temporary file.
    #[test]
    fn read_shot_rejects_empty_and_cleans_up() {
        let path = temp_path();
        std::fs::write(&path, b"png").unwrap();
        assert_eq!(read_shot(&path).unwrap(), b"png");
        assert!(!path.exists());

        let empty = temp_path();
        std::fs::write(&empty, b"").unwrap();
        assert_eq!(read_shot(&empty).unwrap_err(), Error::Empty);
        assert!(!empty.exists());
    }

    #[test]
    fn desktop_builds_support_the_feature() {
        #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
        assert!(supported());
        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        assert!(!supported());
    }
}
