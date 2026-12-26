use crate::proxy::ProxyType;
use crate::state::{ACCENT_IDS, SettingsConfirm, SettingsTab, State, accent_rgb, tg_blue};
use crate::tdlib::{
    AutoDlField, AutoDlSize, ConnectionStatus, NetPreset, NotifScope, PrivacyKind, PrivacyMode,
    SessionInfo,
};
use rune::tok::{self, Theme, motion};
use rune::{
    Color, El, FileDialogOptions, LineCap, ScrollSpec, Shape, SurfaceFit, TextEdit, TextStyle,
    Transition, Tx, col, el, row, text, text_input,
};
use std::f32::consts::PI;

const PANE_W: f32 = 300.0;

const TITLE_20: TextStyle = TextStyle::new(20.0, 700.0);
const TITLE_15: TextStyle = TextStyle::new(15.0, 600.0);
const TITLE_17: TextStyle = TextStyle::new(17.0, 600.0);
const LABEL_14: TextStyle = TextStyle::new(14.0, 500.0);
const BODY_13: TextStyle = TextStyle::new(13.0, 400.0);
const SMALL_12: TextStyle = TextStyle::new(12.0, 400.0);
const BTN_13: TextStyle = TextStyle::new(13.0, 600.0);

fn pane_bg() -> Color {
    Color::srgb_u8(0x11, 0x12, 0x17)
}

fn pane_top() -> Color {
    Color::srgb_u8(0x18, 0x1A, 0x22)
}

fn card_bg() -> Color {
    Color::srgb_u8(0x19, 0x1B, 0x23)
}

fn card_top_border() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16)
}

fn card_bottom_border() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x05)
}

fn input_bg() -> Color {
    Color::srgb_u8(0x0D, 0x0F, 0x14)
}

fn hairline() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A)
}

fn hover_bg() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07)
}

fn press_bg() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12)
}

fn icon_tile_bg() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06)
}

/// Settings view rendered in place of the left chat-list pane (Telegram-style),
/// (root list + detail pages).
pub fn settings_pane(s: &State, t: Theme) -> El {
    col()
        .key("settings-pane")
        .w(PANE_W)
        .h_full()
        .min_h(0.0)
        .linear_gradient(PI, [(0.0, pane_top()), (1.0, pane_bg())])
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
                .radius(22.0)
                .continuous_corners()
                .fill(pane_bg())
                .border_gradient(1.0, card_top_border(), card_bottom_border())
                .shadow(16.0, 40.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x60))
                .clip_rounded(22.0)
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
        .h(58.0)
        .px(16.0)
        .center_y()
        .child(text("Настройки").font(TITLE_20).color(t.text));
    header = header.justify_between().child(close_small(t));
    let _ = show_close;

    let search = row().w_full().px(12.0).pb(12.0).child(
        text_input(&s.settings.query, TextStyle::new(13.5, 400.0))
            .key("settings-search")
            .label("Поиск настроек")
            .placeholder("Поиск настроек…", t.text_secondary)
            .color(t.text)
            .w_full()
            .h(38.0)
            .px(16.0)
            .py(8.0)
            .radius(19.0)
            .continuous_corners()
            .fill(input_bg())
            .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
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
            SettingsTab::Privacy,
            "Приватность",
            "приватность видимость статус фото номер био дата рождения звонки приглашения прочтение новые чаты ttl удаление аккаунта",
            0,
        ),
        (
            SettingsTab::Devices,
            "Устройства",
            "устройства сеансы сессии завершить активные сеансы безопасность",
            0,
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
            SettingsTab::Data,
            "Данные и память",
            "данные память автозагрузка медиа видео аудио истории звонки хранилище статистика",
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
                .key("settings-empty")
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
                list = list.child(
                    el().key(format!("settings-gap-{idx}"))
                        .w_full()
                        .h(8.0)
                        .fill(input_bg()),
                );
            } else {
                list = list.child(
                    el().key(format!("settings-sep-{idx}"))
                        .w_full()
                        .h(1.0)
                        .ml(52.0)
                        .mr(52.0)
                        .fill(hairline()),
                );
            }
        }
        prev_group = Some(*group);
        let hint = row_hint(*tab, s);
        list = list.child(setting_row(*tab, title, hint, t));
    }

    col()
        .key("settings-root-list")
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .child(header.key("settings-root-header"))
        .child(search.key("settings-root-search"))
        .child(
            col().key("settings-root-scroll")
                .w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .child(list),
        )
        .child(
            row()
                .key("settings-root-footer")
                .w_full()
                .h(30.0)
                .px(16.0)
                .center_y()
                .fill(pane_bg())
                .border_sides([1.0, 0.0, 0.0, 0.0], hairline())
                .child(
                    text("RunaGram 0.1.0")
                        .font(TextStyle::new(11.0, 400.0))
                        .color(t.text_secondary),
                ),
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
        SettingsTab::Devices => {
            if s.settings.sessions_loaded {
                format!("{}", s.settings.sessions.len())
            } else {
                String::new()
            }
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
        el().size(48.0, 48.0)
            .radius(24.0)
            .clip_rounded(24.0)
            .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
    } else {
        el().size(48.0, 48.0)
            .radius(24.0)
            .fill(tg_blue())
            .center()
            .child(text(initial).font(TITLE_17).color(Color::WHITE))
    };
    let (status, dot) = match s.sidebar.connection {
        ConnectionStatus::Ready => ("в сети".to_string(), Color::srgb_u8(0x4C, 0xD9, 0x64)),
        ConnectionStatus::Updating => ("обновление…".to_string(), tg_blue()),
        ConnectionStatus::ConnectingToProxy => (
            s.sidebar.connection.label().to_lowercase(),
            Color::srgb_u8(0xE5, 0x6A, 0x5A),
        ),
        st => (st.label().to_lowercase(), Color::srgb_u8(0xE5, 0xA5, 0x3A)),
    };
    row()
        .key("settings-profile-card")
        .role("button")
        .label("Открыть аккаунт")
        .w_full()
        .px(12.0)
        .pt(8.0)
        .pb(8.0)
        .child(
            row()
                .w_full()
                .padding(12.0)
                .gap(12.0)
                .radius(18.0)
                .continuous_corners()
                .fill(card_bg())
                .border_gradient(1.0, card_top_border(), card_bottom_border())
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
                .motion(motion::SNAPPY)
                .center_y()
                .on_press(|s: &mut State| s.select_settings_tab(SettingsTab::Account))
                .child(avatar)
                .child(
                    col()
                        .grow(1.0)
                        .gap(3.0)
                        .child(text(name).font(TITLE_15).color(t.text))
                        .child(
                            row()
                                .gap(6.0)
                                .center_y()
                                .child(el().size(7.0, 7.0).radius(3.5).fill(dot))
                                .child(text(status).font(SMALL_12).color(t.text_secondary)),
                        ),
                )
                .child(chevron_right(t.text_secondary)),
        )
}

fn setting_row(tab: SettingsTab, title: &str, hint: String, t: Theme) -> El {
    let icon_color = Color::srgb_u8(0xC2, 0xCB, 0xD8);
    let mut row_el = row()
        .key(format!("settings-item-{}", tab.key()))
        .role("button")
        .label(title)
        .w_full()
        .h(52.0)
        .px(14.0)
        .gap(12.0)
        .center_y()
        .hover(hover_bg())
        .press(press_bg())
        .motion(motion::SNAPPY)
        .on_press(move |s: &mut State| s.select_settings_tab(tab))
        .child(
            el().size(32.0, 32.0)
                .radius(10.0)
                .continuous_corners()
                .fill(icon_tile_bg())
                .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06))
                .center()
                .child(tab_icon(tab, icon_color)),
        )
        .child(text(title.to_string()).font(LABEL_14).color(t.text))
        .child(el().grow(1.0));
    if !hint.is_empty() {
        row_el = row_el.child(text(hint).font(SMALL_12).color(t.text_secondary));
    }
    row_el.child(chevron_right(Color::srgb_u8(0x7C, 0x86, 0x96)))
}

fn detail(s: &State, t: Theme) -> El {
    let tab = s.settings.tab;
    col()
        .key("settings-detail-view")
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .child(
            row()
                .key("settings-detail-header")
                .w_full()
                .h(56.0)
                .px(12.0)
                .center_y()
                .child(back_btn(t))
                .child(
                    el()
                        .grow(1.0)
                        .center()
                        .child(text(tab.label()).font(TITLE_15).color(t.text)),
                )
                .child(el().w(70.0)),
        )
        .child(
            el().key("settings-detail-divider")
                .w_full()
                .h(1.0)
                .fill(hairline()),
        )
        .child(
            col().key("settings-detail-scroll")
                .w_full()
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
                        .pb(18.0)
                        .gap(14.0)
                        .transition(Transition::opacity())
                        .motion(motion::SNAPPY)
                        .child(detail_content(s, tab, t)),
                ),
        )
}

fn detail_content(s: &State, tab: SettingsTab, t: Theme) -> El {
    match tab {
        SettingsTab::Account => account_detail(s, t),
        SettingsTab::Privacy => privacy_detail(s, t),
        SettingsTab::Devices => devices_detail(s, t),
        SettingsTab::Appearance => appearance_detail(s, t),
        SettingsTab::Chats => chats_detail(s, t),
        SettingsTab::Notifications => notifications_detail(s, t),
        SettingsTab::Data => data_detail(s, t),
        SettingsTab::Proxy => proxy_detail(s, t),
        SettingsTab::About | SettingsTab::Root => about_detail(t),
    }
}

fn account_detail(s: &State, t: Theme) -> El {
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
    out = out.child(photo_button(t));
    out.child(card_box(fields).key("account-fields"))
        .child(status_line(s, t))
        .child(primary_wide("settings-account-save", "Сохранить", |s: &mut State| {
            s.save_account()
        }))
        .child(danger_zone(s, t))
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
        .child(section_label("Эмодзи и эффекты", t))
        .child(list_card(vec![switch_row(
            "opt-animated-emoji",
            "Анимированные эмодзи",
            !option_on(s, "disable_animated_emoji"),
            |s: &mut State| s.toggle_option("disable_animated_emoji"),
            t,
        )]))
        .child(section_label("Акцентный цвет", t))
        .child(accent_picker(s, t))
        .child(section_label("Обои чатов", t))
        .child(wallpaper_picker(s, t))
        .child(status_line(s, t))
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
        .child(section_label("Архив", t))
        .child(list_card(vec![
            switch_row(
                "archive-unknown",
                "Архивировать неизвестных",
                s.settings.archive.archive_and_mute_new_chats_from_unknown_users,
                |s: &mut State| s.toggle_archive_unknown(),
                t,
            ),
            switch_row(
                "archive-unmuted",
                "Не возвращать из архива",
                s.settings.archive.keep_unmuted_chats_archived,
                |s: &mut State| s.toggle_archive_unmuted(),
                t,
            ),
            switch_row(
                "archive-folders",
                "Чаты из папок в архиве",
                s.settings.archive.keep_chats_from_folders_archived,
                |s: &mut State| s.toggle_archive_folders(),
                t,
            ),
        ]))
        .child(section_label("Новые чаты", t))
        .child(list_card(vec![
            cycle_row(
                "chats-auto-delete",
                "Автоудаление сообщений",
                &auto_delete_label(s.settings.default_auto_delete),
                |s: &mut State| s.cycle_default_auto_delete(),
                t,
            ),
            cycle_row(
                "chats-default-reaction",
                "Реакция по умолчанию",
                &s.settings.default_reaction,
                |s: &mut State| s.cycle_default_reaction(),
                t,
            ),
        ]))
        .child(status_line(s, t))
}

fn notifications_detail(s: &State, t: Theme) -> El {
    let mut out = col()
        .w_full()
        .gap(12.0)
        .child(section_label("Системные уведомления Windows", t))
        .child(list_card(vec![
            switch_row(
                "sys-notif-private",
                "Личные чаты (ЛС)",
                s.prefs.notify_private,
                |s: &mut State| {
                    s.prefs.notify_private = !s.prefs.notify_private;
                    let _ = crate::prefs::save_prefs(&s.prefs);
                },
                t,
            ),
            switch_row(
                "sys-notif-groups",
                "Группы",
                s.prefs.notify_groups,
                |s: &mut State| {
                    s.prefs.notify_groups = !s.prefs.notify_groups;
                    let _ = crate::prefs::save_prefs(&s.prefs);
                },
                t,
            ),
            switch_row(
                "sys-notif-channels",
                "Каналы",
                s.prefs.notify_channels,
                |s: &mut State| {
                    s.prefs.notify_channels = !s.prefs.notify_channels;
                    let _ = crate::prefs::save_prefs(&s.prefs);
                },
                t,
            ),
            switch_row(
                "sys-notif-sound",
                "Звук уведомлений",
                s.prefs.notify_sound,
                |s: &mut State| {
                    s.prefs.notify_sound = !s.prefs.notify_sound;
                    let _ = crate::prefs::save_prefs(&s.prefs);
                },
                t,
            ),
        ]));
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
                    cycle_row(
                        &format!("notif-sound-{k}"),
                        "Звук",
                        &sound_label(s, n.sound_id),
                        move |s: &mut State| s.cycle_notif_sound(scope, false),
                        t,
                    ),
                    cycle_row(
                        &format!("notif-story-sound-{k}"),
                        "Звук историй",
                        &sound_label(s, n.story_sound_id),
                        move |s: &mut State| s.cycle_notif_sound(scope, true),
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
        out = out
            .child(section_label(scope.label(), t))
            .child(card.key(format!("notif-card-{}", scope.key())));
    }
    out = out
        .child(section_label("Служебные", t))
        .child(list_card(vec![
            switch_row(
                "opt-contact-registered",
                "Контакт зарегистрировался",
                !option_on(s, "disable_contact_registered_notifications"),
                |s: &mut State| s.toggle_option("disable_contact_registered_notifications"),
                t,
            ),
            switch_row(
                "opt-scheduled-sent",
                "Отложенные сообщения",
                !option_on(s, "disable_sent_scheduled_message_notifications"),
                |s: &mut State| s.toggle_option("disable_sent_scheduled_message_notifications"),
                t,
            ),
        ]))
        .child(status_line(s, t));
    out
}

fn status_line(s: &State, _t: Theme) -> El {
    if s.settings.status.is_empty() {
        el().key("settings-status").size(0.0, 0.0)
    } else {
        text(s.settings.status.clone())
            .key("settings-status")
            .font(TextStyle::new(12.5, 500.0))
            .color(tg_blue())
            .ml(4.0)
            .wrap()
    }
}

fn option_on(s: &State, name: &str) -> bool {
    s.settings.bool_options.get(name).copied().unwrap_or(false)
}

fn days_label(days: i64) -> String {
    match days {
        30 => "1 месяц".into(),
        90 => "3 месяца".into(),
        180 => "6 месяцев".into(),
        365 => "12 месяцев".into(),
        730 => "24 месяца".into(),
        d => format!("{d} дн."),
    }
}

fn auto_delete_label(secs: i64) -> String {
    match secs {
        0 => "Выкл".into(),
        86_400 => "1 день".into(),
        604_800 => "7 дней".into(),
        2_592_000 => "30 дней".into(),
        7_776_000 => "90 дней".into(),
        31_536_000 => "365 дней".into(),
        s => format!("{} дн.", s / 86_400),
    }
}

fn cycle_row<F: Fn(&mut State) + 'static>(
    key: &str,
    label: &str,
    value: &str,
    action: F,
    t: Theme,
) -> El {
    row()
        .key(key.to_string())
        .role("button")
        .label(format!("{label}: {value}"))
        .w_full()
        .h(50.0)
        .px(16.0)
        .center_y()
        .hover(hover_bg())
        .press(press_bg())
        .motion(motion::SNAPPY)
        .on_press(action)
        .child(text(label.to_string()).font(BODY_13).color(t.text))
        .child(el().grow(1.0))
        .child(
            text(value.to_string())
                .font(TextStyle::new(12.5, 600.0))
                .color(tg_blue()),
        )
}

fn loading_row(t: Theme) -> El {
    row()
        .key("loading-row")
        .w_full()
        .h(44.0)
        .px(14.0)
        .center_y()
        .child(text("Загрузка…").font(BODY_13).color(t.text_secondary))
}

fn badge(label: &str, t: Theme) -> El {
    let _ = t;
    row()
        .h(22.0)
        .px(9.0)
        .radius(9.0)
        .continuous_corners()
        .fill(tg_blue().alpha(0.16))
        .border(1.0, tg_blue().alpha(0.28))
        .center_y()
        .child(
            text(label.to_string())
                .font(TextStyle::new(10.5, 700.0))
                .color(tg_blue()),
        )
}

fn privacy_row(kind: PrivacyKind, current: Option<PrivacyMode>, t: Theme) -> El {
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
    let mut seg = row()
        .w_full()
        .h(32.0)
        .padding(3.0)
        .gap(3.0)
        .radius(11.0)
        .continuous_corners()
        .fill(input_bg())
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08));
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
                    tg_blue()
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
    col()
        .key(format!("privacy-row-{}", kind.key()))
        .w_full()
        .gap(7.0)
        .px(14.0)
        .py(11.0)
        .child(text(kind.label()).font(LABEL_14).color(t.text))
        .child(seg)
}

fn privacy_detail(s: &State, t: Theme) -> El {
    let mut rows = Vec::new();
    for kind in PrivacyKind::ALL {
        let cur = s.settings.privacy.get(kind.key()).copied();
        rows.push(privacy_row(kind, cur, t));
    }
    col()
        .w_full()
        .gap(12.0)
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
        ]))
        .child(section_label("Аккаунт", t))
        .child(list_card(vec![cycle_row(
            "privacy-account-ttl",
            "Удаление при неактивности",
            &days_label(s.settings.account_ttl_days),
            |s: &mut State| s.cycle_account_ttl(),
            t,
        )]))
        .child(status_line(s, t))
}

fn session_card(session: &SessionInfo, t: Theme) -> El {
    let title = if session.app_name.trim().is_empty() {
        if session.device_model.trim().is_empty() {
            "Устройство".to_string()
        } else {
            session.device_model.clone()
        }
    } else if session.device_model.trim().is_empty() {
        session.app_name.clone()
    } else {
        format!("{} — {}", session.app_name, session.device_model)
    };
    let mut lines = Vec::new();
    let mut head = row()
        .w_full()
        .gap(8.0)
        .center_y()
        .child(
            col()
                .grow(1.0)
                .child(text(title).font(LABEL_14).color(t.text)),
        );
    if session.is_current {
        head = head.child(badge("Это устройство", t));
    }
    lines.push(head);
    let mut os = String::new();
    if !session.platform.is_empty() {
        os.push_str(&session.platform);
    }
    if !session.system_version.is_empty() {
        if !os.is_empty() {
            os.push(' ');
        }
        os.push_str(&session.system_version);
    }
    if !os.is_empty() {
        lines.push(text(os).font(SMALL_12).color(t.text_secondary));
    }
    let mut net = String::new();
    if !session.ip_address.is_empty() {
        net.push_str(&session.ip_address);
    }
    if !session.location.is_empty() {
        if !net.is_empty() {
            net.push_str(" · ");
        }
        net.push_str(&session.location);
    }
    if !net.is_empty() {
        lines.push(text(net).font(SMALL_12).color(t.text_secondary));
    }
    if session.last_active_date > 0 {
        lines.push(
            text(format!(
                "Активность: {}",
                crate::format::format_date_time(session.last_active_date)
            ))
            .font(SMALL_12)
            .color(t.text_secondary),
        );
    }
    if !session.is_current {
        let id = session.id;
        lines.push(
            row().w_full().pt(4.0).child(secondary_btn(
                &format!("session-terminate-{id}"),
                "Завершить сеанс",
                move |s: &mut State| s.terminate_session(id),
            )),
        );
    }
    card_box(lines).key(format!("session-card-{}", session.id))
}

fn devices_detail(s: &State, t: Theme) -> El {
    let mut out = col().w_full().gap(12.0);
    out = out.child(section_label("Активные сеансы", t));
    if s.settings.sessions.is_empty() {
        let row_el = if s.settings.sessions_loaded {
            row()
                .key("sessions-empty-row")
                .w_full()
                .h(44.0)
                .px(14.0)
                .center_y()
                .child(
                    text("Нет активных сеансов")
                        .font(BODY_13)
                        .color(t.text_secondary),
                )
        } else {
            loading_row(t)
        };
        out = out.child(list_card(vec![row_el]).key("sessions-empty-card"));
    } else {
        for session in &s.settings.sessions {
            out = out.child(session_card(session, t));
        }
        if s.settings.sessions.iter().any(|sess| !sess.is_current) {
            out = out.child(
                row()
                    .key("devices-terminate-others-row")
                    .w_full()
                    .child(secondary_btn(
                        "devices-terminate-others",
                        "Завершить все другие сеансы",
                        |s: &mut State| s.terminate_other_sessions(),
                    )),
            );
        }
    }
    out = out
        .child(section_label("Автозавершение неактивных сеансов", t))
        .child(list_card(vec![cycle_row(
            "devices-inactive-ttl",
            "Завершать через",
            &days_label(s.settings.inactive_ttl_days as i64),
            |s: &mut State| s.cycle_inactive_ttl(),
            t,
        )]))
        .child(status_line(s, t));
    out
}

fn data_detail(s: &State, t: Theme) -> El {
    let mut out = col().w_full().gap(12.0);
    for preset in NetPreset::ALL {
        let dl = s.settings.auto_download.get(preset);
        let k = preset.key();
        out = out.child(section_label(
            &format!("Автозагрузка — {}", preset.label()),
            t,
        ));
        out = out.child(list_card(vec![
            switch_row(
                &format!("autodl-enabled-{k}"),
                "Автозагрузка медиа",
                dl.is_auto_download_enabled,
                move |s: &mut State| s.toggle_autodl(preset, AutoDlField::Enabled),
                t,
            ),
            switch_row(
                &format!("autodl-videos-{k}"),
                "Прелоад видео",
                dl.preload_large_videos,
                move |s: &mut State| s.toggle_autodl(preset, AutoDlField::PreloadVideos),
                t,
            ),
            switch_row(
                &format!("autodl-audio-{k}"),
                "Прелоад следующего аудио",
                dl.preload_next_audio,
                move |s: &mut State| s.toggle_autodl(preset, AutoDlField::PreloadAudio),
                t,
            ),
            switch_row(
                &format!("autodl-stories-{k}"),
                "Прелоад историй",
                dl.preload_stories,
                move |s: &mut State| s.toggle_autodl(preset, AutoDlField::PreloadStories),
                t,
            ),
            switch_row(
                &format!("autodl-calls-{k}"),
                "Меньше данных в звонках",
                dl.use_less_data_for_calls,
                move |s: &mut State| s.toggle_autodl(preset, AutoDlField::LessDataForCalls),
                t,
            ),
            cycle_row(
                &format!("autodl-photo-{k}"),
                "Макс. размер фото",
                &mb_label(dl.max_photo_file_size as i64),
                move |s: &mut State| s.cycle_autodl_size(preset, AutoDlSize::Photo),
                t,
            ),
            cycle_row(
                &format!("autodl-video-{k}"),
                "Макс. размер видео",
                &mb_label(dl.max_video_file_size),
                move |s: &mut State| s.cycle_autodl_size(preset, AutoDlSize::Video),
                t,
            ),
            cycle_row(
                &format!("autodl-other-{k}"),
                "Макс. размер файлов",
                &mb_label(dl.max_other_file_size),
                move |s: &mut State| s.cycle_autodl_size(preset, AutoDlSize::Other),
                t,
            ),
        ]));
    }
    out = out
        .child(section_label("Хранилище", t))
        .child(list_card(vec![
            switch_row(
                "opt-storage-optimizer",
                "Оптимизация хранилища",
                option_on(s, "use_storage_optimizer"),
                |s: &mut State| s.toggle_option("use_storage_optimizer"),
                t,
            ),
            switch_row(
                "opt-persistent-stats",
                "Статистика сети на диске",
                !option_on(s, "disable_persistent_network_statistics"),
                |s: &mut State| s.toggle_option("disable_persistent_network_statistics"),
                t,
            ),
        ]))
        .child(status_line(s, t));
    out
}

fn sound_label(s: &State, id: i64) -> String {
    match id {
        -1 => "По умолчанию".into(),
        0 => "Без звука".into(),
        _ => s
            .settings
            .sounds
            .iter()
            .find(|x| x.id == id)
            .map(|x| {
                if x.title.trim().is_empty() {
                    "Свой звук".to_string()
                } else {
                    x.title.clone()
                }
            })
            .unwrap_or_else(|| "Звук".into()),
    }
}

fn photo_button(_t: Theme) -> El {
    row()
        .key("account-set-photo")
        .role("button")
        .label("Сменить фото профиля")
        .w_full()
        .h(42.0)
        .radius(13.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
        .press_scale(0.98)
        .motion(motion::SNAPPY)
        .center()
        .child(
            text("Сменить фото профиля")
                .font(BTN_13)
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

fn accent_swatch(id: i32, color: Color, selected: bool) -> El {
    el().key(format!("accent-{id}"))
        .role("button")
        .label(format!("Акцентный цвет {id}"))
        .checked(selected)
        .size(26.0, 26.0)
        .radius(13.0)
        .fill(color)
        .border(
            if selected { 2.0 } else { 1.0 },
            if selected {
                Color::WHITE
            } else {
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1A)
            },
        )
        .shadow(2.0, 6.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x40))
        .press_scale(0.9)
        .motion(motion::SNAPPY)
        .on_press(move |s: &mut State| s.set_accent(id))
}

fn accent_picker(s: &State, t: Theme) -> El {
    let mut swatches = row().w_full().gap(8.0).center_y().flex_wrap();
    for id in ACCENT_IDS {
        let rgb = accent_rgb(id);
        let color = Color::srgb_u8(
            ((rgb >> 16) & 0xFF) as u8,
            ((rgb >> 8) & 0xFF) as u8,
            (rgb & 0xFF) as u8,
        );
        swatches = swatches.child(accent_swatch(id, color, s.prefs.accent_color_id == id));
    }
    for c in &s.settings.custom_accents {
        let color = Color::srgb_u8(
            ((c.rgb >> 16) & 0xFF) as u8,
            ((c.rgb >> 8) & 0xFF) as u8,
            (c.rgb & 0xFF) as u8,
        );
        swatches = swatches.child(accent_swatch(c.id, color, s.prefs.accent_color_id == c.id));
    }
    col()
        .w_full()
        .gap(10.0)
        .padding(14.0)
        .radius(16.0)
        .continuous_corners()
        .fill(card_bg())
        .border_gradient(1.0, card_top_border(), card_bottom_border())
        .child(text("Акцент приложения").font(BODY_13).color(t.text))
        .child(swatches)
        .child(
            text("Меняет цвет кнопок и ссылок RunaGram. В Telegram — для Premium.")
                .font(SMALL_12)
                .color(t.text_secondary)
                .wrap(),
        )
}

fn wallpaper_picker(s: &State, t: Theme) -> El {
    if s.media.installed_backgrounds.is_empty() {
        return col()
            .w_full()
            .padding(14.0)
            .radius(16.0)
            .continuous_corners()
            .fill(card_bg())
            .border_gradient(1.0, card_top_border(), card_bottom_border())
            .child(
                text("Обои загружаются из Telegram…")
                    .font(SMALL_12)
                    .color(t.text_secondary),
            );
    }
    let mut grid = row().w_full().gap(8.0).wrap();
    for bg in s.media.installed_backgrounds.iter().take(12) {
        let fill_color = bg
            .fill_rgb
            .map(|rgb| {
                Color::srgb_u8(
                    ((rgb >> 16) & 0xFF) as u8,
                    ((rgb >> 8) & 0xFF) as u8,
                    (rgb & 0xFF) as u8,
                )
            })
            .unwrap_or_else(|| Color::srgb_u8(0x16, 0x1B, 0x24));
        let path_clone = bg.path.clone();
        let rgb_clone = bg.fill_rgb;
        let is_selected = match (&s.media.default_wallpaper_path, &bg.path) {
            (Some(cur), Some(p)) => cur == p,
            _ => s.media.default_wallpaper_rgb.is_some() && s.media.default_wallpaper_rgb == bg.fill_rgb,
        };
        let thumb = if let Some(p) = &bg.path
            && let Some(decoded) = s.media.images.get(p, false)
        {
            el().size(56.0, 42.0)
                .radius(10.0)
                .clip_rounded(10.0)
                .pixels_fit(&decoded.pixels, SurfaceFit::Fill)
        } else {
            el().size(56.0, 42.0)
                .radius(10.0)
                .fill(fill_color)
        };
        grid = grid.child(
            el().key(format!("wp-bg-{}", bg.id))
                .role("button")
                .label(format!("Обои {}", bg.name))
                .size(56.0, 42.0)
                .radius(10.0)
                .border(
                    if is_selected { 2.0 } else { 1.0 },
                    if is_selected {
                        tg_blue()
                    } else {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16)
                    },
                )
                .press_scale(0.94)
                .motion(motion::SNAPPY)
                .on_press(move |s: &mut State| {
                    s.media.default_wallpaper_path = path_clone.clone();
                    s.media.default_wallpaper_rgb = rgb_clone;
                })
                .child(thumb),
        );
    }
    col()
        .w_full()
        .gap(10.0)
        .padding(14.0)
        .radius(16.0)
        .continuous_corners()
        .fill(card_bg())
        .border_gradient(1.0, card_top_border(), card_bottom_border())
        .child(text("Фон переписки").font(BODY_13).color(t.text))
        .child(grid)
}

fn mb_label(bytes: i64) -> String {
    let mb = bytes / (1024 * 1024);
    if mb <= 0 {
        "Без лимита".into()
    } else {
        format!("{mb} МБ")
    }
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
    let mut card = col()
        .w_full()
        .gap(10.0)
        .padding(14.0)
        .radius(16.0)
        .continuous_corners()
        .fill(card_bg())
        .border_gradient(1.0, card_top_border(), card_bottom_border());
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
            card = card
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
        .child(section_label("Соединение", t))
        .child(list_card(vec![
            switch_row(
                "opt-prefer-ipv6",
                "Предпочитать IPv6",
                option_on(s, "prefer_ipv6"),
                |s: &mut State| s.toggle_option("prefer_ipv6"),
                t,
            ),
            switch_row(
                "opt-use-pfs",
                "PFS для облачных чатов",
                option_on(s, "use_pfs"),
                |s: &mut State| s.toggle_option("use_pfs"),
                t,
            ),
            switch_row(
                "opt-quick-ack",
                "Быстрое подтверждение",
                option_on(s, "use_quick_ack"),
                |s: &mut State| s.toggle_option("use_quick_ack"),
                t,
            ),
        ]))
}

fn about_detail(t: Theme) -> El {
    col()
        .w_full()
        .gap(12.0)
        .child(list_card(vec![
            info_row("Версия", "0.1.0", t),
            info_row("Интерфейс", "Rune (Rust)", t),
            info_row("Telegram API", "TDLib 1.8.73", t),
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
    field_h(key, label, placeholder, edit, t, 38.0, on_edit)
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
        .gap(5.0)
        .child(
            text(label)
                .font(TextStyle::new(11.5, 600.0))
                .color(t.text_secondary)
                .ml(2.0),
        )
        .child(
            text_input(edit, TextStyle::new(13.5, 400.0))
                .key(key)
                .label(label)
                .placeholder(placeholder, t.text_secondary)
                .color(t.text)
                .w_full()
                .h(height)
                .px(12.0)
                .py(8.0)
                .radius(11.0)
                .continuous_corners()
                .fill(input_bg())
                .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
                .on_edit(on_edit),
        )
}

fn card_box(rows: Vec<El>) -> El {
    let mut c = col()
        .w_full()
        .gap(12.0)
        .padding(14.0)
        .radius(16.0)
        .continuous_corners()
        .fill(card_bg())
        .border_gradient(1.0, card_top_border(), card_bottom_border());
    for r in rows {
        c = c.child(r);
    }
    c
}

fn list_card(rows: Vec<El>) -> El {
    let mut card = col()
        .w_full()
        .radius(16.0)
        .continuous_corners()
        .fill(card_bg())
        .border_gradient(1.0, card_top_border(), card_bottom_border())
        .clip_rounded(16.0);
    for (i, r) in rows.into_iter().enumerate() {
        if i > 0 {
            card = card.child(el().w_full().h(1.0).ml(16.0).mr(16.0).fill(hairline()));
        }
        card = card.child(r);
    }
    card
}

fn section_label(text_val: &str, _t: Theme) -> El {
    text(text_val.to_uppercase())
        .font(TextStyle::new(11.0, 700.0))
        .color(Color::srgba_u8(0xA9, 0xB4, 0xC4, 0xDD))
        .ml(4.0)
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
        .h(50.0)
        .px(16.0)
        .gap(10.0)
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
    let (w, h, k) = (40.0, 24.0, 18.0);
    let inset = (h - k) / 2.0;
    el().size(w, h)
        .radius(h / 2.0)
        .fill(if on {
            tg_blue()
        } else {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16)
        })
        .border(
            1.0,
            if on {
                tg_blue()
            } else {
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C)
            },
        )
        .motion(motion::SNAPPY)
        .child(
            el().size(k, k)
                .radius(k / 2.0)
                .absolute(if on { w - k - inset } else { inset }, inset)
                .fill(Color::WHITE)
                .shadow(1.0, 3.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x55)),
        )
}

fn primary_btn(key: &'static str, label: &'static str, action: fn(&mut State)) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .grow(1.0)
        .h(40.0)
        .radius(12.0)
        .continuous_corners()
        .fill(tg_blue())
        .hover(tg_blue().alpha(0.88))
        .press_scale(0.97)
        .motion(motion::SNAPPY)
        .shadow(4.0, 12.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x30))
        .center()
        .child(text(label).font(BTN_13).color(Color::WHITE))
        .on_press(action)
}

fn primary_wide(key: &'static str, label: &'static str, action: fn(&mut State)) -> El {
    primary_btn(key, label, action)
}

fn secondary_btn<F: Fn(&mut State) + 'static>(
    key: &str,
    label: &'static str,
    action: F,
) -> El {
    el().key(key.to_string())
        .role("button")
        .label(label)
        .grow(1.0)
        .h(40.0)
        .radius(12.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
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
        .h(34.0)
        .px(10.0)
        .gap(3.0)
        .radius(12.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x09))
        .hover(hover_bg())
        .press_scale(0.96)
        .motion(motion::SNAPPY)
        .center_y()
        .on_press(|s: &mut State| s.select_settings_tab(SettingsTab::Root))
        .child(chevron_left(tg_blue()))
        .child(text("Назад").font(TextStyle::new(13.0, 500.0)).color(tg_blue()))
}

fn close_small(t: Theme) -> El {
    el()
        .key("settings-pane-close")
        .role("button")
        .label("Закрыть настройки")
        .size(32.0, 32.0)
        .radius(16.0)
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
        .press_scale(0.94)
        .motion(motion::SNAPPY)
        .center()
        .child(close_icon(t.text_secondary))
        .on_press(|s: &mut State| s.close_settings())
}

fn tab_icon(tab: SettingsTab, color: Color) -> El {
    match tab {
        SettingsTab::Root => info_icon(color),
        SettingsTab::Account => person_icon(color),
        SettingsTab::Privacy => lock_icon(color),
        SettingsTab::Devices => devices_icon(color),
        SettingsTab::Appearance => sliders_icon(color),
        SettingsTab::Chats => chat_icon(color),
        SettingsTab::Notifications => bell_icon(color),
        SettingsTab::Data => data_icon(color),
        SettingsTab::Proxy => globe_icon(color),
        SettingsTab::About => info_icon(color),
    }
}

fn lock_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M6.0 9.0 L14.0 9.0 C14.6 9.0 15.0 9.4 15.0 10.0 L15.0 15.5 C15.0 16.1 14.6 16.5 14.0 16.5 L6.0 16.5 C5.4 16.5 5.0 16.1 5.0 15.5 L5.0 10.0 C5.0 9.4 5.4 9.0 6.0 9.0 Z",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg(
            "M7.2 9.0 L7.2 6.8 C7.2 5.2 8.4 4.0 10.0 4.0 C11.6 4.0 12.8 5.2 12.8 6.8 L12.8 9.0",
            1.4,
            LineCap::Round,
            color,
        );
    el().size(20.0, 20.0).shape(s)
}

fn devices_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M3.5 4.5 L13.0 4.5 C13.5 4.5 13.8 4.8 13.8 5.3 L13.8 12.5 C13.8 13.0 13.5 13.3 13.0 13.3 L3.5 13.3 C3.0 13.3 2.7 13.0 2.7 12.5 L2.7 5.3 C2.7 4.8 3.0 4.5 3.5 4.5 Z",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M6.2 16.2 L10.3 16.2", 1.4, LineCap::Round, color)
        .stroke_svg(
            "M11.8 7.0 L16.0 7.0 C16.4 7.0 16.7 7.3 16.7 7.7 L16.7 14.3 C16.7 14.7 16.4 15.0 16.0 15.0 L11.8 15.0 C11.4 15.0 11.1 14.7 11.1 14.3 L11.1 7.7 C11.1 7.3 11.4 7.0 11.8 7.0 Z",
            1.4,
            LineCap::Round,
            color,
        );
    el().size(20.0, 20.0).shape(s)
}

fn data_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M4.5 5.5 C4.5 4.4 7.0 3.5 10.0 3.5 C13.0 3.5 15.5 4.4 15.5 5.5 C15.5 6.6 13.0 7.5 10.0 7.5 C7.0 7.5 4.5 6.6 4.5 5.5 Z",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg(
            "M4.5 5.5 L4.5 14.5 C4.5 15.6 7.0 16.5 10.0 16.5 C13.0 16.5 15.5 15.6 15.5 14.5 L15.5 5.5",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg(
            "M4.5 10.0 C4.5 11.1 7.0 12.0 10.0 12.0 C13.0 12.0 15.5 11.1 15.5 10.0",
            1.4,
            LineCap::Round,
            color,
        );
    el().size(20.0, 20.0).shape(s)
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
