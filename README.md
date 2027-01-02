<div align="center">
  <img src="RunaGram/logo.png" alt="RunaGram" width="120" height="120" />
  <h1>RunaGram</h1>
  <p>Нативный GPU-рендеримый Telegram-клиент на <strong>Rust</strong>, <strong>Rune</strong> и <strong>TDLib</strong>.</p>
  <p>
    <a href="https://github.com/rxzsu/RunaGram/actions/workflows/ci.yml"><img src="https://github.com/rxzsu/RunaGram/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
    <a href="https://github.com/rxzsu/RunaGram/releases"><img src="https://img.shields.io/github/v/release/rxzsu/RunaGram" alt="Release" /></a>
  </p>
</div>

## Возможности

- **Нативный UI на GPU** — кастомное frameless-окно, плавающие Liquid Glass пилюли (`BackdropBlur`), шрифт `Inter`, плавные пружинные анимации и `virtual_rows` для длинных списков.
- **Чаты и папки** — реальные папки Telegram (`updateChatFolders` / `chatListFolder`), закрепы (`updateChatPosition`), перетаскивание чатов для изменения порядка (в пределах закреплённых/обычных, порядок сохраняется в `chat_order_<account_id>.json`), 4 уровня расстояния между строками в настройках, статусы онлайн, индикаторы набора текста (`chatActionTyping` / `chatActionRecordingVoiceNote`), нативная анимация «печатает…» (`Sequence`), автопрочтение, глобальный поиск (`searchPublicChats`), «Избранное» (Saved Messages), `@username`-ссылки и кликабельные `@mentions`.
- **Вход и мультиаккаунты** — лого RunaGram на стартовом экране, автоформатирование номера (`+x-xxx-xxx-xx-xx` / `+xx-xxx-xxx-xx-xx` с сохранением курсора) и нативные цветные флаги стран по коду. Несколько независимых TDLib-клиентов в одном процессе: общий поток `td_receive` со строгой маршрутизацией по `@client_id`, безопасный возврат к авторизованному аккаунту без сброса экрана кода/2FA, корректное восстановление при `authorizationStateClosed`, **желейный drag-and-drop** перестановки аккаунтов (`Spring::bouncy` + `BackdropBlur`, 1-й аккаунт открывается при запуске). Метаданные хранятся в `runa_accounts.json`.
- **Сообщения и вложения** — компактные баблы со временем в одну строку и компактными реплаями, **Markdown + Rich Text** (жирный/курсив/моноширинный, блоки кода с подсветкой, `BlockQuote`, мерцающие спойлеры, превью ссылок), контекстное меню по **ПКМ** (быстрые реакции, ответить, переслать, изменить, закрепить, копировать текст, удалить у себя / у всех), **мультивыбор** сообщений и пересылка (`forwardMessages`), **вставка из буфера `Ctrl+V`** (файлы `CF_HDROP`, видео, скриншоты `PNG`/`CF_DIB` с встроенным PNG-кодировщиком), превью-черновик над полем ввода (только превью для фото/видео, короткое имя для файлов), отправка видео через `inputMessageVideo` и честные галочки отправки/прочтения.
- **Медиа** — медиа-альбомы (`media_album_id`) единым коллажем-баблом; **запись и отправка голосовых** (кнопка микрофона в композере, `rune::Recorder` → M4A/AAC, таймер и индикатор уровня, отмена по `Esc`, отправка `inputMessageVoiceNote` с 5-битной волновой формой, `chatActionRecordingVoiceNote`); **inline-видео** прямо в пузырях (ограниченный пул `rune::Player`, автозапуск превью); модальный **видеоплеер** с плавающим стеклянным HUD под видео (звук, play/pause, скорость `0.5×–2×`, скраббар, автоскрытие, `Esc`/`Space`/`←`/`→`/`M`); **голосовые и видеокружочки** (`AudioClipPlayer` на MP3/Opus, 5-битная волновая форма, `.oga` → `.ogg`, скорость воспроизведения `1×/1.5×/2×`); **анимированные `.tgs` эмодзи и стикеры** Telegram через `tlottie` (`EmojiAnimStore`, `messageAnimatedEmoji`, реакции проигрываются 1 раз и повторяются по клику); **инлайн кастомные премиум-эмодзи** (`custom_emoji_ids`); общий **круговой индикатор прогресса** скачивания/выгрузки с кнопкой отмены (`updateFile`, `cancelDownloadFile`/`cancelUploadFile`) и прогресс в панели задач Windows; **адаптивный размер фото** по реальным пропорциям изображения (мелкие не растягиваются, панорамы и длинные скриншоты не сжимаются в тонкую полоску).
- **Пикер эмодзи, GIF и стикеров** — панель прямо в композере на данных TDLib (эмодзи, стикеры, GIF), вставка в текст и отправка стикеров.
- **Кастомные обои и список чатов** — подгрузка обоев (`updateDefaultBackground`, `updateChatBackground`, `backgroundTypePattern`/`backgroundTypeFill`, `getInstalledBackgrounds`), выбор обоев в настройках «Оформление», Liquid Glass хедер и поле ввода, иконка выключенного звука у чатов/каналов и синий/серый бейдж непрочитанных в зависимости от уведомлений, бейдж `@` непрочитанных упоминаний.
- **Профили и подарки** — полноразмерная страница профиля с чатами слева, информацией (`О себе`, телефон, `@username`, день рождения), вкладками **Подарки / Медиа / Файлы / ГС / Ссылки**, виртуализированной сеткой подарков, распаковкой `.tgs` через `rune-deflate` и рендером Lottie через `tlottie` (2× SSAA), плюс модальное окно подарка (отправитель или `Аноним`, дата, стоимость, сообщение) и NFT-карточки с градиентом и узором. Кнопка «Мой профиль», рейтинг и плейлист профиля, `updateProfileAccentColors`.
- **Форум-топики** — при выборе форум-чата список чатов остаётся на месте, а темы открываются отдельной колонкой (`getForumTopics`): иконка из `forumTopicIcon.custom_emoji_id` (кастомный эмодзи догружается через `getCustomEmojiStickers`; фолбэк — первый эмодзи названия или векторный пузырь), закреплённые/закрытые/беззвучные метки, линия раздела непрочитанных, превью последнего сообщения с синим именем отправителя, инлайн-кастомными эмодзи и галочками, время и бейджи непрочитанных/упоминаний; поиск по темам, подгрузка следующих страниц, создание темы (`createForumTopic`). Выбор темы загружает её историю (`getForumTopicHistory`) и отправляет сообщения/файлы/голосовые с `topic_id` (`messageTopicForum`), обновления — `updateForumTopic`/`updateForumTopicInfo`.
- **Группы и каналы** — рабочие кнопки вместо заглушек: звук вкл/выкл (`setChatNotificationSettings`), вступление/выход (`joinChat` / `leaveChat`), переход в обсуждение канала (`linked_chat_id`), отправка комментариев, копирование пригласительной ссылки, счётчик подписчиков/участников и `@username`. Секция «Уведомления этого чата» (`chatNotificationSettings` + `updateChatNotificationSettings`); для админов с `can_change_info` — редактирование названия/описания (`setChatTitle` / `setChatDescription`), права участников (`setChatPermissions`) и список участников (`getSupergroupMembers` / `basicGroupFullInfo.members`). Для каналов — просмотры, подписи, беззвучные посты, панель «ВКЛ./ВЫКЛ. ЗВУК» для не-админов, **недавние действия** (event log), **статистика канала** с графиками и `ForwardOrigin`.
- **Устойчивость соединения** — плавающий статус-баннер (нет сети / подключение / прокси не отвечает) с кнопками «Повторить» и «Настройки», автоматические ретраи (watchdog + переприменение прокси), переключение и отключение прокси без перезапуска, понятные ошибки сохранения настроек/аккаунтов, скрытие `api_hash` в логах TDLib.
- **Настройки** — левая панель вместо списка чатов (как в Telegram Desktop): поиск по разделам, карточка профиля, плоский список с подсказками справа. Возврат к чатам — крестик в шапке, «Назад» или `Esc`. Разделы: **Аккаунт** (`getMe` / `getUserFullInfo` / `setName` / `setUsername` / `setBio` / `setBirthdate` / `setProfilePhoto` с выбором файла через нативный диалог Rune; опасная зона — `logOut` и `deleteAccount` с подтверждением и полем 2FA-пароля), **Приватность** (`getUserPrivacySettingRules` / `setUserPrivacySettingRules` по 10 настройкам, `get/setReadDatePrivacySettings`, `get/setNewChatPrivacySettings`, `get/setAccountTtl`), **Устройства** (`getActiveSessions`, `terminateSession`, `terminateAllOtherSessions`, `setInactiveSessionTtl`), **Оформление** (точка «в сети», анимации подарков, `disable_animated_emoji`, акцентный цвет приложения + `setAccentColor` с сохранением в `prefs.json`, включая кастомные цвета из `updateAccentColors`, выбор обоев), **Чаты** (плотность/расстояние между чатами, папки, счётчик, время, галочки — `prefs.json`; `get/setArchiveChatListSettings`, `get/setDefaultMessageAutoDeleteTime`, `setDefaultReactionType`), **Уведомления и звуки** (`get/setScopeNotificationSettings` + `updateScopeNotificationSettings` по трём scope, выбор звука и звука историй из `getSavedNotificationSounds`, `disable_contact_registered_notifications`, `disable_sent_scheduled_message_notifications`), **Данные и память** (`getAutoDownloadSettingsPresets` / `setAutoDownloadSettings` для Wi-Fi, мобильной сети и роуминга, `use_storage_optimizer`, `disable_persistent_network_statistics`), **Сеть и прокси** (`SOCKS5` / `HTTP` / `MTProto`, `disableProxy`, `prefer_ipv6`, `use_pfs`, `use_quick_ack`) и **О приложении**. На экране входа настройки прокси открываются модальным окном.
- **Системные уведомления Windows** — выборочные Toast-уведомления через `rune-notify` со звуком для не-замученных чатов и переходом в нужный чат по клику.
- **Mini Apps, статусы и Gram** — открытие Telegram Mini Apps (`openWebApp`), эмодзи-статусы и Premium-звезда (`updateEmojiStatus`), кошелёк TON Gram (баланс, транзакции, стейкинг, NFT) с карточкой-модалкой, подарочные звёзды.

## Стек

- **Язык:** Rust (edition 2024)
- **UI-фреймворк:** [`anomalyco/rune`](https://github.com/anomalyco/rune) (git-сабмодуль `vendor/rune`, пин `4f880ae11408b5f8010b9a3a63694642ac927ac6`)
- **Telegram API:** TDLib `1.8.73` (`libtdjson.dll`)
- **Lottie / `.tgs`:** `rune-deflate` (gzip) + [`tlottie`](https://github.com/dkaraush/tlottie) (git-сабмодуль `vendor/tlottie`, 2× SSAA, `LottieCache`)
- **Уведомления:** `rune-notify`
- **Сборка/поставка:** `winresource` (иконка и метаданные exe), Inno Setup (`installer.iss`), CI на `windows-latest` с артефактом-установщиком `.exe`

## Структура проекта

```text
RunaGram/
├── Cargo.toml
├── logo.png
├── icon.ico
├── installer.iss         # Inno Setup установщик Windows
├── docs/
│   └── td_api.tl         # TL-схема TDLib 1.8.73
├── src/
│   ├── main.rs           # Точка входа, view(), оверлеи, горячие клавиши (Esc), прогресс в панели задач
│   ├── state/            # Состояние по доменам и обработка событий TDLib
│   │   ├── mod.rs        # State, Screen, общие типы, акцентный цвет
│   │   ├── accounts.rs   # мультиаккаунты: добавление, переключение, порядок
│   │   ├── chat.rs       # чат: сообщения, отправка, пересылка, мультивыбор
│   │   ├── connection.rs # watchdog соединения: ретраи и переприменение прокси
│   │   ├── voice.rs      # запись/отправка голосовых, waveform и base64
│   │   ├── events.rs     # обработка TdEvent: апдейты чатов, уведомления, файлы
│   │   ├── forum.rs      # форум-топики: список тем, открытая тема, создание темы
│   │   ├── group.rs      # группы/каналы: права, участники, уведомления чата
│   │   ├── media.rs      # загрузка/отмена файлов, inline-видео, голосовые, трансферы
│   │   ├── profile.rs    # профиль, подарки, рейтинг, плейлист
│   │   ├── settings.rs   # настройки по разделам
│   │   ├── sidebar.rs    # папки, поиск, сортировка
│   │   └── proxy.rs      # состояние прокси
│   ├── tdlib/            # Обёртка над libtdjson
│   │   ├── client.rs     # TdClient: запросы (send/forward/voice/files/...)
│   │   ├── session.rs    # поток td_receive, маршрутизация по @client_id
│   │   ├── types.rs      # Доменные типы (ChatMessage, ChatSummary, ...)
│   │   ├── parse.rs      # Разбор ответов TDLib
│   │   └── parse/updates/ # Разбор апдейтов TDLib по доменам: chats, profiles, appearance, settings, wallet
│   ├── media.rs          # Фоновый декодер изображений, tlottie/LottieStore, EmojiAnimStore
│   ├── markdown.rs       # Markdown/Rich Text, подсветка кода, спойлеры, mentions
│   ├── sidebar.rs        # Список чатов, реальные папки, закрепы, поиск
│   ├── chat_pane.rs      # Окно чата, плавающие пилюли, composer, пикер эмодзи/GIF/стикеров
│   ├── bubble.rs         # Баблы, цитаты ответов, реакции, альбомы, inline-видео, голосовые
│   ├── profile_panel/    # Профиль: mod.rs (страница), actions, cards, group, gifts, tabs, icons
│   ├── overlays/         # Модалки: context_menu, lightbox, gift, gift_shop, accounts, video, comments, channel, connection (баннеры), wallet, playlist, rating, gram, avatar_viewer, chat_peek, collectible, contacts, instant_view, photo_editor, premium, reactions_modal, scheduled, sticker_set, story
│   ├── settings_panel/   # Настройки: mod.rs (вход/роутинг), root, widgets, icons и разделы (account, appearance, chats, stars, ...)
│   ├── auth_view.rs      # Экраны входа (телефон, код, 2FA, QR)
│   ├── title_bar.rs      # Кастомный frameless title bar с логотипом
│   ├── format.rs         # Локальное время, даты, размеры файлов
│   ├── log.rs            # Логи TDLib с редакцией секретов (api_hash)
│   ├── paths.rs          # Поиск ресурсов и DLL, папка данных RunaGram (миграция TelegGo)
│   ├── prefs.rs          # Пользовательские предпочтения (prefs.json)
│   ├── proxy.rs          # Загрузка/сохранение настроек прокси
│   ├── accounts.rs       # Метаданные аккаунтов (runa_accounts.json)
│   ├── demo.rs           # Фикстуры для headless-снепшотов (--snap/--scene)
│   ├── clipboard.rs      # Нативное чтение буфера обмена Windows (CF_HDROP / PNG / CF_DIB -> PNG)
│   ├── emoji_atlas.rs    # Атлас эмодзи для рендера пикера/реакций
│   ├── i18n.rs           # Локализация UI (строки интерфейса)
│   ├── miniapp.rs        # Хост Telegram Mini Apps (wry + tao, фича `miniapps`)
│   ├── updater.rs        # Дельта-апдейтер (проверка/загрузка обновлений)
│   └── wallet_sign.rs    # Ed25519 BOC-подпись TON (`SignedRequest<T>`) для `sendTonWalletTransfer`
└── vendor/               # Локальные зависимости (rune, tdlib) — не в git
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
2. Подтяни сабмодули и проверь TDLib:
   ```powershell
   git submodule update --init --recursive
   ```
   `vendor/rune` и `vendor/tlottie` приходят из сабмодулей; `vendor/tdlib` (с `libtdjson.dll`) должен лежать в `RunaGram/vendor/`.
3. Запусти:
   ```powershell
   cargo run --manifest-path RunaGram\Cargo.toml
   ```

## Headless-снепшоты UI

Для быстрой визуальной проверки экранов без входа в аккаунт (флаги `--snap`/`--scene` приходят из `rune-devtools`, поэтому нужна фича `dev-tools` — без неё `--snap` игнорируется и просто открывается обычное окно):

```powershell
cargo build --manifest-path RunaGram\Cargo.toml --features dev-tools
RunaGram\target\debug\runagram.exe --snap chats.png --scene chats
```

Доступные сцены: `auth`, `chats`, `search`, `profile`, `gift`, `proxy`, `settings-list`, `settings`, `settings-search`, `notifications`, `appearance`, `chats-settings`, `privacy`, `devices`, `data`, `stars`, `accounts`, `video`, `channel-profile`, `group-edit`, `about`, `about-update`, `about-progress`, `voice-recording`, `offline`, `proxy-down`, `voice-player`, `forum`, `attach-menu`, `poll-modal`, `checklist-modal`, `location-modal`, `contact-modal`, `new-cards`, `channel-settings`, `saved-messages`, `channel-edit`, `channel-monetization`.

## Диагностика памяти

Сборка с фичей `mem-bench` подключает counting-аллокатор `procwatch` и печатает в stderr строки `[mem]` каждые ~2 с: RSS/peak/private, живой Rust-heap и размеры кешей (фото, аватары, lottie, эмодзи, чаты, сообщения):

```text
cargo build --manifest-path RunaGram\Cargo.toml --features "dev-tools mem-bench"
RunaGram\target\debug\runagram.exe --snap mem.png --scene video --frames 24000
```

## Milestone и цели (Roadmap)

### Выполнено
- [x] Нативный GPU UI на Rune с Liquid Glass хедером и полем ввода
- [x] Авторизация с лого, автоформатированием номера и цветными флагами стран
- [x] Мультиаккаунты: строгая маршрутизация `td_receive`, сохранение экрана кода/2FA при возврате, безопасный выход, желейный drag-and-drop порядка (`runa_accounts.json`)
- [x] Компактные баблы/реплаи, контекстное меню по ПКМ, анимированные `.tgs`-эмодзи Telegram (`getAnimatedEmoji`), инлайн кастомные эмодзи
- [x] Вставка файлов/видео/скринов по `Ctrl+V` с встроенным `CF_DIB → PNG` кодировщиком, черновик вложений и кружок прогресса загрузки
- [x] Минималистичный видеоплеер с HUD под видео (скорость, качество, скраббар, автоскрытие, `Esc`)
- [x] Иконки выключенного звука и цветные (синий/серый) бейджи непрочитанных, парсинг кастомных обоев чатов
- [x] Inline-видео в пузырях чата (пул `rune::Player`, автозапуск превью)
- [x] Кастомные обои: `backgroundTypePattern` / `backgroundTypeFill`, `getInstalledBackgrounds`, выбор в настройках «Оформление»
- [x] Пересылка, мультивыбор и копирование сообщений (`forwardMessages`, `Ctrl+C`)
- [x] Голосовые сообщения и видеокружочки: воспроизведение OGG/Opus/MP3, 5-битная волновая форма, скорость `1×/1.5×/2×`
- [x] Стикеры и кастомные эмодзи: пикер эмодзи/GIF/стикеров, `getCustomEmojiStickers`, рендер `custom_emoji_ids`
- [x] Общий круговой прогресс скачивания/выгрузки медиа с отменой и прогрессом в панели задач
- [x] Системные Toast-уведомления Windows (`rune-notify`) с переходом в чат по клику
- [x] Markdown/Rich Text, `BlockQuote`, подсветка кода, спойлеры, превью ссылок, кликабельные `@mentions`
- [x] Медиа-альбомы коллажем, «Избранное», комментарии в каналах, недавние действия и статистика канала
- [x] Профиль: редизайн, «Мой профиль», рейтинг, плейлист, подарки и NFT-карточки через `tlottie` (2× SSAA)
- [x] Mini Apps (`openWebApp`), эмодзи-статусы и Premium-звезда, кошелёк TON Gram (баланс, стейкинг, NFT)
- [x] Релизная сборка в CI: иконка/метаданные exe, установщик Inno Setup (`.exe`), SHA256SUMS
- [x] Запись и отправка голосовых (#19): микрофон в композере, M4A/AAC через `rune::Recorder`, waveform, `inputMessageVoiceNote`
- [x] Обработка ошибок сети, прокси и TDLib (#10): статус-баннеры и ретраи, переключение прокси без перезапуска, понятные ошибки сохранения, редакция секретов в логах
- [x] Рефакторинг крупных модулей (#18): `overlays`, `settings_panel`, `profile_panel` и `tdlib/parse/updates` разбиты на подмодули; данные мигрируют `TelegGo` → `RunaGram` (`%APPDATA%\RunaGram`, env `RUNAGRAM_*` с фолбэком на `TELEGGO_*`)
- [x] Форум-топики: отдельная колонка тем, кастомные эмодзи-иконки, поиск, создание тем и отправка в `topic_id`
- [x] Повседневные фичи: черновики (`setChatDraftMessage`), ПКМ-меню чата (закреп, звук, непрочитанное, архив, очистка/удаление), архив чатов (`chatListArchive`), контакты (`getContacts`/`addContact`/`removeContacts`), ссылки на сообщения (`getMessageLink`), отправка альбомом (`sendMessageAlbum`), отложенные сообщения (`getChatScheduledMessages` + `messageSchedulingStateSendAtDate`), автоподгрузка старой истории при скролле
- [x] Профиль, звёзды и Gram: меню «Ещё» (автоудаление, блок, секретный чат, защита от копирования, отправка в кошелёк), карточка перевода `messageTonWalletTransfer` (гранёный кристалл, адрес по 4 символа), экран «Мои звёзды» (`updateOwnedStarCount`, `getStarTransactions`, `getStarSubscriptions`), `updateOwnedGramCount` и запрос seed-фразы `getTonWalletSecretPhrase`
- [x] Настройки TDLib (#7): уведомления о реакциях и опросах (`reactionNotificationSettings`), акцент профиля (`setProfileAccentColor`), язык TDLib (`getLocalizationTargetInfo` / `language_pack_id`)
- [x] Обновлён `vendor/rune` до `4f880ae1` и добавлена опциональная ленивая фича `miniapps` (`wry` 0.57 + `tao` 0.34)
- [x] **Перевод и расшифровка голоса** — `built` *(`translateMessageText`, `recognizeSpeech` в контекстном меню)*
- [x] **Опросы (голосование и остановка)** — `built` *(`messagePoll` карточка с полосами процентов, `setPollAnswer`, `stopPoll`)*
- [x] **Управление папками** — `built` *(`createChatFolder`, `deleteChatFolder`, UI в Настройки → Чаты)*
- [x] **Реальная подпись переводов Gram (`WalletTg`)** — `built` *(`wallet_sign.rs`: Ed25519 BOC-подпись `SignedRequest<T>`, `sendTonWalletTransfer` из `overlays/wallet.rs`)*
- [x] **Подарки (отправка / продажа / улучшение)** — `built` *(`overlays/gift_shop.rs`: `sendGift`, `sendResoldGift`, `sendResoldGiftGram`, `getPremiumGiftPaymentForm`, `getGiftOnChainPurchaseTransaction`)*
- [x] **Истории (Stories)** — `built` *(`overlays/story.rs`: просмотрщик, `setStoryReaction`, `deleteStory`, `toggleStoryIsPostedToChatPage`; кольца сторис в сайдбаре)*
- [x] **v0.2.4: профиль и медиа** — редизайн профиля, фото профиля из TDLib (`getUserProfilePhotos`), просмотрщик аватаров (`overlays/avatar_viewer.rs`), разворачивание видеокружочков (`openMessageContent`), префетч аватаров видимой части списка (`ensure_visible_avatars`) и фиксы RAM/архива
- [x] **Новые TDLib-фичи**: отправка геолокации (включая «Моё местоположение» через Windows Geolocation), контакта, кубика, опросов и викторин (с правильным вариантом и пояснением), чек-листов из меню «+» в композере + карточки этих сообщений в баблах; смена/удаление фото чата и редактирование инвайт-ссылок в настройках группы; фильтр по тегам в «Избранном» (`searchSavedMessages`, пагинация, тост «нужен Premium»), снепшот-сцены для новых модалок/карточек; «Статус прочтения» (`getMessageReadDate`); открытие `t.me`-ссылок на сообщения внутри приложения (`getMessageLinkInfo`)
- [x] **Меню вложений и Избранное**: вертикальное меню «+» как в Telegram (Фото или видео, Файл, Деньги, Музыка, Статья, Геопозиция, Список, Контакт + боты `updateAttachmentMenuBots` через `toggleBotIsAddedToAttachmentMenu`/`openWebApp`), отправка аудио (`inputMessageAudio`) и статей (`inputMessageRichMessage`); в Избранном — заголовок «Избранное» вместо своего имени и вкладки Чаты/Медиа/Файлы/Ссылки/Музыка/Голосовые/GIF (`searchChatMessages`); починено копирование ссылки на пост (`getMessageLink` → буфер обмена)
- [x] **Настройки и монетизация канала**: экран «Изменить» (фото, название, описание, тип/`@username`, обсуждение, оформление `setChatAccentColor`, автоперевод `toggleSupergroupHasAutomaticTranslation`, сообщения каналу `setChatDirectMessagesGroup`, реакции, приветствие `loadChatWelcomeMessages`/`addChatWelcomeMessage`, ЧС `supergroupMembersFilterBanned`, статистика, недавние действия, партнёрские программы `getConnectedAffiliatePrograms`), окно «Статистика» с рабочими вкладками Статистика / Голоса (бусты, `getChatBoosts`) / Монетизация (`getStarRevenueStatistics` с графиком и балансами, `getStarWithdrawalUrl`, «История операций» `getStarTransactions` — аватар, кто, сколько ★ и за что; доход от рекламы `getChatRevenueStatistics`/`getChatRevenueTransactions`); в профиле канала — строки Подписчики/Администраторы/Баланс/Настройки канала и вкладки Медиа/Ссылки/Музыка/Опросы/Голосовые
- [x] **Каналы и супергруппы**: смена публичного `@username` (`checkChatUsername` + `setSupergroupUsername`), тумблеры подписи сообщений, доступности истории, вступления по заявке, антиспама и форум-режима (`toggleSupergroup*`), привязка/отвязка группы обсуждения (`setChatDiscussionGroup` + `getSuitableDiscussionChats`), выбор отправителя комментариев (`getChatAvailableMessageSenders`/`setChatMessageSender`), список бустеров (`getChatBoosts`), модерация (удаление сообщений автора `deleteChatMessagesBySender` и за период `deleteChatMessagesByDate` из контекстного меню), реакции чата (`setChatAvailableReactions`: все/набор/выкл), скрытие списка участников (`toggleSupergroupHasHiddenMembers`), кликабельный `@username` в шапке канала
- [x] **Rich-сообщения**: частичные `richMessage` (`is_full == false`) догружаются через `getFullRichMessage` (текст, таблицы, медиа-блоки), `updateMessageContent` обновляет сообщения на лету (правки, догрузка rich, смена медиа)
- [x] **Оптимизация idle-отрисовки (#22)** — `built` *(`wake_after` для видео/голоса/аудио/lottie/соединения в `main.rs`)*

### Следующие цели
- [ ] **Прочие вложения (отправка)** — `in progress` *(клиент `inputMessageDice`, `inputMessageLocation`, `inputMessageContact` и парсинг `messageDice`/`messageLocation` готовы; UI отправки нет)*
- [ ] **Теги Избранного (UI)** — `in progress` *(`getSavedMessagesTags` + парсинг `savedMessagesTags` в `state/chat.rs` готовы; экрана тегов нет)*
- [ ] **Звонки и голосовые чаты** — `не начато` *(`createCall` / `acceptCall`, `createGroupCall`)*
- [ ] **Чек-листы** — `не начато` *(`inputMessageChecklist`)*
- [ ] **Новое из Layer 238** — `не начато` *(Passkeys, суммаризация/AI-тон сообщений, бот-форумы, `audio_search_bot_username`)*
- [ ] **Релиз 1.0 (#9)** — `не начато` *(версия `1.0.0` в `Cargo.toml` и UI, changelog; сейчас `0.2.5`)*
- [ ] **Автотесты и headless-сценарии (#8)** — `in progress` *(20 unit-тестов в 8 модулях (`wallet_sign`, `media`, `updater`, `state/voice`, `state/settings`, `tdlib/session`, `log`, `emoji_atlas`) гоняются в CI (`cargo test --locked`), clippy `--all-targets`; `--script`-сценариев в CI нет)*

Pre-release

## Безопасность

Файлы `tdlib.config.json`, `tdlib_data/`, `tdlib_files/` и `proxy.json` исключены из git через `.gitignore`. Не публикуй их в репозитории.
