//! Targets with no platform gate compiled in (Android uses Rune's presence API through
//! `model::gate`; web/embedded have none in Rune v1).

use super::super::{CancelToken, UserPresenceError, UserPresenceResult};

#[cfg(not(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "ios",
    target_os = "windows"
)))]
#[allow(dead_code)]
pub fn available() -> UserPresenceResult {
    // Android answers through `Tx::request_user_presence`; every other target here
    // (web, embedded views) has no platform gate in Rune v1.
    Err(UserPresenceError::Unavailable)
}

#[cfg(not(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "ios",
    target_os = "windows"
)))]
#[allow(dead_code)]
pub fn verify(_parent: Option<isize>, _cancel: &CancelToken) -> UserPresenceResult {
    Err(UserPresenceError::Unavailable)
}
