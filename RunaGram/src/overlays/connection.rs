use super::*;
use crate::state::SettingsTab;
use crate::tdlib::ConnectionStatus;

fn pill_btn(key: &'static str, label: &'static str, color: Color, t: Theme) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .h(28.0)
        .px(12.0)
        .radius(14.0)
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x22))
        .press_scale(0.95)
        .motion(motion::SNAPPY)
        .center()
        .child(text(label).font(TextStyle::new(11.5, 600.0)).color(color))
        .hover(t.card)
}

/// Connection / error banners shown over the right pane while in the `Ready` screen.
pub fn status_banners(s: &State, t: Theme) -> Option<El> {
    let mut stack = col()
        .key("status-banners")
        .pin(Some(300.0), Some(66.0), Some(0.0), None)
        .items_center()
        .gap(8.0);
    let mut any = false;

    let conn = s.sidebar.connection;
    if !matches!(conn, ConnectionStatus::Ready | ConnectionStatus::Updating) {
        any = true;
        let (color, title, detail) = match conn {
            ConnectionStatus::WaitingForNetwork => (
                Color::srgb_u8(0xFF, 0xB4, 0x40),
                "Нет сети",
                "Ожидание подключения к интернету — соединение восстановится автоматически.",
            ),
            ConnectionStatus::Connecting => (
                Color::srgb_u8(0xFF, 0xB4, 0x40),
                "Подключение…",
                "Устанавливаем соединение с серверами Telegram.",
            ),
            ConnectionStatus::ConnectingToProxy => (
                Color::srgb_u8(0xFF, 0x69, 0x60),
                "Прокси не отвечает",
                "Проверьте настройки прокси или отключите его.",
            ),
            _ => (
                Color::srgb_u8(0xFF, 0xB4, 0x40),
                "Подключение…",
                "Устанавливаем соединение с серверами Telegram.",
            ),
        };
        let mut banner = row()
            .key("connection-banner")
            .h(44.0)
            .px(14.0)
            .gap(10.0)
            .center_y()
            .radius(22.0)
            .continuous_corners()
            .backdrop_blur(BackdropBlur::new(22.0).saturate(1.75).contrast(1.10).brightness(1.02))
            .fill(Color::srgba_u8(0x16, 0x18, 0x1F, 0xE6))
            .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1E))
            .shadow(8.0, 20.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x50))
            .child(el().size(8.0, 8.0).radius(4.0).fill(color))
            .child(
                col()
                    .gap(1.0)
                    .child(text(title).font(type_::LABEL).color(color))
                    .child(
                        text(detail)
                            .font(TextStyle::new(11.0, 400.0))
                            .color(t.text_secondary),
                    ),
            );
        if s.connection_attempts > 0 {
            banner = banner.child(
                text(format!("Попытка {}", s.connection_attempts))
                    .font(TextStyle::new(11.0, 500.0))
                    .color(t.text_secondary),
            );
        }
        banner = banner.child(
            pill_btn("conn-retry", "Повторить", t.text, t)
                .on_press(|s: &mut State| s.retry_connection()),
        );
        if conn == ConnectionStatus::ConnectingToProxy {
            banner = banner.child(
                pill_btn("conn-proxy-settings", "Настройки", tg_blue(), t)
                    .on_press(|s: &mut State| s.open_settings(SettingsTab::Proxy)),
            );
        }
        stack = stack.child(banner);
    }

    if !s.status_hint.is_empty() {
        any = true;
        stack = stack.child(
            row()
                .key("notice-banner")
                .max_w(620.0)
                .min_h(40.0)
                .px(14.0)
                .pr(8.0)
                .gap(10.0)
                .center_y()
                .radius(20.0)
                .continuous_corners()
                .backdrop_blur(
                    BackdropBlur::new(22.0)
                        .saturate(1.75)
                        .contrast(1.10)
                        .brightness(1.02),
                )
                .fill(Color::srgba_u8(0x2A, 0x16, 0x18, 0xE6))
                .border(1.0, Color::srgba_u8(0xFF, 0x7E, 0x75, 0x33))
                .shadow(8.0, 20.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x50))
                .child(
                    text(s.status_hint.clone())
                        .font(TextStyle::new(12.0, 500.0))
                        .color(Color::srgb_u8(0xFF, 0x9F, 0x9A))
                        .truncate(),
                )
                .child(
                    el().role("button")
                        .label("Закрыть уведомление")
                        .size(26.0, 26.0)
                        .radius(13.0)
                        .hover(t.card)
                        .center()
                        .child(text("✕").font(type_::LABEL).color(t.text_secondary))
                        .on_press(|s: &mut State| s.status_hint.clear()),
                ),
        );
    }

    any.then_some(stack)
}
