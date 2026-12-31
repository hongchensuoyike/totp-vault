//! The root view: one phone-shaped column, the current screen, and everything floating above it.

use rune::{col, row, text, Cx, El};

use crate::i18n;
use crate::model::{Screen, State, ThemeChoice, PHONE_W};
use crate::theme::{self, metrics, AppTheme};
use crate::ui;

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = match s.theme {
        ThemeChoice::Light => false,
        ThemeChoice::Dark => true,
        ThemeChoice::System => cx.system_dark(),
    };
    let t = theme::theme(dark);
    let kit = theme::kit(dark);
    // The caption buttons Rune draws over the titlebar follow the app's palette, not the
    // system's: an explicit light theme on a dark desktop keeps a dark close glyph.
    cx.caption_color(t.text);
    let now = crate::model::now_ms();
    // Window width for the modal sheets' `width: 90vw` equivalent. The view re-runs when the
    // window resizes, so the sheets track it live.
    let vw = cx.window_size().0;
    let mut layer = Vec::new();
    let screen = match s.screen {
        Screen::Unlock if s.creating => ui::session::create(s, &t, &kit),
        Screen::Unlock => ui::session::unlock(s, &t, &kit),
        Screen::Codes => ui::codes::codes(s, &t, &kit, now),
        Screen::Add => ui::codes::add(s, &t, &kit, false),
        Screen::Edit => ui::codes::add(s, &t, &kit, true),
        Screen::Settings => ui::settings::settings(s, &t, &kit, &mut layer),
        Screen::Trash => ui::codes::trash(s, &t, &kit, now),
        Screen::Cloud => ui::settings::cloud(s, &t, &kit),
        Screen::Backup => ui::settings::backup(s, &t, &kit),
        Screen::ImportGoogle => ui::settings::import_google(s, &t, &kit),
        Screen::ImportTransfer => ui::settings::import_transfer(s, &t, &kit),
        Screen::Scan => ui::scan::scan(s, &t, &kit),
        Screen::About => ui::settings::about(s, &t, &kit),
    };

    let mut root = col()
        .key("phone")
        .w_full()
        .h_full()
        .fill(t.bg)
        // A window manager's own snap/tile/zoom path can assign a rect the min/max hints in
        // WindowOptions cannot stop (Win+Left or Snap Layouts, a tiling compositor, macOS
        // zoom). The root spans the window, so its laid-out width is the window's: pull it
        // back to the phone width after such a resize and keep the height the user got.
        // Phones are the device itself, so their screen width is never clamped.
        .on_layout_tx(|s: &mut State, [_, _, w, h], tx: &mut rune::Tx| {
            if cfg!(target_arch = "wasm32") || s.mobile || h <= 0.0 {
                return;
            }
            if (w - PHONE_W).abs() > 0.5 {
                tx.resize_window_instant((PHONE_W, h));
            }
        });
    // Where Rune replaced the native titlebar (Wayland without server-side decorations,
    // Windows, macOS) the view owns the band the close button sits over. It stays out of the
    // phone content's 390×844 box so the layout below is unchanged.
    let insets = cx.chrome_insets();
    if insets.height > 0.0 {
        root = root.child(titlebar(&t, insets));
    }
    // iOS and Android run edge-to-edge: the window includes the status bar, and each page
    // insets its own content by the absolute phone-top setting (see `ui::screen`).
    // Every standalone page listens for the back swipe, the same action as its back button.
    root = root.child(if s.screen.has_back() {
        ui::back_swipe(screen)
    } else {
        screen
    });
    // The card menu overlay is built on the kit Menu and mounts at the layer root.
    ui::codes::menu_overlay(s, &kit, &mut layer);
    if let Some(message) = &s.toast {
        root = root.child(toast_layer(&t, &kit, message, s.undo_key.is_some()));
    }
    if let Some(key) = &s.confirm_purge {
        purge_sheet(&kit, &mut layer, vw, key);
    }
    if s.confirm_remove_cred {
        remove_cred_sheet(&kit, &mut layer, vw);
    }
    if s.confirm_clear_data {
        clear_data_sheet(&kit, &mut layer, vw);
    }
    if let Some(key) = &s.confirm_uri {
        uri_sheet(&kit, &mut layer, vw, key);
    }
    // Kit overlays (the auto-lock listbox and its modal scrim) paint above the screen.
    for overlay in layer {
        root = root.child(overlay);
    }
    root
}

fn titlebar(t: &AppTheme, insets: rune::ChromeInsets) -> El {
    // Only desktop platforms get here: Rune takes the native titlebar away there and the app
    // owns the band. It shares the bottom navigation's fill so the window chrome and the app
    // bar look like one surface, while the content between them stays on the page tone.
    // Mobile has no such band (the system draws the status bar) and keeps the page colour.
    // The caption buttons Rune draws over this band take the space `leading`/`trailing`
    // report; the rest of the band moves the window.
    row()
        .key("window/titlebar")
        .w_full()
        .h(insets.height)
        .fill(t.surface)
        .border_sides([0.0, 0.0, 1.0, 0.0], t.line)
        .pl(insets.leading.max(16.0))
        .pr(insets.trailing.max(16.0))
        .center_y()
        .window_drag()
        .child(
            text("TOTP Vault")
                .key("window/titlebar/title")
                .font(ui::LABEL)
                .color(t.muted),
        )
}

fn toast_layer(_t: &AppTheme, k: &rune_kit::Kit, message: &str, undo: bool) -> El {
    col()
        .key("toast-layer")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .justify_end()
        .items_center()
        .pb(metrics::n(48))
        .child(ui::toast(k, message, undo))
}

fn purge_sheet(k: &rune_kit::Kit, layer: &mut Vec<El>, vw: f32, key: &str) {
    let id = key.to_string();
    ui::sheet(
        k,
        layer,
        vw,
        i18n::t("trash.purge"),
        i18n::t("trash.purge_note"),
        vec![
            ui::danger_tx(
                k,
                i18n::t("trash.purge"),
                "purge/confirm",
                move |s: &mut State, tx: &mut rune::Tx| {
                    s.purge(&id);
                    s.persist_or_report(Some(tx.clock()));
                },
            ),
            ui::secondary(
                k,
                i18n::t("common.cancel"),
                "purge/cancel",
                |s: &mut State| s.confirm_purge = None,
            ),
        ],
        |s: &mut State| s.confirm_purge = None,
    );
}

fn uri_sheet(k: &rune_kit::Kit, layer: &mut Vec<El>, vw: f32, key: &str) {
    let id = key.to_string();
    ui::sheet(
        k,
        layer,
        vw,
        i18n::t("uri.title"),
        i18n::t("uri.note"),
        vec![
            ui::primary_tx(
                k,
                i18n::t("codes.copy_uri"),
                "uri/confirm",
                true,
                move |s: &mut State, tx: &mut rune::Tx| {
                    s.copy_uri_for(&id, tx);
                    s.confirm_uri = None;
                    s.show_toast(i18n::t("codes.uri_copied"), tx.clock());
                },
            ),
            ui::secondary(
                k,
                i18n::t("common.cancel"),
                "uri/cancel",
                |s: &mut State| s.confirm_uri = None,
            ),
        ],
        |s: &mut State| s.confirm_uri = None,
    );
}

fn clear_data_sheet(k: &rune_kit::Kit, layer: &mut Vec<El>, vw: f32) {
    ui::sheet(
        k,
        layer,
        vw,
        i18n::t("clear.title"),
        i18n::t("clear.body"),
        vec![
            ui::danger(
                k,
                i18n::t("clear.confirm"),
                "clear/confirm",
                |s: &mut State| {
                    let _ = s.clear_local_data();
                },
            ),
            ui::secondary(
                k,
                i18n::t("common.cancel"),
                "clear/cancel",
                |s: &mut State| s.confirm_clear_data = false,
            ),
        ],
        |s: &mut State| s.confirm_clear_data = false,
    );
}

fn remove_cred_sheet(k: &rune_kit::Kit, layer: &mut Vec<El>, vw: f32) {
    ui::sheet(
        k,
        layer,
        vw,
        i18n::t("cloud.remove"),
        i18n::t("cloud.remove_note"),
        vec![
            ui::danger(
                k,
                i18n::t("cloud.remove"),
                "cred/confirm",
                |s: &mut State| s.remove_credentials(),
            ),
            ui::secondary(
                k,
                i18n::t("common.cancel"),
                "cred/cancel",
                |s: &mut State| s.confirm_remove_cred = false,
            ),
        ],
        |s: &mut State| {
            s.confirm_remove_cred = false;
        },
    );
}
