//! Linux polkit gate: `pkexec` asks the session's authentication agent for an
//! administrator password, then runs a no-op as root; the app only sees the exit status.

use super::super::{CancelToken, UserPresenceError, UserPresenceResult};

/// Ubuntu and every other polkit desktop: `pkexec` asks the session's authentication
/// agent for an administrator password, then runs a no-op as root. There is no API to ask
/// "would this prompt?", so the probe requires a graphical session: without a display
/// there is no agent to draw the dialog and the app would be unopenable.
#[cfg(target_os = "linux")]
fn graphical() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some() || std::env::var_os("DISPLAY").is_some()
}

#[cfg(target_os = "linux")]
pub fn available() -> UserPresenceResult {
    if !graphical() {
        // No agent to draw the dialog: this session has no gate step.
        return Err(UserPresenceError::Unavailable);
    }
    match std::process::Command::new("pkexec")
        .arg("--version")
        .output()
    {
        Ok(out) if out.status.success() => Ok(()),
        // Installed but broken (wrong permissions, a policy error): fail closed.
        Ok(_) => Err(UserPresenceError::Failed("pkexec probe failed".into())),
        // Not installed: no gate step, exactly like a desktop without polkit.
        Err(_) => Err(UserPresenceError::Unavailable),
    }
}

#[cfg(target_os = "linux")]
pub fn verify(_parent: Option<isize>, cancel: &CancelToken) -> UserPresenceResult {
    if cancel.is_cancelled() {
        return Err(UserPresenceError::Cancelled);
    }
    if !graphical() {
        return Err(UserPresenceError::Unavailable);
    }
    // The polkit dialog is drawn by the system; the app only sees the exit status.
    // `/usr/bin/true` is the no-op that proves the authorization; nothing of ours runs as root.
    match std::process::Command::new("pkexec")
        .arg("/usr/bin/true")
        .output()
    {
        Ok(out) if out.status.success() => Ok(()),
        Ok(out) => match out.status.code() {
            // polkit's "the user dismissed the authentication dialog".
            Some(126) => Err(UserPresenceError::Cancelled),
            Some(127) => Err(UserPresenceError::Failed(
                "polkit did not authorize the request".into(),
            )),
            other => Err(UserPresenceError::Failed(format!(
                "pkexec exited with {}",
                other.map_or_else(|| "a signal".to_string(), |code| code.to_string())
            ))),
        },
        Err(_) => Err(UserPresenceError::Unavailable),
    }
}
