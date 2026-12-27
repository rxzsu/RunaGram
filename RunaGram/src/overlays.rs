use crate::format;
use crate::state::{State, tg_blue};
use rune::tok::{self, Theme, motion, type_};
use rune::{
    BackdropBlur, Color, Drag, El, LineCap, Phase, Shape, SurfaceFit, TextStyle, Transition,
    VectorFit, col, el, lottie_fit, row, text,
};
use std::path::PathBuf;

pub fn message_context_menu(s: &State, t: Theme) -> El {
    let Some((chat_id, msg_id, raw_x, raw_y)) = s.chat.context_menu else {
        return el().size(0.0, 0.0);
    };
    let Some(msg) = s
        .chat
        .messages
        .get(&chat_id)
        .and_then(|list| list.iter().find(|m| m.id == msg_id))
        .cloned()
    else {
        return el().size(0.0, 0.0);
    };
    let quick = ["👍", "❤️", "🔥", "😂", "😮", "😢"];
    let mut rx_row = row().w_full().gap(4.0).center_y().justify_between();
    for em in quick {
        let anim_px = s
            .media
            .animated_emoji_paths
            .get(em)
            .and_then(|p| s.media.emoji_anims.pixels(p));
        rx_row = rx_row.child(
            el().key(format!("ctx-rx-{em}"))
                .role("button")
                .label(format!("Реакция {em}"))
                .size(30.0, 30.0)
                .radius(15.0)
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
                .press_scale(0.86)
                .motion(motion::SNAPPY)
                .center()
                .child(if let Some(px) = anim_px {
                    el().size(20.0, 20.0).pixels_fit(px, SurfaceFit::Fit)
                } else {
                    text(em).font(TextStyle::new(15.0, 400.0)).color(Color::WHITE)
                })
                .on_press(move |s: &mut State| {
                    s.toggle_reaction(chat_id, msg_id, em);
                    s.chat.context_menu = None;
                }),
        );
    }

    let menu_item = |key: String, label: &'static str, color: Color, on_press: Box<dyn Fn(&mut State, &mut rune::Tx)>| {
        row()
            .key(key)
            .role("button")
            .label(label)
            .w_full()
            .h(34.0)
            .px(10.0)
            .radius(9.0)
            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
            .press_scale(0.98)
            .motion(motion::SNAPPY)
            .center_y()
            .child(text(label).font(TextStyle::new(13.0, 500.0)).color(color))
            .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                on_press(s, tx);
                s.chat.context_menu = None;
            })
    };

    let r_text = msg.text.clone();
    let e_text = msg.text.clone();
    let c_text = msg.text.clone();
    let p_msg = msg.clone();
    let is_out = msg.is_outgoing;

    let mut menu = col()
        .key("msg-context-menu")
        .w(224.0)
        .padding(8.0)
        .gap(2.0)
        .radius(14.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0x16, 0x18, 0x20, 0xD8))
        .backdrop_blur(BackdropBlur::new(22.0).saturate(1.5).brightness(1.02))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x18))
        .shadow(14.0, 32.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x60))
        .on_press(|_: &mut State| {})
        .child(el().px(2.0).pb(4.0).child(rx_row))
        .child(el().w_full().h(1.0).fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0D)).my(2.0))
        .child(menu_item(
            "ctx-reply".into(),
            "Ответить",
            t.text,
            Box::new(move |s: &mut State, _tx: &mut rune::Tx| {
                s.chat.editing = None;
                s.chat.reply_to = Some((msg_id, r_text.clone()));
            }),
        ));
    if !c_text.is_empty() {
        menu = menu.child(menu_item(
            "ctx-copy".into(),
            "Копировать",
            t.text,
            Box::new(move |_s: &mut State, tx: &mut rune::Tx| {
                let _ = tx.copy(&c_text);
            }),
        ));
    }
    menu = menu.child(menu_item(
        "ctx-forward".into(),
        "Переслать",
        t.text,
        Box::new(move |s: &mut State, _tx: &mut rune::Tx| {
            s.chat.forward_draft = Some((chat_id, vec![msg_id]));
        }),
    ));
    if is_out && !msg.text.is_empty() {
        menu = menu.child(menu_item(
            "ctx-edit".into(),
            "Изменить",
            t.text,
            Box::new(move |s: &mut State, _tx: &mut rune::Tx| {
                s.chat.reply_to = None;
                s.chat.editing = Some((msg_id, e_text.clone()));
                s.chat.composer = rune::TextEdit::new(e_text.clone());
            }),
        ));
    }
    menu = menu
        .child(menu_item(
            "ctx-pin".into(),
            "Закрепить",
            t.text,
            Box::new(move |s: &mut State, _tx: &mut rune::Tx| {
                if let Some(td) = &s.td {
                    td.pin_chat_message(chat_id, msg_id);
                }
                s.chat.pinned_messages.insert(chat_id, p_msg.clone());
            }),
        ))
        .child(el().w_full().h(1.0).fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0D)).my(2.0))
        .child(menu_item(
            "ctx-del-me".into(),
            "Удалить у себя",
            Color::srgb_u8(0xFF, 0x7E, 0x75),
            Box::new(move |s: &mut State, _tx: &mut rune::Tx| {
                if let Some(td) = &s.td {
                    td.delete_messages(chat_id, vec![msg_id], false);
                }
                if let Some(list) = s.chat.messages.get_mut(&chat_id) {
                    list.retain(|m| m.id != msg_id);
                }
            }),
        ))
        .child(menu_item(
            "ctx-del-all".into(),
            "Удалить у всех",
            Color::srgb_u8(0xFF, 0x5E, 0x55),
            Box::new(move |s: &mut State, _tx: &mut rune::Tx| {
                if let Some(td) = &s.td {
                    td.delete_messages(chat_id, vec![msg_id], true);
                }
                if let Some(list) = s.chat.messages.get_mut(&chat_id) {
                    list.retain(|m| m.id != msg_id);
                }
            }),
        ));

    let x = raw_x.clamp(12.0, 860.0);
    let y = (raw_y - 36.0).clamp(48.0, 460.0);
    el().key("msg-context-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .on_press(|s: &mut State| s.chat.context_menu = None)
        .child(el().absolute(x, y).child(menu))
}

pub fn forward_modal(s: &State, t: Theme) -> El {
    let mut list = col().w_full().gap(4.0);
    for &cid in &s.sidebar.chat_order {
        let Some(chat) = s.sidebar.chats.get(&cid) else {
            continue;
        };
        let avatar = if let Some(p) = &chat.photo_path
            && let Some(decoded) = s.media.images.get(p, true)
        {
            el().size(36.0, 36.0)
                .radius(18.0)
                .clip_rounded(18.0)
                .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
        } else {
            let ch = chat
                .title
                .chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .to_string();
            el().size(36.0, 36.0)
                .radius(18.0)
                .fill(tg_blue())
                .center()
                .child(text(ch).font(TextStyle::new(14.0, 600.0)).color(Color::WHITE))
        };
        list = list.child(
            row()
                .key(format!("fwd-chat-{cid}"))
                .role("button")
                .label(format!("Переслать в {}", chat.title))
                .w_full()
                .h(48.0)
                .px(10.0)
                .gap(10.0)
                .radius(12.0)
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
                .press_scale(0.985)
                .motion(motion::SNAPPY)
                .center_y()
                .on_press(move |s: &mut State| s.forward_to_chat(cid))
                .child(avatar)
                .child(
                    text(chat.title.clone())
                        .font(TextStyle::new(14.0, 500.0))
                        .color(t.text)
                        .truncate(),
                ),
        );
    }

    let card = col()
        .key("forward-modal-card")
        .w(340.0)
        .max_h(480.0)
        .padding(14.0)
        .gap(10.0)
        .radius(18.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0x18, 0x1A, 0x22, 0xE6))
        .backdrop_blur(BackdropBlur::new(22.0).saturate(1.4).brightness(1.0))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
        .shadow(16.0, 40.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x66))
        .on_press(|_: &mut State| {})
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(
                    text("Переслать сообщение")
                        .font(TextStyle::new(15.0, 600.0))
                        .color(t.text),
                )
                .child(
                    el().key("forward-close")
                        .role("button")
                        .label("Закрыть пересылку")
                        .size(28.0, 28.0)
                        .radius(14.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
                        .center()
                        .child(text("✕").font(type_::LABEL).color(t.text_secondary))
                        .on_press(|s: &mut State| s.chat.forward_draft = None),
                ),
        )
        .child(
            col()
                .w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .scroll(rune::ScrollSpec::default())
                .child(list),
        );

    el().key("forward-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x80))
        .center()
        .on_press(|s: &mut State| s.chat.forward_draft = None)
        .child(card)
}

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
        .focusable(true)
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x0A, 0x0C, 0x12, 0x58))
        .backdrop_blur(BackdropBlur::new(26.0).saturate(1.2))
        .transition(Transition::opacity())
        .motion(motion::SNAPPY)
        .on_press(|s: &mut State| s.media.lightbox_path = None)
        .on_key(|s: &mut State, ev: &rune::KeyEvent, _tx: &mut rune::Tx| {
            if ev.key == rune::Key::Escape {
                s.media.lightbox_path = None;
                return true;
            }
            false
        })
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

pub fn gift_modal(s: &State, chat_id: i64, idx: usize) -> Option<El> {
    let t = tok::theme(true);
    let (_, list) = s.profile.gifts.get(&chat_id)?;
    let g = list.get(idx)?;

    let visual = if let Some(p) = &g.sticker_path
        && let Some(pix) = s.media.lottie.pixels(p)
    {
        el().size(120.0, 120.0).pixels_fit(pix, SurfaceFit::Fit)
    } else if let Some(p) = &g.sticker_path
        && s.media.lottie.is_raster_failed(p)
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

    let rarity_row = |name: &str, pm: i32| -> El {
        let mut r = row().gap(6.0).center_y().child(
            text(name.to_string())
                .font(type_::BODY)
                .color(t.text),
        );
        if pm > 0 {
            let pct = if pm % 10 == 0 {
                format!("{}%", pm / 10)
            } else {
                format!("{:.1}%", pm as f32 / 10.0)
            };
            r = r.child(
                el().px(6.0)
                    .h(18.0)
                    .radius(9.0)
                    .fill(tg_blue().alpha(0.22))
                    .center()
                    .child(
                        text(pct)
                            .font(TextStyle::new(10.5, 600.0))
                            .color(tg_blue()),
                    ),
            );
        }
        r
    };

    let mut info_rows: Vec<(&str, El)> = Vec::new();

    if !g.owner_address.is_empty() {
        let short_addr = if g.owner_address.len() > 22 {
            format!("{}…{}", &g.owner_address[..12], &g.owner_address[g.owner_address.len() - 6..])
        } else {
            g.owner_address.clone()
        };
        info_rows.push((
            "Владелец",
            text(short_addr)
                .font(TextStyle::new(12.5, 500.0))
                .color(t.text)
                .truncate(),
        ));
    } else if !g.owner_name.is_empty() {
        info_rows.push((
            "Владелец",
            text(g.owner_name.clone()).font(type_::BODY).color(t.text),
        ));
    }

    info_rows.push((if g.is_upgraded { "Telegram" } else { "От" }, sender_row));

    if !g.model_name.is_empty() {
        info_rows.push(("Модель", rarity_row(&g.model_name, g.model_rarity_pm)));
    }
    if !g.backdrop_name.is_empty() {
        info_rows.push(("Фон", rarity_row(&g.backdrop_name, g.backdrop_rarity_pm)));
    }
    if !g.symbol_name.is_empty() {
        info_rows.push(("Узор", rarity_row(&g.symbol_name, g.symbol_rarity_pm)));
    }
    if g.value_amount > 0 && !g.value_currency.is_empty() {
        let amount_str = format!("~{:.2} {}", g.value_amount as f64 / 100.0, g.value_currency);
        info_rows.push(("Ценность", text(amount_str).font(type_::BODY).color(t.text)));
    }
    if g.total_upgraded_count > 0 && g.max_upgraded_count > 0 {
        info_rows.push((
            "Количество",
            text(format!(
                "{} / {} выпущен",
                g.total_upgraded_count, g.max_upgraded_count
            ))
            .font(type_::BODY)
            .color(t.text),
        ));
    }

    let date_str = format::format_date_time(g.date);
    if !date_str.is_empty() && !g.is_upgraded {
        info_rows.push(("Дата", text(date_str).font(type_::BODY).color(t.text)));
    }

    if g.star_count > 0 {
        info_rows.push((
            "Стоимость",
            text(format!("★ {}", g.star_count))
                .font(type_::BODY)
                .color(t.text),
        ));
    }

    if !g.text.is_empty() {
        info_rows.push((
            "Сообщение",
            text(g.text.clone()).font(type_::BODY).color(t.text),
        ));
    }

    let mut table = col()
        .w_full()
        .radius(12.0)
        .clip_rounded(12.0)
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
        .fill(Color::srgba_u8(0x16, 0x18, 0x20, 0xF0));
    for (idx, (label, val)) in info_rows.into_iter().enumerate() {
        table = table.child(gift_info_row(label, val, t, idx > 0));
    }

    let rgb_to_color = |rgb: u32| {
        Color::srgb_u8(
            ((rgb >> 16) & 0xFF) as u8,
            ((rgb >> 8) & 0xFF) as u8,
            (rgb & 0xFF) as u8,
        )
    };
    let mut header_hero = col()
        .w_full()
        .px(20.0)
        .pt(14.0)
        .pb(18.0)
        .gap(6.0)
        .items_center();
    if let (Some(c1), Some(c2)) = (g.backdrop_center_rgb, g.backdrop_edge_rgb) {
        header_hero = header_hero.linear_gradient(
            std::f32::consts::PI,
            [(0.0, rgb_to_color(c1)), (1.0, rgb_to_color(c2))],
        );
    }
    if let Some(sp) = &g.symbol_thumb_path
        && let Some(dec) = s.media.images.get(sp, true).or_else(|| s.media.images.get(sp, false))
    {
        for (px, py, sz, rot) in [
            (28.0, 26.0, 26.0, -0.35),
            (318.0, 28.0, 28.0, 0.30),
            (64.0, 106.0, 24.0, 0.25),
            (286.0, 114.0, 26.0, -0.28),
            (24.0, 178.0, 24.0, 0.22),
            (324.0, 182.0, 22.0, -0.30),
            (116.0, 32.0, 22.0, -0.20),
            (242.0, 36.0, 22.0, 0.20),
        ] {
            header_hero = header_hero.child(
                el().absolute(px, py)
                    .size(sz, sz)
                    .opacity(0.18)
                    .rotate(rot)
                    .pixels_fit(&dec.pixels, SurfaceFit::Fit)
                    .a11y_hidden(),
            );
        }
    }
    header_hero = header_hero
        .child(
            row().w_full().justify_end().child(
                el().key("gift-modal-close")
                    .role("button")
                    .label("Закрыть")
                    .size(28.0, 28.0)
                    .radius(14.0)
                    .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x28))
                    .hover(Color::srgba_u8(0x00, 0x00, 0x00, 0x40))
                    .center()
                    .child(text("✕").font(type_::LABEL).color(Color::WHITE))
                    .on_press(|s: &mut State| s.profile.selected_gift = None),
            ),
        )
        .child(visual)
        .child(
            text(title)
                .font(TextStyle::new(20.0, 700.0))
                .color(Color::WHITE),
        );
    if !g.model_name.is_empty() {
        header_hero = header_hero.child(
            text(g.model_name.clone())
                .font(TextStyle::new(13.0, 500.0))
                .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xD8)),
        );
    }

    let card = col()
        .key("gift-modal-card")
        .w(376.0)
        .max_h(640.0)
        .radius(18.0)
        .clip_rounded(18.0)
        .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
        .shadow(16.0, 44.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x66))
        .transition(Transition::scale(0.92).combined(Transition::opacity()))
        .motion(motion::SNAPPY)
        .on_press(|_s: &mut State| {})
        .child(header_hero)
        .child(
            col()
                .w_full()
                .shrink()
                .min_h(0.0)
                .scroll(rune::ScrollSpec::default())
                .px(16.0)
                .py(14.0)
                .gap(10.0)
                .child(table),
        )
        .child(
            el().w_full()
                .px(16.0)
                .py(12.0)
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

pub fn account_switcher(s: &State, t: Theme) -> El {
    let mut list = col().w_full().gap(4.0);
    for (idx, slot) in s.accounts.iter().enumerate() {
        let active = idx == s.active;
        let raw_name = slot.meta.display_name();
        let name = if raw_name == "Аккаунт" {
            "Новый аккаунт".to_string()
        } else {
            raw_name
        };
        let sub = if !slot.ready {
            let screen = if active { &s.screen } else { &slot.ui.screen };
            match screen {
                crate::state::Screen::AuthCode => "Ожидание кода…".to_string(),
                crate::state::Screen::AuthPassword => "Ввод пароля 2FA…".to_string(),
                crate::state::Screen::AuthQr(_) => "Вход по QR-коду…".to_string(),
                _ => "Вход не выполнен".to_string(),
            }
        } else if !slot.meta.username.is_empty() {
            format!("@{}", slot.meta.username)
        } else if !slot.meta.phone.is_empty() {
            slot.meta.phone.clone()
        } else {
            "Аккаунт".to_string()
        };
        let avatar = if let Some(p) = &slot.meta.photo_path
            && let Some(decoded) = s.media.images.get(p, true)
        {
            el().size(42.0, 42.0)
                .radius(21.0)
                .clip_rounded(21.0)
                .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
        } else {
            el().size(42.0, 42.0)
                .radius(21.0)
                .fill(if active {
                    tg_blue()
                } else {
                    Color::srgb_u8(0x2A, 0x2F, 0x3A)
                })
                .center()
                .child(
                    text(slot.meta.initial())
                        .font(TextStyle::new(16.0, 600.0))
                        .color(if active {
                            Color::WHITE
                        } else {
                            Color::srgb_u8(0xC8, 0xD0, 0xDC)
                        }),
                )
        };
        let slot_id = slot.id;
        let drag_state = s.account_drag.as_ref().filter(|d| d.id == slot_id);
        let is_dragging = drag_state.is_some_and(|d| d.did_drag);
        let (visual_dy, squash_x, stretch_y, tilt, shear) = if let Some(ds) = drag_state
            && ds.did_drag
        {
            let shift = (idx as f32 - ds.start_idx as f32) * 66.0;
            let visual_dy = ds.dy - shift;
            let v = (ds.vy / 1100.0).clamp(-1.0, 1.0);
            let stretch_y = 1.035 + v.abs() * 0.08;
            let squash_x = 1.035 - v.abs() * 0.045;
            (visual_dy, squash_x, stretch_y, v * 0.028, v * 0.022)
        } else {
            (0.0, 1.0, 1.0, 0.0, 0.0)
        };
        let mut row_el = row()
            .key(format!("account-row-{slot_id}"))
            .role("button")
            .label(format!("Переключиться на {name}"))
            .w_full()
            .h(62.0)
            .px(10.0)
            .gap(11.0)
            .radius(14.0)
            .continuous_corners()
            .fill(if is_dragging {
                Color::srgba_u8(0x22, 0x29, 0x36, 0xA8)
            } else if active {
                tg_blue().alpha(0.14)
            } else {
                Color::TRANSPARENT
            })
            .border(
                1.0,
                if is_dragging {
                    tg_blue().alpha(0.65)
                } else if active {
                    tg_blue().alpha(0.35)
                } else {
                    Color::TRANSPARENT
                },
            )
            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
            .press_scale(0.985)
            .motion(rune::Spring::bouncy(0.42, 0.28))
            .scale_xy(squash_x, stretch_y)
            .rotate(tilt)
            .skew_xy(0.0, shear)
            .transform_matrix([1.0, 0.0, 0.0, 1.0, 0.0, visual_dy])
            .center_y()
            .on_drag(move |s: &mut State, d: &mut rune::Drag, tx: &mut rune::Tx| {
                s.drag_account(slot_id, d, tx);
            })
            .child(avatar)
            .child(
                col()
                    .grow(1.0)
                    .gap(2.0)
                    .child(
                        row()
                            .gap(6.0)
                            .center_y()
                            .child(
                                text(name)
                                    .font(TextStyle::new(14.0, 600.0))
                                    .color(t.text),
                            )
                            .child(if idx == 0 && s.accounts.len() > 1 {
                                text("Главный")
                                    .font(TextStyle::new(10.0, 600.0))
                                    .color(tg_blue().alpha(0.85))
                            } else {
                                text("").font(TextStyle::new(10.0, 400.0))
                            }),
                    )
                    .child(
                        text(sub)
                            .font(TextStyle::new(12.0, 400.0))
                            .color(t.text_secondary),
                    ),
            );
        if is_dragging {
            row_el = row_el.backdrop_blur(BackdropBlur::new(18.0).saturate(1.3).brightness(1.02));
        }
        if s.accounts.len() > 1 {
            row_el = row_el.child(
                el().key(format!("account-grip-{slot_id}"))
                    .w(18.0)
                    .h(28.0)
                    .center()
                    .child(
                        text("⋮⋮")
                            .font(TextStyle::new(13.0, 600.0))
                            .color(t.text_secondary.alpha(if is_dragging { 0.9 } else { 0.45 }))
                            .a11y_hidden(),
                    ),
            );
        }
        if active {
            row_el = row_el.child(check_icon(tg_blue()));
        } else if slot.ready {
            let dot = match slot.connection {
                crate::tdlib::ConnectionStatus::Ready => Color::srgb_u8(0x34, 0xC7, 0x59),
                crate::tdlib::ConnectionStatus::Updating => tg_blue(),
                crate::tdlib::ConnectionStatus::Connecting
                | crate::tdlib::ConnectionStatus::WaitingForNetwork => {
                    Color::srgb_u8(0xFF, 0x9F, 0x0A)
                }
                crate::tdlib::ConnectionStatus::ConnectingToProxy => {
                    Color::srgb_u8(0xFF, 0x45, 0x3A)
                }
            };
            row_el = row_el.child(el().size(8.0, 8.0).radius(4.0).fill(dot));
        }
        list = list.child(row_el);
    }

    let add = row()
        .key("account-add")
        .role("button")
        .label("Добавить аккаунт")
        .w_full()
        .h(38.0)
        .px(12.0)
        .gap(12.0)
        .radius(10.0)
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
        .press_scale(0.985)
        .motion(motion::SNAPPY)
        .center_y()
        .on_press(|s: &mut State| {
            s.accounts_open = false;
            s.add_account();
        })
        .child(
            el().size(20.0, 20.0).center().shape(
                Shape::new()
                    .stroke_svg("M10.0 2.5 A7.5 7.5 0 1 0 10.0 17.5 A7.5 7.5 0 1 0 10.0 2.5", 1.4, LineCap::Round, t.text_secondary)
                    .stroke_svg("M10.0 6.5 L10.0 13.5", 1.5, LineCap::Round, t.text_secondary)
                    .stroke_svg("M6.5 10.0 L13.5 10.0", 1.5, LineCap::Round, t.text_secondary),
            ),
        )
        .child(
            text("Добавить аккаунт")
                .font(TextStyle::new(13.5, 500.0))
                .color(t.text),
        );

    let divider = || {
        el().w_full()
            .h(1.0)
            .my(3.0)
            .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
    };

    let nav_item = |key: &'static str, label: &'static str, right: String, icon: Shape, action: Box<dyn Fn(&mut State)>| {
        row()
            .key(key)
            .role("button")
            .label(label)
            .w_full()
            .h(38.0)
            .px(12.0)
            .gap(12.0)
            .radius(10.0)
            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
            .press_scale(0.985)
            .motion(motion::SNAPPY)
            .center_y()
            .on_press(move |s: &mut State| {
                s.accounts_open = false;
                action(s);
            })
            .child(el().size(20.0, 20.0).shape(icon))
            .child(
                text(label)
                    .font(TextStyle::new(13.5, 500.0))
                    .color(t.text)
                    .grow(1.0),
            )
            .child(
                text(right)
                    .font(TextStyle::new(11.5, 500.0))
                    .color(tg_blue()),
            )
    };

    let ic = t.text_secondary;
    let settings_icon = Shape::new()
        .stroke_svg("M10.0 6.8 A3.2 3.2 0 1 0 10.0 13.2 A3.2 3.2 0 1 0 10.0 6.8", 1.45, LineCap::Round, ic)
        .stroke_svg("M10.0 2.5 L10.0 4.6 M10.0 15.4 L10.0 17.5 M2.5 10.0 L4.6 10.0 M15.4 10.0 L17.5 10.0 M4.7 4.7 L6.2 6.2 M13.8 13.8 L15.3 15.3 M15.3 4.7 L13.8 6.2 M6.2 13.8 L4.7 15.3", 1.45, LineCap::Round, ic);
    let bookmark_icon = Shape::new().stroke_svg(
        "M5.5 3.0 L14.5 3.0 L14.5 17.2 L10.0 13.6 L5.5 17.2 Z",
        1.45,
        LineCap::Round,
        ic,
    );
    let diamond_icon = Shape::new()
        .stroke_svg("M5.5 4.0 L14.5 4.0 L17.2 8.2 L10.0 16.5 L2.8 8.2 Z", 1.45, LineCap::Round, ic)
        .stroke_svg("M2.8 8.2 L17.2 8.2", 1.25, LineCap::Round, ic);
    let group_icon = Shape::new()
        .stroke_svg("M7.5 4.2 A2.6 2.6 0 1 0 7.5 9.4 A2.6 2.6 0 1 0 7.5 4.2", 1.4, LineCap::Round, ic)
        .stroke_svg("M2.8 16.2 C2.8 13.0 5.0 11.4 7.5 11.4 C10.0 11.4 12.2 13.0 12.2 16.2", 1.4, LineCap::Round, ic)
        .stroke_svg("M13.2 5.2 A2.1 2.1 0 0 1 13.2 9.4", 1.35, LineCap::Round, ic)
        .stroke_svg("M14.0 12.0 C15.8 12.5 17.0 13.9 17.0 16.0", 1.35, LineCap::Round, ic);

    let gram_lbl = s
        .settings
        .wallet_state
        .as_ref()
        .filter(|w| w.gram_amount > 0)
        .map(|w| format!("{:.2}", w.gram_amount as f64 / 1_000_000_000.0))
        .unwrap_or_default();

    let card = col()
        .key("accounts-menu-card")
        .absolute(10.0, 48.0)
        .w(268.0)
        .padding(8.0)
        .gap(2.0)
        .radius(16.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0x16, 0x18, 0x20, 0xE6))
        .backdrop_blur(BackdropBlur::new(24.0).saturate(1.35).brightness(1.02))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
        .shadow(14.0, 38.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x62))
        .on_press(|_: &mut State| {})
        .child(list)
        .child(add)
        .child(divider())
        .child(nav_item(
            "menu-my-profile",
            "Мой профиль",
            String::new(),
            Shape::new()
                .stroke_svg(
                    "M9.0 3.0 A2.8 2.8 0 1 0 9.0 8.6 A2.8 2.8 0 1 0 9.0 3.0",
                    1.4,
                    LineCap::Round,
                    t.text_secondary,
                )
                .stroke_svg(
                    "M3.5 15.5 C3.5 12.2 6.0 10.6 9.0 10.6 C12.0 10.6 14.5 12.2 14.5 15.5",
                    1.4,
                    LineCap::Round,
                    t.text_secondary,
                ),
            Box::new(|s: &mut State| s.open_my_profile()),
        ))
        .child(nav_item(
            "menu-settings",
            "Настройки",
            String::new(),
            settings_icon,
            Box::new(|s: &mut State| s.open_settings(crate::state::SettingsTab::Root)),
        ))
        .child(nav_item(
            "menu-saved",
            "Избранное",
            String::new(),
            bookmark_icon,
            Box::new(|s: &mut State| s.open_saved_messages()),
        ))
        .child(nav_item(
            "menu-wallet",
            "Деньги",
            gram_lbl,
            diamond_icon,
            Box::new(|s: &mut State| {
                s.settings.wallet_open = true;
                if let Some(td) = &s.td {
                    td.load_ton_wallet_state();
                    td.get_ton_wallet_transactions(30);
                    td.get_ton_transactions(20);
                    td.get_ton_wallet_staking_info();
                    td.get_ton_wallet_nfts(50);
                }
            }),
        ))
        .child(divider())
        .child(nav_item(
            "menu-new-group",
            "Создать группу",
            String::new(),
            group_icon,
            Box::new(|s: &mut State| {
                if let Some(td) = &s.td {
                    td.create_new_supergroup_chat("Новая группа", false);
                }
            }),
        ));

    el().key("accounts-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x28))
        .transition(Transition::opacity())
        .motion(motion::SNAPPY)
        .on_press(|s: &mut State| s.accounts_open = false)
        .child(card)
}

fn plus_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg("M10.0 5.0 L10.0 15.0", 1.8, LineCap::Round, color)
        .stroke_svg("M5.0 10.0 L15.0 10.0", 1.8, LineCap::Round, color);
    el().size(16.0, 16.0).shape(s)
}

fn check_icon(color: Color) -> El {
    let s = Shape::new().stroke_svg("M5.5 10.5 L8.8 13.6 L14.5 7.2", 1.9, LineCap::Round, color);
    el().size(18.0, 18.0).shape(s)
}

const VIDEO_W: f32 = 880.0;
const VIDEO_H: f32 = 500.0;
const HUD_W: f32 = 380.0;
const SCRUB_W: f32 = HUD_W - 28.0;
const SCRUB_H: f32 = 16.0;
const SCRUB_KNOB: f32 = 10.0;
const SCRUB_TRACK_H: f32 = 3.0;

pub fn video_player_modal(s: &State, t: Theme) -> El {
    let Some(v) = &s.video_overlay else {
        return el().size(0.0, 0.0);
    };
    let close_btn = el()
        .key("video-close")
        .role("button")
        .label("Закрыть видеоплеер")
        .pin(None, Some(18.0), Some(18.0), None)
        .size(34.0, 34.0)
        .radius(17.0)
        .fill(Color::srgba_u8(0x14, 0x16, 0x1C, 0xB8))
        .backdrop_blur(BackdropBlur::new(18.0).saturate(1.4).brightness(1.02))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1A))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1E))
        .press_scale(0.92)
        .motion(motion::SNAPPY)
        .center()
        .child(
            text("✕")
                .font(TextStyle::new(13.0, 600.0))
                .color(Color::WHITE),
        )
        .on_press(|s: &mut State| s.close_video());

    let video_area = if let Some(p) = &v.player {
        el()
            .key("video-frame")
            .size(VIDEO_W, VIDEO_H)
            .radius(12.0)
            .clip_rounded(12.0)
            .fill(Color::srgba_u8(0x0E, 0x10, 0x16, 0x40))
            .on_press(|s: &mut State| s.toggle_video())
            .video(p, SurfaceFit::Fit)
    } else {
        el()
            .key("video-placeholder")
            .size(VIDEO_W, VIDEO_H)
            .radius(12.0)
            .fill(Color::srgba_u8(0x0E, 0x10, 0x15, 0xF0))
            .center()
            .child(
                col()
                    .gap(10.0)
                    .center()
                    .child(
                        el().size(48.0, 48.0)
                            .radius(24.0)
                            .border(1.5, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x35))
                            .center()
                            .child(
                                el().size(18.0, 18.0).shape(Shape::new().stroke_svg(
                                    "M4.5 3.0 L13.5 9.0 L4.5 15.0 Z",
                                    1.6,
                                    LineCap::Round,
                                    Color::WHITE,
                                )),
                            ),
                    )
                    .child(
                        text(v.status_text())
                            .font(SMALL_12_STYLE)
                            .color(t.text_secondary),
                    ),
            )
    };

    let scrub = if v.player.is_some() {
        video_scrub_bar(v, SCRUB_W)
    } else {
        el().size(SCRUB_W, SCRUB_H)
    };

    let playing = v.player.as_ref().is_some_and(|p| p.is_playing());
    let (cur_s, dur_s, muted, rate, dims) = v
        .player
        .as_ref()
        .map(|p| {
            (
                p.time(),
                p.duration().unwrap_or(0.0),
                p.muted(),
                p.rate(),
                p.natural_size().unwrap_or((0, 0)),
            )
        })
        .unwrap_or((0.0, 0.0, false, 1.0, (0, 0)));
    let shown_time = v.scrub_target.unwrap_or(cur_s).clamp(0.0, dur_s.max(0.0));
    let speed_lbl = if (rate - 1.0).abs() < 0.05 {
        "1×".to_string()
    } else if (rate - 1.25).abs() < 0.05 {
        "1.25×".to_string()
    } else if (rate - 1.5).abs() < 0.05 {
        "1.5×".to_string()
    } else if (rate - 2.0).abs() < 0.05 {
        "2×".to_string()
    } else {
        format!("{rate:.2}×")
    };
    let quality_lbl = if dims.1 > 0 {
        format!("{}p", dims.1)
    } else {
        "HD".to_string()
    };

    let toggle_btn = el()
        .key("video-toggle")
        .role("button")
        .label(if playing { "Пауза" } else { "Смотреть" })
        .size(30.0, 30.0)
        .radius(15.0)
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
        .press_scale(0.9)
        .motion(motion::SNAPPY)
        .center()
        .child(if playing {
            row()
                .gap(3.0)
                .center()
                .child(el().w(2.5).h(12.0).radius(1.25).fill(Color::WHITE))
                .child(el().w(2.5).h(12.0).radius(1.25).fill(Color::WHITE))
        } else {
            el().size(13.0, 13.0).shape(Shape::new().stroke_svg(
                "M3.0 1.5 L11.0 6.5 L3.0 11.5 Z",
                1.6,
                LineCap::Round,
                Color::WHITE,
            ))
        })
        .on_press(|s: &mut State| s.toggle_video());

    let mute_icon = if muted {
        Shape::new()
            .stroke_svg("M3.0 6.0 L5.8 6.0 L9.2 3.2 L9.2 12.8 L5.8 10.0 L3.0 10.0 Z", 1.4, LineCap::Round, Color::WHITE)
            .stroke_svg("M11.6 6.2 L14.6 9.8", 1.4, LineCap::Round, Color::srgba_u8(0xFF, 0x7A, 0x72, 0xFF))
            .stroke_svg("M14.6 6.2 L11.6 9.8", 1.4, LineCap::Round, Color::srgba_u8(0xFF, 0x7A, 0x72, 0xFF))
    } else {
        Shape::new()
            .stroke_svg("M3.0 6.0 L5.8 6.0 L9.2 3.2 L9.2 12.8 L5.8 10.0 L3.0 10.0 Z", 1.4, LineCap::Round, Color::WHITE)
            .stroke_svg("M11.6 5.6 Q13.6 8.0 11.6 10.4", 1.4, LineCap::Round, Color::WHITE)
    };
    let mute_btn = el()
        .key("video-mute")
        .role("button")
        .label(if muted { "Включить звук" } else { "Выключить звук" })
        .size(30.0, 30.0)
        .radius(15.0)
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
        .press_scale(0.9)
        .motion(motion::SNAPPY)
        .center()
        .child(el().size(16.0, 16.0).shape(mute_icon))
        .on_press(|s: &mut State| s.toggle_video_mute());

    let speed_btn = el()
        .key("video-speed")
        .role("button")
        .label("Скорость воспроизведения")
        .h(26.0)
        .px(7.0)
        .radius(13.0)
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
        .press_scale(0.92)
        .motion(motion::SNAPPY)
        .center()
        .child(
            text(speed_lbl)
                .font(TextStyle::new(11.5, 600.0))
                .color(Color::WHITE),
        )
        .on_press(|s: &mut State| s.cycle_video_speed());

    let quality_lbl_el = text(quality_lbl)
        .font(TextStyle::new(11.0, 500.0))
        .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x8A));

    let hud_visible = !playing
        || v.scrub_target.is_some()
        || v.last_activity.elapsed().as_secs_f32() < 2.2;
    let hud_opacity = if hud_visible { 1.0 } else { 0.0 };

    let hud = col()
        .key("video-hud")
        .w(HUD_W)
        .px(14.0)
        .py(8.0)
        .gap(4.0)
        .radius(16.0)
        .continuous_corners()
        .fill(Color::srgba_u8(
            0x14,
            0x16,
            0x1C,
            if playing { 0xC8 } else { 0x9C },
        ))
        .backdrop_blur(BackdropBlur::new(22.0).saturate(1.6).brightness(1.04))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x18))
        .shadow(8.0, 24.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x55))
        .opacity(hud_opacity)
        .motion(motion::SNAPPY)
        .on_press(|_: &mut State| {})
        .child(
            row()
                .w_full()
                .h(28.0)
                .center_y()
                .gap(6.0)
                .child(mute_btn)
                .child(el().grow(1.0))
                .child(toggle_btn)
                .child(el().grow(1.0))
                .child(quality_lbl_el)
                .child(speed_btn),
        )
        .child(scrub)
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(
                    text(clock_label(shown_time))
                        .font(TextStyle::new(11.0, 500.0))
                        .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xCC)),
                )
                .child(
                    text(clock_label(dur_s))
                        .font(TextStyle::new(11.0, 500.0))
                        .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x7A)),
                ),
        );

    let stage = col()
        .gap(16.0)
        .center()
        .on_press(|_: &mut State| {})
        .on_pointer_move(|s: &mut State, _| s.touch_video_hud())
        .child(video_area)
        .child(hud);

    el().key("video-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .focusable(true)
        .fill(Color::srgba_u8(0x0A, 0x0C, 0x12, 0x64))
        .backdrop_blur(BackdropBlur::new(26.0).saturate(1.2))
        .transition(Transition::opacity())
        .motion(motion::SNAPPY)
        .on_key(|s: &mut State, ev: &rune::KeyEvent, _| {
            if ev.key == rune::Key::Escape {
                s.close_video();
                return true;
            }
            false
        })
        .on_pointer_move(|s: &mut State, _| s.touch_video_hud())
        .on_press(|s: &mut State| s.close_video())
        .center()
        .child(stage)
        .child(close_btn.opacity(hud_opacity).motion(motion::SNAPPY))
}

const SMALL_12_STYLE: TextStyle = TextStyle::new(12.0, 400.0);

fn video_scrub_bar(v: &crate::state::VideoOverlay, width: f32) -> El {
    let duration = v
        .player
        .as_ref()
        .and_then(|p| p.duration())
        .filter(|d| *d > 0.0)
        .unwrap_or(0.0);
    let shown = v
        .scrub_target
        .unwrap_or_else(|| v.player.as_ref().map_or(0.0, |p| p.time()))
        .clamp(0.0, duration.max(0.0));
    let progress = if duration > 0.0 {
        (shown / duration).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    let travel = (width - SCRUB_KNOB).max(1.0);
    let to_frac = move |x: f32| ((x - SCRUB_KNOB / 2.0) / travel).clamp(0.0, 1.0);
    el().key("video-scrub")
        .role("slider")
        .label("Позиция видео")
        .range_value(shown, 0.0, duration.max(1e-6))
        .on_step(|s: &mut State, steps, _| {
            s.seek_video_by(steps as f64 * 5.0);
        })
        .on_set_value(|s: &mut State, value, _| {
            s.seek_video_to(value);
        })
        .size(width, SCRUB_H)
        .on_drag(move |s: &mut State, d: &mut Drag, _tx| {
            let frac = to_frac(d.x);
            match d.phase {
                Phase::Down => s.video_scrub_begin(frac),
                Phase::Move => s.video_scrub_move(frac),
                Phase::Up => s.video_scrub_end(frac, d.cancelled()),
            }
        })
        .child(
            el().key("video-scrub-track")
                .size(width, SCRUB_TRACK_H)
                .absolute(0.0, (SCRUB_H - SCRUB_TRACK_H) / 2.0)
                .radius(SCRUB_TRACK_H / 2.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x28))
                .a11y_hidden(),
        )
        .child(
            el().key("video-scrub-fill")
                .size(SCRUB_KNOB / 2.0 + progress * travel, SCRUB_TRACK_H)
                .absolute(0.0, (SCRUB_H - SCRUB_TRACK_H) / 2.0)
                .radius(SCRUB_TRACK_H / 2.0)
                .fill(Color::WHITE)
                .a11y_hidden(),
        )
        .child(
            el().key("video-scrub-knob")
                .size(SCRUB_KNOB, SCRUB_KNOB)
                .absolute(progress * travel, (SCRUB_H - SCRUB_KNOB) / 2.0)
                .radius(SCRUB_KNOB / 2.0)
                .fill(Color::WHITE)
                .a11y_hidden(),
        )
}

fn clock_label(secs: f64) -> String {
    let total = secs.max(0.0).round() as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let sec = total % 60;
    if h > 0 {
        format!("{h}:{m:02}:{sec:02}")
    } else {
        format!("{m:02}:{sec:02}")
    }
}

pub fn comments_modal(s: &State, t: Theme) -> El {
    let Some((_chat_id, _post_id, _tid, messages)) = &s.chat.comments_thread else {
        return el().size(0.0, 0.0);
    };
    let mut list = col().w_full().gap(8.0);
    if messages.is_empty() {
        list = list.child(
            el().w_full().py(28.0).center().child(
                text("Комментарии загружаются или их пока нет…")
                    .font(type_::LABEL)
                    .color(t.text_secondary),
            ),
        );
    } else {
        for m in messages {
            let sender = s.sender_display_name(m);
            let ts = format::format_time(m.date);
            list = list.child(
                col()
                    .w_full()
                    .px(12.0)
                    .py(8.0)
                    .gap(3.0)
                    .radius(12.0)
                    .fill(Color::srgba_u8(0x22, 0x25, 0x2E, 0xD8))
                    .child(
                        row()
                            .w_full()
                            .justify_between()
                            .child(
                                text(sender)
                                    .font(TextStyle::new(12.0, 600.0))
                                    .color(tg_blue()),
                            )
                            .child(
                                text(ts)
                                    .font(TextStyle::new(10.5, 400.0))
                                    .color(t.text_secondary),
                            ),
                    )
                    .child(
                        text(if m.text.is_empty() {
                            m.media_kind.clone().unwrap_or_else(|| "Медиа".into())
                        } else {
                            m.text.clone()
                        })
                        .font(TextStyle::new(13.0, 400.0))
                        .color(t.text)
                        .wrap(),
                    ),
            );
        }
    }

    let card = col()
        .key("comments-modal-card")
        .w(460.0)
        .max_h(560.0)
        .padding(16.0)
        .gap(12.0)
        .radius(18.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0x16, 0x18, 0x20, 0xEE))
        .backdrop_blur(BackdropBlur::new(22.0).saturate(1.3))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
        .shadow(16.0, 40.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x66))
        .on_press(|_: &mut State| {})
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(
                    text(format!("Комментарии ({})", messages.len()))
                        .font(TextStyle::new(15.5, 600.0))
                        .color(t.text),
                )
                .child(
                    el().key("comments-close")
                        .role("button")
                        .label("Закрыть комментарии")
                        .size(28.0, 28.0)
                        .radius(14.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
                        .center()
                        .child(text("✕").font(type_::LABEL).color(t.text_secondary))
                        .on_press(|s: &mut State| s.chat.comments_thread = None),
                ),
        )
        .child(
            col()
                .w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .scroll(rune::ScrollSpec::default())
                .child(list),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .pt(4.0)
                .child(
                    rune::text_input(&s.chat.comment_input, type_::BODY)
                        .key("comment-input")
                        .label("Комментарий")
                        .placeholder("Написать комментарий…", t.text_secondary)
                        .color(t.text)
                        .grow(1.0)
                        .shrink()
                        .h(38.0)
                        .px(12.0)
                        .py(8.0)
                        .radius(19.0)
                        .fill(Color::srgba_u8(0x22, 0x25, 0x2E, 0xE6))
                        .on_edit(|s: &mut State| &mut s.chat.comment_input)
                        .on_submit(|s: &mut State, _tx: &mut rune::Tx| s.send_channel_comment()),
                )
                .child(
                    el().key("comment-send-btn")
                        .role("button")
                        .label("Отправить комментарий")
                        .px(14.0)
                        .h(38.0)
                        .radius(19.0)
                        .fill(tg_blue())
                        .press_scale(0.94)
                        .motion(motion::SNAPPY)
                        .center()
                        .on_press(|s: &mut State| s.send_channel_comment())
                        .child(text("→").font(TextStyle::new(15.0, 700.0)).color(Color::WHITE)),
                ),
        );

    el().key("comments-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x80))
        .center()
        .on_press(|s: &mut State| s.chat.comments_thread = None)
        .child(card)
}

pub fn event_log_modal(s: &State, t: Theme) -> El {
    let chat_id = s.chat.selected_chat.unwrap_or(0);
    let events = s.profile.event_log.get(&chat_id);
    let mut list = col().w_full().gap(6.0);
    match events {
        None => {
            list = list.child(
                el().w_full().py(32.0).center().child(
                    text("Загрузка недавних действий…")
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                ),
            );
        }
        Some(arr) if arr.is_empty() => {
            list = list.child(
                el().w_full().py(32.0).center().child(
                    text("За последние 48 часов событий нет")
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                ),
            );
        }
        Some(arr) => {
            for ev in arr {
                let actor = ev
                    .actor_user_id
                    .and_then(|uid| s.profile.user_names.get(&uid).cloned())
                    .or_else(|| {
                        ev.actor_chat_id
                            .and_then(|cid| s.sidebar.chats.get(&cid).map(|c| c.title.clone()))
                    })
                    .unwrap_or_else(|| "Участник".into());
                let ts = format::format_time(ev.date);
                if ev.is_system {
                    list = list.child(
                        row().w_full().center().child(
                            el().px(12.0)
                                .py(4.0)
                                .radius(12.0)
                                .fill(Color::srgba_u8(0x1C, 0x1F, 0x28, 0xE6))
                                .child(
                                    text(format!("{actor} {} {ts}", ev.summary))
                                        .font(TextStyle::new(11.5, 500.0))
                                        .color(t.text_secondary),
                                ),
                        ),
                    );
                } else {
                    let mut card = col()
                        .max_w(480.0)
                        .px(12.0)
                        .py(8.0)
                        .gap(3.0)
                        .radius(12.0)
                        .fill(Color::srgba_u8(0x1E, 0x22, 0x2C, 0xEC))
                        .child(
                            row()
                                .gap(6.0)
                                .center_y()
                                .child(
                                    text(format!("{actor} {}", ev.summary))
                                        .font(TextStyle::new(12.5, 500.0))
                                        .color(tg_blue()),
                                )
                                .child(
                                    text(ts)
                                        .font(TextStyle::new(10.5, 400.0))
                                        .color(t.text_secondary),
                                ),
                        );
                    if !ev.detail.is_empty() {
                        card = card.child(
                            text(ev.detail.clone())
                                .font(TextStyle::new(12.5, 400.0))
                                .color(t.text)
                                .wrap(),
                        );
                    }
                    list = list.child(row().w_full().child(card));
                }
            }
        }
    }

    let card = col()
        .key("event-log-card")
        .w(680.0)
        .max_h(600.0)
        .padding(18.0)
        .gap(12.0)
        .radius(18.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0x12, 0x14, 0x1A, 0xF2))
        .backdrop_blur(BackdropBlur::new(22.0).saturate(1.2))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
        .shadow(18.0, 44.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x6E))
        .on_press(|_: &mut State| {})
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(
                    col()
                        .gap(1.0)
                        .child(
                            text("Недавние действия")
                                .font(TextStyle::new(16.0, 600.0))
                                .color(t.text),
                        )
                        .child(
                            text("Все действия за последние 48 ч")
                                .font(TextStyle::new(11.5, 400.0))
                                .color(t.text_secondary),
                        ),
                )
                .child(
                    el().key("event-log-close")
                        .role("button")
                        .label("Закрыть недавние действия")
                        .size(28.0, 28.0)
                        .radius(14.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
                        .center()
                        .child(text("✕").font(type_::LABEL).color(t.text_secondary))
                        .on_press(|s: &mut State| s.profile.event_log_open = false),
                ),
        )
        .child(
            col()
                .w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .scroll(rune::ScrollSpec::default())
                .child(list),
        );

    el().key("event-log-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x86))
        .center()
        .on_press(|s: &mut State| s.profile.event_log_open = false)
        .child(card)
}

pub fn channel_stats_modal(s: &State, t: Theme) -> El {
    let chat_id = s.chat.selected_chat.unwrap_or(0);
    let stats = s.profile.channel_stats.get(&chat_id);
    let active_tab = s.profile.stats_tab;

    let mut content = col().w_full().gap(14.0);
    if active_tab == 0 {
        match stats {
            None => {
                content = content.child(
                    el().w_full().py(40.0).center().child(
                        text("Загрузка статистики канала…")
                            .font(type_::BODY)
                            .color(t.text_secondary),
                    ),
                );
            }
            Some(st) => {
                let metric_cell = |title: &'static str, m: &crate::tdlib::StatMetric, is_int: bool| {
                    let val_s = if is_int {
                        format!("{:.0}", m.value)
                    } else {
                        format!("{:.1}", m.value)
                    };
                    let delta = m.value - m.prev;
                    let delta_s = if delta >= 0.0 {
                        format!("+{:.0} ({:.1}%)", delta, m.growth_pct)
                    } else {
                        format!("{:.0} ({:.1}%)", delta, m.growth_pct)
                    };
                    let delta_c = if delta >= 0.0 {
                        Color::srgb_u8(0x4C, 0xD9, 0x64)
                    } else {
                        Color::srgb_u8(0xFF, 0x62, 0x5A)
                    };
                    col()
                        .gap(2.0)
                        .grow(1.0)
                        .child(
                            row()
                                .gap(6.0)
                                .center_y()
                                .child(
                                    text(val_s)
                                        .font(TextStyle::new(15.0, 700.0))
                                        .color(t.text),
                                )
                                .child(
                                    text(delta_s)
                                        .font(TextStyle::new(11.5, 500.0))
                                        .color(delta_c),
                                ),
                        )
                        .child(
                            text(title)
                                .font(TextStyle::new(11.5, 400.0))
                                .color(t.text_secondary),
                        )
                };
                let summary_card = col()
                    .w_full()
                    .padding(14.0)
                    .gap(12.0)
                    .radius(14.0)
                    .fill(Color::srgb_u8(0x1C, 0x1E, 0x26))
                    .child(
                        row()
                            .w_full()
                            .gap(16.0)
                            .child(metric_cell("Подписчики", &st.member_count, true))
                            .child(
                                col()
                                    .gap(2.0)
                                    .grow(1.0)
                                    .child(
                                        text(format!("{:.1}%", st.enabled_notifications_pct))
                                            .font(TextStyle::new(15.0, 700.0))
                                            .color(t.text),
                                    )
                                    .child(
                                        text("Уведомления включены")
                                            .font(TextStyle::new(11.5, 400.0))
                                            .color(t.text_secondary),
                                    ),
                            ),
                    )
                    .child(
                        row()
                            .w_full()
                            .gap(16.0)
                            .child(metric_cell("Просмотры постов", &st.mean_view_count, true))
                            .child(metric_cell("Пересылка постов", &st.mean_share_count, true)),
                    )
                    .child(metric_cell("Реакции на посты", &st.mean_reaction_count, false));
                content = content
                    .child(
                        text("Общая")
                            .font(TextStyle::new(13.0, 600.0))
                            .color(t.text_secondary),
                    )
                    .child(summary_card);

                if let Some(g) = &st.member_graph {
                    content = content.child(stat_graph_card("Рост", g, t));
                }
                if let Some(g) = &st.join_graph {
                    content = content.child(stat_graph_card("Подписчики", g, t));
                }
                if let Some(g) = &st.view_by_hour_graph {
                    content = content.child(stat_graph_card("Просмотры по часам (UTC)", g, t));
                }
                if let Some(g) = &st.view_by_source_graph {
                    content = content.child(stat_graph_card("Источники просмотров", g, t));
                }
            }
        }
    } else if active_tab == 1 {
        content = content.child(
            el().w_full().py(40.0).center().child(
                text("Голоса канала (Boosts) — данные запрашиваются через TDLib")
                    .font(type_::LABEL)
                    .color(t.text_secondary),
            ),
        );
    } else {
        content = content.child(
            el().w_full().py(40.0).center().child(
                text("Монетизация канала — Telegram Stars / TON")
                    .font(type_::LABEL)
                    .color(t.text_secondary),
            ),
        );
    }

    let tabs = row()
        .gap(4.0)
        .padding(4.0)
        .radius(18.0)
        .fill(Color::srgba_u8(0x1E, 0x20, 0x28, 0xF2))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12));
    let mut tabs = tabs;
    for (idx, lbl) in [(0u8, "Статистика"), (1u8, "Голоса"), (2u8, "Монетизация")] {
        let sel = active_tab == idx;
        tabs = tabs.child(
            el().key(format!("stats-tab-{idx}"))
                .role("button")
                .label(lbl)
                .px(14.0)
                .h(28.0)
                .radius(14.0)
                .fill(if sel { tg_blue().alpha(0.28) } else { Color::TRANSPARENT })
                .center()
                .on_press(move |s: &mut State| s.profile.stats_tab = idx)
                .child(
                    text(lbl)
                        .font(TextStyle::new(12.0, 500.0))
                        .color(if sel { tg_blue() } else { t.text_secondary }),
                ),
        );
    }

    let card = col()
        .key("channel-stats-card")
        .w(780.0)
        .max_h(640.0)
        .padding(18.0)
        .gap(12.0)
        .radius(18.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0x12, 0x14, 0x1A, 0xF6))
        .backdrop_blur(BackdropBlur::new(22.0).saturate(1.2))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
        .shadow(18.0, 44.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x70))
        .on_press(|_: &mut State| {})
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(
                    text("Статистика")
                        .font(TextStyle::new(17.0, 700.0))
                        .color(t.text),
                )
                .child(
                    el().key("stats-close")
                        .role("button")
                        .label("Закрыть статистику")
                        .size(28.0, 28.0)
                        .radius(14.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
                        .center()
                        .child(text("✕").font(type_::LABEL).color(t.text_secondary))
                        .on_press(|s: &mut State| s.profile.stats_open = false),
                ),
        )
        .child(
            col()
                .w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .scroll(rune::ScrollSpec::default())
                .child(content),
        )
        .child(row().w_full().center().pt(4.0).child(tabs));

    el().key("stats-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x86))
        .center()
        .on_press(|s: &mut State| s.profile.stats_open = false)
        .child(card)
}

fn stat_graph_card(title: &str, g: &crate::tdlib::StatGraph, t: Theme) -> El {
    let w = 700.0f32;
    let h = 150.0f32;
    let mut shape = Shape::new();
    // Subtle horizontal gridlines
    for i in 0..=4 {
        let y = 10.0 + (h - 20.0) * (i as f32 / 4.0);
        shape = shape.stroke_svg(
            &format!("M0 {y:.1} L{w:.1} {y:.1}"),
            1.0,
            LineCap::Round,
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10),
        );
    }

    let n = g.series.iter().map(|s| s.values.len()).max().unwrap_or(0);
    if n >= 2 {
        let max_val = if g.is_stacked_bar {
            (0..n)
                .map(|i| {
                    g.series
                        .iter()
                        .map(|s| s.values.get(i).copied().unwrap_or(0.0).max(0.0))
                        .sum::<f64>()
                })
                .fold(1.0f64, f64::max)
        } else {
            g.series
                .iter()
                .flat_map(|s| s.values.iter().copied())
                .fold(1.0f64, f64::max)
        };
        let min_val = if g.is_stacked_bar {
            0.0
        } else {
            g.series
                .iter()
                .flat_map(|s| s.values.iter().copied())
                .fold(f64::MAX, f64::min)
                .min(0.0)
        };
        let span = (max_val - min_val).max(1.0);

        if g.is_stacked_bar {
            let bw = (w / n as f32).max(2.0);
            for i in 0..n {
                let x = i as f32 * bw + bw * 0.5;
                let mut acc = 0.0f64;
                for sr in &g.series {
                    let v = sr.values.get(i).copied().unwrap_or(0.0).max(0.0);
                    if v <= 0.0 {
                        continue;
                    }
                    let y0 = (h - 10.0) - ((acc - min_val) / span) as f32 * (h - 20.0);
                    acc += v;
                    let y1 = (h - 10.0) - ((acc - min_val) / span) as f32 * (h - 20.0);
                    let col_c = parse_hex_color(&sr.color_hex);
                    shape = shape.stroke_svg(
                        &format!("M{x:.1} {y0:.1} L{x:.1} {y1:.1}"),
                        (bw - 1.5).max(1.5),
                        LineCap::Butt,
                        col_c,
                    );
                }
            }
        } else {
            for sr in &g.series {
                let mut d = String::new();
                for (i, v) in sr.values.iter().enumerate() {
                    let x = (i as f32 / (n - 1) as f32) * w;
                    let y = (h - 10.0) - ((*v - min_val) / span) as f32 * (h - 20.0);
                    if i == 0 {
                        d.push_str(&format!("M{x:.1} {y:.1}"));
                    } else if g.is_step {
                        let prev_y = (h - 10.0)
                            - ((sr.values[i - 1] - min_val) / span) as f32 * (h - 20.0);
                        d.push_str(&format!(" L{x:.1} {prev_y:.1} L{x:.1} {y:.1}"));
                    } else {
                        d.push_str(&format!(" L{x:.1} {y:.1}"));
                    }
                }
                shape = shape.stroke_svg(&d, 2.0, LineCap::Round, parse_hex_color(&sr.color_hex));
            }
        }
    }

    let mut legend = row().gap(12.0).wrap().center_y();
    for sr in &g.series {
        legend = legend.child(
            row()
                .gap(5.0)
                .center_y()
                .child(el().size(9.0, 9.0).radius(3.0).fill(parse_hex_color(&sr.color_hex)))
                .child(
                    text(sr.label.clone())
                        .font(TextStyle::new(11.0, 400.0))
                        .color(t.text_secondary),
                ),
        );
    }

    let first_lbl = g.labels.first().cloned().unwrap_or_default();
    let mid_lbl = g.labels.get(g.labels.len() / 2).cloned().unwrap_or_default();
    let last_lbl = g.labels.last().cloned().unwrap_or_default();

    col()
        .w_full()
        .padding(14.0)
        .gap(8.0)
        .radius(14.0)
        .fill(Color::srgb_u8(0x1C, 0x1E, 0x26))
        .child(
            text(title.to_string())
                .font(TextStyle::new(13.0, 600.0))
                .color(t.text),
        )
        .child(el().w(w).h(h).shape(shape))
        .child(
            row()
                .w(w)
                .justify_between()
                .child(text(first_lbl).font(TextStyle::new(10.0, 400.0)).color(t.text_secondary))
                .child(text(mid_lbl).font(TextStyle::new(10.0, 400.0)).color(t.text_secondary))
                .child(text(last_lbl).font(TextStyle::new(10.0, 400.0)).color(t.text_secondary)),
        )
        .child(legend)
}

fn parse_hex_color(hex: &str) -> Color {
    let h = hex.trim_start_matches('#');
    if h.len() >= 6
        && let Ok(v) = u32::from_str_radix(&h[..6], 16)
    {
        return Color::srgb_u8(
            ((v >> 16) & 0xFF) as u8,
            ((v >> 8) & 0xFF) as u8,
            (v & 0xFF) as u8,
        );
    }
    tg_blue()
}

pub fn wallet_modal(s: &State, t: Theme) -> El {
    let ws = s.settings.wallet_state.as_ref();
    let gram_balance = ws.map(|w| w.gram_amount as f64 / 1_000_000_000.0).unwrap_or(0.0);
    let addr = ws.map(|w| w.address.as_str()).unwrap_or("");
    let short_addr = if addr.len() > 20 {
        format!("{}…{}", &addr[..10], &addr[addr.len() - 6..])
    } else if addr.is_empty() {
        "Кошелёк ещё не создан".into()
    } else {
        addr.to_string()
    };
    let copy_addr = addr.to_string();
    let copy_addr_dep = addr.to_string();
    let owner_lbl = s
        .settings
        .me
        .as_ref()
        .map(|m| m.first_name.to_uppercase())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "RUNAGRAM".into());

    let hero = col()
        .w_full()
        .px(20.0)
        .py(18.0)
        .gap(10.0)
        .radius(18.0)
        .continuous_corners()
        .linear_gradient(
            std::f32::consts::PI * 0.78,
            [
                (0.0, Color::srgb_u8(0x1E, 0x7A, 0xFF)),
                (1.0, Color::srgb_u8(0x0E, 0x45, 0xB8)),
            ],
        )
        .shadow(10.0, 26.0, Color::srgba_u8(0x14, 0x62, 0xEE, 0x35))
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(
                    row()
                        .gap(6.0)
                        .center_y()
                        .child(text("◆").font(TextStyle::new(18.0, 700.0)).color(Color::WHITE))
                        .child(
                            text(format!("{gram_balance:.2} GRAM"))
                                .font(TextStyle::new(24.0, 700.0))
                                .color(Color::WHITE),
                        ),
                )
                .child(if !addr.is_empty() {
                    el().key("wallet-copy-chip")
                        .role("button")
                        .label("Скопировать адрес кошелька")
                        .px(10.0)
                        .h(26.0)
                        .radius(13.0)
                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x22))
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x34))
                        .center()
                        .on_press(move |_s: &mut State, tx: &mut rune::Tx| {
                            let _ = tx.copy(&copy_addr);
                        })
                        .child(
                            text("Копир.")
                                .font(TextStyle::new(11.0, 600.0))
                                .color(Color::WHITE),
                        )
                } else {
                    el().size(0.0, 0.0)
                }),
        )
        .child(
            row()
                .w_full()
                .justify_between()
                .items_end()
                .pt(14.0)
                .child(
                    text(owner_lbl)
                        .font(TextStyle::new(12.0, 700.0))
                        .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xE6)),
                )
                .child(
                    text(short_addr)
                        .font(TextStyle::new(11.0, 500.0))
                        .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xB8)),
                ),
        );

    let mode = s.settings.wallet_mode;
    let action_btn = |key: &'static str, label: &'static str, target_mode: u8| {
        let active = mode == target_mode;
        el().key(key)
            .role("button")
            .label(label)
            .grow(1.0)
            .h(40.0)
            .radius(12.0)
            .fill(if active {
                Color::srgb_u8(0x45, 0xB6, 0xFF)
            } else {
                Color::srgb_u8(0x88, 0xC8, 0xFF)
            })
            .hover(Color::srgb_u8(0x9C, 0xD4, 0xFF))
            .press_scale(0.97)
            .motion(motion::SNAPPY)
            .center()
            .on_press(move |s: &mut State| {
                s.settings.wallet_mode = if s.settings.wallet_mode == target_mode {
                    0
                } else {
                    target_mode
                };
                s.settings.wallet_send_status.clear();
            })
            .child(
                text(label)
                    .font(TextStyle::new(13.5, 600.0))
                    .color(Color::srgb_u8(0x0B, 0x1D, 0x33)),
            )
    };
    let action_row = row()
        .w_full()
        .gap(10.0)
        .child(action_btn("wallet-btn-deposit", "Пополнить", 1))
        .child(action_btn("wallet-btn-send", "Отправить", 2));

    let body_el = if mode == 1 {
        col()
            .w_full()
            .padding(14.0)
            .gap(10.0)
            .radius(14.0)
            .fill(Color::srgba_u8(0x1E, 0x22, 0x2C, 0xF0))
            .child(
                text("Пополнение Gram / TON")
                    .font(TextStyle::new(14.0, 600.0))
                    .color(t.text),
            )
            .child(
                text("Переведите Gram или TON на этот адрес:")
                    .font(type_::LABEL)
                    .color(t.text_secondary),
            )
            .child(
                el().w_full()
                    .px(12.0)
                    .py(10.0)
                    .radius(10.0)
                    .fill(Color::srgb_u8(0x11, 0x14, 0x1B))
                    .child(
                        text(if addr.is_empty() {
                            "Адрес ещё не загружен…"
                        } else {
                            addr
                        })
                        .font(TextStyle::new(11.5, 500.0))
                        .color(t.text)
                        .wrap(),
                    ),
            )
            .child(
                el().key("wallet-dep-copy")
                    .role("button")
                    .label("Скопировать адрес для пополнения")
                    .w_full()
                    .h(36.0)
                    .radius(10.0)
                    .fill(tg_blue())
                    .center()
                    .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                        let _ = tx.copy(&copy_addr_dep);
                        s.settings.wallet_send_status = "Адрес скопирован в буфер обмена".into();
                    })
                    .child(
                        text("Скопировать адрес")
                            .font(TextStyle::new(13.0, 600.0))
                            .color(Color::WHITE),
                    ),
            )
            .child(if !s.settings.wallet_send_status.is_empty() {
                text(s.settings.wallet_send_status.clone())
                    .font(type_::LABEL)
                    .color(Color::srgb_u8(0x4C, 0xD9, 0x64))
            } else {
                el().size(0.0, 0.0)
            })
    } else if mode == 2 {
        col()
            .w_full()
            .padding(14.0)
            .gap(8.0)
            .radius(14.0)
            .fill(Color::srgba_u8(0x1E, 0x22, 0x2C, 0xF0))
            .child(
                text("Отправить Gram")
                    .font(TextStyle::new(14.0, 600.0))
                    .color(t.text),
            )
            .child(
                rune::text_input(&s.settings.wallet_send_to, type_::BODY)
                    .key("wallet-send-to")
                    .label("Адрес или @username получателя")
                    .placeholder("Адрес TON или .ton домен…", t.text_secondary)
                    .color(t.text)
                    .w_full()
                    .h(38.0)
                    .px(12.0)
                    .py(8.0)
                    .radius(10.0)
                    .fill(Color::srgb_u8(0x11, 0x14, 0x1B))
                    .on_edit(|s: &mut State| &mut s.settings.wallet_send_to),
            )
            .child(
                rune::text_input(&s.settings.wallet_send_amount, type_::BODY)
                    .key("wallet-send-amount")
                    .label("Сумма GRAM")
                    .placeholder("Сумма в GRAM (напр. 0.5)", t.text_secondary)
                    .color(t.text)
                    .w_full()
                    .h(38.0)
                    .px(12.0)
                    .py(8.0)
                    .radius(10.0)
                    .fill(Color::srgb_u8(0x11, 0x14, 0x1B))
                    .on_edit(|s: &mut State| &mut s.settings.wallet_send_amount),
            )
            .child(
                rune::text_input(&s.settings.wallet_send_comment, type_::BODY)
                    .key("wallet-send-comment")
                    .label("Комментарий к переводу")
                    .placeholder("Комментарий (необязательно)", t.text_secondary)
                    .color(t.text)
                    .w_full()
                    .h(38.0)
                    .px(12.0)
                    .py(8.0)
                    .radius(10.0)
                    .fill(Color::srgb_u8(0x11, 0x14, 0x1B))
                    .on_edit(|s: &mut State| &mut s.settings.wallet_send_comment),
            )
            .child(
                el().key("wallet-send-submit")
                    .role("button")
                    .label("Подтвердить перевод Gram")
                    .w_full()
                    .h(38.0)
                    .radius(10.0)
                    .fill(tg_blue())
                    .center()
                    .on_press(|s: &mut State| {
                        let to = s.settings.wallet_send_to.text.trim();
                        let amt = s.settings.wallet_send_amount.text.trim();
                        if to.is_empty() || amt.is_empty() {
                            s.settings.wallet_send_status = "Укажите адрес и сумму".into();
                        } else {
                            s.settings.wallet_send_status =
                                "Для подписи sendTonWalletTransfer требуется seed-подпись (скоро)".into();
                        }
                    })
                    .child(
                        text("Отправить")
                            .font(TextStyle::new(13.5, 600.0))
                            .color(Color::WHITE),
                    ),
            )
            .child(if !s.settings.wallet_send_status.is_empty() {
                text(s.settings.wallet_send_status.clone())
                    .font(type_::LABEL)
                    .color(t.text_secondary)
                    .wrap()
            } else {
                el().size(0.0, 0.0)
            })
    } else {
        let mut tabs = row()
            .gap(4.0)
            .padding(3.0)
            .radius(16.0)
            .fill(Color::srgba_u8(0x20, 0x24, 0x2E, 0xEE));
        for (idx, lbl) in [(0u8, "Транзакции"), (1u8, "Коллекции")] {
            let sel = s.settings.wallet_tab == idx;
            tabs = tabs.child(
                el().key(format!("wallet-tab-{idx}"))
                    .role("button")
                    .label(lbl)
                    .px(14.0)
                    .h(26.0)
                    .radius(13.0)
                    .fill(if sel { tg_blue().alpha(0.28) } else { Color::TRANSPARENT })
                    .center()
                    .on_press(move |s: &mut State| s.settings.wallet_tab = idx)
                    .child(
                        text(lbl)
                            .font(TextStyle::new(12.0, 500.0))
                            .color(if sel { tg_blue() } else { t.text_secondary }),
                    ),
            );
        }
        let mut tx_list = col().w_full().gap(6.0);
        if s.settings.wallet_tab == 1 {
            if s.settings.wallet_nfts.is_empty() {
                tx_list = tx_list.child(
                    el().w_full().py(24.0).center().child(
                        text("NFT в кошельке пока не найдены")
                            .font(type_::LABEL)
                            .color(t.text_secondary),
                    ),
                );
            } else {
                for nft in &s.settings.wallet_nfts {
                    let thumb = if let Some(p) = &nft.thumb_path
                        && let Some(dec) = s.media.images.get(p, true).or_else(|| s.media.images.get(p, false))
                    {
                        el().size(40.0, 40.0)
                            .radius(10.0)
                            .clip_rounded(10.0)
                            .pixels_fit(&dec.pixels, SurfaceFit::Fill)
                    } else {
                        el().size(40.0, 40.0)
                            .radius(10.0)
                            .fill(tg_blue().alpha(0.22))
                            .center()
                            .child(text("◆").font(TextStyle::new(16.0, 600.0)).color(tg_blue()))
                    };
                    let addr_copy = nft.address.clone();
                    tx_list = tx_list.child(
                        row()
                            .w_full()
                            .px(12.0)
                            .py(8.0)
                            .gap(10.0)
                            .radius(12.0)
                            .fill(Color::srgba_u8(0x20, 0x24, 0x2E, 0xE6))
                            .hover(Color::srgba_u8(0x28, 0x2D, 0x3A, 0xF0))
                            .center_y()
                            .on_press(move |_s: &mut State, tx: &mut rune::Tx| {
                                let _ = tx.copy(&addr_copy);
                            })
                            .child(thumb)
                            .child(
                                col()
                                    .gap(2.0)
                                    .grow(1.0)
                                    .shrink()
                                    .child(
                                        text(nft.name.clone())
                                            .font(TextStyle::new(13.0, 600.0))
                                            .color(t.text)
                                            .truncate(),
                                    )
                                    .child(
                                        text(if !nft.description.is_empty() {
                                            nft.description.clone()
                                        } else {
                                            nft.address.clone()
                                        })
                                        .font(TextStyle::new(11.0, 400.0))
                                        .color(t.text_secondary)
                                        .truncate(),
                                    ),
                            ),
                    );
                }
            }
        } else if s.settings.wallet_txs.is_empty() {
            tx_list = tx_list.child(
                el().w_full().py(24.0).center().child(
                    text("Транзакций пока нет")
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                ),
            );
        } else {
            for tx in &s.settings.wallet_txs {
                let amt = tx.amount as f64 / 1_000_000_000.0;
                let is_pos = tx.amount >= 0;
                let amt_str = if tx.amount == 0 {
                    "—".into()
                } else if is_pos {
                    format!("+{amt:.2} ◆")
                } else {
                    format!("{amt:.2} ◆")
                };
                let peer_short = if tx.peer.len() > 22 {
                    format!("{}…{}", &tx.peer[..10], &tx.peer[tx.peer.len() - 6..])
                } else {
                    tx.peer.clone()
                };
                let ts = format::format_date_time(tx.date);
                tx_list = tx_list.child(
                    row()
                        .w_full()
                        .px(12.0)
                        .py(9.0)
                        .radius(12.0)
                        .fill(Color::srgba_u8(0x20, 0x24, 0x2E, 0xE6))
                        .center_y()
                        .justify_between()
                        .gap(10.0)
                        .child(
                            row()
                                .gap(10.0)
                                .center_y()
                                .grow(1.0)
                                .shrink()
                                .child(
                                    el().size(32.0, 32.0)
                                        .radius(16.0)
                                        .fill(if is_pos {
                                            Color::srgba_u8(0x4C, 0xD9, 0x64, 0x1E)
                                        } else {
                                            tg_blue().alpha(0.22)
                                        })
                                        .center()
                                        .child(
                                            text(if is_pos { "↓" } else { "↑" })
                                                .font(TextStyle::new(14.0, 700.0))
                                                .color(if is_pos {
                                                    Color::srgb_u8(0x4C, 0xD9, 0x64)
                                                } else {
                                                    tg_blue()
                                                }),
                                        ),
                                )
                                .child(
                                    col()
                                        .gap(2.0)
                                        .grow(1.0)
                                        .shrink()
                                        .child(
                                            text(if !peer_short.is_empty() {
                                                peer_short
                                            } else {
                                                tx.kind.clone()
                                            })
                                            .font(TextStyle::new(13.0, 600.0))
                                            .color(t.text)
                                            .truncate(),
                                        )
                                        .child(
                                            text(if !tx.comment.is_empty() {
                                                tx.comment.clone()
                                            } else {
                                                format!("{} · {ts}", tx.kind)
                                            })
                                            .font(TextStyle::new(11.0, 400.0))
                                            .color(t.text_secondary)
                                            .truncate(),
                                        ),
                                ),
                        )
                        .child(
                            text(amt_str)
                                .font(TextStyle::new(12.5, 600.0))
                                .color(if tx.amount == 0 {
                                    t.text_secondary
                                } else if is_pos {
                                    Color::srgb_u8(0x4C, 0xD9, 0x64)
                                } else {
                                    t.text
                                }),
                        ),
                );
            }
        }
        col()
            .w_full()
            .grow(1.0)
            .shrink()
            .min_h(0.0)
            .gap(10.0)
            .child(row().w_full().center().child(tabs))
            .child(
                col()
                    .w_full()
                    .grow(1.0)
                    .shrink()
                    .min_h(0.0)
                    .scroll(rune::ScrollSpec::default())
                    .child(tx_list),
            )
    };

    let card = col()
        .key("wallet-modal-card")
        .w(420.0)
        .max_h(620.0)
        .padding(16.0)
        .gap(12.0)
        .radius(18.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0x14, 0x16, 0x1E, 0xF5))
        .backdrop_blur(BackdropBlur::new(24.0).saturate(1.3))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
        .shadow(18.0, 44.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x6E))
        .on_press(|_: &mut State| {})
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(
                    text("Деньги")
                        .font(TextStyle::new(16.5, 700.0))
                        .color(t.text),
                )
                .child(
                    el().key("wallet-close")
                        .role("button")
                        .label("Закрыть кошелёк")
                        .size(28.0, 28.0)
                        .radius(14.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
                        .center()
                        .child(text("✕").font(type_::LABEL).color(t.text_secondary))
                        .on_press(|s: &mut State| {
                            s.settings.wallet_open = false;
                            s.settings.wallet_mode = 0;
                        }),
                ),
        )
        .child(hero)
        .child(action_row)
        .child(if let Some(st) = &s.settings.wallet_staking
            && st.annual_rate > 0.0
        {
            row()
                .w_full()
                .px(12.0)
                .py(10.0)
                .gap(10.0)
                .radius(12.0)
                .fill(Color::srgba_u8(0x1E, 0x22, 0x2C, 0xF0))
                .center_y()
                .child(
                    el().size(32.0, 32.0)
                        .radius(16.0)
                        .fill(Color::srgba_u8(0x4C, 0xD9, 0x64, 0x22))
                        .center()
                        .child(
                            text("↗")
                                .font(TextStyle::new(15.0, 700.0))
                                .color(Color::srgb_u8(0x4C, 0xD9, 0x64)),
                        ),
                )
                .child(
                    col()
                        .gap(1.0)
                        .grow(1.0)
                        .child(
                            text(format!("Доходность {:.1}% годовых", st.annual_rate))
                                .font(TextStyle::new(13.0, 600.0))
                                .color(t.text),
                        )
                        .child(
                            text(if st.staked_amount > 0 {
                                format!(
                                    "В стейкинге: {:.2} GRAM · Доход: +{:.4}",
                                    st.staked_amount as f64 / 1_000_000_000.0,
                                    st.total_profit as f64 / 1_000_000_000.0
                                )
                            } else {
                                "Вывод в любой момент".into()
                            })
                            .font(TextStyle::new(11.0, 400.0))
                            .color(t.text_secondary),
                        ),
                )
        } else {
            el().size(0.0, 0.0)
        })
        .child(body_el);

    el().key("wallet-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x70))
        .center()
        .on_press(|s: &mut State| {
            s.settings.wallet_open = false;
            s.settings.wallet_mode = 0;
        })
        .child(card)
}

pub fn profile_playlist_modal(s: &State, t: Theme) -> El {
    let chat_id = s.chat.selected_chat;
    let chat = chat_id.and_then(|cid| s.sidebar.chats.get(&cid));
    let owner_name = chat
        .map(|c| c.title.clone())
        .unwrap_or_else(|| "профиля".into());
    let uid = chat.and_then(|c| c.user_id);
    let mut tracks: Vec<crate::tdlib::ProfileAudioItem> = uid
        .and_then(|u| s.profile.profile_audios.get(&u))
        .cloned()
        .unwrap_or_default();
    if tracks.is_empty()
        && let Some(u) = uid
        && let Some(first) = s
            .profile
            .user_full_profiles
            .get(&u)
            .and_then(|p| p.first_audio.clone())
    {
        tracks.push(first);
    }

    let (active_uid, active_idx, active_playing, cur_secs, dur_secs) =
        if let Some((auid, aidx, p)) = &s.media.active_audio {
            (
                Some(*auid),
                Some(*aidx),
                p.is_playing(),
                p.frame_position() as f64 / p.sample_rate().max(1) as f64,
                p.duration().as_secs_f64(),
            )
        } else {
            (None, None, false, 0.0, 0.0)
        };

    let fmt_mmss = |secs: f64| {
        let total = secs.max(0.0) as i32;
        format!("{:02}:{:02}", total / 60, total % 60)
    };
    let track_title = |tr: &crate::tdlib::ProfileAudioItem| {
        if !tr.title.is_empty() {
            tr.title.clone()
        } else if !tr.file_name.is_empty() {
            tr.file_name.clone()
        } else {
            "Аудио".into()
        }
    };
    let track_perf = |tr: &crate::tdlib::ProfileAudioItem| {
        if !tr.performer.is_empty() {
            tr.performer.clone()
        } else {
            "Неизвестный исполнитель".into()
        }
    };

    let header_track = active_idx
        .filter(|_| active_uid == uid)
        .and_then(|i| tracks.get(i))
        .or_else(|| tracks.first());
    let h_title = header_track
        .map(track_title)
        .unwrap_or_else(|| "Плейлист профиля".into());
    let h_perf = header_track
        .map(track_perf)
        .unwrap_or_else(|| owner_name.clone());
    let h_dur = if active_uid == uid && dur_secs > 0.1 {
        dur_secs
    } else {
        header_track.map(|tr| tr.duration as f64).unwrap_or(0.0)
    };
    let h_cur = if active_uid == uid { cur_secs } else { 0.0 };
    let progress = if h_dur > 0.1 {
        (h_cur / h_dur).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    let bar_w = 348.0;
    let fill_w = (bar_w * progress).max(0.0);
    let accent = Color::srgb_u8(0x69, 0xB8, 0xF5);
    let uid_for_play = uid;

    let player_header = col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .items_start()
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .min_w(0.0)
                        .gap(2.0)
                        .child(
                            text(h_title)
                                .font(TextStyle::new(18.0, 700.0))
                                .color(t.text)
                                .truncate(),
                        )
                        .child(
                            text(h_perf)
                                .font(TextStyle::new(13.0, 400.0))
                                .color(t.text_secondary)
                                .truncate(),
                        ),
                )
                .child(
                    el().key("playlist-close")
                        .role("button")
                        .label("Закрыть плейлист")
                        .size(28.0, 28.0)
                        .radius(14.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| s.profile.playlist_open = false)
                        .child(text("✕").font(type_::LABEL).color(t.text_secondary)),
                ),
        )
        // Progress / seek bar
        .child(
            col()
                .w_full()
                .gap(5.0)
                .child(
                    el().key("playlist-seekbar")
                        .role("slider")
                        .label("Перемотать трек")
                        .w(bar_w)
                        .h(14.0)
                        .center_y()
                        .on_drag(move |s: &mut State, d: &mut Drag, _tx| {
                            let frac = (d.x / bar_w).clamp(0.0, 1.0) as f64;
                            s.audio_seek_frac(frac);
                        })
                        .child(
                            el().w(bar_w)
                                .h(3.0)
                                .radius(1.5)
                                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x20))
                                .child(
                                    el().absolute(0.0, 0.0)
                                        .w(fill_w)
                                        .h(3.0)
                                        .radius(1.5)
                                        .fill(accent),
                                )
                                .child(
                                    el().absolute((fill_w - 5.0).max(0.0), -3.5)
                                        .size(10.0, 10.0)
                                        .radius(5.0)
                                        .fill(accent),
                                ),
                        ),
                )
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .child(
                            text(fmt_mmss(h_cur))
                                .font(TextStyle::new(11.0, 400.0))
                                .color(t.text_secondary),
                        )
                        .child(
                            text(fmt_mmss(h_dur))
                                .font(TextStyle::new(11.0, 400.0))
                                .color(t.text_secondary),
                        ),
                ),
        )
        // Transport controls
        .child(
            row()
                .w_full()
                .justify_center()
                .gap(18.0)
                .center_y()
                .child(
                    el().key("paudio-repeat")
                        .role("button")
                        .label("Повтор")
                        .size(32.0, 32.0)
                        .radius(16.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| {
                            s.media.audio_repeat = !s.media.audio_repeat;
                        })
                        .child(
                            text("↻")
                                .font(TextStyle::new(17.0, 600.0))
                                .color(if s.media.audio_repeat {
                                    accent
                                } else {
                                    t.text_secondary
                                }),
                        ),
                )
                .child(
                    el().key("paudio-prev")
                        .role("button")
                        .label("Предыдущий трек")
                        .size(34.0, 34.0)
                        .radius(17.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| s.audio_step(-1))
                        .child(
                            text("⏮")
                                .font(TextStyle::new(16.0, 600.0))
                                .color(t.text),
                        ),
                )
                .child(
                    el().key("paudio-playpause")
                        .role("button")
                        .label(if active_playing { "Пауза" } else { "Воспроизвести" })
                        .size(44.0, 44.0)
                        .radius(22.0)
                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1A))
                        .press_scale(0.94)
                        .motion(motion::SNAPPY)
                        .center()
                        .on_press(move |s: &mut State| {
                            if active_uid == uid_for_play && active_idx.is_some() {
                                s.toggle_audio_play_pause();
                            } else if let Some(u) = uid_for_play {
                                s.play_profile_audio(u, 0);
                            }
                        })
                        .child(
                            text(if active_uid == uid && active_playing {
                                "⏸"
                            } else {
                                "▶"
                            })
                            .font(TextStyle::new(18.0, 700.0))
                            .color(t.text),
                        ),
                )
                .child(
                    el().key("paudio-next")
                        .role("button")
                        .label("Следующий трек")
                        .size(34.0, 34.0)
                        .radius(17.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| s.audio_step(1))
                        .child(
                            text("⏭")
                                .font(TextStyle::new(16.0, 600.0))
                                .color(t.text),
                        ),
                )
                .child(
                    el().key("paudio-shuffle")
                        .role("button")
                        .label("Перемешать")
                        .size(32.0, 32.0)
                        .radius(16.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| {
                            s.media.audio_shuffle = !s.media.audio_shuffle;
                        })
                        .child(
                            text("⇄")
                                .font(TextStyle::new(16.0, 600.0))
                                .color(if s.media.audio_shuffle {
                                    accent
                                } else {
                                    t.text_secondary
                                }),
                        ),
                ),
        );

    let mut list_col = col().w_full().gap(4.0);
    if tracks.is_empty() {
        list_col = list_col.child(
            el().w_full().py(28.0).center().child(
                text("В плейлисте пока нет треков")
                    .font(type_::LABEL)
                    .color(t.text_secondary),
            ),
        );
    } else {
        for (idx, tr) in tracks.iter().enumerate() {
            let title = track_title(tr);
            let performer = track_perf(tr);
            let is_cur = active_uid == uid && active_idx == Some(idx);
            let is_pending = s
                .media
                .pending_audio_play
                .is_some_and(|(puid, pidx, _)| Some(puid) == uid && pidx == idx);
            let dur = format!("{:02}:{:02}", tr.duration / 60, tr.duration % 60);
            let meta = if let Some(sz) = tr.file_size {
                format!("{dur} · {:.1} MB", sz as f64 / (1024.0 * 1024.0))
            } else {
                dur
            };
            let cover_el = if let Some(cp) = &tr.cover_path
                && let Some(dec) = s.media.images.get(cp, true).or_else(|| s.media.images.get(cp, false))
            {
                el().size(44.0, 44.0)
                    .radius(22.0)
                    .clip_rounded(22.0)
                    .pixels_fit(&dec.pixels, SurfaceFit::Fit)
                    .child(
                        el().absolute(0.0, 0.0)
                            .size(44.0, 44.0)
                            .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x38))
                            .center()
                            .child(
                                text(if is_cur && active_playing {
                                    "⏸"
                                } else if is_pending {
                                    "…"
                                } else {
                                    "▶"
                                })
                                .font(TextStyle::new(14.0, 700.0))
                                .color(Color::WHITE),
                            ),
                    )
            } else {
                el().size(44.0, 44.0)
                    .radius(22.0)
                    .fill(if is_cur {
                        accent.alpha(0.32)
                    } else {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10)
                    })
                    .center()
                    .child(
                        text(if is_cur && active_playing {
                            "⏸"
                        } else if is_pending {
                            "…"
                        } else {
                            "▶"
                        })
                        .font(TextStyle::new(14.0, 700.0))
                        .color(Color::WHITE),
                    )
            };
            let uid_click = uid;
            list_col = list_col.child(
                row()
                    .key(format!("paudio-row-{idx}"))
                    .role("button")
                    .label(format!("{title} - {performer}"))
                    .w_full()
                    .px(8.0)
                    .py(7.0)
                    .gap(12.0)
                    .radius(10.0)
                    .fill(if is_cur {
                        accent.alpha(0.14)
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                    .press_scale(0.99)
                    .motion(motion::SNAPPY)
                    .center_y()
                    .on_press(move |s: &mut State| {
                        if let Some(u) = uid_click {
                            s.play_profile_audio(u, idx);
                        }
                    })
                    .child(cover_el)
                    .child(
                        col()
                            .grow(1.0)
                            .shrink()
                            .min_w(0.0)
                            .gap(2.0)
                            .child(
                                text(format!("{title} - {performer}"))
                                    .font(TextStyle::new(13.0, 600.0))
                                    .color(if is_cur { accent } else { t.text })
                                    .truncate(),
                            )
                            .child(
                                text(meta)
                                    .font(type_::LABEL)
                                    .color(t.text_secondary)
                                    .truncate(),
                            ),
                    ),
            );
        }
    }

    let card = col()
        .key("playlist-modal")
        .w(388.0)
        .h(540.0)
        .clip_rounded(16.0)
        .radius(16.0)
        .continuous_corners()
        .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
        .padding(18.0)
        .gap(14.0)
        .on_press(|_s: &mut State| {})
        .child(player_header)
        .child(
            text(format!("Плейлист {owner_name}"))
                .font(TextStyle::new(13.5, 700.0))
                .color(t.text),
        )
        .child(
            col()
                .w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .scroll(rune::ScrollSpec { stick_bottom: false })
                .child(list_col),
        );

    el().key("playlist-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .backdrop_blur(BackdropBlur::new(22.0).saturate(1.25).brightness(0.92))
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x55))
        .center()
        .on_press(|s: &mut State| s.profile.playlist_open = false)
        .child(card)
}

pub fn audio_mini_player(s: &State, t: Theme) -> Option<El> {
    let (uid, idx, p) = s.media.active_audio.as_ref()?;
    let tr = s
        .profile
        .profile_audios
        .get(uid)
        .and_then(|l| l.get(*idx))?;
    let title = if !tr.title.is_empty() {
        tr.title.as_str()
    } else {
        tr.file_name.as_str()
    };
    let label = if !tr.performer.is_empty() {
        format!("{title} - {}", tr.performer)
    } else {
        title.to_string()
    };
    let playing = p.is_playing();
    let dur = p.duration().as_secs_f64();
    let cur = p.frame_position() as f64 / p.sample_rate().max(1) as f64;
    let frac = if dur > 0.1 {
        (cur / dur).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    let accent = Color::srgb_u8(0x69, 0xB8, 0xF5);
    let bar = el()
        .key("audio-mini-player")
        .w_full()
        .h(38.0)
        .fill(Color::srgb_u8(0x1E, 0x21, 0x28))
        .child(
            row()
                .w_full()
                .h_full()
                .px(12.0)
                .gap(8.0)
                .center_y()
                .child(
                    el().key("mini-prev")
                        .role("button")
                        .label("Предыдущий трек")
                        .size(26.0, 26.0)
                        .radius(13.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| s.audio_step(-1))
                        .child(text("⏮").font(TextStyle::new(12.0, 600.0)).color(accent)),
                )
                .child(
                    el().key("mini-playpause")
                        .role("button")
                        .label(if playing { "Пауза" } else { "Воспроизвести" })
                        .size(26.0, 26.0)
                        .radius(13.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| s.toggle_audio_play_pause())
                        .child(
                            text(if playing { "⏸" } else { "▶" })
                                .font(TextStyle::new(12.5, 700.0))
                                .color(accent),
                        ),
                )
                .child(
                    el().key("mini-next")
                        .role("button")
                        .label("Следующий трек")
                        .size(26.0, 26.0)
                        .radius(13.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| s.audio_step(1))
                        .child(text("⏭").font(TextStyle::new(12.0, 600.0)).color(accent)),
                )
                .child(
                    el().key("mini-open-playlist")
                        .role("button")
                        .label("Открыть плейлист")
                        .grow(1.0)
                        .shrink()
                        .min_w(0.0)
                        .h_full()
                        .center_y()
                        .on_press(|s: &mut State| s.profile.playlist_open = true)
                        .child(
                            text(label)
                                .font(TextStyle::new(12.5, 600.0))
                                .color(t.text)
                                .truncate(),
                        ),
                )
                .child(
                    el().key("mini-repeat")
                        .role("button")
                        .label("Повтор")
                        .size(26.0, 26.0)
                        .radius(13.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| {
                            s.media.audio_repeat = !s.media.audio_repeat;
                        })
                        .child(
                            text("↻")
                                .font(TextStyle::new(14.0, 600.0))
                                .color(if s.media.audio_repeat {
                                    accent
                                } else {
                                    t.text_secondary
                                }),
                        ),
                )
                .child(
                    el().key("mini-shuffle")
                        .role("button")
                        .label("Перемешать")
                        .size(26.0, 26.0)
                        .radius(13.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| {
                            s.media.audio_shuffle = !s.media.audio_shuffle;
                        })
                        .child(
                            text("⇄")
                                .font(TextStyle::new(13.0, 600.0))
                                .color(if s.media.audio_shuffle {
                                    accent
                                } else {
                                    t.text_secondary
                                }),
                        ),
                )
                .child(
                    el().key("mini-close")
                        .role("button")
                        .label("Закрыть плеер")
                        .size(26.0, 26.0)
                        .radius(13.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| s.stop_audio())
                        .child(text("✕").font(type_::LABEL).color(t.text_secondary)),
                ),
        )
        .child(
            el().absolute(0.0, 36.0)
                .w_full()
                .h(2.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                .child(
                    el().absolute(0.0, 0.0)
                        .w(1280.0 * frac)
                        .h(2.0)
                        .fill(accent),
                ),
        );
    Some(bar)
}

fn format_spaced_i64(n: i64) -> String {
    let neg = n < 0;
    let s = n.unsigned_abs().to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3 + 1);
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    if neg {
        out.push('-');
    }
    out.chars().rev().collect()
}

pub fn rating_modal(s: &State, t: Theme) -> El {
    let chat_id = s.chat.selected_chat;
    let uid = chat_id
        .and_then(|cid| s.sidebar.chats.get(&cid))
        .and_then(|c| c.user_id);
    let profile = uid.and_then(|u| s.profile.user_full_profiles.get(&u));
    let cur_rating = profile.and_then(|p| p.rating.as_ref());
    let pending_rating = profile.and_then(|p| p.pending_rating.as_ref());
    let pending_date = profile.map(|p| p.pending_rating_date).unwrap_or(0);

    let show_pending = s.profile.rating_show_pending && pending_rating.is_some();
    let active = if show_pending {
        pending_rating
    } else {
        cur_rating
    };
    let (lvl, cur_pts, base_pts, next_pts, is_max) = active
        .map(|r| {
            (
                r.level,
                r.rating,
                r.current_level_rating,
                r.next_level_rating,
                r.is_maximum_level_reached,
            )
        })
        .unwrap_or((1, 0, 0, 1, false));

    let span = (next_pts - base_pts).max(1) as f32;
    let progress = if is_max || next_pts <= base_pts {
        1.0
    } else {
        ((cur_pts - base_pts).max(0) as f32 / span).clamp(0.05, 1.0)
    };
    let pill_bg = Color::srgb_u8(0x69, 0xB8, 0xF5);
    let bar_w = 336.0;
    let fill_w = (bar_w * progress).clamp(120.0, bar_w);

    let pending_block = if let Some(pr) = pending_rating
        && pending_date > 0
    {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let diff_days = ((pending_date - now).max(0) as f64 / 86_400.0).ceil() as i64;
        let delta = pr.rating - cur_rating.map(|r| r.rating).unwrap_or(0);
        let days_unit = match (diff_days % 100, diff_days % 10) {
            (11..=14, _) => "дней",
            (_, 1) => "день",
            (_, 2..=4) => "дня",
            _ => "дней",
        };
        let line1 = if show_pending {
            "Предпросмотр будущего рейтинга".to_string()
        } else {
            format!("Рейтинг обновится через {diff_days} {days_unit}.")
        };
        let line2 = if show_pending {
            "Нажмите, чтобы вернуться к текущему.".to_string()
        } else {
            format!("В ожидании: {} баллов.", format_spaced_i64(delta))
        };
        let toggle_label = if show_pending {
            "< Назад"
        } else {
            "Посмотреть >"
        };
        col()
            .w_full()
            .gap(2.0)
            .items_center()
            .child(
                text(line1)
                    .font(TextStyle::new(12.0, 400.0))
                    .color(t.text_secondary),
            )
            .child(
                row()
                    .gap(5.0)
                    .center_y()
                    .child(
                        text(line2)
                            .font(TextStyle::new(12.0, 400.0))
                            .color(t.text_secondary),
                    )
                    .child(
                        el().key("rating-toggle-pending")
                            .role("button")
                            .label(toggle_label)
                            .hover(tg_blue().alpha(0.14))
                            .radius(4.0)
                            .on_press(|s: &mut State| {
                                s.profile.rating_show_pending = !s.profile.rating_show_pending;
                            })
                            .child(
                                text(toggle_label)
                                    .font(TextStyle::new(12.0, 600.0))
                                    .color(pill_bg),
                            ),
                    ),
            )
    } else {
        el().size(0.0, 0.0)
    };

    let info_item = |icon_txt: &'static str,
                     title_txt: &'static str,
                     badge_txt: &'static str,
                     badge_blue: bool,
                     desc_txt: &'static str| {
        row()
            .w_full()
            .gap(14.0)
            .items_start()
            .child(
                el().size(28.0, 28.0)
                    .center()
                    .child(
                        text(icon_txt)
                            .font(TextStyle::new(18.0, 400.0))
                            .color(t.text),
                    ),
            )
            .child(
                col()
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0)
                    .gap(3.0)
                    .child(
                        text(title_txt)
                            .font(TextStyle::new(14.0, 600.0))
                            .color(t.text),
                    )
                    .child(
                        col()
                            .w_full()
                            .min_w(0.0)
                            .gap(4.0)
                            .items_start()
                            .child(
                                el().h(16.0)
                                    .px(6.0)
                                    .radius(4.0)
                                    .fill(if badge_blue {
                                        pill_bg
                                    } else {
                                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16)
                                    })
                                    .center()
                                    .child(
                                        text(badge_txt)
                                            .font(TextStyle::new(9.5, 700.0))
                                            .color(Color::WHITE),
                                    ),
                            )
                            .child(
                                text(desc_txt)
                                    .font(TextStyle::new(12.0, 400.0))
                                    .color(t.text_secondary)
                                    .w_full()
                                    .wrap(),
                            ),
                    ),
            )
    };

    let card = col()
        .key("rating-modal")
        .w(380.0)
        .clip_rounded(18.0)
        .radius(18.0)
        .continuous_corners()
        .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
        .padding(20.0)
        .gap(16.0)
        .items_center()
        .on_press(|_s: &mut State| {})
        // Top blue capsule pill + level bar
        .child(
            col()
                .w_full()
                .gap(8.0)
                .items_center()
                .child(
                    row()
                        .h(38.0)
                        .px(18.0)
                        .gap(4.0)
                        .radius(19.0)
                        .fill(pill_bg)
                        .center_y()
                        .child(
                            text("★")
                                .font(TextStyle::new(15.0, 700.0))
                                .color(Color::WHITE),
                        )
                        .child(
                            text(format_spaced_i64(cur_pts))
                                .font(TextStyle::new(18.0, 800.0))
                                .color(Color::WHITE),
                        )
                        .child(if !is_max && next_pts > 0 {
                            text(format!("/{}", format_spaced_i64(next_pts)))
                                .font(TextStyle::new(12.0, 600.0))
                                .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xCC))
                        } else {
                            text("MAX")
                                .font(TextStyle::new(11.0, 700.0))
                                .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xCC))
                        }),
                )
                .child(
                    el().w(bar_w)
                        .h(28.0)
                        .radius(8.0)
                        .clip_rounded(8.0)
                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                        .child(
                            el().absolute(0.0, 0.0)
                                .w(fill_w)
                                .h(28.0)
                                .radius(8.0)
                                .fill(pill_bg),
                        )
                        .child(
                            row()
                                .absolute(0.0, 0.0)
                                .w(bar_w)
                                .h(28.0)
                                .px(10.0)
                                .justify_between()
                                .center_y()
                                .child(
                                    text(format!("Уровень {lvl}"))
                                        .font(TextStyle::new(12.5, 700.0))
                                        .color(Color::WHITE),
                                )
                                .child(if !is_max {
                                    text(format!("Уровень {}", lvl + 1))
                                        .font(TextStyle::new(12.5, 700.0))
                                        .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xDD))
                                } else {
                                    el().size(0.0, 0.0)
                                }),
                        ),
                )
                .child(pending_block),
        )
        // Heading + description
        .child(
            col()
                .w_full()
                .gap(4.0)
                .items_center()
                .child(
                    text("Рейтинг")
                        .font(TextStyle::new(19.0, 700.0))
                        .color(t.text),
                )
                .child(
                    text("Рейтинг отражает Вашу активность в Telegram. На него влияют:")
                        .font(TextStyle::new(13.0, 400.0))
                        .color(t.text_secondary)
                        .w_full()
                        .wrap(),
                ),
        )
        // 3 breakdown items
        .child(
            col()
                .w_full()
                .gap(14.0)
                .child(info_item(
                    "🎁",
                    "Подарки от Telegram",
                    "ПЛЮС",
                    true,
                    "100% звёзд, потраченных на приобретение подарков от Telegram.",
                ))
                .child(info_item(
                    "👥",
                    "Маркет и посты",
                    "ПЛЮС",
                    true,
                    "20% звёзд, потраченных на покупку подарков у пользователей, платные сообщения и посты в каналах.",
                ))
                .child(info_item(
                    "↺",
                    "Возвраты и обмены",
                    "МИНУС",
                    false,
                    "Возвращённые звёзды, умноженные на 10, и 85% от стоимости подарков после обмена на звёзды.",
                )),
        )
        // OK button
        .child(
            el().key("rating-modal-ok")
                .role("button")
                .label("OK")
                .w_full()
                .h(40.0)
                .radius(10.0)
                .fill(pill_bg)
                .hover(pill_bg.alpha(0.88))
                .press_scale(0.98)
                .motion(motion::SNAPPY)
                .center()
                .on_press(|s: &mut State| s.profile.rating_modal_open = false)
                .child(
                    text("OK")
                        .font(TextStyle::new(14.0, 700.0))
                        .color(Color::WHITE),
                ),
        );

    el().key("rating-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .backdrop_blur(BackdropBlur::new(22.0).saturate(1.25).brightness(0.92))
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x55))
        .center()
        .on_press(|s: &mut State| s.profile.rating_modal_open = false)
        .child(card)
}

pub fn gram_card_modal(s: &State, t: Theme) -> El {
    let chat_id = s.chat.selected_chat;
    let chat = chat_id.and_then(|cid| s.sidebar.chats.get(&cid));
    let display_name = chat
        .map(|c| c.title.clone())
        .unwrap_or_else(|| "Пользователь".into());
    let uid = chat.and_then(|c| c.user_id);
    let profile = uid.and_then(|u| s.profile.user_full_profiles.get(&u));
    let gram_amt = profile.and_then(|p| p.ton_wallet_gram_amount).unwrap_or(0);
    let address = profile
        .and_then(|p| p.ton_wallet_address.clone())
        .unwrap_or_default();
    let gram_val = gram_amt as f64 / 1_000_000_000.0;
    let gram_str = format!("{gram_val:.2}").replace('.', ",");
    let addr_short = if address.len() >= 12 {
        format!("{}…{}", &address[..6], &address[address.len() - 6..])
    } else {
        address.clone()
    };
    let addr_copy = address.clone();

    let tooltip = row()
        .h(34.0)
        .px(14.0)
        .radius(10.0)
        .fill(Color::srgb_u8(0x28, 0x2A, 0x2E))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0D))
        .center_y()
        .child(
            text(format!("У {display_name} {gram_str} GRAM в блокчейне TON."))
                .font(TextStyle::new(12.5, 500.0))
                .color(Color::WHITE),
        );

    let bank_card = el()
        .key("gram-card-surface")
        .w(360.0)
        .h(210.0)
        .radius(16.0)
        .continuous_corners()
        .clip_rounded(16.0)
        .linear_gradient(
            std::f32::consts::FRAC_PI_4 * 3.0,
            [
                (0.0, Color::srgb_u8(0x0B, 0x62, 0xF6)),
                (0.55, Color::srgb_u8(0x16, 0x82, 0xFF)),
                (1.0, Color::srgb_u8(0x36, 0xA8, 0xFF)),
            ],
        )
        .on_press(|_s: &mut State| {})
        // Subtle light highlights for glossy card feel
        .child(
            el().absolute(210.0, 90.0)
                .size(160.0, 160.0)
                .radius(80.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                .a11y_hidden(),
        )
        .child(
            el().absolute(-30.0, -30.0)
                .size(140.0, 140.0)
                .radius(70.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0B))
                .a11y_hidden(),
        )
        // Main card content
        .child(
            col()
                .w_full()
                .h_full()
                .padding(22.0)
                .justify_between()
                .child(el().size(0.0, 4.0))
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .center_y()
                        .child(
                            col()
                                .gap(6.0)
                                .child(
                                    row()
                                        .gap(7.0)
                                        .center_y()
                                        .child(
                                            text("◆")
                                                .font(TextStyle::new(22.0, 700.0))
                                                .color(Color::srgb_u8(0xD8, 0xF1, 0xFF)),
                                        )
                                        .child(
                                            text(gram_str)
                                                .font(TextStyle::new(28.0, 700.0))
                                                .color(Color::WHITE),
                                        )
                                        .child(
                                            text("GRAM")
                                                .font(TextStyle::new(22.0, 400.0))
                                                .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x80)),
                                        ),
                                )
                                .child(if !addr_short.is_empty() {
                                    text(addr_short)
                                        .font(TextStyle::new(12.0, 500.0))
                                        .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x82))
                                } else {
                                    el().size(0.0, 0.0)
                                }),
                        )
                        .child(if !address.is_empty() {
                            el().key("gram-card-copy-addr")
                                .role("button")
                                .label("Скопировать адрес TON")
                                .size(42.0, 32.0)
                                .radius(8.0)
                                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x88))
                                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xB0))
                                .press_scale(0.94)
                                .motion(motion::SNAPPY)
                                .center()
                                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                                    s.profile.chat_status = "Адрес TON скопирован".into();
                                    let _ = tx.copy(&addr_copy);
                                })
                                .child(
                                    text("⊞")
                                        .font(TextStyle::new(18.0, 600.0))
                                        .color(Color::srgb_u8(0x16, 0x2A, 0x45)),
                                )
                        } else {
                            el().size(0.0, 0.0)
                        }),
                )
                .child(
                    text(display_name.to_uppercase())
                        .font(TextStyle::new(13.0, 700.0))
                        .color(Color::WHITE)
                        .truncate(),
                ),
        );

    let actions = row()
        .w(360.0)
        .gap(10.0)
        .child(
            el().key("gram-card-send")
                .role("button")
                .label("Отправить деньги")
                .grow(1.0)
                .shrink()
                .h(40.0)
                .radius(10.0)
                .fill(Color::srgb_u8(0x69, 0xB8, 0xF5))
                .hover(Color::srgb_u8(0x7C, 0xC4, 0xF8))
                .press_scale(0.97)
                .motion(motion::SNAPPY)
                .center()
                .on_press(|s: &mut State| {
                    s.profile.gram_card_open = false;
                    s.settings.wallet_open = true;
                    s.settings.wallet_mode = 1;
                    if let Some(td) = &s.td {
                        td.load_ton_wallet_state();
                        td.get_ton_wallet_transactions(30);
                        td.get_ton_transactions(20);
                    }
                })
                .child(
                    text("Отправить деньги")
                        .font(TextStyle::new(13.5, 600.0))
                        .color(Color::WHITE),
                ),
        )
        .child(
            el().key("gram-card-close")
                .role("button")
                .label("Закрыть")
                .grow(1.0)
                .shrink()
                .h(40.0)
                .radius(10.0)
                .fill(Color::srgba_u8(0x28, 0x2C, 0x35, 0xE6))
                .hover(Color::srgba_u8(0x36, 0x3B, 0x47, 0xF0))
                .press_scale(0.97)
                .motion(motion::SNAPPY)
                .center()
                .on_press(|s: &mut State| s.profile.gram_card_open = false)
                .child(
                    text("Закрыть")
                        .font(TextStyle::new(13.5, 600.0))
                        .color(t.text),
                ),
        );

    let wrapper = col()
        .gap(12.0)
        .items_center()
        .on_press(|_s: &mut State| {})
        .child(tooltip)
        .child(bank_card)
        .child(actions);

    el().key("gram-card-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .backdrop_blur(BackdropBlur::new(22.0).saturate(1.25).brightness(0.92))
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x55))
        .center()
        .on_press(|s: &mut State| s.profile.gram_card_open = false)
        .child(wrapper)
}
