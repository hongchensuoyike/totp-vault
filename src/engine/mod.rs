//! Private application engine: state, sync, storage and platform backends.
//!
//! Everything that performs IO or touches OS APIs lives in here. `view` and `ui` are
//! siblings of this module outside it, so the compiler only lets them reach the curated
//! `model` re-export (state types and pure handlers). They cannot name `cloud`, `diag`,
//! `gate`, `camera`, `screen`, `keystore` or `prefs` at all — a UI handler that needs a
//! log line, a credential delete or a platform capability calls a `State` method that owns
//! it, rather than reaching across the boundary. That is the structural version of the
//! layering rule in `ARCHITECTURE.md`.

mod camera;
mod cloud;
mod diag;
mod gate;
mod hooks;
mod keystore;
pub(crate) mod model;
mod prefs;
mod scenes;
mod screen;
#[cfg(test)]
mod tests;

pub(crate) use hooks::{on_focus, on_key, on_visibility, poll};
pub(crate) use scenes::*;

/// The Windows prompt owner handle, resolved by the platform gate backend. Kept here so
/// the app entry point (`lib.rs`) does not import the private gate module.
pub(crate) fn gate_parent_handle(window: &rune::WindowHandle) -> Option<isize> {
    gate::parent_handle(window)
}
