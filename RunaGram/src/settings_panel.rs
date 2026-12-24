use crate::proxy::ProxyType;
use crate::state::{SettingsTab, State, tg_blue};
use crate::tdlib::NotifScope;
use rune::tok::{self, Theme, motion};
use rune::{
    Color, El, LineCap, ScrollSpec, Shape, SurfaceFit, TextEdit, TextStyle, Transition, col, el,
    row, text, text_input,
};

const PANE_W: f32 = 300.0;

const TITLE_17: TextStyle = TextStyle::new(17.0, 600.0);
const LABEL_14: TextStyle = TextStyle::new(14.0, 500.0);
const BODY_13: TextStyle = TextStyle::new(13.0, 400.0);
const SMALL_12: TextStyle = TextStyle::new(12.0, 400.0);
const BTN_13: TextStyle = TextStyle::new(13.0, 600.0);

fn pane_bg() -> Color {
    Color::srgb_u8(0x14, 0x15, 0x19)
}

fn card_bg() -> Color {
    Color::srgb_u8(0x1B, 0x1C, 0x23)
}

fn input_bg() -> Color {
    Color::srgb_u8(0x0D, 0x0E, 0x12)
}

fn hairline() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E)
}

fn hover_bg() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06)
}

fn press_bg() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10)
}

/// Settings view rendered in place of the left chat-list pane (Telegram-style),
/// (root list + detail pages).
pub fn settings_pane(s: &State, t: Theme) -> El {
    col()
        .key("settings-pane")
        .w(PANE_W)
        .h_full()
        .min_h(0.0)
        .fill(pane_bg())
        .transition(Transition::opacity())
        .motion(motion::SNAPPY)
        .child(settings_body(s, t, false))
}

/// Fallback modal wrapper for screens without the chat sidebar (auth).
pub fn settings_modal(s: &State) -> El {
    let t = tok::theme(true);
    el().key("settings-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x88))
        .transition(Transition::opacity())
        .motion(motion::SNAPPY)
        .center()
        .on_press(|s: &mut State| s.close_settings())
        .child(
            col()
                .w(340.0)
                .h(640.0)
                .radius(20.0)
                .fill(pane_bg())
                .border(1.0, hairline())
                .shadow(16.0, 40.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x60))
                .clip_rounded(20.0)
                .on_press(|_: &mut State| {})
                .child(settings_body(s, t, true)),
        )
}

fn settings_body(s: &State, t: Theme, show_close: bool) -> El {
    if s.settings.tab == SettingsTab::Root {
        root_list(s, t, show_close)
    } else {
        detail(s, t)
    }
}

fn root_list(s: &State, t: Theme, show_close: bool) -> El {
    let query = s.settings.query.text.trim().to_lowercase();

    let mut header = row()
        .w_full()
        .h(52.0)
        .px(16.0)
        .center_y()
        .child(text("Настройки").font(TITLE_17).color(t.text));
    header = header.justify_between().child(close_small(t));
    let _ = show_close;

    let search = row().w_full().px(12.0).pb(10.0).child(
        text_input(&s.settings.query, TextStyle::new(13.5, 400.0))
            .key("settings-search")
            .label("Поиск настроек")
            .placeholder("Поиск настроек…", t.text_secondary)
            .color(t.text)
            .w_full()
            .h(36.0)
            .px(14.0)
            .py(8.0)
            .radius(18.0)
            .fill(input_bg())
            .border(1.0, hairline())
            .on_edit(|s: &mut State| &mut s.settings.query),
    );

    let mut list = col().w_full().pb(10.0);

    if query.is_empty() {
        list = list.child(profile_card(s, t));
    }

    // Catalog: (tab, title override, search keywords, group)
    let catalog = [
        (
            SettingsTab::Account,
            "Аккаунт",
            "аккаунт профиль имя фамилия ник username био о себе",
            0usize,
        ),
        (
            SettingsTab::Appearance,
            "Оформление",
            "оформление внешний вид тема цвет чаты время галочки подарки анимации",
            0,
        ),
        (
            SettingsTab::Chats,
            "Чаты",
            "чаты список папки непрочитанные значки компактный время галочки",
            0,
        ),
        (
            SettingsTab::Notifications,
            "Уведомления и звуки",
            "уведомления звук звуки баннеры превью текст",
            0,
        ),
        (
            SettingsTab::Proxy,
            "Сеть и прокси",
            "сеть прокси socks5 http mtproto сервер порт интернет",
            1,
        ),
        (
            SettingsTab::About,
            "О приложении",
            "о приложении версия сборка runagram информация",
            1,
        ),
    ];

    let filtered: Vec<_> = catalog
        .iter()
        .filter(|(_tab, title, keys, _)| {
            query.is_empty() || title.to_lowercase().contains(&query) || keys.contains(&query)
        })
        .copied()
        .collect();

    if filtered.is_empty() {
        list = list.child(
            col()
                .w_full()
                .padding(24.0)
                .center()
                .child(
                    text("Ничего не найдено")
                        .font(BODY_13)
                        .color(t.text_secondary),
                ),
        );
    }

    let mut prev_group: Option<usize> = None;
    for (idx, (tab, title, _, group)) in filtered.iter().enumerate() {
        if let Some(pg) = prev_group {
            if pg != *group {
                list = list.child(el().w_full().h(8.0).fill(input_bg()));
            } else {
                list = list.child(el().w_full().h(1.0).ml(52.0).fill(hairline()));
            }
        }
        prev_group = Some(*group);
        let _ = idx;
        let hint = row_hint(*tab, s);
        list = list.child(setting_row(*tab, title, hint, t));
    }

    col()
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .child(header)
        .child(search)
        .child(
            el().w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .child(list),
        )
        .child(
            text("RunaGram 0.1.0")
                .font(TextStyle::new(11.0, 400.0))
                .color(t.text_secondary)
                .px(16.0)
                .pb(10.0),
        )
}

fn row_hint(tab: SettingsTab, s: &State) -> String {
    match tab {
        SettingsTab::Account => s
            .settings
            .me
            .as_ref()
            .filter(|m| !m.username.is_empty())
            .map(|m| format!("@{}", m.username))
            .unwrap_or_default(),
        SettingsTab::Proxy => match (&s.proxy.loaded, &s.proxy.active) {
            (true, Some(_)) => "Вкл".into(),
            (true, None) => "Выкл".into(),
            _ => String::new(),
        },
        SettingsTab::Chats => {
            if s.prefs.compact_chats { "Компактно".into() } else { String::new() }
        }
        SettingsTab::About => "0.1.0".into(),
        _ => String::new(),
    }
}

fn profile_card(s: &State, t: Theme) -> El {
    let (name, initial) = match &s.settings.me {
        Some(me) => {
            let n = format!("{} {}", me.first_name, me.last_name)
                .trim()
                .to_string();
            let i = n
                .chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .to_string();
            (if n.is_empty() { "Аккаунт".into() } else { n }, i)
        }
        None => ("Мой аккаунт".to_string(), "R".into()),
    };
    let avatar = if let Some(path) = &s.settings.me.as_ref().and_then(|m| m.photo_path.clone())
        && let Some(decoded) = s.media.images.get(path, true)
    {
        el().size(44.0, 44.0)
            .radius(22.0)
            .clip_rounded(22.0)
            .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
    } else {
        el().size(44.0, 44.0)
            .radius(22.0)
            .fill(tg_blue())
            .center()
            .child(text(initial).font(TITLE_17).color(Color::WHITE))
    };
    let status = match s.sidebar.connection {
        crate::tdlib::ConnectionStatus::Ready => "в сети".to_string(),
        st => st.label().to_lowercase(),
    };
    row()
        .key("settings-profile-card")
        .role("button")
        .label("Открыть аккаунт")
        .w_full()
        .h(68.0)
        .px(12.0)
        .py(10.0)
        .center_y()
        .child(
            row()
                .w_full()
                .h_full()
                .padding(8.0)
                .gap(12.0)
                .radius(14.0)
                .fill(card_bg())
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                .motion(motion::SNAPPY)
                .center_y()
                .on_press(|s: &mut State| s.select_settings_tab(SettingsTab::Account))
                .child(avatar)
                .child(
                    col()
                        .grow(1.0)
                        .gap(2.0)
                        .child(text(name).font(LABEL_14).color(t.text))
                        .child(text(status).font(SMALL_12).color(t.text_secondary)),
                )
                .child(chevron_right(t.text_secondary)),
        )
}

fn setting_row(tab: SettingsTab, title: &str, hint: String, t: Theme) -> El {
    let icon_color = Color::srgb_u8(0xB8, 0xC2, 0xD0);
    let mut row_el = row()
        .key(format!("settings-item-{}", tab.key()))
        .role("button")
        .label(title)
        .w_full()
        .h(50.0)
        .px(16.0)
        .gap(12.0)
        .center_y()
        .hover(hover_bg())
        .press(press_bg())
        .motion(motion::SNAPPY)
        .on_press(move |s: &mut State| s.select_settings_tab(tab))
        .child(tab_icon(tab, icon_color))
        .child(text(title.to_string()).font(LABEL_14).color(t.text))
        .child(el().grow(1.0));
    if !hint.is_empty() {
        row_el = row_el.child(text(hint).font(SMALL_12).color(t.text_secondary));
    }
    row_el.child(chevron_right(t.text_secondary))
}

fn detail(s: &State, t: Theme) -> El {
    let tab = s.settings.tab;
    col()
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .child(
            row()
                .w_full()
                .h(52.0)
                .px(10.0)
                .center_y()
                .child(back_btn(t))
                .child(el().grow(1.0).center().child(text(tab.label()).font(LABEL_14).color(t.text)))
                .child(el().w(66.0)),
        )
        .child(el().w_full().h(1.0).fill(hairline()))
        .child(
            el().w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .child(
                    col()
                        .key(format!("settings-detail-{}", tab.key()))
                        .w_full()
                        .px(12.0)
                        .pt(12.0)
                        .pb(16.0)
                        .gap(12.0)
                        .transition(Transition::opacity())
                        .motion(motion::SNAPPY)
                        .child(detail_content(s, tab, t)),
                ),
        )
}

fn detail_content(s: &State, tab: SettingsTab, t: Theme) -> El {
    match tab {
        SettingsTab::Account => account_detail(s, t),
        SettingsTab::Appearance => appearance_detail(s, t),
        SettingsTab::Chats => chats_detail(s, t),
        SettingsTab::Notifications => notifications_detail(s, t),
        SettingsTab::Proxy => proxy_detail(s, t),
        SettingsTab::About | SettingsTab::Root => about_detail(t),
    }
}

fn account_detail(s: &State, t: Theme) -> El {
    let status_el = if s.settings.status.is_empty() {
        el().size(0.0, 0.0)
    } else {
        text(s.settings.status.clone()).font(SMALL_12).color(tg_blue())
    };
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
        let name = format!("{} {}", me.first_name, me.last_name);
        let phone = if me.phone.is_empty() {
            format!("ID {}", me.id)
        } else {
            me.phone.clone()
        };
        out = out.child(
            card_box(vec![row()
                .w_full()
                .gap(10.0)
                .center_y()
                .child(avatar_el(me.photo_path.as_ref(), &name, s))
                .child(
                    col()
                        .gap(2.0)
                        .grow(1.0)
                        .child(text(name.trim().to_string()).font(LABEL_14).color(t.text))
                        .child(text(phone).font(SMALL_12).color(t.text_secondary)),
                )]),
        );
    }
    out.child(card_box(fields))
        .child(status_el)
        .child(primary_wide("settings-account-save", "Сохранить", |s: &mut State| {
            s.save_account()
        }))
}

fn avatar_el(photo: Option<&std::path::PathBuf>, name: &str, s: &State) -> El {
    if let Some(path) = photo
        && let Some(decoded) = s.media.images.get(path, true)
    {
        return el()
            .size(40.0, 40.0)
            .radius(20.0)
            .clip_rounded(20.0)
            .pixels_fit(&decoded.pixels, SurfaceFit::Fit);
    }
    let initial = name
        .trim()
        .chars()
        .next()
        .unwrap_or('R')
        .to_uppercase()
        .to_string();
    el().size(40.0, 40.0)
        .radius(20.0)
        .fill(tg_blue())
        .center()
        .child(text(initial).font(LABEL_14).color(Color::WHITE))
}

fn appearance_detail(s: &State, t: Theme) -> El {
    col()
        .w_full()
        .gap(12.0)
        .child(section_label("Статус и присутствие", t))
        .child(list_card(vec![
            switch_row(
                "pref-online-dot",
                "Точка «в сети»",
                s.prefs.online_dot,
                |s: &mut State| s.toggle_online_dot(),
                t,
            ),
        ]))
        .child(section_label("Подарки", t))
        .child(list_card(vec![switch_row(
            "pref-gift-animations",
            "Анимации подарков",
            s.prefs.gift_animations,
            |s: &mut State| s.toggle_gift_animations(),
            t,
        )]))
}

fn chats_detail(s: &State, t: Theme) -> El {
    col()
        .w_full()
        .gap(12.0)
        .child(section_label("Список чатов", t))
        .child(list_card(vec![
            switch_row(
                "pref-compact-chats",
                "Компактный список",
                s.prefs.compact_chats,
                |s: &mut State| s.toggle_compact_chats(),
                t,
            ),
            switch_row(
                "pref-show-folders",
                "Папки чатов",
                s.prefs.show_folders,
                |s: &mut State| s.toggle_show_folders(),
                t,
            ),
            switch_row(
                "pref-unread-badges",
                "Счётчик непрочитанных",
                s.prefs.show_unread_badges,
                |s: &mut State| s.toggle_show_unread_badges(),
                t,
            ),
            switch_row(
                "pref-chat-time",
                "Время последнего сообщения",
                s.prefs.show_chat_time,
                |s: &mut State| s.toggle_show_chat_time(),
                t,
            ),
            switch_row(
                "pref-read-ticks",
                "Галочки прочтения",
                s.prefs.show_read_ticks,
                |s: &mut State| s.toggle_show_read_ticks(),
                t,
            ),
        ]))
}

fn notifications_detail(s: &State, t: Theme) -> El {
    let mut out = col().w_full().gap(12.0);
    for scope in NotifScope::ALL {
        let card = match s.settings.notifs.get(scope.key()) {
            Some(n) => {
                let k = scope.key();
                list_card(vec![
                    switch_row(
                        &format!("notif-mute-{k}"),
                        "Уведомления",
                        !n.muted(),
                        move |s: &mut State| s.toggle_notif_mute(scope),
                        t,
                    ),
                    switch_row(
                        &format!("notif-preview-{k}"),
                        "Показывать текст",
                        n.show_preview,
                        move |s: &mut State| s.toggle_notif_preview(scope),
                        t,
                    ),
                    switch_row(
                        &format!("notif-mentions-{k}"),
                        "Упоминания",
                        !n.disable_mention_notifications,
                        move |s: &mut State| s.toggle_notif_mentions(scope),
                        t,
                    ),
                    switch_row(
                        &format!("notif-pinned-{k}"),
                        "Уведомления о закрепах",
                        !n.disable_pinned_message_notifications,
                        move |s: &mut State| s.toggle_notif_pinned(scope),
                        t,
                    ),
                    switch_row(
                        &format!("notif-stories-{k}"),
                        "Истории",
                        !n.mute_stories,
                        move |s: &mut State| s.toggle_notif_stories(scope),
                        t,
                    ),
                ])
            }
            None => list_card(vec![row()
                .w_full()
                .h(44.0)
                .px(14.0)
                .center_y()
                .child(text("Загрузка…").font(BODY_13).color(t.text_secondary))]),
        };
        out = out.child(section_label(scope.label(), t)).child(card);
    }
    out
}

fn proxy_detail(s: &State, t: Theme) -> El {
    let active_text = match (&s.proxy.loaded, &s.proxy.active) {
        (true, Some(name)) => format!("Активен: {name}"),
        (true, None) => "Прокси не подключён".into(),
        _ => "Проверка прокси…".into(),
    };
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
        col()
            .w_full()
            .gap(10.0)
            .child(field(
                "proxy-user",
                "Логин",
                "Опционально",
                &s.proxy.user,
                t,
                |s: &mut State| &mut s.proxy.user,
            ))
            .child(field(
                "proxy-pass",
                "Пароль",
                "Опционально",
                &s.proxy.pass,
                t,
                |s: &mut State| &mut s.proxy.pass,
            ))
    };
    let status_el = if s.proxy.status.is_empty() {
        el().size(0.0, 0.0)
    } else {
        text(s.proxy.status.clone()).font(SMALL_12).color(tg_blue())
    };
    col()
        .w_full()
        .gap(12.0)
        .child(
            card_box(vec![text(active_text).font(SMALL_12).color(t.text_secondary)])
                ,
        )
        .child(segmented_proxy(s.proxy.proxy_type, t))
        .child(
            row()
                .w_full()
                .gap(8.0)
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
                    col().w(82.0).child(field(
                        "proxy-port",
                        "Порт",
                        "1080",
                        &s.proxy.port,
                        t,
                        |s: &mut State| &mut s.proxy.port,
                    )),
                ),
        )
        .child(creds)
        .child(status_el)
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    secondary_btn("proxy-disable", "Отключить", |s: &mut State| {
                        s.disable_proxy()
                    }),
                )
                .child(primary_btn(
                    "proxy-save",
                    "Сохранить",
                    |s: &mut State| s.save_and_apply_proxy(),
                )),
        )
}

fn about_detail(t: Theme) -> El {
    col()
        .w_full()
        .gap(12.0)
        .child(list_card(vec![
            info_row("Версия", "0.1.0", t),
            info_row("Интерфейс", "Rune (Rust)", t),
            info_row("Telegram API", "TDLib 1.8.72", t),
        ]))
        .child(
            text("Нативный Telegram-клиент на Rust, Rune и TDLib.")
                .font(SMALL_12)
                .color(t.text_secondary),
        )
}

fn field(
    key: &'static str,
    label: &'static str,
    placeholder: &'static str,
    edit: &TextEdit,
    t: Theme,
    on_edit: fn(&mut State) -> &mut TextEdit,
) -> El {
    field_h(key, label, placeholder, edit, t, 36.0, on_edit)
}

#[allow(clippy::too_many_arguments)]
fn field_h(
    key: &'static str,
    label: &'static str,
    placeholder: &'static str,
    edit: &TextEdit,
    t: Theme,
    height: f32,
    on_edit: fn(&mut State) -> &mut TextEdit,
) -> El {
    col()
        .w_full()
        .gap(4.0)
        .child(text(label).font(SMALL_12).color(t.text_secondary))
        .child(
            text_input(edit, TextStyle::new(13.5, 400.0))
                .key(key)
                .label(label)
                .placeholder(placeholder, t.text_secondary)
                .color(t.text)
                .w_full()
                .h(height)
                .px(11.0)
                .py(8.0)
                .radius(10.0)
                .fill(input_bg())
                .border(1.0, hairline())
                .on_edit(on_edit),
        )
}

fn card_box(rows: Vec<El>) -> El {
    let mut c = col()
        .w_full()
        .gap(10.0)
        .padding(12.0)
        .radius(12.0)
        .fill(card_bg())
        .border(1.0, hairline());
    for r in rows {
        c = c.child(r);
    }
    c
}

fn list_card(rows: Vec<El>) -> El {
    let mut card = col()
        .w_full()
        .radius(12.0)
        .fill(card_bg())
        .border(1.0, hairline())
        .clip_rounded(12.0);
    for (i, r) in rows.into_iter().enumerate() {
        if i > 0 {
            card = card.child(el().w_full().h(1.0).ml(14.0).mr(14.0).fill(hairline()));
        }
        card = card.child(r);
    }
    card
}

fn section_label(text_val: &str, t: Theme) -> El {
    text(text_val.to_string())
        .font(TextStyle::new(12.0, 600.0))
        .color(t.text_secondary)
        .ml(2.0)
}

fn switch_row<F: Fn(&mut State) + 'static>(
    key: &str,
    label: &str,
    on: bool,
    flip: F,
    t: Theme,
) -> El {
    row()
        .key(key.to_string())
        .role("switch")
        .label(label)
        .checked(on)
        .w_full()
        .h(48.0)
        .px(14.0)
        .center_y()
        .hover(hover_bg())
        .press(press_bg())
        .motion(motion::SNAPPY)
        .on_press(flip)
        .child(text(label.to_string()).font(BODY_13).color(t.text))
        .child(el().grow(1.0))
        .child(toggle_switch(on))
}

fn toggle_switch(on: bool) -> El {
    let (w, h, k) = (36.0, 21.0, 17.0);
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

fn primary_btn(key: &'static str, label: &'static str, action: fn(&mut State)) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .grow(1.0)
        .h(38.0)
        .radius(11.0)
        .fill(tg_blue())
        .hover(tg_blue().alpha(0.88))
        .press_scale(0.97)
        .motion(motion::SNAPPY)
        .center()
        .child(text(label).font(BTN_13).color(Color::WHITE))
        .on_press(action)
}

fn primary_wide(key: &'static str, label: &'static str, action: fn(&mut State)) -> El {
    primary_btn(key, label, action)
}

fn secondary_btn(key: &'static str, label: &'static str, action: fn(&mut State)) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .grow(1.0)
        .h(38.0)
        .radius(11.0)
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
        .border(1.0, hairline())
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
        .press_scale(0.97)
        .motion(motion::SNAPPY)
        .center()
        .child(text(label).font(BTN_13).color(Color::srgb_u8(0xE6, 0xE8, 0xEE)))
        .on_press(action)
}

fn segmented_proxy(active: ProxyType, t: Theme) -> El {
    let mut seg = row()
        .w_full()
        .h(36.0)
        .padding(3.0)
        .gap(3.0)
        .radius(11.0)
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
                .h(28.0)
                .radius(8.0)
                .fill(if selected {
                    tg_blue().alpha(0.9)
                } else {
                    Color::TRANSPARENT
                })
                .hover(hover_bg())
                .motion(motion::SNAPPY)
                .center()
                .child(
                    text(kind.label())
                        .font(TextStyle::new(11.5, 600.0))
                        .color(if selected { Color::WHITE } else { t.text_secondary }),
                )
                .on_press(move |s: &mut State| s.proxy.proxy_type = kind),
        );
    }
    seg
}

fn info_row(label: &str, value: &str, t: Theme) -> El {
    row()
        .w_full()
        .h(42.0)
        .px(14.0)
        .center_y()
        .child(text(label.to_string()).font(BODY_13).color(t.text))
        .child(el().grow(1.0))
        .child(text(value.to_string()).font(SMALL_12).color(t.text_secondary))
}

fn back_btn(_t: Theme) -> El {
    row()
        .key("settings-back")
        .role("button")
        .label("Назад")
        .h(32.0)
        .px(8.0)
        .gap(4.0)
        .radius(9.0)
        .hover(hover_bg())
        .motion(motion::SNAPPY)
        .center_y()
        .on_press(|s: &mut State| s.select_settings_tab(SettingsTab::Root))
        .child(chevron_left(tg_blue()))
        .child(text("Назад").font(BODY_13).color(tg_blue()))
}

fn close_small(t: Theme) -> El {
    el()
        .key("settings-pane-close")
        .role("button")
        .label("Закрыть настройки")
        .size(28.0, 28.0)
        .radius(14.0)
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
        .motion(motion::SNAPPY)
        .center()
        .child(close_icon(t.text_secondary))
        .on_press(|s: &mut State| s.close_settings())
}

fn tab_icon(tab: SettingsTab, color: Color) -> El {
    match tab {
        SettingsTab::Root => info_icon(color),
        SettingsTab::Account => person_icon(color),
        SettingsTab::Appearance => sliders_icon(color),
        SettingsTab::Chats => chat_icon(color),
        SettingsTab::Notifications => bell_icon(color),
        SettingsTab::Proxy => globe_icon(color),
        SettingsTab::About => info_icon(color),
    }
}

fn chat_icon(color: Color) -> El {
    let s = Shape::new().stroke_svg(
        "M3.5 4.5 L16.5 4.5 C17.1 4.5 17.5 4.9 17.5 5.5 L17.5 13.0 C17.5 13.6 17.1 14.0 16.5 14.0 L8.5 14.0 L4.5 16.8 L4.5 14.0 L3.5 14.0 C2.9 14.0 2.5 13.6 2.5 13.0 L2.5 5.5 C2.5 4.9 2.9 4.5 3.5 4.5 Z",
        1.4,
        LineCap::Round,
        color,
    );
    el().size(20.0, 20.0).shape(s)
}

fn close_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg("M5.0 5.0 L15.0 15.0", 1.7, LineCap::Round, color)
        .stroke_svg("M15.0 5.0 L5.0 15.0", 1.7, LineCap::Round, color);
    el().size(14.0, 14.0).shape(s)
}

fn chevron_left(color: Color) -> El {
    let s = Shape::new().stroke_svg("M12.0 4.0 L6.0 10.0 L12.0 16.0", 1.8, LineCap::Round, color);
    el().size(14.0, 16.0).shape(s)
}

fn chevron_right(color: Color) -> El {
    let s = Shape::new().stroke_svg("M8.0 4.0 L14.0 10.0 L8.0 16.0", 1.6, LineCap::Round, color);
    el().size(12.0, 14.0).shape(s)
}

fn sliders_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg("M4.0 6.0 L16.0 6.0", 1.5, LineCap::Round, color)
        .stroke_svg("M4.0 14.0 L16.0 14.0", 1.5, LineCap::Round, color)
        .stroke_svg("M8.0 3.8 L8.0 8.2", 2.2, LineCap::Round, color)
        .stroke_svg("M12.5 11.8 L12.5 16.2", 2.2, LineCap::Round, color);
    el().size(15.0, 15.0).shape(s)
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
    el().size(20.0, 20.0).shape(s)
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
    el().size(20.0, 20.0).shape(s)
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
    el().size(20.0, 20.0).shape(s)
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
    el().size(20.0, 20.0).shape(s)
}
