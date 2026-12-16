//! Windows Hello gate through `UserConsentVerifier`, with the COM apartment entered on the
//! gate worker. Audited unsafe island for `CoInitializeEx`/`CoUninitialize` and the raw HWND.

// Only the real (non-test) calls use these; the test stubs never touch the OS.
#[cfg(not(test))]
use windows::core::{factory, HSTRING};
#[cfg(not(test))]
use windows::Security::Credentials::UI::{
    UserConsentVerificationResult, UserConsentVerifier, UserConsentVerifierAvailability,
};
#[cfg(not(test))]
use windows::Win32::Foundation::HWND;
#[cfg(not(test))]
use windows::Win32::Foundation::RPC_E_CHANGED_MODE;
#[cfg(not(test))]
use windows::Win32::System::Com::{
    CoInitializeEx, CoUninitialize, COINIT_DISABLE_OLE1DDE, COINIT_MULTITHREADED,
};
#[cfg(not(test))]
use windows::Win32::System::WinRT::IUserConsentVerifierInterop;
#[cfg(not(test))]
use windows_future::IAsyncOperation;

use super::super::{CancelToken, UserPresenceError, UserPresenceResult};

/// Balances the COM apartment this call entered, when it entered one.
#[cfg(not(test))]
struct Apartment {
    uninit: bool,
}

#[cfg(not(test))]
impl Apartment {
    fn enter() -> Option<Self> {
        // SAFETY: initializes COM on the calling thread only. An MTA is what lets
        // `IAsyncOperation::join` finish: completions are delivered on a
        // thread-pool thread instead of being queued to a message loop that is
        // blocked inside the wait. `CoInitializeEx` is refcounted, so `S_FALSE`
        // (already in an apartment) still needs its matching `CoUninitialize`;
        // `RPC_E_CHANGED_MODE` means another apartment is already active on this
        // thread and must not be torn down here.
        let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED | COINIT_DISABLE_OLE1DDE) };
        if hr.is_ok() {
            Some(Self { uninit: true })
        } else if hr == RPC_E_CHANGED_MODE {
            Some(Self { uninit: false })
        } else {
            None
        }
    }
}

#[cfg(not(test))]
impl Drop for Apartment {
    fn drop(&mut self) {
        if self.uninit {
            // SAFETY: balances the successful `CoInitializeEx` in `enter`.
            unsafe { CoUninitialize() };
        }
    }
}

/// Headless tests must not depend on the machine's Hello enrollment or raise a system
/// prompt: the first-run tests bind the PIN path and would otherwise flip to biometric
/// on whichever Windows machine runs them.
#[cfg(test)]
pub fn available() -> UserPresenceResult {
    Err(UserPresenceError::Unavailable)
}

#[cfg(not(test))]
pub fn available() -> UserPresenceResult {
    let Some(_apartment) = Apartment::enter() else {
        // Rune's host never initialized COM on this worker and the apartment
        // could not be entered: this is an error, not "no gate".
        return Err(UserPresenceError::Failed(
            "the COM apartment could not be initialized".into(),
        ));
    };
    let state = UserConsentVerifier::CheckAvailabilityAsync()
        .and_then(|op| op.join())
        .map_err(|_| UserPresenceError::Failed("Windows Hello availability check failed".into()))?;
    if state == UserConsentVerifierAvailability::Available {
        Ok(())
    } else if state == UserConsentVerifierAvailability::NotConfiguredForUser {
        Err(UserPresenceError::NotEnrolled)
    } else if state == UserConsentVerifierAvailability::DeviceNotPresent
        || state == UserConsentVerifierAvailability::DisabledByPolicy
    {
        // No sensor, or the OS policy disabled Hello: nothing can verify here.
        Err(UserPresenceError::Unavailable)
    } else if state == UserConsentVerifierAvailability::DeviceBusy {
        // Another app owns the sensor right now: retryable, so fail closed.
        Err(UserPresenceError::Failed("Windows Hello is busy".into()))
    } else {
        Err(UserPresenceError::Unavailable)
    }
}

#[cfg(test)]
#[allow(dead_code)]
pub fn verify(_parent: Option<isize>, _cancel: &CancelToken) -> UserPresenceResult {
    Err(UserPresenceError::Unavailable)
}

/// Show the system Hello prompt and wait for its verdict. Gate worker only: the UI
/// thread stays free to paint and to pump messages while this blocks. `parent` is
/// the app window's raw HWND, so the sheet is owned by the window; without it the
/// prompt can open behind the app.
#[cfg(not(test))]
pub fn verify(parent: Option<isize>, cancel: &CancelToken) -> UserPresenceResult {
    if cancel.is_cancelled() {
        return Err(UserPresenceError::Cancelled);
    }
    available()?;
    let Some(_apartment) = Apartment::enter() else {
        return Err(UserPresenceError::Failed(
            "the COM apartment could not be initialized".into(),
        ));
    };
    let reason = HSTRING::from(crate::i18n::t(crate::engine::gate::REASON));
    let operation = match parent.filter(|hwnd| *hwnd != 0) {
        Some(raw) => {
            let hwnd = HWND(raw as *mut core::ffi::c_void);
            let owned =
                factory::<UserConsentVerifier, IUserConsentVerifierInterop>().and_then(|interop| {
                    // SAFETY: `hwnd` is this process's own live window, passed to
                    // the interop interface the UserConsentVerifier runtime class
                    // implements; the operation type is the documented one.
                    unsafe {
                        interop.RequestVerificationForWindowAsync::<
                            IAsyncOperation<UserConsentVerificationResult>,
                        >(hwnd, &reason)
                    }
                });
            match owned {
                Ok(operation) => operation,
                // Windows 10 has no interop interface (and a window may already be
                // gone): the plain static API still verifies, it just cannot promise
                // that the sheet is owned by the app window.
                Err(_) => match UserConsentVerifier::RequestVerificationAsync(&reason) {
                    Ok(operation) => operation,
                    Err(_) => {
                        return Err(UserPresenceError::Failed(
                            "the Windows Hello prompt could not be shown".into(),
                        ))
                    }
                },
            }
        }
        // Headless or an early call before the window exists.
        None => match UserConsentVerifier::RequestVerificationAsync(&reason) {
            Ok(operation) => operation,
            Err(_) => {
                return Err(UserPresenceError::Failed(
                    "the Windows Hello prompt could not be shown".into(),
                ))
            }
        },
    };
    let result = operation
        .join()
        .map_err(|_| UserPresenceError::Failed("the Windows Hello prompt failed".into()))?;
    // A lock may have landed while the sheet was up; never report a stale success.
    if cancel.is_cancelled() {
        return Err(UserPresenceError::Cancelled);
    }
    if result == UserConsentVerificationResult::Verified {
        Ok(())
    } else if result == UserConsentVerificationResult::Canceled {
        Err(UserPresenceError::Cancelled)
    } else if result == UserConsentVerificationResult::RetriesExhausted {
        Err(UserPresenceError::LockedOut)
    } else if result == UserConsentVerificationResult::NotConfiguredForUser {
        Err(UserPresenceError::NotEnrolled)
    } else if result == UserConsentVerificationResult::DeviceNotPresent
        || result == UserConsentVerificationResult::DisabledByPolicy
    {
        // The sensor left mid-prompt, or policy turned Hello off: fail closed
        // rather than demote the device to "no gate".
        Err(UserPresenceError::Unavailable)
    } else if result == UserConsentVerificationResult::DeviceBusy {
        Err(UserPresenceError::Failed("Windows Hello is busy".into()))
    } else {
        Err(UserPresenceError::Failed(
            "Windows Hello verification failed".into(),
        ))
    }
}
