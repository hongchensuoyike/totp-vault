//! Pure-ish application state. No Rune element construction here; handlers and `poll`
//! mutate this, `view` only reads it.
//!
//! Each domain owns its `impl State` in its own file: navigation (`nav.rs`), gate, preferences,
//! scan, sync, transfer and the vault. Fields are visible only where they belong:
//! `pub(crate)` for UI reads, `pub(in crate::engine)` for scenes/tests, `pub(super)` for
//! model-internal state.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use rune::TextEdit;
use totpvault_sync::{Hlc, HlcClock, Row};
use totpvault_vault::v2::{PlainRecord, Record, Vault};
use zeroize::Zeroizing;

mod gate;
mod nav;
mod prefs;
mod scan;
mod state;
mod sync;
mod transfer;
mod types;
mod vault;

pub use crate::engine::prefs::ThemeChoice;
pub use state::{PlatformGate, State};
pub use types::*;

/// UI copy keys for the platform gate. Views stay outside `engine`, so the shared
/// catalogue keys are re-exported here instead of exposing the OS backend module.
pub use super::gate::{CHECKING, LABEL, NO_PLATFORM, USE};

/// Bounds and picker choices for the mobile geometry sliders. The saved-preferences
/// schema owns the values; the UI only consumes them.
pub use super::prefs::{
    AUTO_LOCK_CHOICES, BOTTOM_BAR_H_MAX, BOTTOM_BAR_H_MIN, BOTTOM_CONTENT_Y_MAX,
    BOTTOM_CONTENT_Y_MIN, PHONE_TOP_PAD_MAX, PHONE_TOP_PAD_MIN,
};

/// Whether this build can capture the desktop screen for a QR scan. Pure capability
/// report (desktop only; phones use the system image picker), no IO.
pub fn screen_scan_supported() -> bool {
    super::screen::supported()
}

pub const PHONE_W: f32 = 390.0;
pub const PHONE_H: f32 = 844.0;
/// The in-app titlebar band Rune draws instead of the native one. The phone content below
/// still opens at 390×844, so the window starts `PHONE_H + TITLEBAR_H` tall; its height is
/// then up to the user.
pub const TITLEBAR_H: f32 = 40.0;
/// The desktop window keeps the phone's 390 pt width; only its height is user-resizable.
/// This is the floor, titlebar band included, so the header/footer and a scrollable body
/// still fit.
pub const WINDOW_H_MIN: f32 = 480.0;
/// A finite height is required because winit takes one (width, height) maximum pair.
/// 10000 pt is past any display, so it reads as "no height limit".
pub const WINDOW_H_MAX: f32 = 10_000.0;
pub const TRASH_TTL_MS: i64 = 90 * 24 * 3600 * 1000;
/// A round that finished this recently is still fresh enough: auto-lock then an immediate
/// unlock must not dial Cloudflare again.
pub const UNLOCK_SYNC_GAP_MS: i64 = 30_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Unlock,
    Codes,
    Add,
    Edit,
    Settings,
    Trash,
    Cloud,
    Backup,
    ImportGoogle,
    ImportTransfer,
    /// Shared live-camera QR screen (add account / app transfer / Google transfer).
    Scan,
    About,
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn rand_fill(b: &mut [u8]) {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEED: AtomicU64 = AtomicU64::new(0x9e37_79b9_7f4a_7c15);
    for chunk in b.chunks_mut(8) {
        let mut x = SEED.fetch_add(1, Ordering::Relaxed) ^ now_ms() as u64;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        for (i, byte) in chunk.iter_mut().enumerate() {
            *byte = (x >> (i * 8)) as u8;
        }
    }
}

fn device_id() -> String {
    let mut b = [0u8; 16];
    rand_fill(&mut b);
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7], b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]
    )
}

pub fn default_vault_path() -> PathBuf {
    #[cfg(target_os = "android")]
    let dir = crate::engine::prefs::app_dir();
    #[cfg(not(target_os = "android"))]
    let dir = dirs::data_dir()
        .or_else(|| dirs::home_dir().map(|h| h.join(".local/share")))
        .unwrap_or_else(std::env::temp_dir);
    dir.join("TOTP Vault").join("vault.dat")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Picking a language by hand used to be a one-way door. "Follow system" must clear
    /// the flag, re-detect immediately and persist the choice for the next launch.
    #[test]
    fn system_language_can_take_over_again() {
        let dir = std::env::temp_dir().join(format!(
            "totp-locale-system-{}-{}",
            std::process::id(),
            now_ms()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("prefs.json");
        let mut s = State::with_fixtures_at(path.clone());
        s.set_locale(2);
        assert!(s.prefs.locale_manual);

        s.use_system_locale();
        assert!(!s.prefs.locale_manual);
        assert_eq!(s.locale, crate::i18n::detect());
        assert!(
            !crate::engine::prefs::load_from(&path)
                .unwrap()
                .locale_manual
        );
        let _ = std::fs::remove_dir_all(dir);
    }
}
