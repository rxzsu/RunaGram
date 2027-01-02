use super::*;
use super::icons::*;

/// iOS-style navigation rows: 29×29 rounded colour tiles + label, selected row
/// with a quiet tint (no saturated pill, no glow).
pub(super) fn nav_list(s: &State, t: Theme) -> El {
    let query = s.settings.query.text.trim().to_lowercase();

    let mut list = col()
        .key("settings-nav-list")
        .w_full()
        .px(10.0)
        .pt(2.0)
        .pb(10.0)
        .gap(1.0);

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
                        .color(secondary_label()),
                ),
        );
    }

    for (idx, (tab, title, _, group)) in filtered.iter().enumerate() {
        if idx > 0 {
            let prev = filtered[idx - 1].3;
            if prev != *group {
                list = list.child(
                    el().key(format!("settings-gap-{idx}"))
                        .w_full()
                        .h(16.0),
                );
            }
        }
        let hint = row_hint(*tab, s);
        list = list.child(nav_row(*tab, title, hint, s, t));
    }

    if query.is_empty() {
        list = list.child(
            el().key("settings-nav-logout-gap").w_full().h(16.0),
        );
        list = list.child(
            row()
                .key("settings-nav-logout")
                .role("button")
                .label("Выйти из аккаунта")
                .w_full()
                .h(42.0)
                .px(10.0)
                .gap(11.0)
                .center_y()
                .radius(10.0)
                .hover(Color::srgba_u8(0xFF, 0x45, 0x3A, 0x10))
                .press(Color::srgba_u8(0xFF, 0x45, 0x3A, 0x1A))
                .motion(motion::SNAPPY)
                .on_press(|s: &mut State| {
                    s.settings.tab = SettingsTab::Account;
                    s.request_confirm(SettingsConfirm::Logout);
                })
                .child(logout_icon(Color::srgb_u8(0xFF, 0x69, 0x60)))
                .child(
                    text(s.i18n.tr("lng_settings_logout", "Выйти из аккаунта"))
                        .font(TextStyle::new(14.0, 400.0))
                        .color(Color::srgb_u8(0xFF, 0x45, 0x3A)),
                ),
        );
    }

    list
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
        SettingsTab::About => env!("CARGO_PKG_VERSION").into(),
        _ => String::new(),
    }
}

fn nav_row(tab: SettingsTab, title: &str, hint: String, s: &State, t: Theme) -> El {
    let active = if s.settings.tab == SettingsTab::Root {
        SettingsTab::Account
    } else {
        s.settings.tab
    };
    let selected = active == tab;
    let mut r = row()
        .key(format!("settings-nav-item-{}", tab.key()))
        .role("button")
        .label(title)
        .w_full()
        .h(42.0)
        .px(10.0)
        .gap(11.0)
        .center_y()
        .radius(10.0)
        .continuous_corners()
        .motion(motion::SNAPPY);
    r = if selected {
        r.fill(Color::srgb_u8(0x1C, 0x1C, 0x1E))
            .border(0.5, hairline())
            .press_scale(0.98)
    } else {
        r.hover(hover_bg()).press(press_bg())
    };
    r = r
        .on_press(move |s: &mut State| s.select_settings_tab(tab))
        .child(tab_icon(tab, icon_color()))
        .child(
            text(title.to_string())
                .font(TextStyle::new(14.0, 500.0))
                .color(t.text),
        )
        .child(el().grow(1.0));
    if !hint.is_empty() {
        r = r.child(
            text(hint)
                .font(SMALL_12)
                .color(secondary_label()),
        );
    }
    r
}

fn logout_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M8.0 3.5 L4.5 3.5 C3.9 3.5 3.5 3.9 3.5 4.5 L3.5 15.5 C3.5 16.1 3.9 16.5 4.5 16.5 L8.0 16.5",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M12.5 6.5 L16.0 10.0 L12.5 13.5", 1.4, LineCap::Round, color)
        .stroke_svg("M16.0 10.0 L7.5 10.0", 1.4, LineCap::Round, color);
    el().size(18.0, 18.0).shape(s)
}
