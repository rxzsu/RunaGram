use super::*;
use super::icons::*;

/// Full-text settings index: label + keywords + destination tab + icon key.
struct Entry {
    tab: SettingsTab,
    label: &'static str,
    keys: &'static str,
    icon: &'static str,
}

fn catalog() -> Vec<Entry> {
    use SettingsTab::*;
    let mut v = vec![
        // Аккаунт
        Entry { tab: Account, label: "Имя", keys: "имя first name профиль", icon: "account-name" },
        Entry { tab: Account, label: "Фамилия", keys: "фамилия last name профиль", icon: "account-name" },
        Entry { tab: Account, label: "Имя пользователя", keys: "username ник @ логин", icon: "account-username" },
        Entry { tab: Account, label: "О себе", keys: "био bio описание", icon: "account-bio" },
        Entry { tab: Account, label: "Номер телефона", keys: "телефон номер phone", icon: "account-phone" },
        Entry { tab: Account, label: "Дата рождения", keys: "дата рождения birthday возраст", icon: "account-birthdate" },
        Entry { tab: Account, label: "Сменить фото профиля", keys: "фото аватар картинка", icon: "account-photo" },
        Entry { tab: Account, label: "Пароль и безопасность", keys: "2fa пароль код пароль код-пароль", icon: "account-password" },
        Entry { tab: Account, label: "Выйти из аккаунта", keys: "выход logout", icon: "logout" },
        Entry { tab: Account, label: "Удалить аккаунт", keys: "удалить аккаунт delete", icon: "delete" },
        // Приватность
        Entry { tab: Privacy, label: "Время прочтения", keys: "прочтение read date галочки", icon: "privacy-read-date" },
        Entry { tab: Privacy, label: "Писать первыми могут все", keys: "новые чаты new chats", icon: "privacy-new-chats" },
        Entry { tab: Privacy, label: "Удаление при неактивности", keys: "неактивность ttl удаление аккаунта", icon: "privacy-account-ttl" },
        Entry { tab: Privacy, label: "Код-пароль (локальный)", keys: "локальный пин пароль код блокировка", icon: "privacy-code" },
        Entry { tab: Privacy, label: "Платные сообщения от незнакомцев", keys: "платные сообщения звезды paid stars", icon: "stars" },
        Entry { tab: Privacy, label: "Облачный пароль", keys: "облачный пароль синхронизация", icon: "privacy-cloud-pw" },
        Entry { tab: Privacy, label: "Почта для входа", keys: "почта email восстановление", icon: "privacy-recovery-email" },
        Entry { tab: Privacy, label: "Чёрный список", keys: "чёрный список заблокированные блок", icon: "privacy-blacklist" },
        Entry { tab: Privacy, label: "Авторизованные сайты", keys: "сайты websites вход сессии", icon: "privacy-connected-sites" },
        Entry { tab: Privacy, label: "Удалить аккаунт", keys: "удалить аккаунт", icon: "privacy-delete-account" },
        // Устройства
        Entry { tab: Devices, label: "Активные сеансы", keys: "устройства сессии сеансы terminating", icon: "devices" },
        Entry { tab: Devices, label: "Завершить остальные сеансы", keys: "завершить все устройства", icon: "devices" },
        Entry { tab: Devices, label: "Завершать неактивные через", keys: "неактивные сеансы ttl", icon: "devices-inactive-ttl" },
        Entry { tab: Devices, label: "Приём звонков на устройстве", keys: "звонки сеанс calls", icon: "session-calls" },
        Entry { tab: Devices, label: "Секретные чаты на устройстве", keys: "секретные чаты сеанс secret", icon: "session-secret" },
        // Оформление
        Entry { tab: Appearance, label: "Точка «в сети»", keys: "онлайн статусвидимость", icon: "pref-online-dot" },
        Entry { tab: Appearance, label: "Анимации подарков", keys: "подарки анимация", icon: "pref-gift-animations" },
        Entry { tab: Appearance, label: "Анимированные эмодзи", keys: "эмодзи стикеры анимация", icon: "opt-animated-emoji" },
        Entry { tab: Appearance, label: "Акцентный цвет", keys: "цвет акцент тема палитра", icon: "appearance-color" },
        Entry { tab: Appearance, label: "Фон переписки", keys: "обои фон чаты", icon: "appearance-wallpaper" },
        Entry { tab: Appearance, label: "Язык TDLib", keys: "язык locale lang", icon: "appearance-lang" },
        Entry { tab: Appearance, label: "Масштаб шрифта", keys: "шрифт масштаб размер текста font scale", icon: "pref-font-scale" },
        Entry { tab: Appearance, label: "Энергосбережение", keys: "энергосбережение батарея gif видео стикеры блюр power saving", icon: "pref-power-blur" },
        // Чаты
        Entry { tab: Chats, label: "Расстояние между чатами", keys: "плотность размер список", icon: "pref-chat-density" },
        Entry { tab: Chats, label: "Скорость прокрутки тачпада", keys: "скролл тачпад скорость trackpad scroll", icon: "pref-trackpad-scroll" },
        Entry { tab: Chats, label: "Папки чатов", keys: "папки folder", icon: "pref-show-folders" },
        Entry { tab: Chats, label: "Теги папок (Premium)", keys: "теги папок tags premium", icon: "chats-folder-tags" },
        Entry { tab: Chats, label: "Часто используемые чаты", keys: "топ чаты недавние контакты top chats", icon: "opt-top-chats" },
        Entry { tab: Chats, label: "Счётчик непрочитанных", keys: "непрочитанные бейдж счётчик", icon: "pref-unread-badges" },
        Entry { tab: Chats, label: "Время последнего сообщения", keys: "время сообщение", icon: "pref-chat-time" },
        Entry { tab: Chats, label: "Галочки прочтения", keys: "галочки чекмарки прочтение", icon: "pref-read-ticks" },
        Entry { tab: Chats, label: "Архивировать неизвестных", keys: "архив неизвестные", icon: "archive-unknown" },
        Entry { tab: Chats, label: "Не возвращать из архива", keys: "архив неозвученные", icon: "archive-unmuted" },
        Entry { tab: Chats, label: "Чаты из папок в архиве", keys: "архив папки", icon: "archive-folders" },
        Entry { tab: Chats, label: "Автоудаление сообщений", keys: "автоудаление ttl таймер", icon: "chats-auto-delete" },
        Entry { tab: Chats, label: "Реакция по умолчанию", keys: "реакция эмодзи", icon: "chats-default-reaction" },
        // Уведомления
        Entry { tab: Notifications, label: "Личные чаты (ЛС)", keys: "уведомления личные", icon: "sys-notif-private" },
        Entry { tab: Notifications, label: "Группы", keys: "уведомления группы", icon: "sys-notif-groups" },
        Entry { tab: Notifications, label: "Каналы", keys: "уведомления каналы", icon: "sys-notif-channels" },
        Entry { tab: Notifications, label: "Звук уведомлений", keys: "звукзвук sound", icon: "sys-notif-sound" },
        Entry { tab: Notifications, label: "Реакции на сообщения", keys: "реакции уведомления", icon: "notif-rx-msg" },
        Entry { tab: Notifications, label: "Реакции на истории", keys: "реакции истории stories", icon: "notif-rx-story" },
        Entry { tab: Notifications, label: "Голоса в опросах", keys: "опросы голоса poll", icon: "notif-rx-poll" },
        Entry { tab: Notifications, label: "Показывать имя и эмодзи", keys: "превью уведомления имя", icon: "notif-rx-preview" },
        Entry { tab: Notifications, label: "Контакт зарегистрировался", keys: "контакт регистрация", icon: "opt-contact-registered" },
        Entry { tab: Notifications, label: "Отложенные сообщения", keys: "отложенные send scheduled", icon: "opt-scheduled-sent" },
        Entry { tab: Notifications, label: "Игнорировать глобальный mute", keys: "игнорировать беззвучный mute", icon: "opt-ignore-default-mute" },
        Entry { tab: Notifications, label: "Сбросить все настройки уведомлений", keys: "сбросить уведомления reset", icon: "notif-reset-all" },
        // Данные и память
        Entry { tab: Data, label: "Автозагрузка медиа", keys: "автозагрузка медиа данные", icon: "autodl-enabled" },
        Entry { tab: Data, label: "Прелоад видео", keys: "видео предзагрузка", icon: "autodl-videos" },
        Entry { tab: Data, label: "Прелоад следующего аудио", keys: "аудио музыка прелоад", icon: "autodl-audio" },
        Entry { tab: Data, label: "Прелоад историй", keys: "истории stories", icon: "autodl-stories" },
        Entry { tab: Data, label: "Меньше данных в звонках", keys: "звонки экономия трафика", icon: "autodl-calls" },
        Entry { tab: Data, label: "Макс. размер фото", keys: "фото лимит размер", icon: "autodl-photo" },
        Entry { tab: Data, label: "Макс. размер видео", keys: "видео лимит размер", icon: "autodl-video" },
        Entry { tab: Data, label: "Оптимизация хранилища", keys: "хранилище оптимизация память", icon: "opt-storage-optimizer" },
        Entry { tab: Data, label: "Статистика сети на диске", keys: "статистика сеть диск", icon: "opt-persistent-stats" },
        Entry { tab: Data, label: "Кэш TDLib", keys: "кэш очистить память", icon: "data-cache" },
        Entry { tab: Data, label: "Автосохранение фото и видео", keys: "автосохранение галерея autosave фото видео", icon: "autosave-photos" },
        Entry { tab: Data, label: "Битрейт загрузки видео", keys: "битрейт видео качество bitrate", icon: "autodl-bitrate" },
        Entry { tab: Data, label: "Использование сети", keys: "статистика сети трафик отправлено получено", icon: "net-stats" },
        // Звёзды
        Entry { tab: Stars, label: "Баланс Telegram Stars", keys: "звёзды stars баланс", icon: "stars" },
        Entry { tab: Stars, label: "История операций", keys: "история операции звёзды", icon: "stars-history" },
        Entry { tab: Stars, label: "Мои подписки", keys: "подписки stars", icon: "stars-subscriptions" },
        // Сеть и прокси
        Entry { tab: Proxy, label: "Добавить прокси", keys: "прокси socks5 http mtproto", icon: "proxy" },
        Entry { tab: Proxy, label: "Предпочитать IPv6", keys: "ipv6 сеть", icon: "opt-prefer-ipv6" },
        Entry { tab: Proxy, label: "PFS для облачных чатов", keys: "pfs шифрование облачные чаты", icon: "opt-use-pfs" },
        Entry { tab: Proxy, label: "Быстрое подтверждение", keys: "быстрое подтверждение ack", icon: "opt-quick-ack" },
        // О приложении
        Entry { tab: About, label: "Проверить обновления", keys: "обновления версия updater", icon: "about-updates" },
        Entry { tab: Account, label: "Юзернеймы и коллекционные имена", keys: "коллекционные юзернеймы nft username", icon: "account-username" },
        Entry { tab: Account, label: "Telegram Business — ссылки", keys: "бизнес ссылки business links", icon: "account-username" },
        Entry { tab: About, label: "Вопросы и ответы (FAQ)", keys: "faq помощь справка", icon: "about" },
        Entry { tab: About, label: "Политика конфиденциальности", keys: "политика конфиденциальность privacy policy", icon: "about" },
    ];
    for kind in PrivacyKind::ALL {
        v.push(Entry {
            tab: Privacy,
            label: kind.label(),
            keys: "приватность кто видит",
            icon: kind.key(),
        });
    }
    v
}

/// Search results shown in the detail pane while the search field is active.
pub(super) fn search_results(query: &str, t: Theme) -> El {
    let q = query.to_lowercase();
    let matches: Vec<_> = catalog()
        .into_iter()
        .filter(|e| {
            e.label.to_lowercase().contains(&q)
                || e.keys.contains(&q)
                || e.tab.label().to_lowercase().contains(&q)
        })
        .collect();

    if matches.is_empty() {
        return col()
            .w_full()
            .pt(32.0)
            .gap(10.0)
            .center()
            .child(search_icon(Color::srgb_u8(0x6E, 0x6E, 0x73)))
            .child(
                text("Ничего не найдено")
                    .font(TextStyle::new(15.0, 500.0))
                    .color(secondary_label()),
            )
            .child(
                text("Попробуйте другой запрос")
                    .font(SMALL_12)
                    .color(Color::srgb_u8(0x6E, 0x6E, 0x73)),
            );
    }

    let mut rows = Vec::new();
    for e in matches {
        let tab = e.tab;
        let icon_key = e.icon;
        let label_str = e.label;
        let section = e.tab.label().to_string();
        rows.push(
            row()
                .key(format!("settings-search-result-{}-{}", tab.key(), e.label))
                .role("button")
                .label(e.label)
                .w_full()
                .h(48.0)
                .px(16.0)
                .gap(11.0)
                .center_y()
                .hover(hover_bg())
                .press(press_bg())
                .motion(motion::SNAPPY)
                .on_press(move |s: &mut State| {
                    let key = icon_key;
                    s.settings.query = TextEdit::new("");
                    s.settings.highlighted_setting = Some(key.to_string());
                    s.select_settings_tab(tab);
                    match key {
                        "privacy-code" => s.settings.passcode_editor_open = true,
                        "privacy-cloud-pw" => s.settings.pw_editor_open = true,
                        "privacy-recovery-email" => s.settings.email_editor_open = true,
                        _ => {}
                    }
                    s.settings.status = format!("Раздел: {} → {label_str}", tab.label());
                })
                .child(row_icon(e.icon))
                .child(
                    text(e.label.to_string())
                        .font(TextStyle::new(15.0, 400.0))
                        .color(t.text),
                )
                .child(el().grow(1.0))
                .child(
                    text(section)
                        .font(TextStyle::new(12.5, 400.0))
                        .color(secondary_label()),
                )
                .child(chevron_icon(Color::srgb_u8(0x48, 0x48, 0x4A))),
        );
    }

    col()
        .w_full()
        .gap(12.0)
        .child(
            text("Найденные настройки")
                .font(TextStyle::new(12.5, 600.0))
                .color(secondary_label())
                .ml(16.0),
        )
        .child(list_card(rows))
}
