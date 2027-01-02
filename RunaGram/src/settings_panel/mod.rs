use crate::proxy::ProxyType;
use crate::state::{ACCENT_IDS, SettingsConfirm, SettingsTab, State, accent_rgb, tg_blue};
use crate::tdlib::{
    AutoDlField, AutoDlSize, NetPreset, NotifScope, PrivacyKind, PrivacyMode, SessionInfo,
};
use rune::tok::{self, Theme, motion};
use rune::{
    BackdropBlur, Color, El, FileDialogOptions, LineCap, ScrollSpec, Shape, SurfaceFit, TextEdit,
    TextStyle, Transition, Tx, col, el, row, text, text_input,
};

/// Width of the iOS-style navigation sidebar.
pub(super) const NAV_W: f32 = 250.0;

const TITLE_28: TextStyle = TextStyle::new(28.0, 700.0);
const BODY_13: TextStyle = TextStyle::new(13.0, 400.0);
const SMALL_12: TextStyle = TextStyle::new(12.0, 400.0);
const BTN_13: TextStyle = TextStyle::new(13.0, 600.0);

mod widgets;
mod icons;
mod root;
mod search;
mod account;
mod appearance;
mod chats;
mod notifications;
mod privacy;
mod devices;
mod data;
mod stars;
mod proxy;
mod about;

use self::widgets::*;
use self::icons::search_icon;
use self::root::nav_list;
use self::search::search_results;
use self::account::account_detail;
use self::appearance::appearance_detail;
use self::chats::chats_detail;
use self::notifications::notifications_detail;
use self::privacy::privacy_detail;
use self::devices::devices_detail;
use self::data::data_detail;
use self::stars::stars_detail;
use self::proxy::proxy_detail;
use self::about::about_detail;

/// Left navigation sidebar of the settings split view (iPadOS Settings style).
pub fn settings_pane(s: &State, t: Theme) -> El {
    col()
        .key("settings-nav")
        .w(NAV_W)
        .h_full()
        .min_h(0.0)
        .fill(Color::srgba_u8(0x0C, 0x0C, 0x0E, 0xF2))
        .backdrop_blur(BackdropBlur::new(18.0))
        .border_sides([0.0, 1.0, 0.0, 0.0], hairline())
        .clip_rounded(0.0)
        .transition(Transition::opacity())
        .motion(motion::SNAPPY)
        .child(nav_body(s, t))
}

/// Right content pane of the settings split view: the selected section's detail.
pub fn settings_detail_pane(s: &State, t: Theme) -> El {
    detail_pane(s, t, "settings-detail")
}

/// Settings nav column shared by the in-window pane and the auth modal.
fn nav_body(s: &State, t: Theme) -> El {
    let header = row()
        .w_full()
        .pt(12.0)
        .px(18.0)
        .pb(6.0)
        .center_y()
        .justify_between()
        .child(
            text(s.i18n.tr("lng_menu_settings", "Настройки"))
                .font(TITLE_28)
                .color(t.text),
        )
        .child(close_small(t));

    let search = row().w_full().px(16.0).pb(10.0).child(
        row()
            .w_full()
            .h(36.0)
            .px(10.0)
            .gap(7.0)
            .center_y()
            .radius(10.0)
            .continuous_corners()
            .fill(input_bg())
            .border(0.5, hairline())
            .child(search_icon(Color::srgb_u8(0x8E, 0x8E, 0x93)))
            .child(
                text_input(&s.settings.query, TextStyle::new(14.0, 400.0))
                    .selection_style(crate::state::selection_style())
                    .key("settings-search")
                    .label("Поиск настроек")
                    .placeholder(s.i18n.tr("lng_dlg_filter", "Поиск"), secondary_label())
                    .color(t.text)
                    .grow(1.0)
                    .h(34.0)
                    .py(6.0)
                    .px(0.0)
                    .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x00))
                    .border(0.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x00))
                    .on_edit(|s: &mut State| &mut s.settings.query),
            ),
    );

    col()
        .key("settings-nav-body")
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .child(header.key("settings-nav-header"))
        .child(search.key("settings-nav-search"))
        .child(
            col().key("settings-nav-scroll")
                .w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .child(nav_list(s, t)),
        )
        .child(
            row()
                .key("settings-nav-footer")
                .w_full()
                .h(30.0)
                .px(18.0)
                .center_y()
                .border_sides([1.0, 0.0, 0.0, 0.0], hairline())
                .child(
                    text(concat!("RunaGram ", env!("CARGO_PKG_VERSION")))
                        .font(TextStyle::new(11.0, 400.0))
                        .color(Color::srgb_u8(0x6E, 0x6E, 0x73)),
                ),
        )
}

/// Fallback modal wrapper for screens without the chat sidebar (auth): the same
/// split view inside a floating card.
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
            row()
                .w(780.0)
                .h(560.0)
                .radius(18.0)
                .continuous_corners()
                .fill(Color::srgba_u8(0x0A, 0x0A, 0x0C, 0xF4))
                .backdrop_blur(BackdropBlur::new(24.0))
                .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                .shadow(18.0, 44.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x70))
                .clip_rounded(18.0)
                .on_press(|_: &mut State| {})
                .child(
                    col()
                        .key("settings-modal-nav")
                        .w(NAV_W)
                        .h_full()
                        .min_h(0.0)
                        .border_sides([0.0, 1.0, 0.0, 0.0], hairline())
                        .child(nav_body(s, t)),
                )
                .child(settings_detail_pane(s, t)),
        )
}

/// The selected section's detail: large iOS title, grouped scrollable content
/// with a soft blur crossfade when switching sections.
fn detail_pane(s: &State, t: Theme, key: &str) -> El {
    // `Root` is navigation-only; the detail pane always shows a real section.
    let tab = if s.settings.tab == SettingsTab::Root {
        SettingsTab::Account
    } else {
        s.settings.tab
    };
    let q = s.settings.query.text.trim().to_lowercase();
    let searching = !q.is_empty();
    col()
        .key(key.to_string())
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .fill(Color::srgb_u8(0x00, 0x00, 0x00))
        .clip_rounded(0.0)
        .child(
            row()
                .key("settings-detail-header")
                .w_full()
                .pt(12.0)
                .px(18.0)
                .pb(10.0)
                .center_y()
                .justify_between()
                .child(
                    text(if searching { "Поиск" } else { tab.label() })
                        .font(TITLE_28)
                        .color(t.text)
                        .truncate(),
                )
                .child(close_small(t)),
        )
        .child(
            el().key("settings-detail-divider")
                .w_full()
                .h(0.5)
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
                    row()
                        .key("settings-detail-center")
                        .w_full()
                        .justify_center()
                        .px(20.0)
                        .child(
                            col()
                                .key(format!(
                                    "settings-detail-{}{}",
                                    if searching { "search-" } else { "" },
                                    tab.key()
                                ))
                                .w_full()
                                .max_w(620.0)
                                .items_start()
                                .pt(16.0)
                                .pb(28.0)
                                .gap(12.0)
                                .transition(Transition::blur_replace())
                                .motion(motion::SNAPPY)
                                .child(if searching {
                                    search_results(&q, t)
                                } else {
                                    col()
                                        .w_full()
                                        .gap(12.0)
                                        .child(
                                            text(tab_intro(tab))
                                                .font(TextStyle::new(13.0, 400.0))
                                                .color(secondary_label())
                                                .w_full()
                                                .wrap()
                                                .ml(16.0),
                                        )
                                        .child(detail_content(s, tab, t))
                                }),
                        ),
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
        SettingsTab::Stars => stars_detail(s, t),
        SettingsTab::Proxy => proxy_detail(s, t),
        SettingsTab::About | SettingsTab::Root => about_detail(s, t),
    }
}

/// Fullscreen lock overlay shown when the local passcode lock is active.
pub fn passcode_lock_overlay(s: &State) -> El {
    let t = tok::theme(true);
    let err = if s.settings.passcode_unlock_error.is_empty() {
        el().size(0.0, 0.0)
    } else {
        text(s.settings.passcode_unlock_error.clone())
            .font(SMALL_12)
            .color(Color::srgb_u8(0xFF, 0x69, 0x61))
    };
    el().key("passcode-lock-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x06, 0x06, 0x08, 0xF8))
        .backdrop_blur(BackdropBlur::new(32.0))
        .center()
        .child(
            glass_card()
                .w(340.0)
                .padding(24.0)
                .gap(14.0)
                .items_center()
                .child(icons::lock_icon(tg_blue()))
                .child(
                    text("RunaGram заблокирован")
                        .font(TextStyle::new(18.0, 700.0))
                        .color(t.text),
                )
                .child(
                    text("Введите локальный код-пароль")
                        .font(SMALL_12)
                        .color(secondary_label()),
                )
                .child(
                    text_input(&s.settings.passcode_unlock_input, TextStyle::new(15.0, 500.0))
                        .selection_style(crate::state::selection_style())
                        .key("passcode-unlock-input")
                        .label("Код-пароль разблокировки")
                        .placeholder("Код-пароль", Color::srgb_u8(0x58, 0x58, 0x5E))
                        .color(t.text)
                        .w_full()
                        .h(42.0)
                        .px(14.0)
                        .radius(10.0)
                        .fill(input_bg())
                        .border(0.5, hairline())
                        .on_edit(|s: &mut State| &mut s.settings.passcode_unlock_input)
                        .on_submit(|s: &mut State, _| s.try_unlock_passcode()),
                )
                .child(err)
                .child(primary_wide(
                    "passcode-unlock-btn",
                    "Разблокировать",
                    |s: &mut State| s.try_unlock_passcode(),
                )),
        )
}

/// Short grey caption at the top of each section.
fn tab_intro(tab: SettingsTab) -> &'static str {
    match tab {
        SettingsTab::Account => "Имя, фото профиля и имя пользователя. Эти данные видят собеседники.",
        SettingsTab::Privacy => "Кто видит ваш профиль, номер телефона и время последнего визита, и кто может вам писать.",
        SettingsTab::Devices => "Активные сеансы вашего аккаунта. Завершайте незнакомые, чтобы защитить переписку.",
        SettingsTab::Appearance => "Тема, акцентный цвет, обои чатов и анимации интерфейса.",
        SettingsTab::Chats => "Как выглядит список чатов: плотность, папки, счётчики и галочки прочтения.",
        SettingsTab::Notifications => "Звуки, баннеры и содержимое уведомлений по типам чатов.",
        SettingsTab::Data => "Автозагрузка медиа, кэш и использование памяти устройства.",
        SettingsTab::Stars => "Баланс Telegram Stars, история операций и подписки.",
        SettingsTab::Proxy => "Параметры сети и прокси-сервера для подключения к Telegram.",
        SettingsTab::About | SettingsTab::Root => "Версия приложения и сведения о сборке.",
    }
}
