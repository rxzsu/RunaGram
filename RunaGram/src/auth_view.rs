use crate::format::{normalize_phone, phone_country};
use crate::state::{SettingsTab, State, tg_blue};
use crate::title_bar::auth_logo_pixels;
use rune::tok::{Theme, motion, type_};
use rune::{Color, El, SurfaceFit, col, el, row, text, text_input};

fn svg_icon(path: &str, size: f32, stroke: f32, color: Color) -> El {
    let sh = rune::Shape::new().stroke_svg(path, stroke, rune::LineCap::Round, color);
    el().size(size, size).shape(sh).a11y_hidden()
}

fn phone_glyph(color: Color) -> El {
    svg_icon(
        "M6.5 3.5 L9.0 3.5 L10.3 7.0 L8.5 8.6 C9.6 10.9 11.1 12.4 13.4 13.5 L15.0 11.7 L18.5 13.0 L18.5 15.5 C18.5 16.9 17.3 18.0 15.9 17.9 C9.6 17.3 4.7 12.4 4.1 6.1 C4.0 4.7 5.1 3.5 6.5 3.5 Z",
        20.0,
        1.7,
        color,
    )
}

fn qr_glyph(color: Color) -> El {
    el().size(20.0, 20.0)
        .a11y_hidden()
        .child(
            el().absolute(2.0, 2.0)
                .size(6.5, 6.5)
                .radius(1.5)
                .border(1.6, color),
        )
        .child(
            el().absolute(11.5, 2.0)
                .size(6.5, 6.5)
                .radius(1.5)
                .border(1.6, color),
        )
        .child(
            el().absolute(2.0, 11.5)
                .size(6.5, 6.5)
                .radius(1.5)
                .border(1.6, color),
        )
        .child(el().absolute(11.5, 11.5).size(2.8, 2.8).radius(0.5).fill(color))
        .child(el().absolute(15.2, 11.5).size(2.8, 2.8).radius(0.5).fill(color))
        .child(el().absolute(11.5, 15.2).size(2.8, 2.8).radius(0.5).fill(color))
        .child(el().absolute(15.2, 15.2).size(2.8, 2.8).radius(0.5).fill(color))
}

fn globe_glyph(color: Color) -> El {
    el().size(15.0, 15.0)
        .radius(7.5)
        .border(1.3, color)
        .a11y_hidden()
        .child(el().absolute(4.2, 0.0).size(6.6, 15.0).radius(3.3).border(1.1, color))
        .child(el().absolute(0.0, 7.0).size(15.0, 1.1).fill(color))
}

fn arrow_right_glyph(color: Color) -> El {
    svg_icon(
        "M4.0 10.0 L15.5 10.0 M11.0 5.5 L15.5 10.0 L11.0 14.5",
        18.0,
        1.6,
        color,
    )
}

fn humanize_auth_error(err: &str) -> String {
    if err.contains("PHONE_NUMBER_INVALID") {
        "Неверный номер телефона. Проверьте код страны и цифры.".into()
    } else if err.contains("PHONE_NUMBER_BANNED") {
        "Этот номер телефона заблокирован в Telegram.".into()
    } else if err.contains("PHONE_NUMBER_FLOOD") {
        "Слишком много попыток для этого номера. Попробуйте позже.".into()
    } else if err.contains("PHONE_CODE_INVALID") {
        "Неверный код подтверждения. Попробуйте ещё раз.".into()
    } else if err.contains("PHONE_CODE_EXPIRED") {
        "Срок действия кода истёк. Запросите новый код.".into()
    } else if err.contains("PASSWORD_HASH_INVALID") {
        "Неверный облачный пароль 2FA.".into()
    } else if err.contains("FLOOD_WAIT") {
        "Слишком много запросов. Подождите немного и попробуйте снова.".into()
    } else if err.contains("PHONE_NUMBER_UNOCCUPIED") {
        "Аккаунт с этим номером ещё не зарегистрирован.".into()
    } else {
        err.to_string()
    }
}

pub fn auth_card(s: &State, t: Theme, title: &str, subtitle: &str, body: El) -> El {
    let is_welcome = title == "RunaGram";
    let logo_size = if is_welcome { 88.0 } else { 72.0 };
    let badge = if let Some(px) = auth_logo_pixels() {
        el().size(logo_size, logo_size)
            .radius(logo_size / 2.0)
            .clip_rounded(logo_size / 2.0)
            .pixels_fit(px, SurfaceFit::Fit)
    } else {
        el().size(logo_size, logo_size)
            .radius(logo_size / 2.0)
            .fill(tg_blue())
            .center()
            .child(text("R").font(type_::TITLE).color(Color::WHITE))
    };

    let mut center_col = col()
        .w(if is_welcome { 420.0 } else { 360.0 })
        .gap(16.0)
        .child(row().w_full().center().pb(4.0).child(badge));

    if is_welcome {
        center_col = center_col
            .child(
                row().w_full().center().child(
                    text("RunaGram")
                        .font(rune::TextStyle::new(34.0, 700.0))
                        .color(t.text),
                ),
            )
            .child(
                col()
                    .w_full()
                    .gap(5.0)
                    .pb(8.0)
                    .child(
                        row().w_full().center().child(
                            text("Вход в аккаунт")
                                .font(rune::TextStyle::new(17.5, 600.0))
                                .color(t.text),
                        ),
                    )
                    .child(
                        row().w_full().center().child(
                            text(subtitle)
                                .font(rune::TextStyle::new(13.5, 400.0))
                                .color(t.text_secondary)
                                .shrink(),
                        ),
                    ),
            );
    } else {
        center_col = center_col.child(
            col()
                .w_full()
                .gap(6.0)
                .pb(4.0)
                .child(
                    row().w_full().center().child(
                        text(title)
                            .font(rune::TextStyle::new(24.0, 700.0))
                            .color(t.text),
                    ),
                )
                .child(
                    row().w_full().center().child(
                        text(subtitle)
                            .font(rune::TextStyle::new(13.5, 400.0))
                            .color(t.text_secondary)
                            .shrink(),
                    ),
                ),
        );
    }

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
        center_col = center_col.child(
            row()
                .key("auth-conn-status")
                .w_full()
                .center()
                .gap(6.0)
                .child(el().size(6.0, 6.0).radius(3.0).fill(color))
                .child(text(conn.label()).font(type_::LABEL).color(color)),
        );
    }

    center_col = center_col.child(body);

    let proxy_btn = el()
        .key("auth-proxy-btn")
        .role("button")
        .label("Настроить прокси")
        .px(12.0)
        .h(34.0)
        .radius(10.0)
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x05))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0B))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
        .center()
        .on_press(|s: &mut State| {
            s.open_settings(SettingsTab::Proxy);
        })
        .child(
            row()
                .gap(7.0)
                .center_y()
                .child(globe_glyph(t.text_secondary))
                .child(
                    text("Прокси")
                        .font(rune::TextStyle::new(12.5, 500.0))
                        .color(t.text_secondary),
                ),
        );

    let mut bottom_bar = row()
        .key("auth-bottom-bar")
        .w_full()
        .h(62.0)
        .px(24.0)
        .center_y()
        .justify_between()
        .fill(Color::srgb_u8(0x10, 0x13, 0x19))
        .border_sides([1.0, 0.0, 0.0, 0.0], Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07))
        .child(proxy_btn);

    if s.can_cancel_auth() {
        bottom_bar = bottom_bar
            .child(
                el().key("auth-back-to-account")
                    .role("button")
                    .label("Вернуться к аккаунту")
                    .px(14.0)
                    .h(34.0)
                    .radius(10.0)
                    .fill(tg_blue().alpha(0.10))
                    .hover(tg_blue().alpha(0.18))
                    .border(1.0, tg_blue().alpha(0.26))
                    .center()
                    .on_press(|s: &mut State| s.switch_back_from_auth())
                    .child(
                        text("← К аккаунту")
                            .font(rune::TextStyle::new(12.5, 500.0))
                            .color(tg_blue()),
                    ),
            )
            .child(
                el().key("auth-cancel-add")
                    .role("button")
                    .label("Отменить вход")
                    .px(14.0)
                    .h(34.0)
                    .radius(10.0)
                    .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x05))
                    .hover(Color::srgba_u8(0xFF, 0x45, 0x3A, 0x18))
                    .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                    .center()
                    .on_press(|s: &mut State| s.cancel_add_account())
                    .child(
                        text("Отменить")
                            .font(rune::TextStyle::new(12.5, 500.0))
                            .color(t.text_secondary),
                    ),
            );
    }

    let mut root = col()
        .w_full()
        .h_full()
        .fill(Color::srgb_u8(0x0E, 0x11, 0x15))
        .child(el().w_full().grow(1.0).center().child(center_col))
        .child(bottom_bar);

    if !s.status_hint.is_empty() && !s.status_hint.starts_with("Запрос ") {
        let msg = humanize_auth_error(&s.status_hint);
        let toast = el()
            .key("auth-error-toast")
            .absolute(0.0, 22.0)
            .w_full()
            .center()
            .child(
                row()
                    .max_w(440.0)
                    .h(46.0)
                    .pr(12.0)
                    .gap(12.0)
                    .radius(12.0)
                    .fill(Color::srgba_u8(0x18, 0x1B, 0x22, 0xF5))
                    .border(1.0, Color::srgba_u8(0xFF, 0x45, 0x3A, 0x32))
                    .shadow(8.0, 28.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x55))
                    .center_y()
                    .child(
                        // Glowing red left accent bar
                        el().w(4.0)
                            .h(46.0)
                            .radius(2.0)
                            .fill(Color::srgb_u8(0xFF, 0x45, 0x3A))
                            .shadow(0.0, 12.0, Color::srgba_u8(0xFF, 0x45, 0x3A, 0xAA)),
                    )
                    .child(
                        text(msg)
                            .font(rune::TextStyle::new(13.0, 500.0))
                            .color(t.text)
                            .shrink(),
                    )
                    .child(
                        el().key("auth-toast-close")
                            .role("button")
                            .label("Скрыть ошибку")
                            .size(24.0, 24.0)
                            .radius(12.0)
                            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
                            .center()
                            .on_press(|s: &mut State| {
                                s.status_hint.clear();
                            })
                            .child(
                                text("✕")
                                    .font(rune::TextStyle::new(11.0, 600.0))
                                    .color(t.text_secondary),
                            ),
                    ),
            );
        root = root.child(toast);
    }

    root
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
        .h(44.0)
        .radius(13.0)
        .fill(tg_blue())
        .hover(Color::srgb_u8(0x36, 0xB4, 0xF5))
        .press_scale(0.98)
        .motion(motion::SNAPPY)
        .center()
        .child(
            text(label)
                .font(rune::TextStyle::new(14.0, 600.0))
                .color(Color::WHITE),
        )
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
    if !s.auth.phone_mode {
        let phone_card = row()
            .key("auth-choose-phone")
            .role("button")
            .label("Войти по номеру телефона")
            .w_full()
            .h(70.0)
            .px(16.0)
            .gap(14.0)
            .radius(16.0)
            .continuous_corners()
            .fill(Color::srgb_u8(0x2D, 0x8C, 0xEB))
            .hover(Color::srgb_u8(0x38, 0x97, 0xF5))
            .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
            .press_scale(0.985)
            .motion(motion::SNAPPY)
            .center_y()
            .on_press(|s: &mut State| {
                s.auth.phone_mode = true;
                s.status_hint.clear();
            })
            .child(
                el().size(42.0, 42.0)
                    .radius(21.0)
                    .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x20))
                    .center()
                    .child(phone_glyph(Color::WHITE)),
            )
            .child(
                col()
                    .grow(1.0)
                    .gap(2.0)
                    .child(
                        text("Войти по номеру телефона")
                            .font(rune::TextStyle::new(15.0, 600.0))
                            .color(Color::WHITE),
                    )
                    .child(
                        text("Вход по номеру и коду подтверждения")
                            .font(rune::TextStyle::new(12.0, 400.0))
                            .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xCC)),
                    ),
            )
            .child(arrow_right_glyph(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xD8)));

        let qr_card = row()
            .key("auth-choose-qr")
            .role("button")
            .label("Войти по QR-коду")
            .w_full()
            .h(70.0)
            .px(16.0)
            .gap(14.0)
            .radius(16.0)
            .continuous_corners()
            .fill(Color::srgb_u8(0x1A, 0x1E, 0x26))
            .hover(Color::srgb_u8(0x22, 0x27, 0x31))
            .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
            .press_scale(0.985)
            .motion(motion::SNAPPY)
            .center_y()
            .on_press(|s: &mut State| {
                if let Some(td) = &s.td {
                    td.request_qr_code_authentication();
                    s.status_hint = "Запрос QR-кода…".into();
                }
            })
            .child(
                el().size(42.0, 42.0)
                    .radius(21.0)
                    .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0D))
                    .center()
                    .child(qr_glyph(t.text)),
            )
            .child(
                col()
                    .grow(1.0)
                    .gap(2.0)
                    .child(
                        text("Войти по QR-коду")
                            .font(rune::TextStyle::new(15.0, 600.0))
                            .color(t.text),
                    )
                    .child(
                        text("Быстрое сканирование через телефон")
                            .font(rune::TextStyle::new(12.0, 400.0))
                            .color(t.text_secondary),
                    ),
            )
            .child(arrow_right_glyph(t.text_secondary));

        return auth_card(
            s,
            t,
            "RunaGram",
            if s.status_hint.is_empty() {
                "Выберите способ входа в аккаунт Telegram"
            } else {
                &s.status_hint
            },
            col().w_full().gap(12.0).child(phone_card).child(qr_card),
        );
    }

    let (iso, flag_emoji, _) = phone_country(&s.auth.phone.text);
    let phone_field = row()
        .w_full()
        .h(48.0)
        .radius(13.0)
        .fill(Color::srgb_u8(0x1B, 0x1F, 0x2A))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
        .center_y()
        .pl(14.0)
        .gap(10.0)
        .child(country_flag_badge(iso, flag_emoji, t))
        .child(el().w(1.0).h(22.0).fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16)))
        .child(
            text_input(&s.auth.phone, rune::TextStyle::new(16.0, 500.0))
                .selection_style(crate::state::selection_style())
                .key("phone-input")
                .label("Номер телефона")
                .placeholder("+7 999 000 00 00", t.text_secondary)
                .color(t.text)
                .grow(1.0)
                .h(46.0)
                .pr(12.0)
                .py(12.0)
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
        "Номер телефона",
        "Введите номер в международном формате",
        col()
            .w_full()
            .gap(12.0)
            .child(phone_field)
            .child(primary_button("phone-submit", "Продолжить", |s: &mut State| {
                if let Some(td) = &s.td {
                    td.set_phone_number(&normalize_phone(&s.auth.phone.text));
                }
            }))
            .child(
                row().w_full().center().child(
                    el().key("phone-back-menu")
                        .role("button")
                        .label("Войти по QR-коду")
                        .px(10.0)
                        .h(26.0)
                        .radius(13.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                        .center()
                        .child(
                            text("Войти по QR-коду")
                                .font(type_::LABEL)
                                .color(tg_blue()),
                        )
                        .on_press(|s: &mut State| {
                            s.auth.phone_mode = false;
                            s.status_hint.clear();
                        }),
                ),
            ),
    )
}

pub fn auth_code(s: &State, t: Theme) -> El {
    let code_len = s.auth.code_length.clamp(4, 8);
    let digits: Vec<char> = s
        .auth
        .code
        .text
        .chars()
        .filter(|c| c.is_ascii_digit())
        .take(code_len)
        .collect();
    let feedback = s.auth.code_feedback;
    let shake_x = if feedback == 2
        && let Some(err_at) = s.auth.code_error_at
    {
        let ms = err_at.elapsed().as_secs_f32() * 1000.0;
        if ms < 450.0 {
            let decay = 1.0 - (ms / 450.0);
            (ms * 0.065).sin() * 10.0 * decay
        } else {
            0.0
        }
    } else {
        0.0
    };

    let (box_w, box_gap) = match code_len {
        0..=5 => (52.0, 10.0),
        6 => (48.0, 8.0),
        _ => (40.0, 6.0),
    };
    let mut boxes = row().w_full().center().gap(box_gap).offset(shake_x, 0.0);
    for (i, digit_at) in s.auth.code_digit_at.iter().enumerate().take(code_len) {
        let ch = digits.get(i).copied();
        let is_active = i == digits.len() && feedback == 0;
        let is_lit_green = if feedback == 1 {
            if let Some(ok_at) = s.auth.code_success_at {
                ok_at.elapsed().as_millis() >= (i as u128) * 80
            } else {
                true
            }
        } else {
            false
        };
        let (bg, border_color, glow) = match feedback {
            1 if is_lit_green => (
                Color::srgba_u8(0x34, 0xC7, 0x59, 0x18),
                Color::srgb_u8(0x34, 0xC7, 0x59),
                Some(Color::srgba_u8(0x34, 0xC7, 0x59, 0x70)),
            ),
            2 => (
                Color::srgba_u8(0xFF, 0x45, 0x3A, 0x18),
                Color::srgb_u8(0xFF, 0x45, 0x3A),
                Some(Color::srgba_u8(0xFF, 0x45, 0x3A, 0x70)),
            ),
            _ if is_active => (
                Color::srgba_u8(0x2A, 0xAB, 0xEE, 0x10),
                tg_blue(),
                None,
            ),
            _ if ch.is_some() => (
                Color::srgba_u8(0x22, 0x26, 0x31, 0xF5),
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x24),
                None,
            ),
            _ => (t.card, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12), None),
        };
        let mut cell = el()
            .key(format!("otp-box-{i}"))
            .size(box_w, 58.0)
            .radius(13.0)
            .fill(bg)
            .border(
                if is_active || is_lit_green || feedback == 2 {
                    2.0
                } else {
                    1.0
                },
                border_color,
            );
        if let Some(g) = glow {
            cell = cell.shadow(0.0, 16.0, g);
        }
        // Keep clip_rounded on an inner layer so the outer border glow is never clipped away.
        let inner = el()
            .size(box_w, 58.0)
            .radius(13.0)
            .clip_rounded(13.0)
            .center()
            .child(if let Some(d) = ch {
                let p = digit_at
                    .map(|ts| (ts.elapsed().as_secs_f32() / 0.22).clamp(0.0, 1.0))
                    .unwrap_or(1.0);
                let ease = 1.0 - (1.0 - p).powi(3);
                let slide_y = (1.0 - ease) * 30.0;
                text(d.to_string())
                    .key(format!("otp-digit-{i}-{d}"))
                    .font(rune::TextStyle::new(23.0, 700.0))
                    .color(match feedback {
                        1 if is_lit_green => Color::srgb_u8(0x4C, 0xD9, 0x64),
                        2 => Color::srgb_u8(0xFF, 0x69, 0x60),
                        _ => t.text,
                    })
                    .offset(0.0, slide_y)
                    .opacity(ease)
            } else {
                el().size(0.0, 0.0)
            });
        boxes = boxes.child(cell.child(inner));
    }

    // Transparent native input positioned directly over the 5 digit boxes so clicking any box
    // focuses it and typing, paste, and backspace work seamlessly.
    let otp_layer = el()
        .w_full()
        .h(62.0)
        .child(boxes)
        .child(
            text_input(&s.auth.code, rune::TextStyle::new(20.0, 500.0))
                .selection_style(crate::state::selection_style())
                .key("code-input")
                .label("Код подтверждения")
                .color(Color::TRANSPARENT)
                .absolute(0.0, 0.0)
                .w_full()
                .h(62.0)
                .px(12.0)
                .py(18.0)
                .on_edit(|s: &mut State| &mut s.auth.code)
                .on_submit(|s: &mut State, _| {
                    let clean: String = s
                        .auth
                        .code
                        .text
                        .chars()
                        .filter(|c| c.is_ascii_digit())
                        .collect();
                    if !clean.is_empty()
                        && clean != s.auth.code_last_submitted
                        && s.auth.code_feedback != 1
                        && let Some(td) = &s.td
                    {
                        s.auth.code_last_submitted = clean.clone();
                        td.check_code(&clean);
                    }
                }),
        );

    auth_card(
        s,
        t,
        "Код подтверждения",
        "Введите код подтверждения из Telegram",
        col()
            .w_full()
            .gap(14.0)
            .child(otp_layer)
            .child(primary_button("code-submit", "Подтвердить", |s: &mut State| {
                let clean: String = s
                    .auth
                    .code
                    .text
                    .chars()
                    .filter(|c| c.is_ascii_digit())
                    .collect();
                if !clean.is_empty()
                    && clean != s.auth.code_last_submitted
                    && s.auth.code_feedback != 1
                    && let Some(td) = &s.td
                {
                    s.auth.code_last_submitted = clean.clone();
                    td.check_code(&clean);
                }
            })),
    )
}

pub fn auth_password(s: &State, t: Theme) -> El {
    auth_card(
        s,
        t,
        "Облачный пароль",
        "Введите пароль двухфакторной аутентификации",
        col()
            .w_full()
            .gap(10.0)
            .child(
                row().w_full().center().child(
                    el().px(10.0)
                        .h(24.0)
                        .radius(12.0)
                        .fill(Color::srgba_u8(0x34, 0xC7, 0x59, 0x1E))
                        .center()
                        .child(
                            text("✓ Код подтверждён")
                                .font(rune::TextStyle::new(11.5, 600.0))
                                .color(Color::srgb_u8(0x4C, 0xD9, 0x64)),
                        ),
                ),
            )
            .child(
                text_input(&s.auth.password, type_::BODY)
                    .selection_style(crate::state::selection_style())
                    .key("password-input")
                    .label("Облачный пароль")
                    .placeholder("Пароль 2FA", t.text_secondary)
                    .color(t.text)
                    .w_full()
                    .h(44.0)
                    .px(12.0)
                    .py(11.0)
                    .radius(12.0)
                    .fill(t.card)
                    .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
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
