use crate::proxy::ProxyType;
use crate::state::{SettingsTab, State, tg_blue};
use crate::tdlib::NotifScope;
use rune::tok::{self, Theme, motion};
use rune::{
    Color, El, LineCap, ScrollSpec, Shape, SurfaceFit, TextEdit, TextStyle, Transition, col, el,
    row, text, text_input,
};

const WINDOW_W: f32 = 880.0;
const WINDOW_H: f32 = 600.0;

const TITLE_20: TextStyle = TextStyle::new(20.0, 700.0);
const H2_15: TextStyle = TextStyle::new(15.0, 600.0);
const LABEL_14: TextStyle = TextStyle::new(14.0, 500.0);
const BODY_13: TextStyle = TextStyle::new(13.0, 400.0);
const SMALL_12: TextStyle = TextStyle::new(12.0, 400.0);
const GROUP_12: TextStyle = TextStyle::new(12.0, 600.0);

fn window_bg() -> Color {
    Color::srgb_u8(0x11, 0x12, 0x17)
}

fn sidebar_bg() -> Color {
    Color::srgb_u8(0x15, 0x16, 0x1C)
}

fn card_bg() -> Color {
    Color::srgb_u8(0x18, 0x19, 0x21)
}

fn input_bg() -> Color {
    Color::srgb_u8(0x0F, 0x10, 0x15)
}

fn hairline() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0F)
}

fn hover_bg() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07)
}

fn press_bg() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10)
}

/// Desktop workspace-style settings window: matte dark surfaces, left navigation
/// with grouped items, right pane with a page header and cards.
pub fn settings_modal(s: &State) -> El {
    let t = tok::theme(true);
    el().key("settings-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x8C))
        .transition(Transition::opacity())
        .motion(motion::SNAPPY)
        .center()
        .on_press(|s: &mut State| s.close_settings())
        .child(
            col()
                .key("settings-window")
                .w(WINDOW_W)
                .h(WINDOW_H)
                .radius(24.0)
                .fill(window_bg())
                .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
                .shadow(20.0, 50.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x66))
                .transition(Transition::scale(0.98).combined(Transition::opacity()))
                .motion(motion::SNAPPY)
                .on_press(|_: &mut State| {})
                .child(
                    row()
                        .w_full()
                        .h_full()
                        .radius(23.0)
                        .clip_rounded(23.0)
                        .child(sidebar(s, t))
                        .child(el().w(1.0).h_full().fill(hairline()))
                        .child(content_pane(s, t)),
                ),
        )
}

fn sidebar(s: &State, t: Theme) -> El {
    col()
        .w(232.0)
        .h_full()
        .fill(sidebar_bg())
        .padding(12.0)
        .gap(4.0)
        .child(
            row()
                .w_full()
                .px(8.0)
                .pt(4.0)
                .pb(12.0)
                .gap(10.0)
                .center_y()
                .child(
                    el().size(30.0, 30.0)
                        .radius(10.0)
                        .fill(tg_blue())
                        .center()
                        .child(
                            text("R")
                                .font(TextStyle::new(15.0, 700.0))
                                .color(Color::WHITE),
                        ),
                )
                .child(
                    col()
                        .gap(1.0)
                        .child(text("RunaGram").font(H2_15).color(t.text))
                        .child(text("Настройки").font(SMALL_12).color(t.text_secondary)),
                ),
        )
        .child(group_label("Профиль", t))
        .child(nav_item(s, SettingsTab::Account, person_icon, t))
        .child(nav_item(s, SettingsTab::Appearance, sliders_icon, t))
        .child(el().h(8.0))
        .child(group_label("Приложение", t))
        .child(nav_item(s, SettingsTab::Notifications, bell_icon, t))
        .child(nav_item(s, SettingsTab::Proxy, globe_icon, t))
        .child(nav_item(s, SettingsTab::About, info_icon, t))
        .child(el().grow(1.0))
        .child(proxy_badge(s, t))
}

fn group_label(label: &str, t: Theme) -> El {
    text(label)
        .font(TextStyle::new(11.0, 600.0))
        .color(t.text_secondary)
        .px(10.0)
        .pt(6.0)
        .pb(4.0)
}

fn nav_item(
    s: &State,
    tab: SettingsTab,
    icon: fn(Color) -> El,
    t: Theme,
) -> El {
    let active = s.settings.tab == tab;
    row()
        .key(format!("settings-nav-{}", tab.key()))
        .role("button")
        .label(tab.label())
        .w_full()
        .h(38.0)
        .px(10.0)
        .gap(9.0)
        .radius(12.0)
        .center_y()
        .fill(if active {
            tg_blue().alpha(0.16)
        } else {
            Color::TRANSPARENT
        })
        .hover(if active {
            tg_blue().alpha(0.22)
        } else {
            hover_bg()
        })
        .motion(motion::SNAPPY)
        .on_press(move |s: &mut State| s.select_settings_tab(tab))
        .child(icon(if active { tg_blue() } else { t.text_secondary }))
        .child(
            text(tab.label())
                .font(TextStyle::new(13.0, if active { 600.0 } else { 500.0 }))
                .color(if active { t.text } else { t.text_secondary }),
        )
}

fn proxy_badge(s: &State, t: Theme) -> El {
    let (dot, label) = match (&s.proxy.loaded, &s.proxy.active) {
        (true, Some(_)) => (Color::srgb_u8(0x34, 0xC7, 0x59), "Прокси активен"),
        (true, None) => (t.text_secondary, "Прямое подключение"),
        (false, _) => (t.text_secondary, "Прокси не задан"),
    };
    col()
        .w_full()
        .gap(6.0)
        .child(
            row()
                .w_full()
                .h(34.0)
                .px(10.0)
                .gap(8.0)
                .radius(11.0)
                .fill(card_bg())
                .center_y()
                .child(el().size(7.0, 7.0).radius(4.0).fill(dot))
                .child(text(label).font(SMALL_12).color(t.text_secondary)),
        )
        .child(
            text("Версия 0.1.0")
                .font(TextStyle::new(11.0, 400.0))
                .color(t.text_secondary)
                .px(10.0),
        )
}

fn close_btn() -> El {
    el().key("settings-close")
        .role("button")
        .label("Закрыть настройки")
        .size(32.0, 32.0)
        .radius(16.0)
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
        .press_scale(0.94)
        .motion(motion::SNAPPY)
        .center()
        .child(close_icon(t_text_secondary()))
        .on_press(|s: &mut State| s.close_settings())
}

fn t_text_secondary() -> Color {
    Color::srgb_u8(0x9A, 0xA0, 0xAE)
}

fn content_pane(s: &State, t: Theme) -> El {
    let tab = s.settings.tab;
    col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h_full()
        .fill(window_bg())
        .child(
            row()
                .w_full()
                .h(74.0)
                .px(28.0)
                .center_y()
                .justify_between()
                .child(
                    col()
                        .gap(4.0)
                        .child(text(tab.label()).font(TITLE_20).color(t.text))
                        .child(text(tab.subtitle()).font(BODY_13).color(t.text_secondary)),
                )
                .child(close_btn()),
        )
        .child(el().w_full().h(1.0).fill(hairline()))
        .child(
            col().w_full().grow(1.0).shrink().min_h(0.0).child(
                col()
                    .key(format!("settings-page-{}", tab.key()))
                    .w_full()
                    .h_full()
                    .scroll(ScrollSpec::default())
                    .px(28.0)
                    .pt(20.0)
                    .pb(24.0)
                    .gap(18.0)
                    .transition(Transition::opacity().combined(Transition::offset(0.0, 8.0)))
                    .motion(motion::SNAPPY)
                    .child(page(s, tab, t)),
            ),
        )
}

fn page(s: &State, tab: SettingsTab, t: Theme) -> El {
    match tab {
        SettingsTab::Account => account_page(s, t),
        SettingsTab::Appearance => appearance_page(s, t),
        SettingsTab::Notifications => notifications_page(s, t),
        SettingsTab::Proxy => proxy_page(s, t),
        SettingsTab::About => about_page(t),
    }
}

fn form_card(children: Vec<El>) -> El {
    let mut card = col()
        .w_full()
        .gap(14.0)
        .padding(18.0)
        .radius(16.0)
        .fill(card_bg())
        .border(1.0, hairline());
    for c in children {
        card = card.child(c);
    }
    card
}

fn list_card(rows: Vec<El>) -> El {
    let mut card = col()
        .w_full()
        .radius(16.0)
        .fill(card_bg())
        .border(1.0, hairline())
        .clip_rounded(16.0);
    for (i, r) in rows.into_iter().enumerate() {
        if i > 0 {
            card = card.child(el().w_full().h(1.0).ml(16.0).mr(16.0).fill(hairline()));
        }
        card = card.child(r);
    }
    card
}

fn section(title: &str, card: El, t: Theme) -> El {
    col()
        .w_full()
        .gap(8.0)
        .child(text(title).font(GROUP_12).color(t.text_secondary).ml(2.0))
        .child(card)
}

fn primary_btn(key: &'static str, label: &'static str, action: fn(&mut State)) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .px(20.0)
        .h(40.0)
        .radius(12.0)
        .fill(tg_blue())
        .hover(tg_blue().alpha(0.88))
        .press_scale(0.97)
        .motion(motion::SNAPPY)
        .center()
        .child(text(label).font(LABEL_14).color(Color::WHITE))
        .on_press(action)
}

fn secondary_btn(key: &'static str, label: &'static str, action: fn(&mut State)) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .px(16.0)
        .h(40.0)
        .radius(12.0)
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
        .border(1.0, hairline())
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
        .press_scale(0.97)
        .motion(motion::SNAPPY)
        .center()
        .child(text(label).font(LABEL_14).color(t_text_secondary()))
        .on_press(action)
}

fn field(
    key: &'static str,
    label: &'static str,
    placeholder: &'static str,
    edit: &TextEdit,
    t: Theme,
    on_edit: fn(&mut State) -> &mut TextEdit,
) -> El {
    col()
        .w_full()
        .gap(6.0)
        .child(text(label).font(SMALL_12).color(t.text_secondary))
        .child(
            text_input(edit, TextStyle::new(14.0, 400.0))
                .key(key)
                .label(label)
                .placeholder(placeholder, t.text_secondary)
                .color(t.text)
                .w_full()
                .h(42.0)
                .px(12.0)
                .py(10.0)
                .radius(12.0)
                .fill(input_bg())
                .border(1.0, hairline())
                .on_edit(on_edit),
        )
}

fn switch_row<F: Fn(&mut State) + 'static>(
    key: &'static str,
    label: &str,
    hint: &str,
    on: bool,
    flip: F,
    t: Theme,
) -> El {
    row()
        .key(key)
        .role("switch")
        .label(label)
        .checked(on)
        .w_full()
        .h(58.0)
        .px(16.0)
        .center_y()
        .hover(hover_bg())
        .press(press_bg())
        .motion(motion::SNAPPY)
        .on_press(flip)
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .gap(2.0)
                .child(text(label).font(LABEL_14).color(t.text))
                .child(text(hint).font(SMALL_12).color(t.text_secondary)),
        )
        .child(toggle_switch(on))
}

fn toggle_switch(on: bool) -> El {
    let (w, h, k) = (38.0, 22.0, 18.0);
    let inset = (h - k) / 2.0;
    el().size(w, h)
        .radius(h / 2.0)
        .fill(if on {
            tg_blue()
        } else {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1C)
        })
        .motion(motion::SNAPPY)
        .child(
            el().size(k, k)
                .radius(k / 2.0)
                .absolute(if on { w - k - inset } else { inset }, inset)
                .fill(Color::WHITE)
                .shadow(1.0, 2.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x40)),
        )
}

fn account_page(s: &State, t: Theme) -> El {
    let Some(me) = &s.settings.me else {
        return form_card(vec![text("Загрузка данных аккаунта…")
            .font(BODY_13)
            .color(t.text_secondary)]);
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
        el().size(52.0, 52.0)
            .radius(26.0)
            .clip_rounded(26.0)
            .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
    } else {
        el().size(52.0, 52.0)
            .radius(26.0)
            .fill(tg_blue())
            .center()
            .child(
                text(initial)
                    .font(TextStyle::new(19.0, 700.0))
                    .color(Color::WHITE),
            )
    };
    let mut meta = col().gap(3.0).grow(1.0).shrink();
    meta = meta.child(
        text(if full_name.is_empty() {
            "Без имени".into()
        } else {
            full_name
        })
        .font(H2_15)
        .color(t.text),
    );
    let mut lines: Vec<String> = Vec::new();
    if !me.username.is_empty() {
        lines.push(format!("@{}", me.username));
    }
    if !me.phone.is_empty() {
        lines.push(me.phone.clone());
    }
    lines.push(format!("ID {}", me.id));
    meta = meta.child(text(lines.join("  ·  ")).font(BODY_13).color(t.text_secondary));
    let summary = form_card(vec![row().w_full().gap(14.0).center_y().child(avatar).child(meta)]);

    let name_row = row()
        .w_full()
        .gap(12.0)
        .child(
            col().grow(1.0).shrink().min_w(0.0).child(field(
                "settings-first-name",
                "Имя",
                "Ваше имя",
                &s.settings.first_input,
                t,
                |s: &mut State| &mut s.settings.first_input,
            )),
        )
        .child(
            col().grow(1.0).shrink().min_w(0.0).child(field(
                "settings-last-name",
                "Фамилия",
                "Ваша фамилия",
                &s.settings.last_input,
                t,
                |s: &mut State| &mut s.settings.last_input,
            )),
        );
    let username_field = field(
        "settings-username",
        "@username",
        "username",
        &s.settings.username_input,
        t,
        |s: &mut State| &mut s.settings.username_input,
    );
    let bio_field = field(
        "settings-bio",
        "О себе",
        "Немного о себе",
        &s.settings.bio_input,
        t,
        |s: &mut State| &mut s.settings.bio_input,
    );
    let footer = row()
        .w_full()
        .center_y()
        .justify_between()
        .child(
            text(s.settings.status.clone())
                .font(BODY_13)
                .color(tg_blue()),
        )
        .child(primary_btn(
            "settings-account-save",
            "Сохранить",
            |s: &mut State| s.save_account(),
        ));

    col()
        .w_full()
        .gap(18.0)
        .child(summary)
        .child(section(
            "Основные данные",
            form_card(vec![name_row, username_field, bio_field]),
            t,
        ))
        .child(footer)
}

fn appearance_page(s: &State, t: Theme) -> El {
    col()
        .w_full()
        .gap(18.0)
        .child(section(
            "Список чатов",
            list_card(vec![
                switch_row(
                    "pref-chat-time",
                    "Время последнего сообщения",
                    "Показывать время в правой части строки чата",
                    s.prefs.show_chat_time,
                    |s: &mut State| s.toggle_show_chat_time(),
                    t,
                ),
                switch_row(
                    "pref-read-ticks",
                    "Галочки прочтения",
                    "Показывать ✓ и ✓✓ перед временем отправленных сообщений",
                    s.prefs.show_read_ticks,
                    |s: &mut State| s.toggle_show_read_ticks(),
                    t,
                ),
            ]),
            t,
        ))
        .child(section(
            "Подарки",
            list_card(vec![switch_row(
                "pref-gift-animations",
                "Анимации подарков",
                "Проигрывать Lottie-анимации в профиле и в карточке подарка",
                s.prefs.gift_animations,
                |s: &mut State| s.toggle_gift_animations(),
                t,
            )]),
            t,
        ))
        .child(
            text("Изменения сохраняются автоматически в prefs.json.")
                .font(SMALL_12)
                .color(t.text_secondary),
        )
}

fn notifications_page(s: &State, t: Theme) -> El {
    let mut out = col().w_full().gap(18.0);
    for scope in NotifScope::ALL {
        let card = match s.settings.notifs.get(scope.key()) {
            Some(n) => list_card(vec![
                switch_row(
                    "notif-mute",
                    "Уведомления",
                    "Звук и баннеры для этого типа чатов",
                    !n.muted(),
                    move |s: &mut State| s.toggle_notif_mute(scope),
                    t,
                ),
                switch_row(
                    "notif-preview",
                    "Показывать текст сообщения",
                    "Превью текста в баннере уведомления",
                    n.show_preview,
                    move |s: &mut State| s.toggle_notif_preview(scope),
                    t,
                ),
            ]),
            None => list_card(vec![row()
                .key("notif-loading")
                .w_full()
                .h(52.0)
                .px(16.0)
                .center_y()
                .child(text("Загрузка из Telegram…").font(BODY_13).color(t.text_secondary))]),
        };
        out = out.child(section(scope.label(), card, t));
    }
    out.child(
        text("Настройки синхронизируются с Telegram и действуют на всех устройствах.")
            .font(SMALL_12)
            .color(t.text_secondary),
    )
}

fn proxy_page(s: &State, t: Theme) -> El {
    let (dot_color, status_title, status_hint) = if s.proxy.loaded {
        match &s.proxy.active {
            Some(name) => (
                Color::srgb_u8(0x34, 0xC7, 0x59),
                "Прокси подключён".to_string(),
                name.clone(),
            ),
            None => (
                t.text_secondary,
                "Прямое соединение".to_string(),
                "Прокси не активен".to_string(),
            ),
        }
    } else {
        (
            t.text_secondary,
            "Проверка статуса…".to_string(),
            "Запрашиваем список прокси у Telegram".to_string(),
        )
    };
    let status_card = form_card(vec![row()
        .w_full()
        .gap(12.0)
        .center_y()
        .child(el().size(10.0, 10.0).radius(5.0).fill(dot_color))
        .child(
            col()
                .gap(2.0)
                .grow(1.0)
                .child(text(status_title).font(LABEL_14).color(t.text))
                .child(text(status_hint).font(SMALL_12).color(t.text_secondary)),
        )]);

    let server_row = row()
        .w_full()
        .gap(12.0)
        .child(
            col().grow(1.0).shrink().min_w(0.0).child(field(
                "proxy-server",
                "Сервер",
                "127.0.0.1",
                &s.proxy.server,
                t,
                |s: &mut State| &mut s.proxy.server,
            )),
        )
        .child(
            col().w(120.0).child(field(
                "proxy-port",
                "Порт",
                "1080",
                &s.proxy.port,
                t,
                |s: &mut State| &mut s.proxy.port,
            )),
        );
    let creds = if s.proxy.proxy_type == ProxyType::Mtproto {
        field(
            "proxy-secret",
            "Secret",
            "dd...",
            &s.proxy.secret,
            t,
            |s: &mut State| &mut s.proxy.secret,
        )
    } else {
        row()
            .w_full()
            .gap(12.0)
            .child(
                col().grow(1.0).shrink().min_w(0.0).child(field(
                    "proxy-user",
                    "Логин",
                    "Опционально",
                    &s.proxy.user,
                    t,
                    |s: &mut State| &mut s.proxy.user,
                )),
            )
            .child(
                col().grow(1.0).shrink().min_w(0.0).child(field(
                    "proxy-pass",
                    "Пароль",
                    "Опционально",
                    &s.proxy.pass,
                    t,
                    |s: &mut State| &mut s.proxy.pass,
                )),
            )
    };
    let footer = row()
        .w_full()
        .center_y()
        .justify_between()
        .child(
            text(s.proxy.status.clone())
                .font(BODY_13)
                .color(tg_blue()),
        )
        .child(
            row()
                .gap(8.0)
                .child(secondary_btn("proxy-disable", "Отключить", |s: &mut State| {
                    s.disable_proxy()
                }))
                .child(primary_btn("proxy-save", "Сохранить", |s: &mut State| {
                    s.save_and_apply_proxy()
                })),
        );

    col()
        .w_full()
        .gap(18.0)
        .child(status_card)
        .child(section(
            "Параметры подключения",
            form_card(vec![
                segmented_proxy(s.proxy.proxy_type),
                server_row,
                creds,
            ]),
            t,
        ))
        .child(footer)
}

fn segmented_proxy(active: ProxyType) -> El {
    let mut seg = row()
        .w_full()
        .h(40.0)
        .padding(4.0)
        .gap(4.0)
        .radius(13.0)
        .fill(input_bg())
        .border(1.0, hairline());
    for kind in [ProxyType::Socks5, ProxyType::Http, ProxyType::Mtproto] {
        let selected = active == kind;
        seg = seg.child(
            el()
                .key(format!("proxy-type-{}", kind.label()))
                .role("button")
                .label(kind.label())
                .grow(1.0)
                .h(32.0)
                .radius(10.0)
                .fill(if selected {
                    tg_blue().alpha(0.9)
                } else {
                    Color::TRANSPARENT
                })
                .hover(if selected {
                    tg_blue().alpha(0.9)
                } else {
                    hover_bg()
                })
                .motion(motion::SNAPPY)
                .center()
                .child(
                    text(kind.label())
                        .font(TextStyle::new(12.0, 600.0))
                        .color(if selected { Color::WHITE } else { t_text_secondary() }),
                )
                .on_press(move |s: &mut State| s.proxy.proxy_type = kind),
        );
    }
    seg
}

fn about_page(t: Theme) -> El {
    let app_card = form_card(vec![row()
        .w_full()
        .gap(14.0)
        .center_y()
        .child(
            el().size(48.0, 48.0)
                .radius(12.0)
                .fill(tg_blue())
                .center()
                .child(
                    text("R")
                        .font(TextStyle::new(22.0, 700.0))
                        .color(Color::WHITE),
                ),
        )
        .child(
            col()
                .gap(3.0)
                .grow(1.0)
                .child(text("RunaGram").font(H2_15).color(t.text))
                .child(
                    text("Нативный Telegram-клиент на Rust, Rune и TDLib")
                        .font(BODY_13)
                        .color(t.text_secondary),
                ),
        )
        .child(
            el()
                .px(10.0)
                .h(24.0)
                .radius(12.0)
                .fill(tg_blue().alpha(0.16))
                .center()
                .child(text("v0.1.0").font(GROUP_12).color(tg_blue())),
        )]);
    col()
        .w_full()
        .gap(18.0)
        .child(app_card)
        .child(section(
            "Сведения о сборке",
            list_card(vec![
                info_row("Версия", "0.1.0", t),
                info_row("UI-фреймворк", "Rune (Rust, GPU)", t),
                info_row("Telegram API", "TDLib 1.8.72", t),
            ]),
            t,
        ))
        .child(section(
            "Клавиши",
            list_card(vec![info_row("Esc — закрыть настройки", "Esc", t)]),
            t,
        ))
}

fn info_row(label: &str, value: &str, t: Theme) -> El {
    row()
        .w_full()
        .h(44.0)
        .px(16.0)
        .center_y()
        .child(text(label).font(BODY_13).color(t.text))
        .child(el().grow(1.0))
        .child(text(value).font(BODY_13).color(t.text_secondary))
}

fn close_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg("M5.0 5.0 L15.0 15.0", 1.7, LineCap::Round, color)
        .stroke_svg("M15.0 5.0 L5.0 15.0", 1.7, LineCap::Round, color);
    el().size(16.0, 16.0).shape(s)
}

fn person_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M10.0 3.8 A2.9 2.9 0 1 0 10.0 9.6 A2.9 2.9 0 1 0 10.0 3.8",
            1.5,
            LineCap::Round,
            color,
        )
        .stroke_svg(
            "M4.4 16.2 C4.4 12.8 6.9 11.0 10.0 11.0 C13.1 11.0 15.6 12.8 15.6 16.2",
            1.5,
            LineCap::Round,
            color,
        );
    el().size(18.0, 18.0).shape(s)
}

fn sliders_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg("M4.0 6.0 L16.0 6.0", 1.5, LineCap::Round, color)
        .stroke_svg("M4.0 14.0 L16.0 14.0", 1.5, LineCap::Round, color)
        .stroke_svg("M8.0 3.8 L8.0 8.2", 2.2, LineCap::Round, color)
        .stroke_svg("M12.5 11.8 L12.5 16.2", 2.2, LineCap::Round, color);
    el().size(18.0, 18.0).shape(s)
}

fn bell_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M10.0 3.2 C7.2 3.2 5.4 5.2 5.4 8.0 L5.4 11.4 L4.2 13.8 L15.8 13.8 L14.6 11.4 L14.6 8.0 C14.6 5.2 12.8 3.2 10.0 3.2 Z",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg(
            "M8.4 16.2 C8.8 17.0 9.4 17.4 10.0 17.4 C10.6 17.4 11.2 17.0 11.6 16.2",
            1.4,
            LineCap::Round,
            color,
        );
    el().size(18.0, 18.0).shape(s)
}

fn globe_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M10.0 2.8 A7.2 7.2 0 1 0 10.0 17.2 A7.2 7.2 0 1 0 10.0 2.8",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M2.8 10.0 L17.2 10.0", 1.4, LineCap::Round, color)
        .stroke_svg(
            "M10.0 2.8 C6.8 6.0 6.8 14.0 10.0 17.2 C13.2 14.0 13.2 6.0 10.0 2.8",
            1.4,
            LineCap::Round,
            color,
        );
    el().size(18.0, 18.0).shape(s)
}

fn info_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M10.0 2.8 A7.2 7.2 0 1 0 10.0 17.2 A7.2 7.2 0 1 0 10.0 2.8",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M10.0 9.0 L10.0 13.8", 1.5, LineCap::Round, color)
        .stroke_svg("M10.0 6.2 L10.0 6.4", 1.8, LineCap::Round, color);
    el().size(18.0, 18.0).shape(s)
}
