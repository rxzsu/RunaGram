use super::*;

pub(super) fn account_detail(s: &State, t: Theme) -> El {
    let mut fields = vec![field(
        "settings-first-name",
        "Имя",
        "Ваше имя",
        &s.settings.first_input,
        t,
        |s: &mut State| &mut s.settings.first_input,
    )];
    fields.push(field(
        "settings-last-name",
        "Фамилия",
        "Ваша фамилия",
        &s.settings.last_input,
        t,
        |s: &mut State| &mut s.settings.last_input,
    ));
    fields.push(field(
        "settings-username",
        "@username",
        "username",
        &s.settings.username_input,
        t,
        |s: &mut State| &mut s.settings.username_input,
    ));
    fields.push(field_h(
        "settings-bio",
        "О себе",
        "Немного о себе",
        &s.settings.bio_input,
        t,
        52.0,
        |s: &mut State| &mut s.settings.bio_input,
    ));
    fields.push(field(
        "settings-birthdate",
        "Дата рождения (пусто — убрать)",
        "ДД.ММ.ГГГГ или ДД.ММ",
        &s.settings.birth_input,
        t,
        |s: &mut State| &mut s.settings.birth_input,
    ));

    let mut out = col().w_full().gap(12.0);
    if let Some(me) = &s.settings.me {
        let name = format!("{} {}", me.first_name, me.last_name).trim().to_string();
        let sub = if !me.username.is_empty() && !me.phone.is_empty() {
            format!("@{} · {}", me.username, me.phone)
        } else if !me.username.is_empty() {
            format!("@{}", me.username)
        } else if !me.phone.is_empty() {
            me.phone.clone()
        } else {
            format!("ID {}", me.id)
        };
        out = out.child(
            glass_card()
                .padding(18.0)
                .gap(10.0)
                .items_center()
                .child(avatar_el_lg(me.photo_path.as_ref(), &name, s))
                .child(
                    col()
                        .gap(2.0)
                        .items_center()
                        .child(
                            text(name)
                                .font(TextStyle::new(19.0, 700.0))
                                .color(t.text),
                        )
                        .child(text(sub).font(SMALL_12).color(secondary_label())),
                )
                .child(photo_button(t)),
        );
    } else {
        out = out.child(photo_button(t));
    }
    out.child(card_box(fields).key("account-fields"))
        .child(status_line(s, t))
        .child(primary_wide("settings-account-save", "Сохранить", |s: &mut State| {
            s.save_account()
        }))
        .child(usernames_section(s, t))
        .child(business_links_section(s, t))
        .child(danger_zone(s, t))
}

fn usernames_section(s: &State, t: Theme) -> El {
    let Some(me) = &s.settings.me else {
        return el().size(0.0, 0.0);
    };
    if me.active_usernames.len() <= 1 && me.disabled_usernames.is_empty() {
        return el().size(0.0, 0.0);
    }
    let total_active = me.active_usernames.len();
    let mut rows: Vec<El> = Vec::new();
    for (idx, u) in me.active_usernames.iter().enumerate() {
        let uname = u.clone();
        let uname_up = u.clone();
        let uname_down = u.clone();
        let is_collectible = me.collectible_usernames.contains(u);
        rows.push(
            row()
                .key(format!("uname-active-{u}"))
                .w_full()
                .h(44.0)
                .px(14.0)
                .gap(6.0)
                .center_y()
                .child(
                    text(format!("@{u}"))
                        .font(TextStyle::new(14.0, 500.0))
                        .color(t.text)
                        .grow(1.0)
                        .truncate(),
                )
                .child(if is_collectible {
                    status_pill(
                        "NFT",
                        tg_blue().alpha(0.16),
                        tg_blue(),
                    )
                } else {
                    el().size(0.0, 0.0)
                })
                .child(
                    el().key(format!("uname-up-{u}"))
                        .role("button")
                        .label("Выше")
                        .size(24.0, 24.0)
                        .radius(8.0)
                        .hover(hover_bg())
                        .center()
                        .on_press(move |s: &mut State| {
                            if idx > 0 {
                                s.move_active_username(uname_up.clone(), -1);
                            }
                        })
                        .child(text("↑").font(SMALL_12).color(if idx > 0 { t.text } else { Color::srgb_u8(0x48, 0x48, 0x4A) })),
                )
                .child(
                    el().key(format!("uname-down-{u}"))
                        .role("button")
                        .label("Ниже")
                        .size(24.0, 24.0)
                        .radius(8.0)
                        .hover(hover_bg())
                        .center()
                        .on_press(move |s: &mut State| {
                            if idx + 1 < total_active {
                                s.move_active_username(uname_down.clone(), 1);
                            }
                        })
                        .child(text("↓").font(SMALL_12).color(if idx + 1 < total_active { t.text } else { Color::srgb_u8(0x48, 0x48, 0x4A) })),
                )
                .child(chip_toggle(
                    &format!("uname-toggle-{u}"),
                    "Вкл",
                    true,
                    move |s: &mut State| s.toggle_username_active(uname.clone(), false),
                )),
        );
    }
    for u in &me.disabled_usernames {
        let uname = u.clone();
        rows.push(
            row()
                .key(format!("uname-off-{u}"))
                .w_full()
                .h(44.0)
                .px(14.0)
                .gap(6.0)
                .center_y()
                .child(
                    text(format!("@{u}"))
                        .font(TextStyle::new(14.0, 400.0))
                        .color(secondary_label())
                        .grow(1.0)
                        .truncate(),
                )
                .child(chip_toggle(
                    &format!("uname-toggle-on-{u}"),
                    "Включить",
                    false,
                    move |s: &mut State| s.toggle_username_active(uname.clone(), true),
                )),
        );
    }
    col()
        .w_full()
        .gap(8.0)
        .child(section_label("Юзернеймы и коллекционные имена", t))
        .child(list_card(rows))
}

fn business_links_section(s: &State, t: Theme) -> El {
    if !s.settings.biz_links_loaded || s.settings.biz_links.is_empty() {
        return el().size(0.0, 0.0);
    }
    let mut rows = Vec::new();
    for l in s.settings.biz_links.iter().take(6) {
        let title = if l.title.is_empty() {
            l.link.clone()
        } else {
            l.title.clone()
        };
        rows.push(
            row()
                .w_full()
                .h(48.0)
                .px(14.0)
                .gap(8.0)
                .center_y()
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(1.0)
                        .child(text(title).font(BODY_13).color(t.text).truncate())
                        .child(text(l.link.clone()).font(SMALL_12).color(tg_blue()).truncate()),
                )
                .child(
                    text(format!("{} просм.", l.view_count))
                        .font(SMALL_12)
                        .color(secondary_label()),
                ),
        );
    }
    col()
        .w_full()
        .gap(8.0)
        .child(section_label("Telegram Business — ссылки", t))
        .child(list_card(rows))
}

fn avatar_el_lg(photo: Option<&std::path::PathBuf>, name: &str, s: &State) -> El {
    if let Some(path) = photo
        && let Some(decoded) = s.media.images.get(path, true)
    {
        return el()
            .size(64.0, 64.0)
            .radius(32.0)
            .clip_rounded(32.0)
            .pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown);
    }
    let initial = name
        .trim()
        .chars()
        .next()
        .unwrap_or('R')
        .to_uppercase()
        .to_string();
    el().size(64.0, 64.0)
        .radius(32.0)
        .fill(tg_blue())
        .center()
        .child(text(initial).font(TextStyle::new(24.0, 700.0)).color(Color::WHITE))
}

fn photo_button(_t: Theme) -> El {
    row()
        .key("account-set-photo")
        .role("button")
        .label("Сменить фото профиля")
        .h(32.0)
        .px(16.0)
        .radius(16.0)
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x09))
        .border(0.5, hairline())
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
        .press_scale(0.96)
        .motion(motion::SNAPPY)
        .center()
        .child(
            text("Сменить фото")
                .font(TextStyle::new(12.5, 600.0))
                .color(Color::srgb_u8(0xE6, 0xE8, 0xEE)),
        )
        .on_press(|_s: &mut State, tx: &mut Tx| {
            let options = FileDialogOptions {
                title: "Фото профиля".into(),
                ..Default::default()
            }
            .filter("Изображения", &["jpg", "jpeg", "png", "webp"]);
            tx.open_file(options, |s: &mut State, result, _| match result {
                Ok(Some(path)) => s.set_profile_photo(&path),
                Ok(None) => {}
                Err(e) => s.settings.status = format!("Диалог недоступен: {e}"),
            });
        })
}

fn danger_btn<F: Fn(&mut State) + 'static>(key: &str, label: &'static str, action: F) -> El {
    el().key(key.to_string())
        .role("button")
        .label(label)
        .grow(1.0)
        .h(40.0)
        .radius(12.0)
        .continuous_corners()
        .fill(Color::srgb_u8(0xE0, 0x52, 0x4A))
        .hover(Color::srgb_u8(0xEC, 0x63, 0x5A))
        .press_scale(0.97)
        .motion(motion::SNAPPY)
        .center()
        .child(text(label).font(BTN_13).color(Color::WHITE))
        .on_press(action)
}

fn danger_tint_btn<F: Fn(&mut State) + 'static>(
    key: &str,
    label: &'static str,
    action: F,
) -> El {
    el().key(key.to_string())
        .role("button")
        .label(label)
        .w_full()
        .h(40.0)
        .radius(12.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0xE0, 0x52, 0x4A, 0x14))
        .border(1.0, Color::srgba_u8(0xE0, 0x52, 0x4A, 0x3A))
        .hover(Color::srgba_u8(0xE0, 0x52, 0x4A, 0x24))
        .press_scale(0.98)
        .motion(motion::SNAPPY)
        .center()
        .child(
            text(label)
                .font(BTN_13)
                .color(Color::srgb_u8(0xF0, 0x8A, 0x82)),
        )
        .on_press(action)
}

fn danger_zone(s: &State, t: Theme) -> El {
    let mut card = glass_card().gap(10.0).padding(14.0);
    match s.settings.confirm {
        Some(SettingsConfirm::Logout) => {
            card = card
                .child(
                    text("Выйти из аккаунта на этом устройстве?")
                        .font(BODY_13)
                        .color(t.text)
                        .wrap(),
                )
                .child(
                    text("Понадобится снова войти по номеру телефона.")
                        .font(SMALL_12)
                        .color(t.text_secondary)
                        .wrap(),
                )
                .child(
                    row()
                        .w_full()
                        .gap(8.0)
                        .child(secondary_btn("logout-cancel", "Отмена", |s: &mut State| {
                            s.cancel_confirm()
                        }))
                        .child(danger_btn("logout-confirm", "Выйти", |s: &mut State| {
                            s.logout()
                        })),
                );
        }
        Some(SettingsConfirm::DeleteAccount) => {
            card = card
                .child(
                    text("Удалить аккаунт навсегда?")
                        .font(BODY_13)
                        .color(t.text),
                )
                .child(
                    text("Аккаунт и все данные в Telegram будут удалены. Если включён двухфакторный пароль — введите его.")
                        .font(SMALL_12)
                        .color(t.text_secondary)
                        .wrap(),
                )
                .child(field_h(
                    "settings-delete-password",
                    "Пароль 2FA",
                    "Пусто, если 2FA не включён",
                    &s.settings.delete_password,
                    t,
                    38.0,
                    |s: &mut State| &mut s.settings.delete_password,
                ))
                .child(
                    row()
                        .w_full()
                        .gap(8.0)
                        .child(secondary_btn("delete-cancel", "Отмена", |s: &mut State| {
                            s.cancel_confirm()
                        }))
                        .child(danger_btn(
                            "delete-confirm",
                            "Удалить навсегда",
                            |s: &mut State| s.delete_account(),
                        )),
                );
        }
        None => {
            let pw_label = match &s.chat.password_state {
                Some(pw) if pw.has_password => {
                    if pw.password_hint.is_empty() {
                        "2FA включён".to_string()
                    } else {
                        format!("2FA включён (подсказка: {})", pw.password_hint)
                    }
                }
                Some(_) => "2FA отключён".to_string(),
                None => "2FA: не проверено".to_string(),
            };
            card = card
                .child(
                    text("Безопасность и вход")
                        .font(TextStyle::new(11.0, 700.0))
                        .color(tg_blue()),
                )
                .child(text(pw_label).font(SMALL_12).color(t.text_secondary))
                .child(
                    row()
                        .w_full()
                        .gap(8.0)
                        .child(secondary_btn("pw-check", "Проверить 2FA", |s: &mut State| {
                            if let Some(td) = &s.td {
                                td.get_password_state();
                                s.toast("Запрос статуса 2FA…".into());
                            }
                        }))
                        .child(secondary_btn("qr-auth", "Вход по QR", |s: &mut State| {
                            if let Some(td) = &s.td {
                                td.request_qr_code_authentication();
                                s.toast("Запрос QR-кода…".into());
                            }
                        })),
                )
                .child(
                    text("Необратимые действия")
                        .font(TextStyle::new(11.0, 700.0))
                        .color(Color::srgb_u8(0xE0, 0x7A, 0x72)),
                )
                .child(danger_tint_btn(
                    "account-logout",
                    "Выйти из аккаунта",
                    |s: &mut State| s.request_confirm(SettingsConfirm::Logout),
                ))
                .child(danger_tint_btn(
                    "account-delete",
                    "Удалить аккаунт",
                    |s: &mut State| s.request_confirm(SettingsConfirm::DeleteAccount),
                ));
        }
    }
    let key = match s.settings.confirm {
        None => "danger-idle",
        Some(SettingsConfirm::Logout) => "danger-logout",
        Some(SettingsConfirm::DeleteAccount) => "danger-delete",
    };
    col()
        .key(format!("danger-zone-{key}"))
        .w_full()
        .gap(8.0)
        .child(section_label("Опасная зона", t))
        .child(card)
}
