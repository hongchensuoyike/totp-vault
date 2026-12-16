//! Buttons, rows and form controls built on rune-kit. Every control carries its key,
//! role and accessible label so views only supply placement and behaviour.

use rune::tok::motion;
use rune::{row, text, El};

use rune_kit::{Field, Kit, TextInput};

use super::{icons, lighten, BODY, CAPTION, LABEL};
use crate::model::State;
use crate::theme::{metrics, AppTheme};

pub fn icon_button<F>(t: &AppTheme, icon: El, key: &str, label: impl Into<String>, on: F) -> El
where
    F: Fn(&mut State) + 'static,
{
    row()
        .key(key)
        .role("button")
        .label(label.into())
        .focusable(true)
        .size(34.0, 34.0)
        .radius(17.0)
        .center()
        // A rest fill keeps the arrow readable against the page in both themes; hover
        // lifts it one step instead of introducing the background on approach.
        .fill(t.surface_2)
        .border(1.0, t.line)
        .hover(lighten(t.surface_2, t.dark))
        .press(t.line_strong)
        .motion(motion::SNAPPY)
        .on_press(on)
        .child(icon)
}

pub fn primary<F>(t: &AppTheme, label: impl Into<String>, key: &str, enabled: bool, on: F) -> El
where
    F: Fn(&mut State) + 'static,
{
    let label = label.into();
    let base = row()
        .key(key)
        .role("button")
        .label(label.clone())
        .focusable(enabled)
        .w_full()
        .h(50.0)
        .radius(15.0)
        .center()
        .motion(motion::SNAPPY)
        .child(
            text(label)
                .font(LABEL)
                .color(if enabled { t.on_brand } else { t.faint })
                .truncate(),
        );
    if enabled {
        base.fill(t.brand)
            .hover(lighten(t.brand, t.dark))
            .press_scale(0.985)
            .on_press(on)
    } else {
        base.fill(t.surface_2).border(1.0, t.line)
    }
}

pub fn primary_tx<F>(t: &AppTheme, label: impl Into<String>, key: &str, enabled: bool, on: F) -> El
where
    F: Fn(&mut State, &mut rune::Tx) + 'static,
{
    let label = label.into();
    let base = row()
        .key(key)
        .role("button")
        .label(label.clone())
        .focusable(enabled)
        .w_full()
        .h(50.0)
        .radius(15.0)
        .center()
        .motion(motion::SNAPPY)
        .child(
            text(label)
                .font(LABEL)
                .color(if enabled { t.on_brand } else { t.faint })
                .truncate(),
        );
    if enabled {
        base.fill(t.brand)
            .hover(lighten(t.brand, t.dark))
            .press_scale(0.985)
            .on_press(on)
    } else {
        base.fill(t.surface_2).border(1.0, t.line)
    }
}

pub fn secondary<F>(t: &AppTheme, label: impl Into<String>, key: &str, on: F) -> El
where
    F: Fn(&mut State) + 'static,
{
    let label = label.into();
    row()
        .key(key)
        .role("button")
        .label(label.clone())
        .focusable(true)
        .w_full()
        .h(44.0)
        .radius(14.0)
        .center()
        .fill(t.surface)
        .border(1.0, t.line_strong)
        .hover(t.surface_2)
        .press(t.line)
        .motion(motion::SNAPPY)
        .on_press(on)
        .child(text(label).font(LABEL).color(t.text).truncate())
}

/// [`secondary`] for a handler that needs `Tx` (clipboard, file dialog, copy), with an
/// optional leading icon.
pub fn secondary_tx<F>(
    t: &AppTheme,
    icon: Option<El>,
    label: impl Into<String>,
    key: &str,
    on: F,
) -> El
where
    F: Fn(&mut State, &mut rune::Tx) + 'static,
{
    let label = label.into();
    let mut content = row().gap(metrics::n(4)).center_y();
    if let Some(icon) = icon {
        content = content.child(icon);
    }
    content = content.child(text(label.clone()).font(LABEL).color(t.text).truncate());
    row()
        .key(key)
        .role("button")
        .label(label.clone())
        .focusable(true)
        .w_full()
        .h(44.0)
        .radius(14.0)
        .center()
        .fill(t.surface)
        .border(1.0, t.line_strong)
        .hover(t.surface_2)
        .press(t.line)
        .motion(motion::SNAPPY)
        .on_press(on)
        .child(content)
}

pub fn danger<F>(t: &AppTheme, label: impl Into<String>, key: &str, on: F) -> El
where
    F: Fn(&mut State) + 'static,
{
    let label = label.into();
    row()
        .key(key)
        .role("button")
        .label(label.clone())
        .focusable(true)
        .w_full()
        .h(44.0)
        .radius(14.0)
        .center()
        .fill(t.danger_soft)
        .hover(t.danger.alpha(0.2))
        .motion(motion::SNAPPY)
        .on_press(on)
        .child(text(label).font(LABEL).color(t.danger).truncate())
}

/// Like danger, but for a handler that needs Tx (a failed write shows its toast).
pub fn danger_tx<F>(t: &AppTheme, label: impl Into<String>, key: &str, on: F) -> El
where
    F: Fn(&mut State, &mut rune::Tx) + 'static,
{
    let label = label.into();
    row()
        .key(key)
        .role("button")
        .label(label.clone())
        .focusable(true)
        .w_full()
        .h(44.0)
        .radius(14.0)
        .center()
        .fill(t.danger_soft)
        .hover(t.danger.alpha(0.2))
        .motion(motion::SNAPPY)
        .on_press(on)
        .child(text(label).font(LABEL).color(t.danger).truncate())
}

pub fn nav_row<F>(
    t: &AppTheme,
    key: &str,
    title: impl Into<String>,
    value: Option<String>,
    on: F,
) -> El
where
    F: Fn(&mut State) + 'static,
{
    let title = title.into();
    let mut right = row().gap(metrics::n(3)).center_y();
    if let Some(value) = value {
        right = right.child(text(value).font(CAPTION).color(t.muted).truncate());
    }
    right = right.child(icons::chevron(14.0, t.faint));
    row()
        .key(key)
        .role("button")
        .label(title.clone())
        .focusable(true)
        .w_full()
        .min_h(46.0)
        .gap(metrics::n(5))
        .center_y()
        .radius(10.0)
        .px(metrics::n(1))
        .hover(t.surface_2)
        .press(t.line)
        .motion(motion::SNAPPY)
        .on_press(on)
        .child(text(title).font(BODY).color(t.text).grow(1.0).truncate())
        .child(right)
}

pub fn input<S, F>(
    k: &Kit,
    key: &str,
    edit: &rune::TextEdit,
    field: F,
    placeholder: &str,
    secure: bool,
) -> El
where
    S: 'static,
    F: for<'a> Fn(&'a mut S) -> &'a mut rune::TextEdit + Clone + 'static,
{
    let mut input = TextInput::new(edit)
        .placeholder(placeholder)
        .width(None)
        .height(metrics::FIELD_H)
        .on_edit(field);
    if secure {
        input = input.secure();
    }
    input.build(k).key(key)
}

pub fn labelled(k: &Kit, label: impl Into<String>, control: El) -> El {
    Field::new().label(label).control(control).build(k)
}
