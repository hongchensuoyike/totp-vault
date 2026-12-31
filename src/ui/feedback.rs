//! Status lines, notices, empty states, toasts and modal dialogs — the transient
//! surfaces floating over or between pages.

use rune::{col, el, row, text, Align, El};
use rune_kit::{Button, ButtonVariant, Callout, ControlSize, Dialog, Kit, Toast};

use super::{BODY, CAPTION, HEADING};
use crate::model::State;
use crate::theme::{metrics, AppTheme};

/// A calm in-progress line: neutral surface, brand text. Unlike [`notice`], a job that is
/// still working should not look like a warning.
pub fn status(t: &AppTheme, k: &Kit, message: impl Into<String>) -> El {
    Callout::neutral()
        .description(message)
        .description_color(t.brand)
        .description_font(CAPTION)
        .hide_icon()
        .build(k)
}

pub fn notice(_t: &AppTheme, k: &Kit, message: impl Into<String>) -> El {
    // `wrap_anywhere`, not `wrap`: a notice can carry a token with no spaces in it (a url,
    // a path, a fingerprint), and word wrapping lets that run straight out of the card.
    Callout::warning()
        .description(message)
        .description_font(CAPTION)
        .hide_icon()
        .wrap_anywhere()
        .build(k)
}

/// The sync banner stack: the state line, then the reason in the app's own words.
/// A raw transport error never reaches the screen — it is English library text with the
/// API url inside, and the worker already wrote it, redacted, to the log.
pub fn sync_notices(s: &State, t: &AppTheme, k: &Kit) -> Vec<El> {
    let mut items = Vec::new();
    if let Some(message) = s.net.sync_message {
        items.push(notice(t, k, crate::i18n::t(message)));
    }
    if let Some(key) = s.net.sync_error {
        items.push(notice(t, k, crate::i18n::t(key)));
    }
    if let Some(detail) = &s.net.error_detail {
        items.push(notice(t, k, detail.clone()));
    }
    items
}

pub fn empty(t: &AppTheme, glyph: El, title: impl Into<String>, body: impl Into<String>) -> El {
    col()
        .w_full()
        .gap(metrics::n(5))
        .padding(metrics::n(14))
        .items_center()
        .child(
            el().size(58.0, 58.0)
                .radius(29.0)
                .center()
                .fill(t.surface_2)
                .child(glyph),
        )
        .child(
            text(title.into())
                .font(HEADING)
                .color(t.text)
                .align(Align::Center),
        )
        .child(
            text(body.into())
                .font(BODY)
                .color(t.muted)
                .w_full()
                .wrap()
                .align(Align::Center),
        )
}

pub fn toast(k: &Kit, message: &str, undo: bool) -> El {
    let mut toast = Toast::new("toast", message).width(340.0);
    if undo {
        let action = Button::new(crate::i18n::t("undo.action"))
            .variant(ButtonVariant::Neutral)
            .control_size(ControlSize::Regular)
            .on_press(|s: &mut State, tx: &mut rune::Tx| {
                if let Some(id) = s.undo_key.take() {
                    if s.restore(&id) {
                        s.persist_or_report(Some(tx.clock()));
                    }
                }
            })
            .build(k)
            .key("toast/undo");
        toast = toast.child(
            row()
                .key("toast/actions")
                .w_full()
                .justify_end()
                .child(action),
        );
    }
    toast.build(k)
}

/// Modal confirmation dialog, shared by the confirm sheets. It floats centred in the window
/// and spans 90% of the window width — the Rune take on `width: 90vw`, matching the modal
/// dialogs in `view.rs`. The framework Dialog owns the scrim, focus trap, Escape and
/// outside-press dismissal.
pub fn sheet<F>(
    k: &Kit,
    layer: &mut Vec<El>,
    vw: f32,
    title: impl Into<String>,
    body: impl Into<String>,
    actions: Vec<El>,
    on_dismiss: F,
) where
    F: Fn(&mut State) + 'static,
{
    let actions = col()
        .key("sheet/actions")
        .w_full()
        .grow(1.0)
        .gap(metrics::n(4))
        .children(actions);
    Dialog::new("sheet", title)
        .open(true)
        .content_key("sheet/panel")
        .description(body)
        .width((vw * 0.9).max(0.0))
        .fit()
        .close_button(false)
        .on_close(on_dismiss)
        .footer(actions)
        .build(k, layer);
}
