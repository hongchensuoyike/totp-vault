//! Buttons, rows and form controls built on rune-kit. Every control carries its key,
//! role and accessible label so views only supply placement and behaviour.

use rune::{text, El};
use rune_kit::{
    Button, ButtonVariant, ControlSize, Field, IconButton, IconButtonVariant, Kit, ListRow,
    TextInput,
};

use super::CAPTION;
use crate::model::State;
use crate::theme::{metrics, AppTheme};

pub fn icon_button<F>(k: &Kit, icon: El, key: &str, label: impl Into<String>, on: F) -> El
where
    F: Fn(&mut State) + 'static,
{
    IconButton::from_el(icon)
        .variant(IconButtonVariant::Neutral)
        .size_px(34.0, 34.0)
        .label(label)
        .on_press(on)
        .build(k)
        .key(key)
}

pub fn primary<F>(k: &Kit, label: impl Into<String>, key: &str, enabled: bool, on: F) -> El
where
    F: Fn(&mut State) + 'static,
{
    Button::new(label)
        .variant(ButtonVariant::Submit)
        .control_size(ControlSize::ExtraLarge)
        .disabled(!enabled)
        .on_press(on)
        .build(k)
        .key(key)
        .w_full()
        .h(50.0)
}

pub fn primary_tx<F>(k: &Kit, label: impl Into<String>, key: &str, enabled: bool, on: F) -> El
where
    F: Fn(&mut State, &mut rune::Tx) + 'static,
{
    Button::new(label)
        .variant(ButtonVariant::Submit)
        .control_size(ControlSize::ExtraLarge)
        .disabled(!enabled)
        .on_press(on)
        .build(k)
        .key(key)
        .w_full()
        .h(50.0)
}

pub fn secondary<F>(k: &Kit, label: impl Into<String>, key: &str, on: F) -> El
where
    F: Fn(&mut State) + 'static,
{
    Button::new(label)
        .variant(ButtonVariant::Neutral)
        .control_size(ControlSize::ExtraLarge)
        .on_press(on)
        .build(k)
        .key(key)
        .w_full()
        .h(44.0)
}

/// [`secondary`] for a handler that needs `Tx` (clipboard, file dialog, copy), with an
/// optional leading icon.
pub fn secondary_tx<F>(k: &Kit, icon: Option<El>, label: impl Into<String>, key: &str, on: F) -> El
where
    F: Fn(&mut State, &mut rune::Tx) + 'static,
{
    let mut button = Button::new(label)
        .variant(ButtonVariant::Neutral)
        .control_size(ControlSize::ExtraLarge)
        .on_press(on);
    if let Some(icon) = icon {
        button = button.leading(icon);
    }
    button.build(k).key(key).w_full().h(44.0)
}

pub fn danger<F>(k: &Kit, label: impl Into<String>, key: &str, on: F) -> El
where
    F: Fn(&mut State) + 'static,
{
    Button::new(label)
        .variant(ButtonVariant::Danger)
        .control_size(ControlSize::ExtraLarge)
        .on_press(on)
        .build(k)
        .key(key)
        .w_full()
        .h(44.0)
}

/// Like danger, but for a handler that needs Tx (a failed write shows its toast).
pub fn danger_tx<F>(k: &Kit, label: impl Into<String>, key: &str, on: F) -> El
where
    F: Fn(&mut State, &mut rune::Tx) + 'static,
{
    Button::new(label)
        .variant(ButtonVariant::Danger)
        .control_size(ControlSize::ExtraLarge)
        .on_press(on)
        .build(k)
        .key(key)
        .w_full()
        .h(44.0)
}

pub fn nav_row<F>(
    k: &Kit,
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
    let mut row = ListRow::new(title)
        .key(key)
        .control_size(ControlSize::Large)
        .on_press(on);
    if let Some(value) = value {
        row = row.trailing_accessory(text(value).font(CAPTION).color(t.muted).truncate());
    }
    row.chevron().build(k)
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
