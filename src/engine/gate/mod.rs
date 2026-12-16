//! App-open gate: the platform's own user verification, and nothing else.
//!
//! There is no app password and no app PIN. The vault data key lives in the OS
//! keystore (`keystore.rs`); before the key is read, the OS is asked to verify the
//! user (Windows Hello, Touch ID / Face ID, or polkit on Linux). A device with no enrolled
//! platform gate opens under the keystore's own at-rest protection, and the UI says
//! so plainly instead of inventing a weaker second secret.
//!
//! Android is the one target that does not live in this module: Rune's
//! [`Tx::request_user_presence`](rune::Tx::request_user_presence) owns the
//! `BiometricPrompt` there (API 26+, no AndroidX), so `model::gate` hands it the request
//! from `poll`. The other targets answer through the [`platform_verify`] worker below.
//!
//! The result type is Rune's [`UserPresenceResult`]: a probe or prompt that cannot
//! verify is not a boolean. `Unavailable`/`NotEnrolled` mean "this device has no gate"
//! (keystore protection is all there is), while `LockedOut`/`Failed` mean the gate
//! exists but refuses right now and the app must fail closed.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use rune::{UserPresenceError, UserPresenceResult};

/// User-facing copy for the platform gate. Windows Hello is the OS feature, and it may ask
/// for the Hello PIN, so the Windows build must not say "biometric", "face" or "fingerprint".
pub const LABEL: &str = if cfg!(target_os = "windows") {
    "gate.hello"
} else if cfg!(target_os = "linux") {
    "gate.system"
} else if cfg!(target_os = "android") {
    "gate.android"
} else {
    "gate.biometric"
};
pub const USE: &str = if cfg!(target_os = "windows") {
    "gate.use_hello"
} else if cfg!(target_os = "linux") {
    "gate.use_system"
} else if cfg!(target_os = "android") {
    "gate.use_android"
} else {
    "gate.use_biometric"
};
pub const FAILED: &str = if cfg!(target_os = "windows") {
    "gate.hello_failed"
} else if cfg!(target_os = "linux") {
    "gate.system_failed"
} else if cfg!(target_os = "android") {
    "gate.android_failed"
} else {
    "gate.biometric_failed"
};

/// This device has no enrolled platform gate, so opening is left to the keystore's
/// own at-rest protection (the signed-in OS account). Never dress that up as a
/// verification step: there is nobody to verify against.
pub const NO_PLATFORM: &str = "gate.platform_missing";
/// The startup probe has not landed yet; the gate screens must not guess.
pub const CHECKING: &str = "gate.checking";
/// The gate exists but stopped verifying. Failing closed is the only safe answer:
/// opening from the keystore here would skip a verification the device promises.
pub const LOCKED_OUT: &str = "gate.locked_out";
/// A prompt reported the credential is no longer enrolled. The attempt stays closed;
/// the next one opens under the keystore, so the notice says what is about to happen.
pub const NOT_ENROLLED: &str = "gate.not_enrolled";
/// A prompt could not run (sensor busy, OS API error). Fail closed and retry.
/// Android maps this to "no gate" instead (its probe is the first prompt).
#[cfg_attr(target_os = "android", allow(dead_code))]
pub const UNAVAILABLE: &str = "gate.unavailable";
/// The reason shown in the OS prompt (Apple `localizedReason`, Windows Hello's message).
/// Unused on Linux and in test builds, where no real OS prompt is raised.
#[allow(dead_code)]
pub const REASON: &str = "gate.biometric_reason";
/// Android's prompt title wants a sentence, not the lowercase reason fragment Apple takes.
#[cfg(target_os = "android")]
pub const TITLE: &str = "gate.biometric_title";

/// Cancels the prompt a worker is showing. A lock flips this token and wakes the worker's
/// wait, so Apple's sheet is dismissed immediately instead of lingering for the timeout;
/// Windows and polkit cannot dismiss their system UI, but their verdict is fenced out.
#[derive(Clone, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    /// Mark the running prompt stale. The worker returns `Cancelled` as soon as it notices.
    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    /// Whether the prompt was abandoned, so the worker should stop waiting.
    #[cfg_attr(any(test, target_os = "android"), allow(dead_code))]
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// Whether this device offers the platform gate (Hello, Touch ID, or polkit). Called only
/// from a worker: the check is itself a platform call (WinRT async, a pkexec version probe,
/// an LAContext preflight), so a view or a UI handler must never wait for it.
///
/// `Unavailable`/`NotEnrolled` say there is no gate to run; `LockedOut`/`Failed` say the
/// gate exists and must not be skipped.
#[cfg_attr(any(test, target_os = "android"), allow(dead_code))]
pub fn platform_available() -> UserPresenceResult {
    platform::available()
}

/// Show the platform gate's own prompt and block until the OS answers. Called only from
/// the gate worker; the UI thread stays free to paint, and on Windows that is also what
/// lets COM deliver the async completion instead of deadlocking the app.
///
/// `parent` is the native window handle used to own the prompt on Windows. Without it a
/// desktop `UserConsentVerifier` prompt can open behind the window, which looks exactly
/// like a frozen app. `cancel` is flipped when the vault locks while the prompt is up.
#[cfg_attr(any(test, target_os = "android"), allow(dead_code))]
pub fn platform_verify(parent: Option<isize>, cancel: &CancelToken) -> UserPresenceResult {
    platform::verify(parent, cancel)
}

/// The parent handle for the system prompt. Only Windows needs one; every other target
/// keeps the platform's own prompt ownership.
#[cfg(target_os = "windows")]
pub fn parent_handle(window: &rune::WindowHandle) -> Option<isize> {
    use rune::raw_window_handle::RawWindowHandle;
    window
        .with_raw_handle(|handle| match handle.as_raw() {
            RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
            _ => None,
        })
        .ok()
        .flatten()
}

#[cfg(not(target_os = "windows"))]
pub fn parent_handle(_window: &rune::WindowHandle) -> Option<isize> {
    None
}

#[cfg_attr(any(test, target_os = "android"), allow(dead_code))]
mod platform;
