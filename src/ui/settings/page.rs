use super::*;

pub fn settings(s: &State, t: &AppTheme, k: &Kit, layer: &mut Vec<El>) -> El {
    let trash_count = s.trashed().len();
    // A mobile biometric gate fixes the policy to "immediately" and has no control
    // to offer: the whole auto-lock row is hidden rather than shown read-only.
    let mut security = Vec::new();
    // Without a platform gate there is nothing to re-verify after an idle lock;
    // offering a timer would only promise a gate that does not exist.
    if !s.requires_immediate_lock() && s.platform_gate_available() {
        let labels = lock_labels();
        let current = lock_label(s.auto_lock_min, &labels);
        let choices = labels.clone();
        let lock_picker = Select::new("settings/lock", &labels)
            .label(i18n::t("settings.lock"))
            .current(Some(&current))
            .open(s.lock_open)
            .on_toggle(|s: &mut State| s.lock_open = !s.lock_open)
            .on_close(|s: &mut State| s.lock_open = false)
            .on_choose(move |s: &mut State, value: &str, tx: &mut rune::Tx| {
                if let Some(i) = choices.iter().position(|label| label == value) {
                    s.set_auto_lock_min(crate::model::AUTO_LOCK_CHOICES[i], tx.clock());
                }
                s.lock_open = false;
            })
            .appearance(SelectAppearance::Field)
            .width(150.0)
            .menu_width(220.0)
            .build(k, layer);
        security.push(
            ListRow::new(i18n::t("settings.lock"))
                .key("settings/lock-row")
                .control_size(ControlSize::Large)
                .trailing(lock_picker)
                .build(k),
        );
    }
    security.extend([
        ui::nav_row(
            k,
            t,
            "settings/language",
            i18n::t("settings.language"),
            Some(if s.prefs.locale_manual {
                crate::i18n::NAMES[s.locale].to_string()
            } else {
                format!(
                    "{} · {}",
                    i18n::t("settings.language_system"),
                    crate::i18n::NAMES[s.locale]
                )
            }),
            |s: &mut State| s.lang_open = !s.lang_open,
        ),
        ui::nav_row(
            k,
            t,
            "settings/theme",
            i18n::t("settings.theme"),
            Some(i18n::t(theme_name(s.theme)).into()),
            |s: &mut State| s.cycle_theme(),
        ),
        {
            let gate_value = if s.gate_probe_pending() {
                i18n::t("gate.checking").to_string()
            } else if let Some(reason) = s.gate_refused() {
                i18n::t(reason).to_string()
            } else if s.platform_gate_available() {
                i18n::t(crate::model::LABEL).to_string()
            } else {
                i18n::t("settings.gate_os_store").to_string()
            };
            ListRow::new(i18n::t("settings.gate"))
                .key("settings/gate")
                .control_size(ControlSize::Large)
                .trailing_accessory(text(gate_value).font(CAPTION).color(t.muted).truncate())
                .build(k)
        },
    ]);
    if s.lang_open {
        let mut group = RadioGroup::new()
            .key("settings/lang-picker")
            .label(i18n::t("settings.language"))
            .hide_label()
            .gap(metrics::n(3))
            .item(
                RadioItem::new(i18n::t("settings.language_system"), !s.prefs.locale_manual)
                    .key("settings/lang/system")
                    .on_select(|s: &mut State| {
                        s.use_system_locale();
                        s.lang_open = false;
                    }),
            );
        for (i, name) in i18n::NAMES.iter().enumerate() {
            group = group.item(
                RadioItem::new(*name, s.prefs.locale_manual && s.locale == i)
                    .key(format!("settings/lang/{i}"))
                    .on_select(move |s: &mut State| {
                        s.set_locale(i);
                        s.lang_open = false;
                    }),
            );
        }
        security.push(group.build(k));
    }
    let mut items = vec![
        ui::section(t, i18n::t("settings.security")).key("settings/security"),
        ui::card(t).children(security),
        ui::section(t, i18n::t("settings.cloud")),
        ui::card(t).children(vec![ui::nav_row(
            k,
            t,
            "settings/cloud",
            i18n::t("settings.cloud"),
            Some(
                if s.net.credentials.is_some() {
                    i18n::t("cloud.on")
                } else {
                    i18n::t("cloud.off")
                }
                .into(),
            ),
            |s: &mut State| s.open_cloud(),
        )]),
        ui::section(t, i18n::t("settings.backup")),
        ui::card(t).key("settings/card/backup").children(vec![
            ui::nav_row(
                k,
                t,
                "settings/trash",
                i18n::t("settings.trash"),
                trash_count_text(trash_count),
                |s: &mut State| s.go(Screen::Trash),
            ),
            ui::nav_row(
                k,
                t,
                "settings/backup",
                i18n::t("settings.backup"),
                None,
                |s: &mut State| s.go(Screen::Backup),
            ),
            ui::nav_row(
                k,
                t,
                "settings/about",
                i18n::t("settings.about"),
                None,
                |s: &mut State| s.go(Screen::About),
            ),
        ]),
        ui::section(t, i18n::t("settings.local_data")),
        ui::card(t).key("settings/card/local-data").children(vec![
            text(i18n::t("settings.clear_data_hint"))
                .font(CAPTION)
                .color(t.muted)
                .w_full()
                .wrap(),
            ui::danger(
                k,
                i18n::t("settings.clear_data"),
                "settings/clear-data",
                |s: &mut State| s.confirm_clear_data = true,
            ),
        ]),
    ];
    if s.mobile {
        // A phone has a status bar to clear and a bottom bar to tune; a desktop window
        // owns a titlebar and has no business exposing these device measurements.
        let layout = vec![
            px_row(
                t,
                k,
                "settings/layout/phone-top",
                i18n::t("settings.phone_top"),
                s.prefs.phone_top_pad,
                crate::model::PHONE_TOP_PAD_MIN,
                crate::model::PHONE_TOP_PAD_MAX,
                |s: &State| s.prefs.phone_top_pad,
                State::set_phone_top_pad,
            ),
            ui::divider(k),
            px_row(
                t,
                k,
                "settings/layout/bottom-h",
                i18n::t("settings.bottom_h"),
                s.prefs.bottom_bar_h,
                crate::model::BOTTOM_BAR_H_MIN,
                crate::model::BOTTOM_BAR_H_MAX,
                |s: &State| s.prefs.bottom_bar_h,
                State::set_bottom_bar_h,
            ),
            ui::divider(k),
            px_row(
                t,
                k,
                "settings/layout/bottom-y",
                i18n::t("settings.bottom_y"),
                s.prefs.bottom_content_y,
                crate::model::BOTTOM_CONTENT_Y_MIN,
                crate::model::BOTTOM_CONTENT_Y_MAX,
                |s: &State| s.prefs.bottom_content_y,
                State::set_bottom_content_y,
            ),
        ];
        // Keep the block where it has always sat on a phone: right after Security,
        // before Cloud sync.
        items.insert(2, ui::card(t).children(layout));
        items.insert(2, ui::section(t, i18n::t("settings.layout")));
    }
    items.extend(ui::sync_notices(s, t, k));
    // The settings screen has no title bar, so there is no fixed band to hold the status
    // bar: the list itself carries the inset and scrolls under it (see `status_body`).
    ui::screen_under_status(
        "settings",
        t,
        ui::status_body(s, items),
        Some(ui::codes::nav(s, t, k)),
    )
}
