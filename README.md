<div align="center">
  <img src="RunaGram/logo.png" alt="RunaGram" width="120" height="120" />
  <h1>RunaGram</h1>
  <p>Нативный GPU-рендеримый Telegram-клиент на <strong>Rust</strong>, <strong>Rune</strong> и <strong>TDLib</strong>.</p>
</div>

## Возможности

- **Нативный UI на GPU** — кастомное frameless-окно, плавающие Liquid Glass пилюли (`BackdropBlur`), шрифт `Inter`, плавные пружинные анимации и `virtual_rows` для длинных списков.
- **Чаты и папки** — реальные папки Telegram (`updateChatFolders` / `chatListFolder`), закрепы (`updateChatPosition`), статусы онлайн, индикаторы набора текста, автопрочтение, глобальный поиск (`searchPublicChats`).
- **Вход и мультиаккаунты** — лого RunaGram на стартовом экране, автоформатирование номера (`+x-xxx-xxx-xx-xx` / `+xx-xxx-xxx-xx-xx` с сохранением курсора) и нативные цветные флаги стран по коду. Несколько независимых TDLib-клиентов в одном процессе: общий поток `td_receive` со строгой маршрутизацией по `@client_id`, безопасный возврат к авторизованному аккаунту без сброса экрана кода/2FA, корректное восстановление при `authorizationStateClosed`, **желейный drag-and-drop** перестановки аккаунтов (`Spring::bouncy` + `BackdropBlur`, 1-й аккаунт открывается при запуске). Метаданные хранятся в `runa_accounts.json`.
- **Сообщения и вложения** — компактные баблы со временем в одну строку и компактными реплаями, контекстное меню по **ПКМ** (быстрые реакции, ответить, изменить, закрепить, удалить у себя / у всех), **анимированные `.tgs` эмодзи Telegram** через `getAnimatedEmoji` (`EmojiAnimStore` на `rasterlottie`, реакции проигрываются 1 раз и повторяются при клике), **вставка из буфера `Ctrl+V`** (файлы `CF_HDROP`, видео, скриншоты `PNG`/`CF_DIB` с встроенным PNG-кодировщиком), превью-черновик над полем ввода (только превью для фото/видео, короткое имя для файлов), отправка видео через `inputMessageVideo` и кружок прогресса загрузки (`updateFile`), честные галочки отправки/прочтения.
- **Кастомные обои и список чатов** — подгрузка обоев чатов (`updateDefaultBackground`, `updateChatBackground`, `chat.background`), Liquid Glass хедер и поле ввода (`BackdropBlur`, `continuous_corners`), иконка выключенного звука у чатов/каналов и синий/серый бейдж непрочитанных в зависимости от уведомлений.
- **Видеоплеер** — минималистичный нативный плеер на `rune::Player` (Media Foundation / WASAPI): чистое превью-сообщение с длительностью сверху слева и временем снизу справа, открытие с начала и со звуком, компактный плавающий стеклянный HUD под видео (звук, play/pause, качество, скорость `0.5×–2×`, скраббар, автоскрытие во время игры), закрытие по `Esc` и клавиши `Space`, `←`/`→`, `M`.
- **Профили и подарки** — полноразмерная страница профиля с чатами слева, информацией (`О себе`, телефон, `@username`, день рождения), вкладками **Подарки / Медиа / Файлы / ГС / Ссылки**, виртуализированной сеткой подарков, распаковкой `.tgs` через `rune-deflate` и растровым рендером Lottie, плюс модальное окно подарка (отправитель или `Аноним`, дата, стоимость, сообщение). Для **групп и каналов** — рабочие кнопки вместо заглушек: звук вкл/выкл (`setChatNotificationSettings`), вступление/выход (`joinChat` / `leaveChat`), переход в обсуждение канала (`linked_chat_id`), копирование приглашательной ссылки в буфер, счётчик подписчиков/участников и `@username`, бейдж `@` непрочитанных упоминаний в списке чатов. Секция **«Уведомления этого чата»** (`chatNotificationSettings` + `updateChatNotificationSettings`), а для админов с `can_change_info` — редактирование названия/описания (`setChatTitle` / `setChatDescription`), права участников (`setChatPermissions`) и список участников (`getSupergroupMembers` / `basicGroupFullInfo.members` с резолвом имён через `getUser`).
- **Настройки** — левая панель вместо списка чатов (как в Telegram Desktop): поиск по разделам, карточка профиля, плоский список с подсказками справа. Возврат к чатам — крестик в шапке, «Назад» или `Esc`. Разделы: **Аккаунт** (`getMe` / `getUserFullInfo` / `setName` / `setUsername` / `setBio` / `setBirthdate` / `setProfilePhoto` с выбором файла через нативный диалог Rune; опасная зона — `logOut` и `deleteAccount` с подтверждением и полем 2FA-пароля), **Приватность** (`getUserPrivacySettingRules` / `setUserPrivacySettingRules` по 10 настройкам, `get/setReadDatePrivacySettings`, `get/setNewChatPrivacySettings`, `get/setAccountTtl`), **Устройства** (`getActiveSessions`, `terminateSession`, `terminateAllOtherSessions`, `setInactiveSessionTtl`), **Оформление** (точка «в сети», анимации подарков, `disable_animated_emoji`, акцентный цвет приложения + `setAccentColor` с сохранением в `prefs.json`, включая кастомные цвета из `updateAccentColors`), **Чаты** (компактный список, папки, счётчик, время, галочки — `prefs.json`; `get/setArchiveChatListSettings`, `get/setDefaultMessageAutoDeleteTime`, `setDefaultReactionType`), **Уведомления и звуки** (`get/setScopeNotificationSettings` + `updateScopeNotificationSettings` по трём scope, выбор звука и звука историй из `getSavedNotificationSounds`, `disable_contact_registered_notifications`, `disable_sent_scheduled_message_notifications`), **Данные и память** (`getAutoDownloadSettingsPresets` / `setAutoDownloadSettings` для Wi-Fi, мобильной сети и роуминга (включая лимиты размеров фото/видео/файлов), `use_storage_optimizer`, `disable_persistent_network_statistics`), **Сеть и прокси** (`SOCKS5` / `HTTP` / `MTProto`, `disableProxy`, `prefer_ipv6`, `use_pfs`, `use_quick_ack`) и **О приложении**. На экране входа настройки прокси открываются модальным окном.

## Стек

- **Язык:** Rust (edition 2024)
- **UI-фреймворк:** [`anomalyco/rune`](https://github.com/anomalyco/rune) (`vendor/rune`)
- **Telegram API:** TDLib `1.8.73` (`libtdjson.dll`)
- **Lottie / `.tgs`:** `rune-deflate` + `rune::LottieCache`

## Структура проекта

```text
RunaGram/
├── Cargo.toml
├── logo.png
├── docs/
│   └── td_api.tl        # TL-схема TDLib
├── src/
│   ├── main.rs          # Точка входа, view, горячие клавиши (Esc)
│   ├── state/           # Состояние по доменам (auth, sidebar, chat, profile, media, settings, proxy) и обработка событий TDLib
│   ├── tdlib/           # Обёртка над libtdjson: types, client, session, parse/updates
│   ├── media.rs         # Фоновый декодер изображений и LottieStore (.tgs/.json)
│   ├── sidebar.rs       # Список чатов, реальные папки, закрепы, поиск
│   ├── chat_pane.rs     # Окно чата, плавающие пилюли, composer
│   ├── bubble.rs        # Баблы, цитаты ответов, реакции, галочки
│   ├── profile_panel.rs # Полноразмерный профиль, вкладки и сетка подарков
│   ├── overlays.rs      # Лайтбокс фото и модалка подарка
│   ├── settings_panel.rs # Панель настроек в сайдбаре: список с поиском и разделы
│   ├── auth_view.rs     # Экраны входа (телефон, код, 2FA, QR)
│   ├── title_bar.rs     # Кастомный frameless title bar с логотипом
│   ├── format.rs        # Локальное время, даты, размеры файлов
│   ├── paths.rs         # Поиск ресурсов и DLL
│   ├── proxy.rs         # Загрузка/сохранение настроек прокси
│   ├── demo.rs          # Фикстуры для headless-снепшотов (--snap)
│   └── clipboard.rs     # Нативное чтение буфера обмена Windows (CF_HDROP / PNG / CF_DIB -> PNG)
└── vendor/              # Локальные зависимости (rune, tdlib) — не в git
```

## Быстрый старт

1. Положи `tdlib.config.json` (с `api_id` и `api_hash` с [my.telegram.org](https://my.telegram.org)) в `RunaGram/`:
   ```json
   {
     "api_id": 123456,
     "api_hash": "your_api_hash",
     "database_directory": "tdlib_data",
     "files_directory": "tdlib_files"
   }
   ```
2. Убедись, что `vendor/rune` и `vendor/tdlib` (с `libtdjson.dll`) находятся в `RunaGram/vendor/`.
3. Запусти:
   ```powershell
   cargo run --manifest-path RunaGram\Cargo.toml
   ```

## Headless-снепшоты UI

Для быстрой визуальной проверки экранов без входа в аккаунт:

```powershell
cargo build --manifest-path RunaGram\Cargo.toml
RunaGram\target\debug\runagram.exe --snap chats.png --scene chats
```

Доступные сцены: `auth`, `chats`, `search`, `profile`, `gift`, `proxy`, `settings-list`, `settings`, `notifications`, `appearance`, `about`.

## Milestone и цели (Roadmap)

### Выполнено
- [x] Нативный GPU UI на Rune с Liquid Glass хедером и полем ввода
- [x] Авторизация с лого, автоформатированием номера и цветными флагами стран
- [x] Мультиаккаунты: строгая маршрутизация `td_receive`, сохранение экрана кода/2FA при возврате, безопасный выход, желейный drag-and-drop порядка (`runa_accounts.json`)
- [x] Компактные баблы/реплаи, контекстное меню по ПКМ (удалить у себя / у всех), анимированные `.tgs`-эмодзи Telegram (`getAnimatedEmoji`)
- [x] Вставка файлов/видео/скринов по `Ctrl+V` с встроенным `CF_DIB → PNG` кодировщиком, черновик вложений и кружок прогресса загрузки
- [x] Минималистичный видеоплеер с HUD под видео (скорость, качество, скраббар, автоскрытие, `Esc`)
- [x] Иконки выключенного звука и цветные (синий/серый) бейджи непрочитанных, парсинг кастомных обоев чатов

### Следующие цели
- [ ] **Inline-видео в чате:** кэш тихих зацикленных `rune::Player` (ограниченный пул) для автовоспроизведения превью без звука прямо в пузырях
- [ ] **Полный цикл кастомных обоев:** поддержка `backgroundTypePattern` / `backgroundTypeFill` и явный запрос обоев через `getInstalledBackgrounds` + выбор обоев в настройках «Оформление»
- [ ] **Пересылка и мультивыбор сообщений:** `forwardMessages`, выделение нескольких сообщений, копирование текста в буфер (`Ctrl+C`)
- [ ] **Голосовые сообщения и кружочки:** воспроизведение OGG/Opus (`waveform`), скорость `1.5×`/`2×` и запись голосовых
- [ ] **Стикеры и кастомные эмодзи:** панель стикеров/эмодзи и рендер `custom_emoji_ids` (`getCustomEmojiStickers`) внутри текста сообщений
- [ ] **Прогресс загрузки медиа и предзагрузка:** общий индикатор скачивания/выгрузки для видео и документов с кнопкой отмены
- [ ] **Уведомления Windows:** нативные toast-уведомления для не-замученных чатов с переходом к чату по клику
- [ ] **Рефакторинг крупных модулей:** разбить `settings_panel.rs`, `profile_panel.rs` и `tdlib/parse/updates.rs` на более компактные подмодули и переименовать пути данных `TelegGo` → `RunaGram` с мягкой миграцией

## Безопасность

Файлы `tdlib.config.json`, `tdlib_data/`, `tdlib_files/` и `proxy.json` исключены из git через `.gitignore`. Не публикуй их в репозитории.
