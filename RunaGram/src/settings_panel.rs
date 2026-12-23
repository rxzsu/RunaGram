use crate::proxy::ProxyType;
use crate::state::{SettingsTab, State, tg_blue};
use crate::tdlib::NotifScope;
use rune::tok::{self, Theme, motion};
use rune::{
    BackdropBlur, Color, Edge, El, LineCap, ScrollSpec, Shape, SurfaceFit, TextEdit, TextStyle,
    Transition, col, el, row, text, text_input,
};

const SHEET_W: f32 = 440.0;
const SHEET_H: f32 = 600.0;
const SHEET_R: f32 = 30.0;

const TITLE_26: TextStyle = TextStyle::new(26.0, 700.0);
const HEAD_16: TextStyle = TextStyle::new(16.0, 600.0);
const ROW_15: TextStyle = TextStyle::new(15.0, 500.0);
const BODY_15: TextStyle = TextStyle::new(15.0, 400.0);
const SUB_13: TextStyle = TextStyle::new(13.0, 400.0);
const SECTION_12: TextStyle = TextStyle::new(12.0, 600.0);
const FOOT_12: TextStyle = TextStyle::new(12.0, 500.0);
const BUTTON_15: TextStyle = TextStyle::new(15.0, 600.0);

fn hairline() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1A)
}

fn group_fill() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E)
}

fn field_fill() -> Color {
    Color::srgba_u8(0x00, 0x00, 0x00, 0x30)
}

fn row_hover() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C)
}

fn row_press() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16)
}

/// iOS-style frosted settings sheet with a root list and push/back navigation.
pub fn settings_modal(s: &State) -> El {
    let t = tok::theme(true);
    let card = sheet_card(s, t);
    el().key("settings-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x38))
        .transition(Transition::opacity())
        .motion(motion::SNAPPY)
        .center()
        .on_press(|s: &mut State| s.close_settings())
        .child(card)
}

fn sheet_card(s: &State, t: Theme) -> El {
    let page = subpage(s, s.settings.tab, t);
    let header = if s.settings.tab == SettingsTab::Root {
        row()
            .w_full()
            .px(22.0)
            .pt(2.0)
            .pb(8.0)
            .child(text("Настройки").font(TITLE_26).color(t.text))
    } else {
        sub_header(s.settings.tab, t)
    };
    let page_transition = if s.settings.nav_back {
        Transition::push(Edge::Leading)
    } else {
        Transition::push(Edge::Trailing)
    };
    col()
        .key("settings-card")
        .w(SHEET_W)
        .h(SHEET_H)
        .radius(SHEET_R)
        .continuous_corners()
        .backdrop_blur(BackdropBlur::new(30.0).saturate(1.8).contrast(1.06))
        .fill(Color::srgba_u8(0x1A, 0x1C, 0x24, 0xB8))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x2E))
        .shadow(16.0, 40.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x66))
        .transition(
            Transition::offset(0.0, 56.0)
                .combined(Transition::scale(0.97))
                .combined(Transition::opacity()),
        )
        .motion(motion::SNAPPY)
        .on_press(|_: &mut State| {})
        .child(
            row().w_full().pt(8.0).pb(2.0).center().child(
                el().w(36.0)
                    .h(5.0)
                    .radius(2.5)
                    .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x30)),
            ),
        )
        .child(header)
        .child(
            col()
                .w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .clip_rounded(24.0)
                .child(
                    col()
                        .key(format!("settings-page-{}", s.settings.tab.key()))
                        .w_full()
                        .grow(1.0)
                        .shrink()
                        .min_h(0.0)
                        .transition(page_transition)
                        .child(page),
                ),
        )
}

fn sub_header(tab: SettingsTab, t: Theme) -> El {
    row()
        .w_full()
        .h(42.0)
        .px(10.0)
        .center_y()
        .child(back_button())
        .child(
            el().grow(1.0).center().child(
                text(tab.label())
                    .font(HEAD_16)
                    .color(t.text),
            ),
        )
        .child(el().w(78.0))
}

fn back_button() -> El {
    row()
        .key("settings-back")
        .role("button")
        .label("Назад")
        .h(34.0)
        .px(6.0)
        .gap(3.0)
        .center_y()
        .radius(10.0)
        .hover(row_hover())
        .press_scale(0.94)
        .motion(motion::SNAPPY)
        .on_press(|s: &mut State| s.settings_back())
        .child(chevron_left(tg_blue()))
        .child(text("Назад").font(ROW_15).color(tg_blue()))
}

fn subpage(s: &State, tab: SettingsTab, t: Theme) -> El {
    match tab {
        SettingsTab::Root => root_page(t),
        SettingsTab::Account => account_page(s, t),
        SettingsTab::Notifications => notifications_page(s, t),
        SettingsTab::Appearance => appearance_page(s, t),
        SettingsTab::Proxy => proxy_page(s, t),
        SettingsTab::About => about_page(t),
    }
}

fn root_page(t: Theme) -> El {
    let icon_color = Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xD2);
    let rows = vec![
        nav_row(
            "settings-nav-account",
            "Аккаунт",
            person_icon(icon_color),
            SettingsTab::Account,
            t,
        ),
        nav_row(
            "settings-nav-notifications",
            "Уведомления",
            bell_icon(icon_color),
            SettingsTab::Notifications,
            t,
        ),
        nav_row(
            "settings-nav-appearance",
            "Внешний вид",
            sun_icon(icon_color),
            SettingsTab::Appearance,
            t,
        ),
        nav_row(
            "settings-nav-proxy",
            "Прокси",
            globe_icon(icon_color),
            SettingsTab::Proxy,
            t,
        ),
        nav_row(
            "settings-nav-about",
            "О приложении",
            info_icon(icon_color),
            SettingsTab::About,
            t,
        ),
    ];
    col()
        .w_full()
        .h_full()
        .gap(16.0)
        .px(16.0)
        .pb(18.0)
        .child(grouped(rows))
        .child(el().grow(1.0))
        .child(
            row().w_full().center().child(
                text("RunaGram 0.1.0 · Rune + TDLib")
                    .font(FOOT_12)
                    .color(t.text_secondary),
            ),
        )
}

fn nav_row(
    key: &'static str,
    label: &str,
    icon: El,
    tab: SettingsTab,
    t: Theme,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(label)
        .w_full()
        .h(50.0)
        .px(14.0)
        .gap(12.0)
        .center_y()
        .hover(row_hover())
        .press(row_press())
        .press_scale(0.99)
        .motion(motion::SNAPPY)
        .on_press(move |s: &mut State| s.settings_nav(tab))
        .child(
            el().size(30.0, 30.0)
                .radius(8.0)
                .continuous_corners()
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
                .border(1.0, hairline())
                .center()
                .child(icon),
        )
        .child(text(label).font(ROW_15).color(t.text))
        .child(el().grow(1.0))
        .child(chevron_right(t.text_secondary))
}

fn grouped(rows: Vec<El>) -> El {
    let mut card = col()
        .w_full()
        .radius(16.0)
        .continuous_corners()
        .fill(group_fill())
        .border(1.0, hairline())
        .clip_rounded(16.0);
    for (i, r) in rows.into_iter().enumerate() {
        if i > 0 {
            card = card.child(
                row()
                    .w_full()
                    .h(1.0)
                    .pl(56.0)
                    .child(el().grow(1.0).h(1.0).fill(hairline())),
            );
        }
        card = card.child(r);
    }
    card
}

fn card_box(rows: Vec<El>) -> El {
    let mut card = col()
        .w_full()
        .gap(10.0)
        .padding(12.0)
        .radius(16.0)
        .continuous_corners()
        .fill(group_fill())
        .border(1.0, hairline());
    for r in rows {
        card = card.child(r);
    }
    card
}

fn section(title: &str, content: El, t: Theme) -> El {
    col()
        .w_full()
        .gap(6.0)
        .child(
            text(title.to_uppercase())
                .font(SECTION_12)
                .color(t.text_secondary)
                .ml(6.0),
        )
        .child(content)
}

fn page_scroll() -> El {
    col()
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .px(16.0)
        .pb(20.0)
        .gap(14.0)
}

fn account_page(s: &State, t: Theme) -> El {
    let Some(me) = &s.settings.me else {
        return col().w_full().h_full().center().child(
            text("Загрузка данных аккаунта…")
                .font(BODY_15)
                .color(t.text_secondary),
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
        el().size(76.0, 76.0)
            .radius(38.0)
            .clip_rounded(38.0)
            .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
    } else {
        el().size(76.0, 76.0)
            .radius(38.0)
            .continuous_corners()
            .fill(tg_blue())
            .center()
            .child(
                text(initial)
                    .font(TextStyle::new(26.0, 700.0))
                    .color(Color::WHITE),
            )
    };
    let display_name = if full_name.is_empty() {
        "Без имени".to_string()
    } else {
        full_name
    };
    let sub = if me.phone.is_empty() {
        format!("ID {}", me.id)
    } else {
        format!("{} · ID {}", me.phone, me.id)
    };
    let mut info = col()
        .w_full()
        .gap(2.0)
        .items_center()
        .child(text(display_name).font(TextStyle::new(19.0, 600.0)).color(t.text));
    if !me.username.is_empty() {
        info = info.child(
            text(format!("@{}", me.username))
                .font(SUB_13)
                .color(tg_blue()),
        );
    }
    info = info.child(text(sub).font(SUB_13).color(t.text_secondary));
    let header = col()
        .w_full()
        .items_center()
        .gap(8.0)
        .pt(2.0)
        .child(avatar)
        .child(info);

    let name_row = row()
        .w_full()
        .gap(8.0)
        .child(
            col().grow(1.0).shrink().min_w(0.0).child(labeled_input(
                "settings-first-name",
                "Имя",
                "Ваше имя",
                &s.settings.first_input,
                t,
                |s: &mut State| &mut s.settings.first_input,
            )),
        )
        .child(
            col().grow(1.0).shrink().min_w(0.0).child(labeled_input(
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
        row().w_full().center().child(
            text(s.settings.status.clone())
                .font(SUB_13)
                .color(tg_blue()),
        )
    };
    let save = el().key("settings-account-save")
        .role("button")
        .label("Сохранить профиль")
        .w_full()
        .h(46.0)
        .radius(14.0)
        .fill(tg_blue())
        .hover(Color::srgb_u8(0x2A, 0x93, 0xFF))
        .press_scale(0.98)
        .motion(motion::SNAPPY)
        .center()
        .child(text("Сохранить").font(BUTTON_15).color(Color::WHITE))
        .on_press(|s: &mut State| s.save_account());

    page_scroll()
        .child(header)
        .child(section(
            "Профиль",
            card_box(vec![name_row, username_field, bio_field]),
            t,
        ))
        .child(status_el)
        .child(save)
}

fn appearance_page(s: &State, t: Theme) -> El {
    page_scroll()
        .child(section(
            "Интерфейс",
            card_box(vec![
                toggle_row(
                    "pref-chat-time",
                    "Время в списке чатов",
                    s.prefs.show_chat_time,
                    |s: &mut State| s.toggle_show_chat_time(),
                    t,
                ),
                toggle_row(
                    "pref-read-ticks",
                    "Галочки прочтения",
                    s.prefs.show_read_ticks,
                    |s: &mut State| s.toggle_show_read_ticks(),
                    t,
                ),
            ]),
            t,
        ))
        .child(section(
            "Подарки",
            card_box(vec![toggle_row(
                "pref-gift-animations",
                "Анимации подарков",
                s.prefs.gift_animations,
                |s: &mut State| s.toggle_gift_animations(),
                t,
            )]),
            t,
        ))
        .child(
            text("Настройки применяются сразу и сохраняются локально.")
                .font(SUB_13)
                .color(t.text_secondary)
                .ml(6.0),
        )
}

fn notifications_page(s: &State, t: Theme) -> El {
    let mut page = page_scroll();
    for scope in NotifScope::ALL {
        let rows = match s.settings.notifs.get(scope.key()) {
            Some(n) => vec![
                toggle_row(
                    "notif-mute",
                    "Уведомления",
                    !n.muted(),
                    move |s: &mut State| s.toggle_notif_mute(scope),
                    t,
                ),
                toggle_row(
                    "notif-preview",
                    "Показывать текст",
                    n.show_preview,
                    move |s: &mut State| s.toggle_notif_preview(scope),
                    t,
                ),
            ],
            None => vec![
                row()
                    .key("notif-loading")
                    .w_full()
                    .h(50.0)
                    .px(14.0)
                    .center_y()
                    .child(
                        text("Загрузка…")
                            .font(BODY_15)
                            .color(t.text_secondary),
                    ),
            ],
        };
        page = page.child(section(scope.label(), card_box(rows), t));
    }
    page.child(
        text("Применяется к уведомлениям Telegram на всех устройствах.")
            .font(SUB_13)
            .color(t.text_secondary)
            .ml(6.0),
    )
}

fn toggle_row<F: Fn(&mut State) + 'static>(
    key: &'static str,
    label: &str,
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
        .h(50.0)
        .px(14.0)
        .center_y()
        .hover(row_hover())
        .press(row_press())
        .press_scale(0.99)
        .motion(motion::SNAPPY)
        .on_press(flip)
        .child(text(label).font(ROW_15).color(t.text))
        .child(el().grow(1.0))
        .child(ios_switch(on))
}

fn ios_switch(on: bool) -> El {
    let (w, h, k) = (46.0, 28.0, 24.0);
    let inset = (h - k) / 2.0;
    el().size(w, h)
        .radius(h / 2.0)
        .fill(if on {
            Color::srgb_u8(0x34, 0xC7, 0x59)
        } else {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x22)
        })
        .motion(motion::SNAPPY)
        .child(
            el().size(k, k)
                .radius(k / 2.0)
                .absolute(if on { w - k - inset } else { inset }, inset)
                .fill(Color::WHITE)
                .shadow(1.0, 3.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x45))
                .motion(motion::SNAPPY),
        )
}

fn proxy_page(s: &State, t: Theme) -> El {
    let seg = segmented_proxy(s.proxy.proxy_type, t);
    let server_row = row()
        .w_full()
        .gap(8.0)
        .child(
            col().grow(1.0).shrink().min_w(0.0).child(labeled_input(
                "proxy-server",
                "Сервер",
                "127.0.0.1",
                &s.proxy.server,
                t,
                |s: &mut State| &mut s.proxy.server,
            )),
        )
        .child(
            col().w(104.0).child(labeled_input(
                "proxy-port",
                "Порт",
                "1080",
                &s.proxy.port,
                t,
                |s: &mut State| &mut s.proxy.port,
            )),
        );
    let creds = if s.proxy.proxy_type == ProxyType::Mtproto {
        labeled_input(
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
            .gap(8.0)
            .child(
                col().grow(1.0).shrink().min_w(0.0).child(labeled_input(
                    "proxy-user",
                    "Логин",
                    "опционально",
                    &s.proxy.user,
                    t,
                    |s: &mut State| &mut s.proxy.user,
                )),
            )
            .child(
                col().grow(1.0).shrink().min_w(0.0).child(labeled_input(
                    "proxy-pass",
                    "Пароль",
                    "опционально",
                    &s.proxy.pass,
                    t,
                    |s: &mut State| &mut s.proxy.pass,
                )),
            )
    };
    let active_el = if s.proxy.loaded {
        let (dot, label) = match &s.proxy.active {
            Some(name) => (
                Color::srgb_u8(0x30, 0xD1, 0x58),
                format!("Активный прокси: {name}"),
            ),
            None => (t.text_secondary, "Прокси не подключён".to_string()),
        };
        row()
            .w_full()
            .gap(8.0)
            .center_y()
            .child(el().size(8.0, 8.0).radius(4.0).fill(dot))
            .child(text(label).font(SUB_13).color(t.text_secondary))
    } else {
        el().size(0.0, 0.0)
    };
    let status_el = if s.proxy.status.is_empty() {
        el().size(0.0, 0.0)
    } else {
        row().w_full().center().child(
            text(s.proxy.status.clone())
                .font(SUB_13)
                .color(tg_blue()),
        )
    };
    let buttons = row()
        .w_full()
        .gap(8.0)
        .child(
            el().key("proxy-disable")
                .role("button")
                .label("Отключить прокси")
                .grow(1.0)
                .h(46.0)
                .radius(14.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1C))
                .press_scale(0.98)
                .motion(motion::SNAPPY)
                .center()
                .child(text("Отключить").font(BUTTON_15).color(t.text))
                .on_press(|s: &mut State| s.disable_proxy()),
        )
        .child(
            el().key("proxy-save")
                .role("button")
                .label("Сохранить прокси")
                .grow(1.0)
                .h(46.0)
                .radius(14.0)
                .fill(tg_blue())
                .hover(Color::srgb_u8(0x2A, 0x93, 0xFF))
                .press_scale(0.98)
                .motion(motion::SNAPPY)
                .center()
                .child(text("Сохранить").font(BUTTON_15).color(Color::WHITE))
                .on_press(|s: &mut State| s.save_and_apply_proxy()),
        );

    page_scroll()
        .child(section(
            "Прокси-сервер",
            card_box(vec![seg, server_row, creds, active_el]),
            t,
        ))
        .child(status_el)
        .child(buttons)
}

fn about_page(t: Theme) -> El {
    let icon = el().size(64.0, 64.0)
        .radius(16.0)
        .continuous_corners()
        .fill(tg_blue())
        .center()
        .child(
            text("R")
                .font(TextStyle::new(30.0, 700.0))
                .color(Color::WHITE),
        );
    let header = col()
        .w_full()
        .items_center()
        .gap(5.0)
        .pt(4.0)
        .pb(4.0)
        .child(icon)
        .child(
            text("RunaGram")
                .font(TextStyle::new(20.0, 600.0))
                .color(t.text),
        )
        .child(
            text("Нативный Telegram-клиент на Rust, Rune и TDLib.")
                .font(SUB_13)
                .color(t.text_secondary),
        );
    let info_card = card_box(vec![
        info_row("Версия", "0.1.0", t),
        info_row("UI", "Rune", t),
        info_row("API", "TDLib 1.8.72", t),
    ]);
    let keys_card = card_box(vec![info_row("Esc", "Назад / закрыть окно", t)]);
    page_scroll()
        .child(header)
        .child(section("О приложении", info_card, t))
        .child(section("Горячие клавиши", keys_card, t))
}

fn info_row(label: &str, value: &str, t: Theme) -> El {
    row()
        .w_full()
        .h(28.0)
        .center_y()
        .child(text(label).font(ROW_15).color(t.text))
        .child(el().grow(1.0))
        .child(text(value).font(BODY_15).color(t.text_secondary))
}

fn segmented_proxy(active: ProxyType, t: Theme) -> El {
    let mut seg = row()
        .w_full()
        .h(36.0)
        .padding(2.0)
        .gap(2.0)
        .radius(11.0)
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x33))
        .border(1.0, hairline());
    for kind in [ProxyType::Socks5, ProxyType::Http, ProxyType::Mtproto] {
        let selected = active == kind;
        seg = seg.child(
            el().key(format!("proxy-type-{}", kind.label()))
                .role("button")
                .label(kind.label())
                .grow(1.0)
                .h(30.0)
                .radius(9.0)
                .fill(if selected {
                    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1F)
                } else {
                    Color::TRANSPARENT
                })
                .hover(if selected {
                    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x24)
                } else {
                    row_hover()
                })
                .press_scale(0.96)
                .motion(motion::SNAPPY)
                .center()
                .child(
                    text(kind.label())
                        .font(if selected {
                            TextStyle::new(13.0, 600.0)
                        } else {
                            TextStyle::new(13.0, 500.0)
                        })
                        .color(if selected { t.text } else { t.text_secondary }),
                )
                .on_press(move |s: &mut State| s.proxy.proxy_type = kind),
        );
    }
    seg
}

fn modal_input(
    key: &'static str,
    label: &'static str,
    placeholder: &'static str,
    edit: &TextEdit,
    t: Theme,
    on_edit: fn(&mut State) -> &mut TextEdit,
) -> El {
    text_input(edit, TextStyle::new(15.0, 400.0))
        .key(key)
        .label(label)
        .placeholder(placeholder, t.text_secondary)
        .color(t.text)
        .w_full()
        .h(38.0)
        .px(12.0)
        .py(9.0)
        .radius(10.0)
        .fill(field_fill())
        .border(1.0, hairline())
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
        .child(text(label).font(SECTION_12).color(t.text_secondary))
        .child(modal_input(key, label, placeholder, edit, t, on_edit))
}

fn chevron_left(color: Color) -> El {
    let s = Shape::new().stroke_svg("M12.0 4.0 L6.0 10.0 L12.0 16.0", 1.9, LineCap::Round, color);
    el().size(15.0, 18.0).shape(s)
}

fn chevron_right(color: Color) -> El {
    let s = Shape::new().stroke_svg("M8.0 4.0 L14.0 10.0 L8.0 16.0", 1.7, LineCap::Round, color);
    el().size(13.0, 16.0).shape(s)
}

fn bell_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M10.0 3.2 C7.2 3.2 5.4 5.2 5.4 8.0 L5.4 11.4 L4.2 13.8 L15.8 13.8 L14.6 11.4 L14.6 8.0 C14.6 5.2 12.8 3.2 10.0 3.2 Z",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M8.4 16.2 C8.8 17.0 9.4 17.4 10.0 17.4 C10.6 17.4 11.2 17.0 11.6 16.2", 1.4, LineCap::Round, color);
    el().size(18.0, 18.0).shape(s)
}

fn sun_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M10.0 6.4 A3.6 3.6 0 1 0 10.0 13.6 A3.6 3.6 0 1 0 10.0 6.4",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M10.0 2.4 L10.0 4.0", 1.4, LineCap::Round, color)
        .stroke_svg("M10.0 16.0 L10.0 17.6", 1.4, LineCap::Round, color)
        .stroke_svg("M2.4 10.0 L4.0 10.0", 1.4, LineCap::Round, color)
        .stroke_svg("M16.0 10.0 L17.6 10.0", 1.4, LineCap::Round, color)
        .stroke_svg("M4.6 4.6 L5.8 5.8", 1.4, LineCap::Round, color)
        .stroke_svg("M14.2 14.2 L15.4 15.4", 1.4, LineCap::Round, color)
        .stroke_svg("M15.4 4.6 L14.2 5.8", 1.4, LineCap::Round, color)
        .stroke_svg("M5.8 14.2 L4.6 15.4", 1.4, LineCap::Round, color);
    el().size(18.0, 18.0).shape(s)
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
