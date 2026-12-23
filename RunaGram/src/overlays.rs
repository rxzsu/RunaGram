use crate::format;
use crate::proxy::ProxyType;
use crate::state::{State, tg_blue};
use rune::tok::{self, Theme, motion, radius, type_};
use rune::{
    Color, El, SurfaceFit, TextEdit, Transition, VectorFit, col, el, lottie_fit, lottie_static,
    row, text, text_input,
};
use std::path::PathBuf;

pub fn photo_lightbox(s: &State, path: &PathBuf) -> El {
    let t = tok::theme(true);
    let image_el = if let Some(decoded) = s.media.images.get(path, false) {
        let (pw, ph) = s.media.images.fit_size(path, 960.0, 620.0);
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
        .on_press(|s: &mut State| s.media.lightbox_path = None);

    col()
        .key("lightbox-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0xD8))
        .transition(Transition::opacity())
        .motion(motion::SNAPPY)
        .on_press(|s: &mut State| s.media.lightbox_path = None)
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
        .child(type_tab(s.proxy.proxy_type, ProxyType::Socks5, t))
        .child(type_tab(s.proxy.proxy_type, ProxyType::Http, t))
        .child(type_tab(s.proxy.proxy_type, ProxyType::Mtproto, t));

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
                    &s.proxy.server,
                    t,
                    |s: &mut State| &mut s.proxy.server,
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
                    &s.proxy.port,
                    t,
                    |s: &mut State| &mut s.proxy.port,
                )),
        );

    let creds = if s.proxy.proxy_type == ProxyType::Mtproto {
        col()
            .w_full()
            .gap(4.0)
            .child(text("Secret").font(type_::LABEL).color(t.text_secondary))
            .child(modal_input(
                "proxy-secret",
                "MTProto Secret",
                "dd...",
                &s.proxy.secret,
                t,
                |s: &mut State| &mut s.proxy.secret,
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
                        &s.proxy.user,
                        t,
                        |s: &mut State| &mut s.proxy.user,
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
                        &s.proxy.pass,
                        t,
                        |s: &mut State| &mut s.proxy.pass,
                    )),
            )
    };

    let status_el = if s.proxy.status.is_empty() {
        el().size(0.0, 0.0)
    } else {
        text(s.proxy.status.clone())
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
                .on_press(|s: &mut State| s.proxy.open = false),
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
        .on_press(|s: &mut State| s.proxy.open = false)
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
        .on_press(move |s: &mut State| s.proxy.proxy_type = kind)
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

pub fn gift_modal(s: &State, chat_id: i64, idx: usize) -> Option<El> {
    let t = tok::theme(true);
    let (_, list) = s.profile.gifts.get(&chat_id)?;
    let g = list.get(idx)?;

    let visual = if let Some(p) = &g.sticker_path
        && let Some(ctrl) = s.media.lottie.control(p)
    {
        el().size(120.0, 120.0)
            .child(lottie_fit(&ctrl, VectorFit::Contain).w_full().h_full())
    } else if let Some(p) = &g.thumb_path
        && let Some(decoded) = s.media.images.get(p, true).or_else(|| s.media.images.get(p, false))
    {
        el().size(120.0, 120.0)
            .radius(16.0)
            .clip_rounded(16.0)
            .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
    } else if let Some(p) = &g.sticker_path
        && let Some(anim) = s.media.lottie.animation(p)
    {
        el().size(120.0, 120.0)
            .child(lottie_static(anim, 0.0, VectorFit::Contain).w_full().h_full())
    } else {
        el().size(120.0, 120.0)
            .center()
            .child(text(g.emoji.clone()).font(type_::TITLE).color(t.text))
    };

    let title = if g.is_upgraded && g.number > 0 {
        format!("{} #{}", g.title, g.number)
    } else {
        g.title.clone()
    };

    let is_anon = g.is_private || (g.sender_user_id.is_none() && g.sender_chat_id.is_none());
    let sender_row = if is_anon {
        row()
            .gap(8.0)
            .center_y()
            .child(
                el().size(24.0, 24.0)
                    .radius(12.0)
                    .fill(tg_blue())
                    .center()
                    .child(text("?").font(type_::LABEL).color(Color::WHITE)),
            )
            .child(text("Аноним").font(type_::BODY).color(tg_blue()))
    } else if let Some(uid) = g.sender_user_id {
        let name = s
            .profile
            .user_names
            .get(&uid)
            .cloned()
            .unwrap_or_else(|| "Пользователь".into());
        let avatar_path = s
            .sidebar
            .chats
            .values()
            .find(|c| c.user_id == Some(uid))
            .and_then(|c| c.photo_path.as_ref());
        let avatar = if let Some(p) = avatar_path
            && let Some(decoded) = s.media.images.get(p, true)
        {
            el().size(24.0, 24.0)
                .radius(12.0)
                .clip_rounded(12.0)
                .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
        } else {
            let ch = name
                .chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .to_string();
            el().size(24.0, 24.0)
                .radius(12.0)
                .fill(tg_blue())
                .center()
                .child(text(ch).font(type_::LABEL).color(Color::WHITE))
        };
        row()
            .gap(8.0)
            .center_y()
            .child(avatar)
            .child(text(name).font(type_::BODY).color(tg_blue()).truncate())
    } else {
        let cid = g.sender_chat_id.unwrap_or(0);
        let name = s
            .sidebar
            .chats
            .get(&cid)
            .map(|c| c.title.clone())
            .unwrap_or_else(|| "Чат".into());
        let avatar = if let Some(p) = s.sidebar.chats.get(&cid).and_then(|c| c.photo_path.as_ref())
            && let Some(decoded) = s.media.images.get(p, true)
        {
            el().size(24.0, 24.0)
                .radius(12.0)
                .clip_rounded(12.0)
                .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
        } else {
            let ch = name
                .chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .to_string();
            el().size(24.0, 24.0)
                .radius(12.0)
                .fill(tg_blue())
                .center()
                .child(text(ch).font(type_::LABEL).color(Color::WHITE))
        };
        row()
            .gap(8.0)
            .center_y()
            .child(avatar)
            .child(text(name).font(type_::BODY).color(tg_blue()).truncate())
    };

    let mut table = col()
        .w_full()
        .radius(10.0)
        .clip_rounded(10.0)
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
        .child(gift_info_row("От", sender_row, t, false));

    let date_str = format::format_date_time(g.date);
    if !date_str.is_empty() {
        table = table.child(gift_info_row(
            "Дата",
            text(date_str).font(type_::BODY).color(t.text),
            t,
            true,
        ));
    }

    if g.star_count > 0 {
        table = table.child(gift_info_row(
            "Стоимость",
            text(format!("★ {}", g.star_count))
                .font(type_::BODY)
                .color(t.text),
            t,
            true,
        ));
    } else if g.is_upgraded && g.number > 0 {
        table = table.child(gift_info_row(
            "Номер",
            text(format!("#{}", g.number))
                .font(type_::BODY)
                .color(t.text),
            t,
            true,
        ));
    }

    if !g.text.is_empty() {
        table = table.child(gift_info_row(
            "Сообщение",
            text(g.text.clone()).font(type_::BODY).color(t.text),
            t,
            true,
        ));
    }

    let card = col()
        .key("gift-modal-card")
        .w(360.0)
        .radius(16.0)
        .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
        .transition(Transition::scale(0.92).combined(Transition::opacity()))
        .motion(motion::SNAPPY)
        .on_press(|_s: &mut State| {})
        .child(
            col()
                .w_full()
                .px(20.0)
                .pt(14.0)
                .pb(18.0)
                .gap(12.0)
                .items_center()
                .child(
                    row().w_full().justify_end().child(
                        el().key("gift-modal-close")
                            .role("button")
                            .label("Закрыть")
                            .size(28.0, 28.0)
                            .radius(14.0)
                            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                            .center()
                            .child(text("✕").font(type_::LABEL).color(t.text_secondary))
                            .on_press(|s: &mut State| s.profile.selected_gift = None),
                    ),
                )
                .child(visual)
                .child(text(title).font(type_::TITLE).color(t.text))
                .child(table),
        )
        .child(
            el().w_full()
                .px(20.0)
                .py(14.0)
                .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x18))
                .child(
                    el().key("gift-modal-ok")
                        .role("button")
                        .label("OK")
                        .w_full()
                        .h(38.0)
                        .radius(10.0)
                        .fill(tg_blue())
                        .hover(tg_blue().alpha(0.88))
                        .press_scale(0.97)
                        .motion(motion::SNAPPY)
                        .center()
                        .child(text("OK").font(type_::BODY).color(Color::WHITE))
                        .on_press(|s: &mut State| s.profile.selected_gift = None),
                ),
        );

    Some(
        el().key("gift-modal-backdrop")
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0xA8))
            .transition(Transition::opacity())
            .motion(motion::SNAPPY)
            .center()
            .on_press(|s: &mut State| s.profile.selected_gift = None)
            .child(card),
    )
}

fn gift_info_row(label: &str, value: El, t: Theme, top_border: bool) -> El {
    let r = row()
        .w_full()
        .min_h(40.0)
        .child(
            el().w(104.0)
                .px(12.0)
                .py(8.0)
                .center_y()
                .child(text(label.to_string()).font(type_::LABEL).color(t.text_secondary)),
        )
        .child(
            el().w(1.0)
                .h_full()
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E)),
        )
        .child(
            el().grow(1.0)
                .shrink()
                .min_w(0.0)
                .px(12.0)
                .py(8.0)
                .center_y()
                .child(value),
        );
    if top_border {
        col()
            .w_full()
            .child(
                el().w_full()
                    .h(1.0)
                    .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E)),
            )
            .child(r)
    } else {
        r
    }
}
