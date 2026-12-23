use crate::proxy::ProxyType;
use crate::state::{State, tg_blue};
use rune::tok::{self, Theme, motion, radius, type_};
use rune::{Color, El, SurfaceFit, TextEdit, Transition, col, el, row, text, text_input};
use std::path::PathBuf;

pub fn photo_lightbox(s: &State, path: &PathBuf) -> El {
    let t = tok::theme(true);
    let image_el = if let Some(decoded) = s.images.get(path, false) {
        let (pw, ph) = s.images.fit_size(path, 960.0, 620.0);
        el().key("lightbox-img")
            .size(pw, ph)
            .radius(12.0)
            .clip_rounded(12.0)
            .transition(Transition::scale(0.92).combined(Transition::opacity()))
            .motion(motion::SNAPPY)
            .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
    } else {
        el().size(320.0, 200.0)
            .radius(12.0)
            .fill(t.card)
            .center()
            .child(
                text("Загрузка изображения…")
                    .font(type_::BODY)
                    .color(t.text_secondary),
            )
    };

    let close_btn = el()
        .key("lightbox-close")
        .role("button")
        .label("Закрыть просмотр фото")
        .px(14.0)
        .h(34.0)
        .radius(17.0)
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1A))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x28))
        .press_scale(0.94)
        .motion(motion::SNAPPY)
        .center()
        .child(text("Esc  ·  Закрыть").font(type_::LABEL).color(Color::WHITE))
        .on_press(|s: &mut State| s.lightbox_path = None);

    col()
        .key("lightbox-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0xD8))
        .transition(Transition::opacity())
        .motion(motion::SNAPPY)
        .on_press(|s: &mut State| s.lightbox_path = None)
        .child(
            row()
                .w_full()
                .h(56.0)
                .px(20.0)
                .center_y()
                .justify_end()
                .child(close_btn),
        )
        .child(
            el().w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .center()
                .child(image_el),
        )
}

pub fn proxy_modal(s: &State) -> El {
    let t = tok::theme(true);

    let type_tabs = row()
        .w_full()
        .gap(6.0)
        .child(type_tab(s.proxy_type, ProxyType::Socks5, t))
        .child(type_tab(s.proxy_type, ProxyType::Http, t))
        .child(type_tab(s.proxy_type, ProxyType::Mtproto, t));

    let server_row = row()
        .w_full()
        .gap(8.0)
        .child(
            col()
                .grow(1.0)
                .gap(4.0)
                .child(text("Сервер").font(type_::LABEL).color(t.text_secondary))
                .child(modal_input(
                    "proxy-server",
                    "Сервер прокси",
                    "127.0.0.1",
                    &s.proxy_server,
                    t,
                    |s: &mut State| &mut s.proxy_server,
                )),
        )
        .child(
            col()
                .w(110.0)
                .gap(4.0)
                .child(text("Порт").font(type_::LABEL).color(t.text_secondary))
                .child(modal_input(
                    "proxy-port",
                    "Порт прокси",
                    "1080",
                    &s.proxy_port,
                    t,
                    |s: &mut State| &mut s.proxy_port,
                )),
        );

    let creds = if s.proxy_type == ProxyType::Mtproto {
        col()
            .w_full()
            .gap(4.0)
            .child(text("Secret").font(type_::LABEL).color(t.text_secondary))
            .child(modal_input(
                "proxy-secret",
                "MTProto Secret",
                "dd...",
                &s.proxy_secret,
                t,
                |s: &mut State| &mut s.proxy_secret,
            ))
    } else {
        row()
            .w_full()
            .gap(8.0)
            .child(
                col()
                    .grow(1.0)
                    .gap(4.0)
                    .child(text("Логин").font(type_::LABEL).color(t.text_secondary))
                    .child(modal_input(
                        "proxy-user",
                        "Логин прокси",
                        "опционально",
                        &s.proxy_user,
                        t,
                        |s: &mut State| &mut s.proxy_user,
                    )),
            )
            .child(
                col()
                    .grow(1.0)
                    .gap(4.0)
                    .child(text("Пароль").font(type_::LABEL).color(t.text_secondary))
                    .child(modal_input(
                        "proxy-pass",
                        "Пароль прокси",
                        "опционально",
                        &s.proxy_pass,
                        t,
                        |s: &mut State| &mut s.proxy_pass,
                    )),
            )
    };

    let status_el = if s.proxy_status.is_empty() {
        el().size(0.0, 0.0)
    } else {
        text(s.proxy_status.clone())
            .font(type_::LABEL)
            .color(tg_blue())
    };

    let buttons = row()
        .w_full()
        .gap(8.0)
        .justify_end()
        .child(
            el().key("proxy-cancel")
                .role("button")
                .label("Отмена")
                .px(16.0)
                .h(38.0)
                .radius(radius::SM)
                .fill(t.card)
                .hover(t.control_off)
                .press_scale(0.95)
                .motion(motion::SNAPPY)
                .center()
                .child(text("Отмена").font(type_::LABEL).color(t.text))
                .on_press(|s: &mut State| s.proxy_open = false),
        )
        .child(
            el().key("proxy-save")
                .role("button")
                .label("Сохранить прокси")
                .px(18.0)
                .h(38.0)
                .radius(radius::SM)
                .fill(tg_blue())
                .press_scale(0.95)
                .motion(motion::SNAPPY)
                .center()
                .child(text("Сохранить").font(type_::LABEL).color(Color::WHITE))
                .on_press(|s: &mut State| s.save_and_apply_proxy()),
        );

    let card = col()
        .key("proxy-card")
        .w(440.0)
        .padding(24.0)
        .gap(14.0)
        .radius(16.0)
        .fill(Color::srgb_u8(0x16, 0x18, 0x1E))
        .transition(
            Transition::scale(0.94)
                .combined(Transition::offset(0.0, 12.0))
                .combined(Transition::opacity()),
        )
        .motion(motion::SNAPPY)
        .on_press(|_: &mut State| {})
        .child(text("Настройки прокси").font(type_::TITLE).color(t.text))
        .child(type_tabs)
        .child(server_row)
        .child(creds)
        .child(status_el)
        .child(buttons);

    el().key("proxy-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0xAA))
        .transition(Transition::opacity())
        .motion(motion::SNAPPY)
        .center()
        .on_press(|s: &mut State| s.proxy_open = false)
        .child(card)
}

fn type_tab(active: ProxyType, kind: ProxyType, t: Theme) -> El {
    let selected = active == kind;
    el().key(format!("proxy-type-{}", kind.label()))
        .role("button")
        .label(kind.label())
        .grow(1.0)
        .h(34.0)
        .radius(radius::SM)
        .fill(if selected { tg_blue() } else { t.card })
        .press_scale(0.96)
        .motion(motion::SNAPPY)
        .center()
        .child(
            text(kind.label())
                .font(type_::LABEL)
                .color(if selected { Color::WHITE } else { t.text_secondary }),
        )
        .on_press(move |s: &mut State| s.proxy_type = kind)
}

fn modal_input(
    key: &'static str,
    label: &'static str,
    placeholder: &'static str,
    edit: &TextEdit,
    t: Theme,
    on_edit: fn(&mut State) -> &mut TextEdit,
) -> El {
    text_input(edit, type_::BODY)
        .key(key)
        .label(label)
        .placeholder(placeholder, t.text_secondary)
        .color(t.text)
        .w_full()
        .h(38.0)
        .px(12.0)
        .py(9.0)
        .radius(radius::SM)
        .fill(t.card)
        .on_edit(on_edit)
}
