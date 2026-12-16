//! Screen navigation and form/transfer resets shared by the bottom bar, back button
//! and page swipes. Pure state transitions: no IO and no platform calls.

use super::*;

impl State {
    pub fn go(&mut self, screen: Screen) {
        // Leaving the camera screen must always release the device. open_scan sets up a
        // fresh session before calling go(Screen::Scan), so that path is exempt here.
        if screen != Screen::Scan && self.screen == Screen::Scan {
            self.stop_scan();
        }
        // A screen scan belongs to the add form; leaving the form drops a late result
        // instead of filling a page the user is no longer on.
        if screen != Screen::Add
            && self.screen == Screen::Add
            && matches!(self.scan.phase, ScanPhase::Capturing | ScanPhase::Retrying)
        {
            self.stop_scan();
        }
        if screen == Screen::ImportGoogle {
            // A previous preview holds raw seeds; never carry it into a fresh scan.
            self.reset_google_import();
        }
        if screen == Screen::ImportTransfer {
            self.reset_transfer_import();
        }
        if screen == Screen::Add {
            // A manual visit never inherits a scanned-import marker from an earlier one.
            self.add.scanned_secret = None;
        }
        if screen == Screen::Settings && self.screen != Screen::Settings {
            // Settings is a bottom-bar tab, so arriving from another page is a fresh
            // visit and the list starts at the top. A return from one of its subpages
            // goes through `back`, not `go`, and is the only path that keeps the
            // saved position.
            self.settings_scroll.set(0.0);
        }
        self.return_to = self.screen;
        self.screen = screen;
        self.menu_key = None;
        self.swipe = None;
        self.transfer.qr_drag = None;
        self.lang_open = false;
        self.lock_open = false;
    }

    /// Open the cloud screen and ask for one fresh round: the page renders device
    /// count and last-sync time from state, so without a round it would keep showing
    /// the numbers of the previous one. The usual 30 s gap still applies, so walking
    /// in and out of the screen is not a request loop.
    pub fn open_cloud(&mut self) {
        self.go(Screen::Cloud);
        if self.net.credentials.is_some() {
            self.net.unlock_sync = true;
        }
    }

    /// Enter the shared camera scan screen for one of the two QR workflows. Called from
    /// the add-account and Google-transfer entry points. The actual device is
    /// opened by `start_scan` from the UI handler, never inside `view`.
    pub fn open_scan(&mut self, target: ScanTarget) {
        self.stop_scan();
        self.scan = ScanSession::new(target);
        self.go(Screen::Scan);
        self.begin_scan();
    }

    pub fn back(&mut self) {
        if self.screen == Screen::Scan {
            self.stop_scan();
        }
        if self.screen == Screen::ImportGoogle {
            self.reset_google_import();
        }
        if self.screen == Screen::ImportTransfer {
            self.reset_transfer_import();
        }
        self.screen = match self.screen {
            Screen::Codes => Screen::Codes,
            Screen::Unlock => Screen::Unlock,
            // The settings subpages are pages of that tab, not of the code list: they are
            // only ever opened from Settings, so leaving one goes back there.
            Screen::Trash | Screen::Cloud | Screen::Backup | Screen::About => Screen::Settings,
            // The camera returns to whichever page opened it (the add form), so a transfer
            // code that arrives there lands on the right preview.
            Screen::Scan => self.return_to,
            // Settings itself is a bottom-bar tab; Escape (its only back path) lands home.
            Screen::Settings | Screen::Add | Screen::Edit => Screen::Codes,
            // An import preview can replace itself after a re-scan; it never backs into itself.
            Screen::ImportGoogle | Screen::ImportTransfer => match self.return_to {
                Screen::ImportGoogle | Screen::ImportTransfer => Screen::Codes,
                return_to => return_to,
            },
        };
        self.menu_key = None;
        self.swipe = None;
        self.transfer.qr_drag = None;
        self.confirm_purge = None;
        self.confirm_remove_cred = false;
        self.confirm_cloud_empty = false;
        self.confirm_clear_data = false;
        self.lang_open = false;
        self.lock_open = false;
    }
}
