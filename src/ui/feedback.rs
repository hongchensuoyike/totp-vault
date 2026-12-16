//! Status lines, notices, empty states, toasts and modal sheets — the transient
//! surfaces floating over or between pages.

use rune::{col, el, row, text, Align, Color, El};

use super::{BODY, CAPTION, HEADING, LABEL};
use crate::model::State;
use crate::theme::{metrics, AppTheme};

/// A calm in-progress line: neutral surface, brand text. Unlike [`notice`], a job that is
/// still working should not look like a warning.
pub fn status(t: &AppTheme, message: impl Into<String>) -> El {
    row()
        .w_full()
        .gap(metrics::n(4))
        .padding(metrics::n(6))
        .radius(12.0)
        .fill(t.surface)
        .border(1.0, t.line)
        .child(
            text(message.into())
                .font(CAPTION)
                .color(t.brand)
                .grow(1.0)
                .min_w(0.0)
                .wrap(),
        )
}

pub fn notice(t: &AppTheme, message: impl Into<String>) -> El {
    row()
        .w_full()
        .gap(metrics::n(4))
        .padding(metrics::n(6))
        .radius(12.0)
        .fill(t.warn_soft)
        .child(
            // `wrap_anywhere`, not `wrap`: a notice can carry a token with no spaces in
            // it (a url, a path, a fingerprint), and word wrapping lets that run straight
            // out of the card.
            text(message.into())
                .font(CAPTION)
                .color(t.text)
                .grow(1.0)
                .min_w(0.0)
                .w_full()
                .wrap_anywhere(),
        )
}

/// The sync banner stack: the state line, then the reason in the app's own words.
/// A raw transport error never reaches the screen — it is English library text with the
/// API url inside, and the worker already wrote it, redacted, to the log.
pub fn sync_notices(s: &State, t: &AppTheme) -> Vec<El> {
    let mut items = Vec::new();
    if let Some(message) = s.net.sync_message {
        items.push(notice(t, crate::i18n::t(message)));
    }
    if let Some(key) = s.net.sync_error {
        items.push(notice(t, crate::i18n::t(key)));
    }
    if let Some(detail) = &s.net.error_detail {
        items.push(notice(t, detail.clone()));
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

pub fn toast(t: &AppTheme, message: &str, undo: bool) -> El {
    let mut pill = row()
        .key("toast")
        .role("status")
        .label(message.to_string())
        .h(40.0)
        .max_w(340.0)
        .px(metrics::n(7))
        .gap(metrics::n(5))
        .radius(20.0)
        .center()
        .fill(if t.dark { t.surface_2 } else { t.text })
        .border(1.0, t.line_strong)
        .shadow(10.0, 22.0, t.shadow)
        .child(
            text(message.to_string())
                .font(LABEL)
                .color(if t.dark { t.text } else { Color::WHITE })
                .truncate(),
        );
    if undo {
        pill = pill.child(
            row()
                .key("toast/undo")
                .role("button")
                .label(crate::i18n::t("undo.action"))
                .focusable(true)
                .px(metrics::n(4))
                .py(metrics::n(2))
                .radius(10.0)
                .fill(t.brand)
                .on_press(|s: &mut State, tx: &mut rune::Tx| {
                    if let Some(id) = s.undo_key.take() {
                        if s.restore(&id) {
                            s.persist_or_report(Some(tx.clock()));
                        }
                    }
                })
                .child(
                    text(crate::i18n::t("undo.action"))
                        .font(CAPTION)
                        .color(t.on_brand),
                ),
        );
    }
    pill
}

/// Modal sheet, shared by the confirm dialogs. It floats centred in the window both ways
/// (a CSS `place-items: center` scrim) and spans 90% of the window width — the Rune take
/// on `width: 90vw`, matching the modal sheets in `view.rs`.
pub fn sheet<F>(
    t: &AppTheme,
    vw: f32,
    title: impl Into<String>,
    body: impl Into<String>,
    actions: Vec<El>,
    on_dismiss: F,
) -> El
where
    F: Fn(&mut State) + Clone + 'static,
{
    let dismiss = on_dismiss.clone();
    col()
        .key("sheet")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .justify_center()
        .items_center()
        .fill(Color::BLACK.alpha(0.45))
        .on_press(move |s: &mut State| dismiss(s))
        .child(
            col()
                .key("sheet/panel")
                .w(vw * 0.9)
                .gap(metrics::n(6))
                .padding(metrics::n(10))
                .pb(metrics::n(12))
                .radius(24.0)
                .fill(t.surface)
                .border(1.0, t.line)
                .shadow(-8.0, 40.0, t.shadow)
                .child(
                    text(title.into())
                        .font(HEADING)
                        .color(t.text)
                        .w_full()
                        .wrap(),
                )
                .child(text(body.into()).font(BODY).color(t.muted).w_full().wrap())
                .child(el().h(4.0))
                .children(actions),
        )
}
