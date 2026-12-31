//! Page layout and chrome: headers, scroll viewports, cards, footers and the shared
//! page shell. No business logic, no IO.

use rune::{col, el, row, text, El, TextCase, Transition};
use rune_kit::{Divider, Kit};

use super::{icon_button, icons, HEADING, MICRO};
use crate::model::State;
use crate::theme::{metrics, AppTheme};

pub fn section(t: &AppTheme, label: impl Into<String>) -> El {
    text(label.into())
        .font(MICRO)
        .color(t.faint)
        .w_full()
        .text_case(TextCase::Uppercase)
}

pub fn header(
    s: &State,
    t: &AppTheme,
    k: &Kit,
    title: impl Into<String>,
    trailing: Option<El>,
) -> El {
    // The bar itself keeps its layout height; only its content is shifted, so a
    // vertical tweak cannot push the scrollable body out of place.
    let mut content = row()
        .key("header/content")
        .w_full()
        .h_full()
        .center_y()
        .gap(metrics::n(3))
        .px(metrics::PAD)
        .offset(0.0, s.top_content_y());
    if s.screen.has_back() {
        content = content.child(icon_button(
            k,
            icons::back(18.0, t.text),
            "header/back",
            crate::i18n::t("common.back"),
            |s: &mut State| s.back(),
        ));
    } else {
        content = content.child(el().w(6.0));
    }
    let title = title.into();
    if !title.is_empty() {
        content = content.child(text(title).font(HEADING).color(t.text).grow(1.0).truncate());
    } else {
        // No title: keep a growing filler so a trailing element stays right-aligned.
        content = content.child(el().grow(1.0));
    }
    if let Some(trailing) = trailing {
        content = content.child(trailing);
    }
    row().key("header").w_full().h(s.top_bar_h()).child(content)
}

/// The gap between a page's sections, shared by `body` and `status_body` so their
/// top spacing stays the same. It matches `metrics::PAD` so a page reads as one grid.
pub const BODY_GAP: f32 = metrics::PAD;

fn body_with(key: &str, children: Vec<El>, pad: f32, padding_top: f32, gap: f32) -> El {
    col()
        .key(key)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(Default::default())
        // The list's empty space is the tap target that puts a swiped card back.
        .on_background_press(|s: &mut State| s.swipe = None)
        .gap(gap)
        .padding(pad)
        .pb(0.0)
        .pt(padding_top)
        .children(children)
}

fn with_bottom_space(children: impl IntoIterator<Item = El>, gap: f32) -> Vec<El> {
    // A scroll viewport's bottom padding is not part of its scrollable extent:
    // scrolled to the end, the last card would sit flush against the footer below it.
    // Put the breathing room in the content instead, where scrolling cannot eat it.
    // A page that ends in the bottom navigation does not need this: the bar carries an
    // inset of its own and the viewport stops there (see `codes::nav`).
    let mut children: Vec<El> = children.into_iter().collect();
    children.push(el().key("body/bottom-space").w_full().h(gap).a11y_hidden());
    children
}

pub fn body(children: impl IntoIterator<Item = El>) -> El {
    body_with(
        "body",
        with_bottom_space(children, BODY_GAP),
        metrics::PAD,
        metrics::PAD,
        BODY_GAP,
    )
}

/// A page body that starts flush under a fixed header: the header already carries the
/// gap below itself, so the body must not add a second one (the vault list). The bottom
/// navigation below it carries its own inset, so the list stops one inset above the bar
/// exactly as it starts one inset below the search row.
pub fn body_flush(children: impl IntoIterator<Item = El>) -> El {
    body_with(
        "body",
        children.into_iter().collect(),
        metrics::PAD,
        0.0,
        BODY_GAP,
    )
}

/// The body of a page without a fixed header (Settings). The viewport reaches the top of
/// the window and the status-bar inset is its first content row, so scrolling slides the
/// sections under a transparent status band instead of clipping them at a dead strip.
/// On desktop the inset is zero and the first section lands exactly where `body` puts it.
pub fn status_body(s: &State, children: impl IntoIterator<Item = El>) -> El {
    // Settings ends in the bottom navigation, which owns the inset itself.
    let mut children: Vec<El> = children.into_iter().collect();
    // The first gap is part of the page's breathing room: the spacer only carries the
    // rest of the inset plus one PAD, minus the section gap that follows it.
    let inset = if s.mobile { s.phone_top_inset() } else { 0.0 };
    children.insert(
        0,
        el().key("body/status-space")
            .w_full()
            .h(inset + metrics::PAD - BODY_GAP)
            .a11y_hidden(),
    );
    let mut body = body_with("settings/body", children, metrics::PAD, 0.0, BODY_GAP);
    // There is no fixed header to paint the band on a phone, so a section scrolling up
    // must not run under the clock at full strength. The fade spans exactly the inset the
    // user set (the status-bar band): the page colour at the top edge, clear content
    // below it. At rest nothing is hidden, so no fade is drawn; desktop keeps its
    // titlebar and gets none.
    if s.mobile {
        body = body.scroll_edge_fade(s.phone_top_inset().max(20.0));
    }
    // Settings' subpages are separate screens, so this viewport is destroyed when one
    // opens. Remember where it stood and put the list back when it mounts again: a back
    // press belongs on the row it came from, not at the top of the page.
    let saved = s.settings_scroll.clone();
    body.on_scroll_offset(move |at: rune::ScrollPos| {
        saved.set(at.offset[1]);
    })
    .on_mount(|s: &mut State, tx: &mut rune::Tx| {
        let y = s.settings_scroll.get();
        if y > 0.0 {
            tx.scroll_to_instant("settings/body", 0.0, y);
        }
    })
}

pub fn footer(children: impl IntoIterator<Item = El>) -> El {
    col()
        .key("footer")
        .w_full()
        .gap(metrics::n(4))
        .px(metrics::PAD)
        .pb(metrics::n(35))
        .pt(metrics::n(4))
        .children(children)
}

pub fn card(t: &AppTheme) -> El {
    col()
        .w_full()
        .gap(metrics::n(5))
        .padding(metrics::n(8))
        .radius(metrics::CARD_RADIUS)
        .fill(t.surface)
        .border(1.0, t.line)
}

pub fn divider(k: &Kit) -> El {
    Divider::horizontal().build(k)
}

fn page(name: &'static str, t: &AppTheme, header: Option<El>, body: El, footer: Option<El>) -> El {
    let mut root = col()
        .key(format!("screen/{name}"))
        .w_full()
        // The window titlebar band (when the platform has one) takes the first points of the
        // window; the screen fills what is left so its 390×844 content keeps its height.
        .grow(1.0)
        .min_h(0.0)
        .fill(t.bg)
        .transition(Transition::opacity());
    if let Some(header) = header {
        root = root.child(header);
    }
    root = root.child(body);
    if let Some(footer) = footer {
        root = root.child(footer);
    }
    root
}

pub fn screen(
    s: &State,
    name: &'static str,
    t: &AppTheme,
    header: El,
    body: El,
    footer: Option<El>,
) -> El {
    // iOS/Android run edge-to-edge under the status bar. A page with a fixed header insets
    // the whole page: the header holds the band, so nothing scrolls into it. The value is
    // the absolute phone-top setting, not the platform safe area.
    page(name, t, Some(header), body, footer).pt(if s.mobile { s.phone_top_inset() } else { 0.0 })
}

/// A page with no fixed header (Settings): its body carries the status-bar inset itself
/// (see [`status_body`]), so the page itself takes no top padding and content scrolls
/// under the status band rather than being clipped below a dead strip.
pub fn screen_under_status(name: &'static str, t: &AppTheme, body: El, footer: Option<El>) -> El {
    page(name, t, None, body, footer)
}
