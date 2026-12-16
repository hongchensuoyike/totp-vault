//! One camera backend per target, selected at compile time. Every backend exposes
//! `available` and `open` and returns the shared `Frame`/`Error` types from the parent module.

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod desktop;
#[cfg(target_os = "ios")]
#[allow(unsafe_code)]
mod ios;
#[cfg(not(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_os = "ios"
)))]
mod unsupported;

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
pub use desktop::{available, open};
#[cfg(target_os = "ios")]
pub use ios::{available, open};
#[cfg(not(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_os = "ios"
)))]
pub use unsupported::{available, open};
