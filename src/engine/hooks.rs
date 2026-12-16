//! App callbacks that bridge Rune's lifecycle to the pure state model.

use rune::{Key, KeyEvent, Tx};

use crate::model::{Screen, State};

pub(crate) fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    let gate = s.take_gate_verdict(tx);
    let probe = s.take_gate_probe(tx);
    let import = s.take_import_result(tx);
    let sync = s.take_sync_result(tx);
    let scan = s.take_scan_result(tx);
    let image = s.take_add_image_result(tx);
    let started = s.poll_scan_started();
    let ticked = s.tick(clock, tx);
    // Android hands the prompt to Rune's presence API after this frame's work, so a
    // prompt requested by the idle lock, a button or the probe is sent exactly once.
    let _ = s.issue_gate_prompt(tx);
    gate || probe || import || sync || scan || image || started || ticked
}

/// returning to the window is a sync trigger, throttled inside the model so
/// alt-tabbing never turns into a request loop. Focus loss is ignored. On a
/// phone that locked on the way out, the same focus gain re-asks the biometric
/// gate: the app is active by then, so the system prompt can open.
pub(crate) fn on_focus(s: &mut State, focused: bool, tx: &mut Tx) {
    // The idle auto-lock reads this to decide whether it may raise the OS
    // prompt now or must wait for the next focus gain.
    s.gate.window_focused = focused;
    if !focused {
        return;
    }
    let mut changed = false;
    if s.resume_gate_unlock() {
        tx.instant();
        changed = true;
    }
    if s.sync_after_focus(tx.clock()) {
        tx.instant();
        changed = true;
    }
    if changed {
        // This update came from the focus callback, not from a display-link tick.
        // On iOS the link rests between frames, so the commit above would sit
        // undrawn until the next touch (a successful Face ID unlock appeared to
        // need a tap before it showed the codes). Wake the host so it starts the
        // link and presents the frame this callback just built.
        s.wake_window();
    }
}

/// A phone with a biometric gate locks the moment its window leaves the screen.
/// On iOS and Android that is the app going to the background; desktop windows
/// keep their idle timer because `requires_immediate_lock` is mobile-only.
pub(crate) fn on_visibility(s: &mut State, visible: bool, tx: &mut Tx) {
    if !visible && s.lock_on_leaving_foreground(tx.clock()) {
        tx.instant();
    }
}

pub(crate) fn on_key(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    match &ev.key {
        Key::Escape => {
            if s.menu_key.is_some() {
                s.menu_key = None;
            } else if !s.search.text.is_empty() && s.screen == Screen::Codes {
                s.search = rune::TextEdit::new("");
            } else if s.confirm_purge.is_some() {
                s.confirm_purge = None;
            } else if s.screen != Screen::Codes && s.screen != Screen::Unlock {
                s.back();
            } else {
                return false;
            }
            true
        }
        Key::Text(t) if t == "/" && s.screen == Screen::Codes => {
            tx.focus("codes/search-input", true);
            true
        }
        Key::Left | Key::Right
            if s.screen == Screen::Backup
                && (s.transfer.qr_frames.len() > 1
                    || s.transfer.google_export.batches.len() > 1) =>
        {
            let dir = if matches!(ev.key, Key::Left) { -1 } else { 1 };
            if s.transfer.qr_frames.len() > 1 {
                s.step_transfer_qr(dir);
            } else {
                s.step_google_export_qr(dir);
            }
            true
        }
        _ => false,
    }
}
