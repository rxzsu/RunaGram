use crate::state::{SettingsTab, State, tg_blue};
use rune::tok::{Theme, motion, radius, type_};
use rune::{Color, El, col, el, row, text, text_input};

pub fn auth_card(s: &State, t: Theme, title: &str, subtitle: &str, body: El) -> El {
    let badge = el()
        .size(56.0, 56.0)
        .radius(28.0)
        .fill(tg_blue())
        .center()
        .child(text("R").font(type_::TITLE).color(Color::WHITE));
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
        )
        .child(body)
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
            row().w_full().center().child(
                el().key("auth-cancel-add")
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

pub fn auth_phone(s: &State, t: Theme) -> El {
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
            .child(
                text_input(&s.auth.phone, type_::BODY)
                    .key("phone-input")
                    .label("Номер телефона")
                    .placeholder("+7 999 000 00 00", t.text_secondary)
                    .color(t.text)
                    .w_full()
                    .h(42.0)
                    .px(12.0)
                    .py(11.0)
                    .radius(radius::SM)
                    .fill(t.card)
                    .on_edit(|s: &mut State| &mut s.auth.phone)
                    .on_submit(|s: &mut State, _| {
                        if let Some(td) = &s.td {
                            td.set_phone_number(&s.auth.phone.text);
                        }
                    }),
            )
            .child(primary_button("phone-submit", "Продолжить", |s: &mut State| {
                if let Some(td) = &s.td {
                    td.set_phone_number(&s.auth.phone.text);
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
