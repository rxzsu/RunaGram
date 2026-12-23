use crate::proxy::ProxyType;
use crate::state::{SettingsTab, State, tg_blue};
use rune::tok::{self, Theme, motion, radius, type_};
use rune::{
    Color, El, ScrollSpec, SurfaceFit, TextEdit, Transition, col, el, row, text, text_input,
};

pub fn settings_modal(s: &State) -> El {
    let t = tok::theme(true);
    let card = col()
        .key("settings-card")
        .w(720.0)
        .h(540.0)
        .radius(18.0)
        .fill(Color::srgb_u8(0x16, 0x18, 0x1E))
        .transition(Transition::scale(0.96).combined(Transition::opacity()))
        .motion(motion::SNAPPY)
        .on_press(|_: &mut State| {})
        .child(
            row()
                .w_full()
                .h(58.0)
                .px(22.0)
                .center_y()
                .justify_between()
                .child(text("Настройки").font(type_::TITLE).color(t.text))
                .child(
                    el().key("settings-close")
                        .role("button")
                        .label("Закрыть настройки")
                        .size(30.0, 30.0)
                        .radius(15.0)
                        .fill(t.card)
                        .hover(t.control_off)
                        .press_scale(0.92)
                        .motion(motion::SNAPPY)
                        .center()
                        .child(text("×").font(type_::TITLE).color(t.text_secondary))
                        .on_press(|s: &mut State| s.close_settings()),
                ),
        )
        .child(
            row()
                .w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .child(nav(s, t))
                .child(el().w(1.0).h_full().fill(t.separator))
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .min_w(0.0)
                        .h_full()
                        .padding(22.0)
                        .gap(14.0)
                        .scroll(ScrollSpec::default())
                        .child(match s.settings.tab {
                            SettingsTab::Account => account_tab(s, t),
                            SettingsTab::Proxy => proxy_tab(s, t),
                            SettingsTab::About => about_tab(t),
                        }),
                ),
        );

    el().key("settings-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0xAA))
        .transition(Transition::opacity())
        .motion(motion::SNAPPY)
        .center()
        .on_press(|s: &mut State| s.close_settings())
        .child(card)
}

fn nav(s: &State, t: Theme) -> El {
    let mut items = col().w(190.0).h_full().padding(12.0).gap(4.0);
    for tab in [SettingsTab::Account, SettingsTab::Proxy, SettingsTab::About] {
        let selected = s.settings.tab == tab;
        items = items.child(
            row()
                .key(format!("settings-tab-{}", tab.label()))
                .role("button")
                .label(tab.label())
                .w_full()
                .h(38.0)
                .px(12.0)
                .radius(10.0)
                .fill(if selected {
                    tg_blue().alpha(0.22)
                } else {
                    Color::TRANSPARENT
                })
                .hover(if selected {
                    tg_blue().alpha(0.28)
                } else {
                    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A)
                })
                .press_scale(0.98)
                .motion(motion::SNAPPY)
                .center_y()
                .child(
                    text(tab.label())
                        .font(if selected { type_::TITLE } else { type_::BODY })
                        .color(if selected { t.text } else { t.text_secondary }),
                )
                .on_press(move |s: &mut State| s.open_settings(tab)),
        );
    }
    items
}

fn section(t: Theme, title: &str, rows: Vec<El>) -> El {
    let mut card = col().w_full().padding(14.0).gap(10.0).radius(14.0).fill(t.card);
    for r in rows {
        card = card.child(r);
    }
    col()
        .w_full()
        .gap(6.0)
        .child(text(title).font(type_::SECTION).color(t.text_secondary))
        .child(card)
}

fn account_tab(s: &State, t: Theme) -> El {
    let Some(me) = &s.settings.me else {
        return section(
            t,
            "Аккаунт",
            vec![text("Загрузка данных аккаунта…")
                .font(type_::BODY)
                .color(t.text_secondary)],
        );
    };
    let full_name = format!("{} {}", me.first_name, me.last_name)
        .trim()
        .to_string();
    let initial = full_name
        .chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string();
    let avatar = if let Some(path) = &me.photo_path
        && let Some(decoded) = s.media.images.get(path, true)
    {
        el().size(64.0, 64.0)
            .radius(32.0)
            .clip_rounded(32.0)
            .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
    } else {
        el().size(64.0, 64.0)
            .radius(32.0)
            .fill(tg_blue())
            .center()
            .child(text(initial).font(type_::TITLE).color(Color::WHITE))
    };
    let mut info = col().grow(1.0).shrink().gap(3.0).child(
        text(if full_name.is_empty() {
            "Без имени".to_string()
        } else {
            full_name
        })
        .font(type_::TITLE)
        .color(t.text),
    );
    if !me.username.is_empty() {
        info = info.child(
            text(format!("@{}", me.username))
                .font(type_::BODY)
                .color(tg_blue()),
        );
    }
    if !me.phone.is_empty() {
        info = info.child(
            text(format!("{} · ID {}", me.phone, me.id))
                .font(type_::BODY)
                .color(t.text_secondary),
        );
    } else {
        info = info.child(
            text(format!("ID {}", me.id))
                .font(type_::BODY)
                .color(t.text_secondary),
        );
    }
    let header = row().w_full().gap(14.0).center_y().child(avatar).child(info);

    let name_row = row()
        .w_full()
        .gap(8.0)
        .child(
            col().grow(1.0).child(labeled_input(
                "settings-first-name",
                "Имя",
                "Ваше имя",
                &s.settings.first_input,
                t,
                |s: &mut State| &mut s.settings.first_input,
            )),
        )
        .child(
            col().grow(1.0).child(labeled_input(
                "settings-last-name",
                "Фамилия",
                "Ваша фамилия",
                &s.settings.last_input,
                t,
                |s: &mut State| &mut s.settings.last_input,
            )),
        );
    let username_field = labeled_input(
        "settings-username",
        "@username",
        "username",
        &s.settings.username_input,
        t,
        |s: &mut State| &mut s.settings.username_input,
    );
    let bio_field = labeled_input(
        "settings-bio",
        "О себе",
        "Немного о себе",
        &s.settings.bio_input,
        t,
        |s: &mut State| &mut s.settings.bio_input,
    );

    let status_el = if s.settings.status.is_empty() {
        el().size(0.0, 0.0)
    } else {
        text(s.settings.status.clone())
            .font(type_::LABEL)
            .color(tg_blue())
    };
    let actions = row()
        .w_full()
        .center_y()
        .justify_between()
        .child(status_el)
        .child(
            el().key("settings-account-save")
                .role("button")
                .label("Сохранить профиль")
                .px(18.0)
                .h(38.0)
                .radius(radius::SM)
                .fill(tg_blue())
                .press_scale(0.95)
                .motion(motion::SNAPPY)
                .center()
                .child(text("Сохранить").font(type_::LABEL).color(Color::WHITE))
                .on_press(|s: &mut State| s.save_account()),
        );

    col()
        .w_full()
        .gap(14.0)
        .child(
            row()
                .w_full()
                .padding(16.0)
                .gap(14.0)
                .center_y()
                .radius(14.0)
                .fill(t.card)
                .child(header),
        )
        .child(section(t, "Профиль", vec![name_row, username_field, bio_field]))
        .child(actions)
}

fn proxy_tab(s: &State, t: Theme) -> El {
    let type_tabs = row()
        .w_full()
        .gap(6.0)
        .child(type_tab(s.proxy.proxy_type, ProxyType::Socks5, t))
        .child(type_tab(s.proxy.proxy_type, ProxyType::Http, t))
        .child(type_tab(s.proxy.proxy_type, ProxyType::Mtproto, t));

    let server_row = row()
        .w_full()
        .gap(8.0)
        .child(
            col()
                .grow(1.0)
                .gap(4.0)
                .child(text("Сервер").font(type_::LABEL).color(t.text_secondary))
                .child(modal_input(
                    "proxy-server",
                    "Сервер прокси",
                    "127.0.0.1",
                    &s.proxy.server,
                    t,
                    |s: &mut State| &mut s.proxy.server,
                )),
        )
        .child(
            col()
                .w(110.0)
                .gap(4.0)
                .child(text("Порт").font(type_::LABEL).color(t.text_secondary))
                .child(modal_input(
                    "proxy-port",
                    "Порт прокси",
                    "1080",
                    &s.proxy.port,
                    t,
                    |s: &mut State| &mut s.proxy.port,
                )),
        );

    let creds = if s.proxy.proxy_type == ProxyType::Mtproto {
        col()
            .w_full()
            .gap(4.0)
            .child(text("Secret").font(type_::LABEL).color(t.text_secondary))
            .child(modal_input(
                "proxy-secret",
                "MTProto Secret",
                "dd...",
                &s.proxy.secret,
                t,
                |s: &mut State| &mut s.proxy.secret,
            ))
    } else {
        row()
            .w_full()
            .gap(8.0)
            .child(
                col()
                    .grow(1.0)
                    .gap(4.0)
                    .child(text("Логин").font(type_::LABEL).color(t.text_secondary))
                    .child(modal_input(
                        "proxy-user",
                        "Логин прокси",
                        "опционально",
                        &s.proxy.user,
                        t,
                        |s: &mut State| &mut s.proxy.user,
                    )),
            )
            .child(
                col()
                    .grow(1.0)
                    .gap(4.0)
                    .child(text("Пароль").font(type_::LABEL).color(t.text_secondary))
                    .child(modal_input(
                        "proxy-pass",
                        "Пароль прокси",
                        "опционально",
                        &s.proxy.pass,
                        t,
                        |s: &mut State| &mut s.proxy.pass,
                    )),
            )
    };

    let status_el = if s.proxy.status.is_empty() {
        el().size(0.0, 0.0)
    } else {
        text(s.proxy.status.clone())
            .font(type_::LABEL)
            .color(tg_blue())
    };

    let buttons = row()
        .w_full()
        .gap(8.0)
        .justify_end()
        .child(
            el().key("proxy-disable")
                .role("button")
                .label("Отключить прокси")
                .px(16.0)
                .h(38.0)
                .radius(radius::SM)
                .fill(t.card)
                .hover(t.control_off)
                .press_scale(0.95)
                .motion(motion::SNAPPY)
                .center()
                .child(text("Отключить").font(type_::LABEL).color(t.text))
                .on_press(|s: &mut State| s.disable_proxy()),
        )
        .child(
            el().key("proxy-save")
                .role("button")
                .label("Сохранить прокси")
                .px(18.0)
                .h(38.0)
                .radius(radius::SM)
                .fill(tg_blue())
                .press_scale(0.95)
                .motion(motion::SNAPPY)
                .center()
                .child(text("Сохранить").font(type_::LABEL).color(Color::WHITE))
                .on_press(|s: &mut State| s.save_and_apply_proxy()),
        );

    let mut tab = col()
        .w_full()
        .gap(14.0)
        .child(
            text("Прокси-сервер")
                .font(type_::SECTION)
                .color(t.text_secondary),
        )
        .child(type_tabs)
        .child(server_row)
        .child(creds);
    if s.proxy.loaded {
        let (dot_color, label) = match &s.proxy.active {
            Some(name) => (
                Color::srgb_u8(0x34, 0xC7, 0x59),
                format!("Активный прокси: {name}"),
            ),
            None => (t.text_secondary, "Прокси не подключён".to_string()),
        };
        tab = tab.child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(el().size(8.0, 8.0).radius(4.0).fill(dot_color))
                .child(text(label).font(type_::BODY).color(t.text_secondary)),
        );
    }
    tab.child(status_el).child(buttons)
}

fn about_tab(t: Theme) -> El {
    col()
        .w_full()
        .gap(14.0)
        .child(
            text("О приложении")
                .font(type_::SECTION)
                .color(t.text_secondary),
        )
        .child(
            col()
                .w_full()
                .gap(8.0)
                .padding(18.0)
                .radius(14.0)
                .fill(t.card)
                .child(text("RunaGram").font(type_::TITLE).color(t.text))
                .child(
                    text("Нативный Telegram-клиент на Rust, Rune и TDLib.")
                        .font(type_::BODY)
                        .color(t.text_secondary),
                )
                .child(
                    text("Версия 0.1.0")
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                )
                .child(
                    text("UI: Rune · API: TDLib 1.8.72")
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                ),
        )
        .child(
            col()
                .w_full()
                .gap(8.0)
                .padding(18.0)
                .radius(14.0)
                .fill(t.card)
                .child(text("Горячие клавиши").font(type_::LABEL).color(t.text))
                .child(
                    text("Esc — закрыть активное окно или панель")
                        .font(type_::BODY)
                        .color(t.text_secondary),
                ),
        )
}

fn type_tab(active: ProxyType, kind: ProxyType, t: Theme) -> El {
    let selected = active == kind;
    el().key(format!("proxy-type-{}", kind.label()))
        .role("button")
        .label(kind.label())
        .grow(1.0)
        .h(34.0)
        .radius(radius::SM)
        .fill(if selected { tg_blue() } else { t.card })
        .press_scale(0.96)
        .motion(motion::SNAPPY)
        .center()
        .child(
            text(kind.label())
                .font(type_::LABEL)
                .color(if selected { Color::WHITE } else { t.text_secondary }),
        )
        .on_press(move |s: &mut State| s.proxy.proxy_type = kind)
}

fn modal_input(
    key: &'static str,
    label: &'static str,
    placeholder: &'static str,
    edit: &TextEdit,
    t: Theme,
    on_edit: fn(&mut State) -> &mut TextEdit,
) -> El {
    text_input(edit, type_::BODY)
        .key(key)
        .label(label)
        .placeholder(placeholder, t.text_secondary)
        .color(t.text)
        .w_full()
        .h(38.0)
        .px(12.0)
        .py(9.0)
        .radius(radius::SM)
        .fill(Color::srgb_u8(0x10, 0x12, 0x17))
        .on_edit(on_edit)
}

fn labeled_input(
    key: &'static str,
    label: &'static str,
    placeholder: &'static str,
    edit: &TextEdit,
    t: Theme,
    on_edit: fn(&mut State) -> &mut TextEdit,
) -> El {
    col()
        .w_full()
        .gap(4.0)
        .child(text(label).font(type_::LABEL).color(t.text_secondary))
        .child(modal_input(key, label, placeholder, edit, t, on_edit))
}
