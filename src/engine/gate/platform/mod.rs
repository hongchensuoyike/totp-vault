//! One backend per OS; the module tree narrows at compile time so only the current
//! target's dependencies are referenced.

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[allow(unsafe_code)]
mod apple;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(not(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "ios",
    target_os = "windows"
)))]
mod unsupported;
#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
mod windows;

#[cfg(any(target_os = "macos", target_os = "ios"))]
pub use apple::{available, verify};
#[cfg(target_os = "linux")]
pub use linux::{available, verify};
#[cfg(not(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "ios",
    target_os = "windows"
)))]
pub use unsupported::{available, verify};
#[cfg(target_os = "windows")]
pub use windows::{available, verify};
