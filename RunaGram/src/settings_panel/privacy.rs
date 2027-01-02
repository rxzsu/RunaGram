use super::*;
use super::icons::*;
use crate::state::SettingsConfirm;

fn privacy_row(
    s: &State,
    kind: PrivacyKind,
    current: Option<PrivacyMode>,
    t: Theme,
) -> El {
    const ALL_MODES: [PrivacyMode; 3] = [
        PrivacyMode::Everyone,
        PrivacyMode::Contacts,
        PrivacyMode::Nobody,
    ];
    const PAIR_MODES: [PrivacyMode; 2] = [PrivacyMode::Everyone, PrivacyMode::Contacts];
    let modes: &[PrivacyMode] = if kind.allow_only() {
        &PAIR_MODES
    } else {
        &ALL_MODES
    };
    let exc = s.settings.privacy_exceptions.get(kind.key());
    let exc_count = exc.map(|e| e.count()).unwrap_or(0);
    let expanded = s.settings.expanded_privacy == Some(kind);

    let mut seg = row()
        .w_full()
        .h(32.0)
        .padding(3.0)
        .gap(3.0)
        .radius(11.0)
        .continuous_corners()
        .fill(input_bg())
        .border(0.5, hairline());
    for &mode in modes {
        let selected = current == Some(mode);
        seg = seg.child(
            el()
                .key(format!("privacy-{}-{}", kind.key(), mode.label()))
                .role("button")
                .label(format!("{}: {}", kind.label(), mode.label()))
                .checked(selected)
                .grow(1.0)
                .h(26.0)
                .radius(8.0)
                .continuous_corners()
                .fill(if selected {
                    Color::srgb_u8(0x3A, 0x3A, 0x3C)
                } else {
                    Color::TRANSPARENT
                })
                .hover(hover_bg())
                .press_scale(0.97)
                .motion(motion::SNAPPY)
                .center()
                .child(
                    text(mode.label())
                        .font(TextStyle::new(11.5, 600.0))
                        .color(if selected {
                            Color::WHITE
                        } else {
                            t.text_secondary
                        }),
                )
                .on_press(move |s: &mut State| s.set_privacy(kind, mode)),
        );
    }

    let mut out = col()
        .key(format!("privacy-row-{}", kind.key()))
        .w_full()
        .gap(7.0)
        .px(14.0)
        .py(11.0)
        .child(
            row()
                .w_full()
                .gap(10.0)
                .center_y()
                .child(row_icon(kind.key()))
                .child(
                    text(kind.label())
                        .font(TextStyle::new(15.0, 400.0))
                        .color(t.text)
                        .grow(1.0),
                )
                .child(
                    el()
                        .key(format!("privacy-exc-toggle-{}", kind.key()))
                        .role("button")
                        .label(format!("Исключения: {}", kind.label()))
                        .h(22.0)
                        .px(8.0)
                        .radius(9.0)
                        .fill(if expanded || exc_count > 0 {
                            tg_blue().alpha(0.16)
                        } else {
                            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06)
                        })
                        .hover(hover_bg())
                        .center()
                        .on_press(move |s: &mut State| {
                            s.settings.expanded_privacy = if expanded {
                                None
                            } else {
                                Some(kind)
                            };
                        })
                        .child(
                            text(if exc_count > 0 {
                                format!("Искл: {exc_count}")
                            } else {
                                "Исключения".into()
                            })
                            .font(TextStyle::new(10.5, 600.0))
                            .color(if expanded || exc_count > 0 {
                                tg_blue()
                            } else {
                                secondary_label()
                            }),
                        ),
                ),
        )
        .child(seg);

    if expanded {
        let allow_prem = exc.is_some_and(|e| e.allow_premium);
        let allow_bots = exc.is_some_and(|e| e.allow_bots);
        out = out.child(
            row()
                .w_full()
                .pt(2.0)
                .gap(6.0)
                .flex_wrap()
                .child(chip_toggle(
                    &format!("privacy-exc-prem-{}", kind.key()),
                    "Premium",
                    allow_prem,
                    move |s: &mut State| s.toggle_privacy_exception_flag(kind, true),
                ))
                .child(chip_toggle(
                    &format!("privacy-exc-bots-{}", kind.key()),
                    "Боты",
                    allow_bots,
                    move |s: &mut State| s.toggle_privacy_exception_flag(kind, false),
                )),
        );
    }
    out
}

fn local_passcode_editor(s: &State, t: Theme) -> El {
    let has = s.prefs.has_passcode();
    let mut out = card_box(vec![text(if has {
        "Локальный код-пароль RunaGram"
    } else {
        "Включить локальный код-пароль"
    })
    .font(TextStyle::new(13.5, 600.0))
    .color(t.text)]);
    if has {
        out = out.child(
            text_input(&s.settings.passcode_old_input, TextStyle::new(14.0, 400.0))
                .selection_style(crate::state::selection_style())
                .key("local-passcode-old")
                .label("Текущий код-пароль")
                .placeholder("Текущий код-пароль", Color::srgb_u8(0x58, 0x58, 0x5E))
                .color(t.text)
                .w_full()
                .h(40.0)
                .px(12.0)
                .radius(10.0)
                .fill(input_bg())
                .border(0.5, hairline())
                .on_edit(|s: &mut State| &mut s.settings.passcode_old_input),
        );
    }
    out = out
        .child(
            text_input(&s.settings.passcode_new_input, TextStyle::new(14.0, 400.0))
                .selection_style(crate::state::selection_style())
                .key("local-passcode-new")
                .label("Новый код-пароль")
                .placeholder(
                    if has {
                        "Новый код (пусто — отключить)"
                    } else {
                        "Минимум 4 символа"
                    },
                    Color::srgb_u8(0x58, 0x58, 0x5E),
                )
                .color(t.text)
                .w_full()
                .h(40.0)
                .px(12.0)
                .radius(10.0)
                .fill(input_bg())
                .border(0.5, hairline())
                .on_edit(|s: &mut State| &mut s.settings.passcode_new_input),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(primary_btn(
                    "local-passcode-save",
                    "Сохранить",
                    |s: &mut State| s.apply_local_passcode(),
                ))
                .child(secondary_btn(
                    "local-passcode-cancel",
                    "Отмена",
                    |s: &mut State| {
                        s.settings.passcode_editor_open = false;
                        s.settings.passcode_old_input = TextEdit::new("");
                        s.settings.passcode_new_input = TextEdit::new("");
                    },
                )),
        );
    out
}

fn pw_editor(s: &State, t: Theme) -> El {
    let has_password = s.chat.password_state.as_ref().is_some_and(|p| p.has_password);
    let mut out = card_box(vec![
        text(if has_password {
            "Изменение или отключение код-пароля"
        } else {
            "Установка код-пароля (2FA)"
        })
        .font(TextStyle::new(13.5, 600.0))
        .color(t.text),
    ]);
    if has_password {
        out = out.child(
            text_input(&s.settings.pw_old_input, TextStyle::new(14.0, 400.0))
                .selection_style(crate::state::selection_style())
                .key("privacy-pw-old")
                .label("Текущий пароль")
                .placeholder("Текущий пароль", Color::srgb_u8(0x58, 0x58, 0x5E))
                .color(t.text)
                .w_full()
                .h(40.0)
                .px(12.0)
                .radius(10.0)
                .fill(input_bg())
                .border(0.5, hairline())
                .on_edit(|s: &mut State| &mut s.settings.pw_old_input),
        );
    }
    out = out
        .child(
            text_input(&s.settings.pw_new_input, TextStyle::new(14.0, 400.0))
                .selection_style(crate::state::selection_style())
                .key("privacy-pw-new")
                .label("Новый пароль")
                .placeholder(
                    if has_password {
                        "Новый пароль (пусто — отключить)"
                    } else {
                        "Новый пароль"
                    },
                    Color::srgb_u8(0x58, 0x58, 0x5E),
                )
                .color(t.text)
                .w_full()
                .h(40.0)
                .px(12.0)
                .radius(10.0)
                .fill(input_bg())
                .border(0.5, hairline())
                .on_edit(|s: &mut State| &mut s.settings.pw_new_input),
        )
        .child(
            text_input(&s.settings.pw_hint_input, TextStyle::new(14.0, 400.0))
                .selection_style(crate::state::selection_style())
                .key("privacy-pw-hint")
                .label("Подсказка к паролю")
                .placeholder("Подсказка к паролю (необязательно)", Color::srgb_u8(0x58, 0x58, 0x5E))
                .color(t.text)
                .w_full()
                .h(40.0)
                .px(12.0)
                .radius(10.0)
                .fill(input_bg())
                .border(0.5, hairline())
                .on_edit(|s: &mut State| &mut s.settings.pw_hint_input),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(primary_btn(
                    "privacy-pw-save",
                    "Сохранить",
                    |s: &mut State| s.apply_2fa_password(),
                ))
                .child(secondary_btn(
                    "privacy-pw-cancel",
                    "Отмена",
                    |s: &mut State| {
                        s.settings.pw_editor_open = false;
                        s.settings.pw_old_input = TextEdit::new("");
                        s.settings.pw_new_input = TextEdit::new("");
                        s.settings.pw_hint_input = TextEdit::new("");
                    },
                )),
        );
    out
}

fn blocked_name(s: &State, is_user: bool, id: i64) -> String {
    let found = if is_user {
        s.sidebar
            .chats
            .values()
            .find(|c| c.user_id == Some(id) && !c.title.is_empty())
            .map(|c| c.title.clone())
    } else {
        s.sidebar
            .chats
            .get(&id)
            .filter(|c| !c.title.is_empty())
            .map(|c| c.title.clone())
    };
    found.unwrap_or_else(|| format!("Пользователь #{id}"))
}

fn email_editor(s: &State, t: Theme) -> El {
    card_box(vec![
        text("Почта для входа и восстановления")
            .font(TextStyle::new(13.5, 600.0))
            .color(t.text),
        text_input(&s.settings.email_password_input, TextStyle::new(14.0, 400.0))
            .selection_style(crate::state::selection_style())
            .key("privacy-email-pw")
            .label("Пароль от аккаунта")
            .placeholder("Пароль (если установлен)", Color::srgb_u8(0x58, 0x58, 0x5E))
            .color(t.text)
            .w_full()
            .h(40.0)
            .px(12.0)
            .radius(10.0)
            .fill(input_bg())
            .border(0.5, hairline())
            .on_edit(|s: &mut State| &mut s.settings.email_password_input),
        text_input(&s.settings.email_address_input, TextStyle::new(14.0, 400.0))
            .selection_style(crate::state::selection_style())
            .key("privacy-email-address")
            .label("Адрес почты")
            .placeholder("name@example.com", Color::srgb_u8(0x58, 0x58, 0x5E))
            .color(t.text)
            .w_full()
            .h(40.0)
            .px(12.0)
            .radius(10.0)
            .fill(input_bg())
            .border(0.5, hairline())
            .on_edit(|s: &mut State| &mut s.settings.email_address_input),
        row()
            .w_full()
            .gap(8.0)
            .child(primary_btn(
                "privacy-email-save",
                "Сохранить",
                |s: &mut State| s.set_recovery_email(),
            ))
            .child(secondary_btn(
                "privacy-email-cancel",
                "Отмена",
                |s: &mut State| {
                    s.settings.email_editor_open = false;
                    s.settings.email_password_input = TextEdit::new("");
                    s.settings.email_address_input = TextEdit::new("");
                },
            )),
    ])
}

fn websites_section(s: &State, t: Theme) -> El {
    let websites = &s.settings.connected_websites;
    let count = if s.settings.connected_websites_loaded {
        format!("{}", websites.len())
    } else {
        String::new()
    };
    let mut out = col().w_full().gap(10.0).child(list_card(vec![nav_row(
        "privacy-connected-sites",
        "Авторизованные сайты",
        &count,
        |s: &mut State| {
            if let Some(td) = &s.td {
                td.get_connected_websites();
            }
        },
    )]));
    if s.settings.connected_websites_loaded && !websites.is_empty() {
        for site in websites {
            let id = site.id;
            let mut detail = site.domain.clone();
            if !site.browser.is_empty() {
                detail.push_str(&format!(" · {}", site.browser));
            }
            if !site.platform.is_empty() {
                detail.push_str(&format!(" · {}", site.platform));
            }
            out = out.child(glass_card().child(
                col()
                    .w_full()
                    .px(16.0)
                    .py(10.0)
                    .gap(6.0)
                    .child(
                        row()
                            .w_full()
                            .center_y()
                            .child(
                                text(detail)
                                    .font(TextStyle::new(13.5, 500.0))
                                    .color(t.text)
                                    .truncate()
                                    .grow(1.0),
                            )
                            .child(
                                el()
                                    .key(format!("website-disconnect-{id}"))
                                    .role("button")
                                    .label("Отключить сайт")
                                    .h(28.0)
                                    .px(10.0)
                                    .radius(9.0)
                                    .fill(Color::srgba_u8(0xFF, 0x69, 0x60, 0x14))
                                    .hover(Color::srgba_u8(0xFF, 0x69, 0x60, 0x24))
                                    .center()
                                    .on_press(move |s: &mut State| {
                                        s.disconnect_website(id);
                                    })
                                    .child(
                                        text("Отключить")
                                            .font(TextStyle::new(12.0, 600.0))
                                            .color(Color::srgb_u8(0xFF, 0x69, 0x60)),
                                    ),
                            ),
                    )
                    .child(
                        text(format!(
                            "Вход: {} · IP: {}",
                            crate::format::format_date_time(site.log_in_date as i64),
                            if site.ip_address.is_empty() {
                                "—"
                            } else {
                                &site.ip_address
                            }
                        ))
                        .font(SMALL_12)
                        .color(secondary_label()),
                    ),
            ));
        }
        out = out.child(secondary_btn(
            "privacy-disconnect-all-sites",
            "Отключить все сайты",
            |s: &mut State| s.disconnect_all_websites(),
        ));
    }
    out
}

pub(super) fn privacy_detail(s: &State, t: Theme) -> El {
    let mut rows = Vec::new();
    for kind in PrivacyKind::ALL {
        let cur = s.settings.privacy.get(kind.key()).copied();
        rows.push(privacy_row(s, kind, cur, t));
    }

    let passcode_status = if s.prefs.has_passcode() {
        format!("Вкл · {}", s.prefs.passcode_timeout_label())
    } else {
        "Выкл".into()
    };

    let pw = s.chat.password_state.as_ref();
    let cloud_status = match pw {
        Some(p) if p.has_password => {
            if p.password_hint.is_empty() {
                "Включён".into()
            } else {
                format!("Включён · {}", p.password_hint)
            }
        }
        Some(_) => "Отключён".into(),
        None => String::new(),
    };
    let email_status = match pw {
        Some(p) if p.has_recovery_email => "Указана".into(),
        Some(p) if !p.login_email_pattern.is_empty() => p.login_email_pattern.clone(),
        Some(_) => "Не указана".into(),
        None => String::new(),
    };
    let blocked_status = if s.settings.blocked_senders_loaded {
        format!("{}", s.settings.blocked_senders.len())
    } else {
        String::new()
    };

    let mut sec_rows = vec![
        nav_row(
            "privacy-code",
            "Код-пароль (локальный)",
            &passcode_status,
            |s: &mut State| {
                s.settings.passcode_editor_open = !s.settings.passcode_editor_open;
            },
        ),
    ];
    if s.prefs.has_passcode() {
        sec_rows.push(cycle_row(
            "privacy-passcode-timeout",
            "Автоблокировка",
            s.prefs.passcode_timeout_label(),
            |s: &mut State| s.cycle_passcode_timeout(),
            t,
        ));
        sec_rows.push(nav_row(
            "privacy-lock-now",
            "Заблокировать сейчас",
            "",
            |s: &mut State| s.lock_app_now(),
        ));
    }
    sec_rows.extend([
        nav_row(
            "privacy-cloud-pw",
            "Облачный пароль (2FA)",
            &cloud_status,
            |s: &mut State| {
                s.settings.pw_editor_open = !s.settings.pw_editor_open;
            },
        ),
        nav_row(
            "privacy-recovery-email",
            "Почта для входа",
            &email_status,
            |s: &mut State| {
                s.settings.email_editor_open = !s.settings.email_editor_open;
            },
        ),
        nav_row(
            "privacy-blacklist",
            "Чёрный список",
            &blocked_status,
            |s: &mut State| {
                if let Some(td) = &s.td {
                    td.get_blocked_message_senders();
                }
            },
        ),
    ]);

    let mut out = col()
        .w_full()
        .gap(12.0)
        .child(section_label("Безопасность", t))
        .child(list_card(sec_rows));

    if s.settings.passcode_editor_open {
        out = out.child(local_passcode_editor(s, t));
    }
    if s.settings.pw_editor_open {
        out = out.child(pw_editor(s, t));
    }
    if s.settings.email_editor_open {
        out = out.child(email_editor(s, t));
    }
    if s.settings.blocked_senders_loaded && !s.settings.blocked_senders.is_empty() {
        let mut names = Vec::new();
        for b in s.settings.blocked_senders.iter().take(15) {
            let is_user = b.is_user;
            let bid = b.id;
            names.push(
                row()
                    .w_full()
                    .h(44.0)
                    .px(14.0)
                    .gap(10.0)
                    .center_y()
                    .child(row_icon("privacy-blacklist"))
                    .child(
                        text(blocked_name(s, is_user, bid))
                            .font(TextStyle::new(14.0, 400.0))
                            .color(t.text)
                            .truncate()
                            .grow(1.0),
                    )
                    .child(
                        el()
                            .key(format!("unblock-{bid}"))
                            .role("button")
                            .label("Разблокировать")
                            .h(26.0)
                            .px(10.0)
                            .radius(8.0)
                            .fill(Color::srgba_u8(0xFF, 0x69, 0x60, 0x14))
                            .hover(Color::srgba_u8(0xFF, 0x69, 0x60, 0x24))
                            .center()
                            .on_press(move |s: &mut State| s.unblock_sender(is_user, bid))
                            .child(
                                text("Разблокировать")
                                    .font(TextStyle::new(11.5, 600.0))
                                    .color(Color::srgb_u8(0xFF, 0x69, 0x60)),
                            ),
                    ),
            );
        }
        out = out.child(list_card(names));
    }

    let paid_label = if s.settings.paid_stars > 0 {
        format!("{} ★", s.settings.paid_stars)
    } else {
        "Бесплатно".into()
    };

    out = out
        .child(section_label("Видимость и взаимодействие", t))
        .child(list_card(rows))
        .child(section_label("Чтение и новые чаты", t))
        .child(list_card(vec![
            switch_row(
                "privacy-read-date",
                "Время прочтения",
                s.settings.read_date,
                |s: &mut State| s.toggle_read_date(),
                t,
            ),
            switch_row(
                "privacy-new-chats",
                "Писать первыми могут все",
                s.settings.allow_new_chats,
                |s: &mut State| s.toggle_new_chats(),
                t,
            ),
            cycle_row(
                "privacy-paid-stars",
                "Платные сообщения от незнакомцев",
                &paid_label,
                |s: &mut State| s.cycle_paid_message_stars(),
                t,
            ),
        ]))
        .child(section_label("Аккаунт", t))
        .child(list_card(vec![
            cycle_row(
                "privacy-account-ttl",
                "Удаление при неактивности",
                &days_label(s.settings.account_ttl_days),
                |s: &mut State| s.cycle_account_ttl(),
                t,
            ),
            nav_row(
                "privacy-delete-account",
                "Удалить аккаунт",
                "",
                |s: &mut State| s.request_confirm(SettingsConfirm::DeleteAccount),
            ),
        ]))
        .child(section_label("Боты и сайты", t))
        .child(websites_section(s, t))
        .child(status_line(s, t));
    out
}
