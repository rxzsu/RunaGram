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
        .child(danger_zone(s, t))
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
