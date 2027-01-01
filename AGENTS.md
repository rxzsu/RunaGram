# AGENTS.md — RunaGram

Правила для работы с проектом `RunaGram` (ветка `main`).

## 1. Всегда сверяйся с исходниками Rune
Перед добавлением любой UI-фичи, нового метода `El`, `Tx`, `Cx`, `App`, `Titlebar`, `Chrome`, `Pixels`, `rune-kit` и т.д. — **обязательно смотри реальный исходный код в `RunaGram/vendor/rune/`**, а не угадывай API по памяти или по другим фреймворкам:
- Ядро и реэкспорты: `RunaGram/vendor/rune/crates/rune/src/lib.rs`
- Окна, titlebar, frameless, chrome: `RunaGram/vendor/rune/crates/rune-el/src/window/titlebar.rs`, `RunaGram/vendor/rune/crates/rune-host/src/app.rs`
- Действия над окном (`Tx`): `RunaGram/vendor/rune/crates/rune-el/src/el/tx/window.rs`
- Картинки и декодирование: `RunaGram/vendor/rune/crates/rune-image/src/` (`raster_rgba_cover`, `raster_rgba_contain`, `Pixels`)
- Готовые компоненты: `RunaGram/vendor/rune/crates/rune-kit-core/src/lib.rs`
- Рабочие примеры: `RunaGram/vendor/rune/examples/`

`vendor/rune` — git-сабмодуль (`anomalyco/rune`, ветка `dev`), пин закреплён в индексе репозитория (`git ls-tree HEAD RunaGram/vendor/rune`, сейчас `4f880ae11408b5f8010b9a3a63694642ac927ac6`). `vendor/tlottie` — тоже сабмодуль (`dkaraush/tlottie`, подключён как path-зависимость `vendor/tlottie`). Инициализация после клона: `git submodule update --init --recursive`. Не обновляй пины без явного запроса.

## 2. Всегда сверяйся с TL-схемой TDLib
Перед добавлением/изменением любого метода, типа или апдейта TDLib в `RunaGram/src/tdlib/` (`client.rs`, `types.rs`, `parse.rs`, `parse/updates/{chats,profiles,appearance,settings,wallet}.rs`) — **обязательно проверяй точные имена полей и типов в TL-схеме**:
- Основная TL-схема в репозитории: `RunaGram/docs/td_api.tl`
- Библиотека TDLib: `RunaGram/vendor/tdlib/tdlib-v1.8.73-windows-x64/bin/libtdjson.dll` (слой проверяется по логу запуска `Create Td with layer ...`).

Не выдумывай названия полей (`@type`, `order` как строка/число, вложенные `formattedText`, `reply_to`, `positions` и т.д.) — сверяй по `td_api.tl`.

## 3. Архитектура и проверка изменений
- Фоновая работа (TDLib, декодирование изображений, сеть) — только вне UI-потока с пробуждением через `rune::Waker`.
- После правок UI собирай проект (`cargo build --manifest-path RunaGram\Cargo.toml`) и проверяй результат headless-снепшотами (`--snap <path>.png --scene chats|auth|profile|settings|...` — полный список сцен в `README.md`), открывая PNG для визуальной проверки. Для `--snap`/`--scene` собирай с фичей `dev-tools` (`cargo build --features dev-tools`): без неё `--snap` игнорируется и открывается обычное окно.
- У каждого фокусируемого текстового поля должен быть `.label(...)` (без debug a11y-предупреждений).
- Не храни секреты (`tdlib.config.json`, `tdlib_data/`, `tdlib_files/`, `proxy.json`) в git.
