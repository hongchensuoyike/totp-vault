//! Cross-platform camera capture for QR scanning.
//!
//! The rest of the app only knows two things: whether this device can offer a camera
//! ([`available`]) and how to open one ([`open`]). The concrete backend is selected by
//! target, mirroring the `platform` split in `gate.rs`:
//!
//! | target | backend | source |
//! | --- | --- | --- |
//! | Linux | Video4Linux2 | `nokhwa` native |
//! | Windows | MediaFoundation | `nokhwa` native |
//! | macOS | AVFoundation | `nokhwa` native |
//! | iOS | AVFoundation | the objc2 bridge in this file |
//! | Android | none | image entry lives on the add-account page |
//! | other / WASM | none | image entry lives on the add-account page |
//!
//! Every frame is delivered as straight-alpha RGBA8 (rows top-to-bottom) so the caller can
//! hand it straight to `rune::Pixels` for preview and to `totpvault_qrimg::decode_rgba` for
//! detection. The crate-level `#![deny(unsafe_code)]` holds: nokhwa's unsafe internals stay
//! inside that dependency; this module only uses its safe API.
//!
//! A camera is optional. When no device exists, is busy, or is denied, [`open`] returns an
//! error and the scan screen shows the reason; the image entry lives on the add-account page.
//! Nothing here panics on a missing or hostile device.

use std::time::Duration;

/// One captured frame, ready for both preview and decoding.
pub struct Frame {
    pub width: u32,
    pub height: u32,
    /// Straight-alpha RGBA8, `width * height * 4` bytes.
    pub rgba: Vec<u8>,
}

/// Failure to enumerate or open a camera. Kept deliberately coarse: the UI shows one
/// "camera unavailable, use an image" message for all of them; details go to the log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// This target has no capture backend compiled in (Android / WASM). Kept for the
    /// cross-platform contract even though the desktop targets never construct it.
    #[allow(dead_code)]
    Unsupported,
    /// No camera device is present.
    NotFound,
    /// The device exists but could not be opened (busy, permission denied, unplugged).
    Busy,
    /// A frame could not be captured or converted to RGBA.
    Frame,
}

impl Error {
    pub fn i18n_key(self) -> &'static str {
        match self {
            Error::Unsupported | Error::NotFound => "scan.no_camera",
            Error::Busy => "scan.camera_busy",
            Error::Frame => "scan.camera_frame",
        }
    }
}

/// A live capture session. `next_frame` blocks until a frame arrives or the timeout elapses.
/// Dropping the session releases the device. The session stays on its dedicated thread, so
/// it does not need to be `Send` (nokhwa's device holds a non-Send backend handle).
pub trait Camera {
    fn next_frame(&mut self, timeout: Duration) -> Result<Frame, Error>;
}

/// Whether this build can offer a camera at all (compiled backend + at least one device).
/// Cheap enough to call when entering a scan screen. A false result must not disable the
/// image/clipboard fallback.
pub fn available() -> bool {
    platform::available()
}

/// Open the first usable camera. Callers must treat an error as "fall back to image".
pub fn open() -> Result<Box<dyn Camera>, Error> {
    platform::open()
}

/// Start a background capture loop. It owns the device until a code is found, the stop flag
/// is set, or capture fails. Frames paint straight into `preview` via `Pixels::set` (which
/// wakes only the windows showing it, off the UI thread); decode is throttled to roughly
/// 8 Hz so a 720p `rxing` pass never saturates the CPU. A successful decode is handed to
/// `Latest`, which wakes the window and is drained in `poll` on the UI thread.
///
/// No state is mutated off-thread except through `Pixels`/`Latest`, so the view stays pure.
pub fn spawn(
    preview: rune::Pixels,
    latest: std::sync::Arc<rune::Latest<Result<String, Error>>>,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    started: std::sync::Arc<std::sync::atomic::AtomicBool>,
) {
    let _ = std::thread::Builder::new()
        .name("qr-camera".into())
        .spawn(move || {
            use std::sync::atomic::Ordering;
            use std::time::Instant;

            let mut cam = match open() {
                Ok(c) => c,
                Err(e) => {
                    latest.request((), move |_| Err(e));
                    return;
                }
            };
            let mut last_decode = Instant::now() - Duration::from_secs(1);
            while !stop.load(Ordering::Relaxed) {
                let frame = match cam.next_frame(Duration::from_millis(500)) {
                    Ok(f) => f,
                    Err(e) => {
                        if !stop.load(Ordering::Relaxed) {
                            latest.request((), move |_| Err(e));
                        }
                        return;
                    }
                };
                preview.set(frame.width, frame.height, frame.rgba.clone());
                started.store(true, Ordering::Relaxed);

                if last_decode.elapsed() >= Duration::from_millis(120) {
                    last_decode = Instant::now();
                    if let Ok(text) =
                        totpvault_qrimg::decode_rgba(frame.width, frame.height, &frame.rgba)
                    {
                        latest.request((), move |_| Ok(text));
                        return;
                    }
                }
            }
            // Device drops here, releasing the camera for the next scan.
        });
}

// ---- Platform backends ----------------------------------------------------------------

mod platform;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_keys_are_stable_and_distinct() {
        assert_eq!(Error::Unsupported.i18n_key(), "scan.no_camera");
        assert_eq!(Error::NotFound.i18n_key(), "scan.no_camera");
        assert_eq!(Error::Busy.i18n_key(), "scan.camera_busy");
        assert_eq!(Error::Frame.i18n_key(), "scan.camera_frame");
    }

    /// Enumerating must never panic, even on a headless machine with no device nodes.
    #[test]
    fn enumeration_never_panics() {
        let _ = available();
        // On a target without a backend open must fail closed, never succeed.
        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        assert!(matches!(open(), Err(Error::Unsupported)));
    }
}
