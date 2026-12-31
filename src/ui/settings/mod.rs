//! Settings, cloud sync, backup/recovery and the about page.

use rune::{col, el, row, text, Align, Color, Drag, El, ImageFilter, Phase};
use rune_kit::{
    Button, ButtonVariant, ControlSize, DescriptionList, IconButton, IconButtonVariant, Kit,
    ListRow, RadioGroup, RadioItem, Select, SelectAppearance, Slider,
};

use crate::i18n;
use crate::model::{QrDrag, ScanTarget, Screen, State, SyncState, ThemeChoice};
use crate::theme::{metrics, AppTheme};
use crate::ui::{self, icons, BODY, CAPTION, HEADING, LABEL};

mod about;
mod backup;
mod cloud;
mod page;
mod transfer;

pub use about::about;
pub use backup::backup;
pub use cloud::cloud;
pub use page::settings;
pub use transfer::{import_google, import_transfer};

#[allow(clippy::too_many_arguments)] // one row spec: label, range, getter, setter
fn px_row<G, F>(
    t: &AppTheme,
    k: &Kit,
    key: &str,
    label: &str,
    value: i32,
    min: i32,
    max: i32,
    get: G,
    set: F,
) -> El
where
    G: Fn(&State) -> i32 + Copy + 'static,
    F: Fn(&mut State, i32) + Clone + 'static,
{
    let dec = set.clone();
    let dec_get = get;
    let inc = set.clone();
    let inc_get = get;
    let change = set.clone();
    col()
        .key(key)
        .w_full()
        .gap(metrics::n(4))
        .child(
            text(label.to_string())
                .font(BODY)
                .color(t.text)
                .w_full()
                .truncate(),
        )
        .child(
            row()
                .key(format!("{key}/controls"))
                .w_full()
                .gap(metrics::n(4))
                .center_y()
                .child(step_button(
                    k,
                    format!("{key}/minus"),
                    &rune_kit::glyphs::MINUS,
                    format!("{label} −"),
                    move |s: &mut State| {
                        let next = (dec_get(s) - 1).clamp(min, max);
                        dec(s, next);
                    },
                ))
                .child(
                    Slider::new(format!("{key}/slider"), value as f32)
                        .range(min as f32..=max as f32)
                        .step(1.0)
                        .label(label.to_string())
                        .hide_label()
                        .value_text(format!("{value}px"))
                        .width(170.0)
                        .on_change(move |s: &mut State, next, _done| {
                            change(s, (next.round() as i32).clamp(min, max));
                        })
                        .build(k),
                )
                .child(step_button(
                    k,
                    format!("{key}/plus"),
                    &rune_kit::glyphs::PLUS,
                    format!("{label} +"),
                    move |s: &mut State| {
                        let next = (inc_get(s) + 1).clamp(min, max);
                        inc(s, next);
                    },
                ))
                .child(
                    text(format!("{value}px"))
                        .key(format!("{key}/value"))
                        .font(CAPTION)
                        .color(t.muted)
                        .w(46.0)
                        .align(Align::End),
                ),
        )
}

fn step_button<F>(
    k: &Kit,
    key: impl Into<String>,
    icon: &'static rune::Icon,
    label: impl Into<String>,
    on: F,
) -> El
where
    F: Fn(&mut State) + 'static,
{
    let key: String = key.into();
    IconButton::new(icon)
        .variant(IconButtonVariant::Neutral)
        .control_size(ControlSize::Large)
        .size_px(28.0, 28.0)
        .label(label)
        .on_press(on)
        .build(k)
        .key(key)
}

fn trash_count_text(n: usize) -> Option<String> {
    if n == 0 {
        None
    } else {
        Some(i18n::number(n as i64))
    }
}

fn lock_labels() -> Vec<String> {
    crate::model::AUTO_LOCK_CHOICES
        .iter()
        .map(|&min| {
            if min == 0 {
                i18n::t("settings.lock_never").to_string()
            } else {
                i18n::f("settings.lock_minutes", "value", &min.to_string())
            }
        })
        .collect()
}

fn lock_label(min: u32, labels: &[String]) -> String {
    let index = crate::model::AUTO_LOCK_CHOICES
        .iter()
        .position(|&m| m == min)
        .unwrap_or(2);
    labels[index].clone()
}

fn theme_name(choice: ThemeChoice) -> &'static str {
    match choice {
        ThemeChoice::Light => "settings.light",
        ThemeChoice::Dark => "settings.dark",
        ThemeChoice::System => "settings.system",
    }
}

fn status_row(s: &State, k: &Kit) -> El {
    let variant = match s.net.sync {
        SyncState::Idle => rune_kit::BadgeVariant::Success,
        SyncState::Pending(_) | SyncState::Running => rune_kit::BadgeVariant::Warning,
        SyncState::Blocked | SyncState::Conflict(_) => rune_kit::BadgeVariant::Danger,
    };
    rune_kit::Badge::new(i18n::t(s.sync_label()))
        .variant(variant)
        .build(k)
}
