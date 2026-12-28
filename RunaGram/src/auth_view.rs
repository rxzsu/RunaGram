use crate::format::{normalize_phone, phone_country};
use crate::state::{SettingsTab, State, tg_blue};
use crate::title_bar::auth_logo_pixels;
use rune::tok::{Theme, motion, radius, type_};
use rune::{Color, El, SurfaceFit, col, el, row, text, text_input};

pub fn auth_card(s: &State, t: Theme, title: &str, subtitle: &str, body: El) -> El {
    let badge = if let Some(px) = auth_logo_pixels() {
        el().size(72.0, 72.0)
            .radius(36.0)
            .clip_rounded(36.0)
            .pixels_fit(px, SurfaceFit::Fit)
    } else {
        el().size(72.0, 72.0)
            .radius(36.0)
            .fill(tg_blue())
            .center()
            .child(text("R").font(type_::TITLE).color(Color::WHITE))
    };
    let mut card = col()
        .w(400.0)
        .padding(28.0)
        .gap(14.0)
        .radius(18.0)
        .fill(t.bg)
        .child(row().w_full().center().child(badge))
        .child(
            row()
                .w_full()
                .center()
                .child(text(title).font(type_::TITLE).color(t.text)),
        )
        .child(
            row().w_full().center().child(
                text(subtitle)
                    .font(type_::BODY)
                    .color(t.text_secondary)
                    .shrink(),
            ),
        );
    let conn = s.sidebar.connection;
    if !matches!(
        conn,
        crate::tdlib::ConnectionStatus::Ready | crate::tdlib::ConnectionStatus::Updating
    ) {
        let color = if conn == crate::tdlib::ConnectionStatus::ConnectingToProxy {
            Color::srgb_u8(0xFF, 0x69, 0x60)
        } else {
            Color::srgb_u8(0xFF, 0xB4, 0x40)
        };
        card = card.child(
            row()
                .w_full()
                .center()
                .gap(6.0)
                .child(el().size(6.0, 6.0).radius(3.0).fill(color))
                .child(text(conn.label()).font(type_::LABEL).color(color)),
        );
    }
    let mut card = card.child(body)
        .child(
            row().w_full().center().pt(4.0).child(
                el().key("auth-proxy-btn")
                    .role("button")
                    .label("Настроить прокси")
                    .px(12.0)
                    .h(28.0)
                    .radius(14.0)
                    .hover(t.card)
                    .center()
                    .child(
                        text("Настроить прокси")
                            .font(type_::LABEL)
                            .color(t.text_secondary),
                    )
                    .on_press(|s: &mut State| {
                        s.open_settings(SettingsTab::Proxy);
                    }),
            ),
        );
    if s.can_cancel_auth() {
        card = card.child(
            row()
                .w_full()
                .center()
                .gap(8.0)
                .child(
                    el().key("auth-back-to-account")
                        .role("button")
                        .label("Вернуться к аккаунту")
                        .px(12.0)
                        .h(28.0)
                        .radius(14.0)
                        .hover(t.card)
                        .center()
                        .child(
                            text("← Вернуться к аккаунту")
                                .font(type_::LABEL)
                                .color(tg_blue()),
                        )
                        .on_press(|s: &mut State| s.switch_back_from_auth()),
                )
                .child(
                    el().key("auth-cancel-add")
                        .role("button")
                        .label("Отменить вход")
                        .px(10.0)
                        .h(28.0)
                        .radius(14.0)
                        .hover(t.card)
                        .center()
                        .child(
                            text("Отменить")
                                .font(type_::LABEL)
                                .color(t.text_secondary),
                        )
                        .on_press(|s: &mut State| s.cancel_add_account()),
                ),
        );
    }
    col()
        .w_full()
        .h_full()
        .center()
        .fill(Color::srgb_u8(0x0D, 0x0D, 0x11))
        .child(card)
}

pub fn auth_error(s: &State, t: Theme, err: &str) -> El {
    auth_card(
        s,
        t,
        "RunaGram — ошибка",
        err,
        col().w_full().gap(10.0).child(primary_button(
            "auth-retry",
            "Войти снова",
            |s: &mut State| s.recover_from_error(),
        )),
    )
}

pub fn primary_button(key: &'static str, label: &'static str, on_press: fn(&mut State)) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .w_full()
        .h(42.0)
        .radius(radius::SM)
        .fill(tg_blue())
        .press_scale(0.97)
        .motion(motion::SNAPPY)
        .center()
        .child(text(label).font(type_::LABEL).color(Color::WHITE))
        .on_press(on_press)
}

fn rgb(hex: u32) -> Color {
    Color::srgb_u8(
        ((hex >> 16) & 0xFF) as u8,
        ((hex >> 8) & 0xFF) as u8,
        (hex & 0xFF) as u8,
    )
}

fn flag_h2(a: u32, b: u32) -> El {
    col()
        .size(24.0, 16.0)
        .radius(3.0)
        .clip_rounded(3.0)
        .child(el().w_full().grow(1.0).fill(rgb(a)))
        .child(el().w_full().grow(1.0).fill(rgb(b)))
}

fn flag_h3(a: u32, b: u32, c: u32) -> El {
    col()
        .size(24.0, 16.0)
        .radius(3.0)
        .clip_rounded(3.0)
        .child(el().w_full().grow(1.0).fill(rgb(a)))
        .child(el().w_full().grow(1.0).fill(rgb(b)))
        .child(el().w_full().grow(1.0).fill(rgb(c)))
}

fn flag_v3(a: u32, b: u32, c: u32) -> El {
    row()
        .size(24.0, 16.0)
        .radius(3.0)
        .clip_rounded(3.0)
        .child(el().h_full().grow(1.0).fill(rgb(a)))
        .child(el().h_full().grow(1.0).fill(rgb(b)))
        .child(el().h_full().grow(1.0).fill(rgb(c)))
}

fn flag_cross(bg: u32, fg: u32, x: f32) -> El {
    el().size(24.0, 16.0)
        .radius(3.0)
        .clip_rounded(3.0)
        .fill(rgb(bg))
        .child(el().absolute(x, 0.0).w(3.0).h(16.0).fill(rgb(fg)))
        .child(el().absolute(0.0, 6.5).w(24.0).h(3.0).fill(rgb(fg)))
}

/// Crisp mini country flag rendered natively (Windows Segoe UI Emoji lacks color flag glyphs).
fn country_flag_badge(iso: &str, fallback_emoji: &str, t: Theme) -> El {
    let drawn = match iso {
        "RU" => Some(flag_h3(0xFFFFFF, 0x0039A6, 0xD52B1E)),
        "UA" => Some(flag_h2(0x0057B7, 0xFFD700)),
        "PL" => Some(flag_h2(0xFFFFFF, 0xDC143C)),
        "ID" => Some(flag_h2(0xCE1126, 0xFFFFFF)),
        "BY" => Some(
            el().size(24.0, 16.0)
                .radius(3.0)
                .clip_rounded(3.0)
                .child(
                    col()
                        .size(24.0, 16.0)
                        .child(el().w_full().h(10.5).fill(rgb(0xC8313E)))
                        .child(el().w_full().h(5.5).fill(rgb(0x4AA657))),
                )
                .child(el().absolute(0.0, 0.0).w(3.5).h(16.0).fill(rgb(0xFFFFFF))),
        ),
        "KZ" => Some(
            el().size(24.0, 16.0)
                .radius(3.0)
                .clip_rounded(3.0)
                .fill(rgb(0x00AFCA))
                .child(el().absolute(9.0, 5.0).size(6.0, 6.0).radius(3.0).fill(rgb(0xFEC50C))),
        ),
        "DE" => Some(flag_h3(0x111111, 0xDD0000, 0xFFCE00)),
        "FR" => Some(flag_v3(0x0055A4, 0xFFFFFF, 0xEF4135)),
        "IT" => Some(flag_v3(0x009246, 0xFFFFFF, 0xCE2B37)),
        "IE" => Some(flag_v3(0x169B62, 0xFFFFFF, 0xFF883E)),
        "BE" => Some(flag_v3(0x111111, 0xFDDA24, 0xEF3340)),
        "RO" | "MD" => Some(flag_v3(0x002B7F, 0xFCD116, 0xCE1126)),
        "NL" => Some(flag_h3(0xAE1C28, 0xFFFFFF, 0x21468B)),
        "LU" => Some(flag_h3(0xEF3340, 0xFFFFFF, 0x00A3E0)),
        "AT" => Some(flag_h3(0xED2939, 0xFFFFFF, 0xED2939)),
        "HU" => Some(flag_h3(0xCD2A3E, 0xFFFFFF, 0x436F4D)),
        "BG" => Some(flag_h3(0xFFFFFF, 0x00966E, 0xD62612)),
        "EE" => Some(flag_h3(0x0072CE, 0x111111, 0xFFFFFF)),
        "LV" => Some(flag_h3(0x9E3039, 0xFFFFFF, 0x9E3039)),
        "LT" => Some(flag_h3(0xFDB913, 0x006A44, 0xC1272D)),
        "AM" => Some(flag_h3(0xD90012, 0x0033A0, 0xF2A800)),
        "AZ" => Some(flag_h3(0x00B5E2, 0xEF3340, 0x509E2F)),
        "UZ" => Some(flag_h3(0x1EB53A, 0xFFFFFF, 0x0099B5)),
        "RS" => Some(flag_h3(0xC6363C, 0x0C4076, 0xFFFFFF)),
        "HR" => Some(flag_h3(0xFF0000, 0xFFFFFF, 0x171796)),
        "SI" => Some(flag_h3(0xFFFFFF, 0x005DA4, 0xED1C24)),
        "ES" => Some(
            col()
                .size(24.0, 16.0)
                .radius(3.0)
                .clip_rounded(3.0)
                .child(el().w_full().h(4.0).fill(rgb(0xAA151B)))
                .child(el().w_full().h(8.0).fill(rgb(0xF1BF00)))
                .child(el().w_full().h(4.0).fill(rgb(0xAA151B))),
        ),
        "FI" => Some(flag_cross(0xFFFFFF, 0x003580, 7.0)),
        "SE" => Some(flag_cross(0x006AA7, 0xFECC00, 7.0)),
        "DK" => Some(flag_cross(0xC60C30, 0xFFFFFF, 7.0)),
        "NO" => Some(flag_cross(0xBA0C2F, 0x00205B, 7.0)),
        "CH" => Some(
            el().size(24.0, 16.0)
                .radius(3.0)
                .clip_rounded(3.0)
                .fill(rgb(0xD52B1E))
                .child(el().absolute(10.5, 3.0).w(3.0).h(10.0).fill(rgb(0xFFFFFF)))
                .child(el().absolute(7.0, 6.5).w(10.0).h(3.0).fill(rgb(0xFFFFFF))),
        ),
        "GE" => Some(flag_cross(0xFFFFFF, 0xFF0000, 10.5)),
        "GB" => Some(
            el().size(24.0, 16.0)
                .radius(3.0)
                .clip_rounded(3.0)
                .fill(rgb(0x012169))
                .child(el().absolute(9.5, 0.0).w(5.0).h(16.0).fill(rgb(0xFFFFFF)))
                .child(el().absolute(0.0, 5.5).w(24.0).h(5.0).fill(rgb(0xFFFFFF)))
                .child(el().absolute(10.5, 0.0).w(3.0).h(16.0).fill(rgb(0xC8102E)))
                .child(el().absolute(0.0, 6.5).w(24.0).h(3.0).fill(rgb(0xC8102E))),
        ),
        "US" => Some(
            el().size(24.0, 16.0)
                .radius(3.0)
                .clip_rounded(3.0)
                .child(
                    col()
                        .size(24.0, 16.0)
                        .child(el().w_full().grow(1.0).fill(rgb(0xB22234)))
                        .child(el().w_full().grow(1.0).fill(rgb(0xFFFFFF)))
                        .child(el().w_full().grow(1.0).fill(rgb(0xB22234)))
                        .child(el().w_full().grow(1.0).fill(rgb(0xFFFFFF)))
                        .child(el().w_full().grow(1.0).fill(rgb(0xB22234)))
                        .child(el().w_full().grow(1.0).fill(rgb(0xFFFFFF)))
                        .child(el().w_full().grow(1.0).fill(rgb(0xB22234))),
                )
                .child(el().absolute(0.0, 0.0).w(11.0).h(9.0).fill(rgb(0x3C3B6E))),
        ),
        "JP" => Some(
            el().size(24.0, 16.0)
                .radius(3.0)
                .clip_rounded(3.0)
                .fill(rgb(0xFFFFFF))
                .center()
                .child(el().size(8.0, 8.0).radius(4.0).fill(rgb(0xBC002D))),
        ),
        "TR" => Some(
            el().size(24.0, 16.0)
                .radius(3.0)
                .clip_rounded(3.0)
                .fill(rgb(0xE30A17))
                .child(el().absolute(6.5, 4.0).size(8.0, 8.0).radius(4.0).fill(rgb(0xFFFFFF)))
                .child(el().absolute(8.5, 4.5).size(7.0, 7.0).radius(3.5).fill(rgb(0xE30A17))),
        ),
        "AE" => Some(
            el().size(24.0, 16.0)
                .radius(3.0)
                .clip_rounded(3.0)
                .child(flag_h3(0x00732F, 0xFFFFFF, 0x111111))
                .child(el().absolute(0.0, 0.0).w(6.0).h(16.0).fill(rgb(0xFF0000))),
        ),
        "CZ" => Some(
            el().size(24.0, 16.0)
                .radius(3.0)
                .clip_rounded(3.0)
                .child(flag_h2(0xFFFFFF, 0xD7141A))
                .child(el().absolute(0.0, 0.0).w(7.5).h(16.0).fill(rgb(0x11457E))),
        ),
        "CN" => Some(
            el().size(24.0, 16.0)
                .radius(3.0)
                .clip_rounded(3.0)
                .fill(rgb(0xDE2910))
                .child(el().absolute(4.0, 3.0).size(5.0, 5.0).radius(2.5).fill(rgb(0xFFDE00))),
        ),
        "IN" => Some(
            el().size(24.0, 16.0)
                .radius(3.0)
                .clip_rounded(3.0)
                .child(flag_h3(0xFF9933, 0xFFFFFF, 0x138808))
                .center()
                .child(el().size(4.0, 4.0).radius(2.0).fill(rgb(0x000080))),
        ),
        "BR" => Some(
            el().size(24.0, 16.0)
                .radius(3.0)
                .clip_rounded(3.0)
                .fill(rgb(0x009C3B))
                .center()
                .child(el().size(11.0, 7.0).radius(3.5).fill(rgb(0xFFDF00)))
                .child(el().absolute(9.5, 5.5).size(5.0, 5.0).radius(2.5).fill(rgb(0x002776))),
        ),
        "KG" => Some(
            el().size(24.0, 16.0)
                .radius(3.0)
                .clip_rounded(3.0)
                .fill(rgb(0xE8112D))
                .center()
                .child(el().size(7.0, 7.0).radius(3.5).fill(rgb(0xFFEF00))),
        ),
        "TJ" => Some(flag_h3(0xCC0000, 0xFFFFFF, 0x006600)),
        "TM" => Some(el().size(24.0, 16.0).radius(3.0).fill(rgb(0x28AE60))),
        "IL" => Some(
            col()
                .size(24.0, 16.0)
                .radius(3.0)
                .clip_rounded(3.0)
                .fill(rgb(0xFFFFFF))
                .child(el().w_full().h(2.5).fill(rgb(0x0038B8)).mt(2.0))
                .child(el().grow(1.0).w_full())
                .child(el().w_full().h(2.5).fill(rgb(0x0038B8)).mb(2.0)),
        ),
        "TH" => Some(
            col()
                .size(24.0, 16.0)
                .radius(3.0)
                .clip_rounded(3.0)
                .child(el().w_full().h(2.5).fill(rgb(0xA51931)))
                .child(el().w_full().h(2.5).fill(rgb(0xF4F5F8)))
                .child(el().w_full().h(6.0).fill(rgb(0x2D2A4A)))
                .child(el().w_full().h(2.5).fill(rgb(0xF4F5F8)))
                .child(el().w_full().h(2.5).fill(rgb(0xA51931))),
        ),
        "KR" => Some(
            el().size(24.0, 16.0)
                .radius(3.0)
                .clip_rounded(3.0)
                .fill(rgb(0xFFFFFF))
                .center()
                .child(
                    col()
                        .size(7.0, 7.0)
                        .radius(3.5)
                        .clip_rounded(3.5)
                        .child(el().w_full().grow(1.0).fill(rgb(0xCD2E3A)))
                        .child(el().w_full().grow(1.0).fill(rgb(0x0047A0))),
                ),
        ),
        "EG" => Some(flag_h3(0xCE1126, 0xFFFFFF, 0x111111)),
        "AR" => Some(flag_h3(0x74ACDF, 0xFFFFFF, 0x74ACDF)),
        _ => None,
    };
    if let Some(flag) = drawn {
        el().key("phone-flag")
            .size(24.0, 16.0)
            .radius(3.0)
            .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1A))
            .center()
            .child(flag)
    } else {
        el().key("phone-flag")
            .w(24.0)
            .h(16.0)
            .center()
            .child(
                text(fallback_emoji)
                    .font(type_::LABEL)
                    .color(t.text_secondary)
                    .a11y_hidden(),
            )
    }
}

pub fn auth_phone(s: &State, t: Theme) -> El {
    let (iso, flag_emoji, _) = phone_country(&s.auth.phone.text);
    let phone_field = row()
        .w_full()
        .h(42.0)
        .radius(radius::SM)
        .fill(t.card)
        .center_y()
        .pl(12.0)
        .gap(10.0)
        .child(country_flag_badge(iso, flag_emoji, t))
        .child(el().w(1.0).h(20.0).fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16)))
        .child(
            text_input(&s.auth.phone, type_::BODY)
                .key("phone-input")
                .label("Номер телефона")
                .placeholder("+7-999-000-00-00", t.text_secondary)
                .color(t.text)
                .grow(1.0)
                .h(42.0)
                .pr(12.0)
                .py(11.0)
                .on_edit(|s: &mut State| &mut s.auth.phone)
                .on_submit(|s: &mut State, _| {
                    if let Some(td) = &s.td {
                        td.set_phone_number(&normalize_phone(&s.auth.phone.text));
                    }
                }),
        );
    auth_card(
        s,
        t,
        "Вход в Telegram",
        if s.status_hint.is_empty() {
            "Введите номер телефона в международном формате"
        } else {
            &s.status_hint
        },
        col()
            .w_full()
            .gap(10.0)
            .child(phone_field)
            .child(primary_button("phone-submit", "Продолжить", |s: &mut State| {
                if let Some(td) = &s.td {
                    td.set_phone_number(&normalize_phone(&s.auth.phone.text));
                }
            })),
    )
}

pub fn auth_code(s: &State, t: Theme) -> El {
    auth_card(
        s,
        t,
        "Код подтверждения",
        if s.status_hint.is_empty() {
            "Введите код из Telegram"
        } else {
            &s.status_hint
        },
        col()
            .w_full()
            .gap(10.0)
            .child(
                text_input(&s.auth.code, type_::BODY)
                    .key("code-input")
                    .label("Код подтверждения")
                    .placeholder("12345", t.text_secondary)
                    .color(t.text)
                    .w_full()
                    .h(42.0)
                    .px(12.0)
                    .py(11.0)
                    .radius(radius::SM)
                    .fill(t.card)
                    .on_edit(|s: &mut State| &mut s.auth.code)
                    .on_submit(|s: &mut State, _| {
                        if let Some(td) = &s.td {
                            td.check_code(&s.auth.code.text);
                        }
                    }),
            )
            .child(primary_button("code-submit", "Подтвердить", |s: &mut State| {
                if let Some(td) = &s.td {
                    td.check_code(&s.auth.code.text);
                }
            })),
    )
}

pub fn auth_password(s: &State, t: Theme) -> El {
    auth_card(
        s,
        t,
        "Облачный пароль",
        if s.status_hint.is_empty() {
            "Введите пароль двухфакторной аутентификации"
        } else {
            &s.status_hint
        },
        col()
            .w_full()
            .gap(10.0)
            .child(
                text_input(&s.auth.password, type_::BODY)
                    .key("password-input")
                    .label("Облачный пароль")
                    .placeholder("Пароль", t.text_secondary)
                    .color(t.text)
                    .w_full()
                    .h(42.0)
                    .px(12.0)
                    .py(11.0)
                    .radius(radius::SM)
                    .fill(t.card)
                    .on_edit(|s: &mut State| &mut s.auth.password)
                    .on_submit(|s: &mut State, _| {
                        if let Some(td) = &s.td {
                            td.check_password(&s.auth.password.text);
                        }
                    }),
            )
            .child(primary_button("password-submit", "Войти", |s: &mut State| {
                if let Some(td) = &s.td {
                    td.check_password(&s.auth.password.text);
                }
            })),
    )
}
