//! Apple LocalAuthentication gate (macOS Touch ID, iOS Face ID / Touch ID with the
//! system passcode fallback). Audited unsafe island: objc2 exposes every call as unsafe.

use std::sync::mpsc;
use std::time::{Duration, Instant};

use block2::RcBlock;
use objc2::runtime::Bool;
use objc2_foundation::{NSError, NSString};
use objc2_local_authentication::{LAContext, LAError, LAPolicy};

use super::super::{CancelToken, UserPresenceError, UserPresenceResult};

/// Keep the dialog open while the user reaches for the sensor, but never
/// leave a gate call waiting forever.
const TIMEOUT: Duration = Duration::from_secs(90);
/// How often a waiting worker checks whether the vault locked underneath it.
const POLL: Duration = Duration::from_millis(50);

fn policy() -> LAPolicy {
    // The OS's own user verification: biometrics first, with the device
    // passcode/password as the system-managed fallback. Biometrics-only returns
    // `UserFallback` when the user picks the system's "Enter Passcode" option
    // without showing a passcode sheet, and locks Face ID/Touch ID into a dead end.
    // This is still the platform gate (like Windows Hello's PIN and Android's
    // device credential), not an app password or app PIN.
    LAPolicy::DeviceOwnerAuthentication
}

/// Map an `LAError` code to the framework's typed outcome. Lockout is not "no
/// gate": the device has an enrolled biometric and must fail closed.
fn map_error(code: isize) -> UserPresenceError {
    match code {
        c if c == LAError::UserCancel.0
            || c == LAError::UserFallback.0
            || c == LAError::SystemCancel.0 =>
        {
            UserPresenceError::Cancelled
        }
        c if c == LAError::BiometryNotEnrolled.0 || c == LAError::PasscodeNotSet.0 => {
            UserPresenceError::NotEnrolled
        }
        c if c == LAError::BiometryNotAvailable.0 => UserPresenceError::Unavailable,
        c if c == LAError::BiometryLockout.0 => UserPresenceError::LockedOut,
        c if c == LAError::AuthenticationFailed.0 => {
            UserPresenceError::Failed("authentication failed".into())
        }
        other => UserPresenceError::Failed(format!("LocalAuthentication error {other}")),
    }
}

/// True when the device has a usable owner credential: biometrics or a passcode/password.
pub fn available() -> UserPresenceResult {
    // Headless tests must never depend on the machine's sensor or raise a system
    // prompt: the first-run tests bind the PIN path and would otherwise flip to
    // biometric on whichever Mac runs them.
    #[cfg(test)]
    {
        Err(UserPresenceError::Unavailable)
    }
    #[cfg(not(test))]
    {
        // SAFETY: `new` initializes a fresh LAContext; `canEvaluatePolicy` is a local
        // preflight query that shows no UI and returns an owned error on failure.
        unsafe {
            match LAContext::new().canEvaluatePolicy_error(policy()) {
                Ok(()) => Ok(()),
                Err(error) => Err(map_error(error.code())),
            }
        }
    }
}

/// Show the system biometric sheet and wait for its verdict (gate worker only).
pub fn verify(_parent: Option<isize>, cancel: &CancelToken) -> UserPresenceResult {
    if cancel.is_cancelled() {
        return Err(UserPresenceError::Cancelled);
    }
    available()?;
    let reason = NSString::from_str(crate::i18n::t(crate::engine::gate::REASON));
    let (sender, receiver) = mpsc::channel::<(bool, isize)>();
    let reply = RcBlock::new(move |success: Bool, error: *mut NSError| {
        // Map inside the block: the NSError pointer only lives for this call.
        // SAFETY: the pointer is either null or a live NSError for the call.
        let code = unsafe { error.as_ref().map_or(0, |error| error.code()) };
        // The receiver may be gone after a timeout; that is not an error.
        let _ = sender.send((success.as_bool(), code));
    });
    // SAFETY: the context stays alive for the whole call, the reason is a non-empty
    // NSString, and the reply block matches `BOOL (^)(BOOL, NSError *)`.
    unsafe {
        let context = LAContext::new();
        context.evaluatePolicy_localizedReason_reply(policy(), &reason, &reply);
        let started = Instant::now();
        loop {
            match receiver.recv_timeout(POLL) {
                Ok((true, _)) => return Ok(()),
                Ok((false, code)) if code != 0 => return Err(map_error(code)),
                Ok((false, _)) => {
                    return Err(UserPresenceError::Failed("authentication failed".into()))
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    if cancel.is_cancelled() {
                        // Dismiss the sheet the lock walked away from.
                        context.invalidate();
                        return Err(UserPresenceError::Cancelled);
                    }
                    if started.elapsed() >= TIMEOUT {
                        context.invalidate();
                        return Err(UserPresenceError::Failed(
                            "the system prompt timed out".into(),
                        ));
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return Err(UserPresenceError::Failed(
                        "the system prompt closed without an answer".into(),
                    ))
                }
            }
        }
    }
}
