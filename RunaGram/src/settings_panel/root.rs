use super::*;
use super::icons::*;

pub(super) fn root_list(s: &State, t: Theme, show_close: bool) -> El {
    let query = s.settings.query.text.trim().to_lowercase();

    let mut header = row()
        .w_full()
        .h(58.0)
        .px(16.0)
        .center_y()
        .child(text(s.i18n.tr("lng_menu_settings", "Настройки")).font(TITLE_20).color(t.text));
    header = header.justify_between().child(close_small(t));
    let _ = show_close;

    let search = row().w_full().px(12.0).pb(12.0).child(
        text_input(&s.settings.query, TextStyle::new(13.5, 400.0))
            .selection_style(crate::state::selection_style())
            .key("settings-search")
            .label("Поиск настроек")
            .placeholder(s.i18n.tr("lng_dlg_filter", "Поиск настроек…"), t.text_secondary)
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
            s.i18n.tr("lng_settings_my_account", "Аккаунт"),
            "аккаунт профиль имя фамилия ник username био о себе",
            0usize,
        ),
        (
            SettingsTab::Privacy,
            s.i18n.tr("lng_settings_section_privacy", "Приватность"),
            "приватность видимость статус фото номер био дата рождения звонки приглашения прочтение новые чаты ttl удаление аккаунта",
            0,
        ),
        (
            SettingsTab::Devices,
            s.i18n.tr("lng_settings_section_devices", "Устройства"),
            "устройства сеансы сессии завершить активные сеансы безопасность",
            0,
        ),
        (
            SettingsTab::Appearance,
            s.i18n.tr("lng_settings_appearance", "Оформление"),
            "оформление внешний вид тема цвет чаты время галочки подарки анимации",
            0,
        ),
        (
            SettingsTab::Chats,
            s.i18n.tr("lng_settings_section_chat_settings", "Чаты"),
            "чаты список папки непрочитанные значки компактный время галочки",
            0,
        ),
        (
            SettingsTab::Notifications,
            s.i18n.tr("lng_settings_section_notify", "Уведомления и звуки"),
            "уведомления звук звуки баннеры превью текст",
            0,
        ),
        (
            SettingsTab::Data,
            s.i18n.tr("lng_settings_section_advanced", "Данные и память"),
            "данные память автозагрузка медиа видео аудио истории звонки хранилище статистика",
            0,
        ),
        (
            SettingsTab::Stars,
            "Мои звёзды".to_string(),
            "звезды звёзды telegram stars баланс операции подписки подарки",
            1,
        ),
        (
            SettingsTab::Proxy,
            s.i18n.tr("lng_settings_proxy", "Сеть и прокси"),
            "сеть прокси socks5 http mtproto сервер порт интернет",
            1,
        ),
        (
            SettingsTab::About,
            s.i18n.tr("lng_settings_about", "О приложении"),
            "о приложении версия сборка runagram информация",
            1,
        ),
    ];

    let filtered: Vec<_> = catalog
        .iter()
        .filter(|(_tab, title, keys, _)| {
            query.is_empty() || title.to_lowercase().contains(&query) || keys.contains(&query)
        })
        .cloned()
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

    if query.is_empty() {
        list = list
            .child(
                el().key("settings-logout-gap")
                    .w_full()
                    .h(8.0)
                    .fill(input_bg()),
            )
            .child(
                row()
                    .key("settings-root-logout")
                    .role("button")
                    .label("Выйти из аккаунта")
                    .w_full()
                    .h(46.0)
                    .px(16.0)
                    .center_y()
                    .justify_between()
                    .hover(Color::srgba_u8(0xFF, 0x45, 0x3A, 0x16))
                    .on_press(|s: &mut State| {
                        s.settings.tab = SettingsTab::Account;
                        s.request_confirm(SettingsConfirm::Logout);
                    })
                    .child(
                        text(s.i18n.tr("lng_settings_logout", "Выйти из аккаунта"))
                            .font(TextStyle::new(13.5, 500.0))
                            .color(Color::srgb_u8(0xFF, 0x69, 0x60)),
                    ),
            );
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
                    text(concat!("RunaGram ", env!("CARGO_PKG_VERSION")))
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
        SettingsTab::Chats => s.prefs.chat_density_label().into(),
        SettingsTab::Devices => {
            if s.settings.sessions_loaded {
                format!("{}", s.settings.sessions.len())
            } else {
                String::new()
            }
        }
        SettingsTab::Stars => {
            if !s.settings.star_count_loaded {
                String::new()
            } else if s.settings.nanostar_count > 0 {
                let frac = (s.settings.nanostar_count / 100_000_000).clamp(1, 9);
                format!("{},{frac}", s.settings.star_count)
            } else {
                s.settings.star_count.to_string()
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
            .pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown)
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
