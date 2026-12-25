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

    let menu_item = |key: String, label: &'static str, color: Color, on_press: Box<dyn Fn(&mut State)>| {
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
            .on_press(move |s: &mut State| {
                on_press(s);
                s.chat.context_menu = None;
            })
    };

    let r_text = msg.text.clone();
    let e_text = msg.text.clone();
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
            Box::new(move |s: &mut State| {
                s.chat.editing = None;
                s.chat.reply_to = Some((msg_id, r_text.clone()));
            }),
        ));
    if is_out && !msg.text.is_empty() {
        menu = menu.child(menu_item(
            "ctx-edit".into(),
            "Изменить",
            t.text,
            Box::new(move |s: &mut State| {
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
            Box::new(move |s: &mut State| {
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
            Box::new(move |s: &mut State| {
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
            Box::new(move |s: &mut State| {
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
        .h(50.0)
        .px(10.0)
        .gap(11.0)
        .radius(14.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x04))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
        .press_scale(0.985)
        .motion(motion::SNAPPY)
        .center_y()
        .on_press(|s: &mut State| s.add_account())
        .child(
            el().size(42.0, 42.0)
                .radius(21.0)
                .border(1.0, tg_blue().alpha(0.4))
                .center()
                .child(plus_icon(tg_blue())),
        )
        .child(
            text("Добавить аккаунт")
                .font(TextStyle::new(14.0, 600.0))
                .color(tg_blue()),
        );

    let close_btn = el()
        .key("accounts-close")
        .role("button")
        .label("Закрыть список аккаунтов")
        .size(30.0, 30.0)
        .radius(15.0)
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
        .motion(motion::SNAPPY)
        .center()
        .child(
            text("✕")
                .font(TextStyle::new(13.0, 600.0))
                .color(t.text_secondary),
        )
        .on_press(|s: &mut State| s.accounts_open = false);

    let card = col()
        .w(360.0)
        .padding(16.0)
        .gap(10.0)
        .radius(20.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0x18, 0x1A, 0x22, 0xCC))
        .backdrop_blur(BackdropBlur::new(24.0).saturate(1.25).brightness(0.95))
        .border_gradient(
            1.0,
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16),
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x05),
        )
        .shadow(18.0, 44.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x66))
        .on_press(|_: &mut State| {})
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(
                    text("Аккаунты")
                        .font(TextStyle::new(17.0, 700.0))
                        .color(t.text),
                )
                .child(close_btn),
        )
        .child(list)
        .child(add);

    col()
        .key("accounts-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x88))
        .transition(Transition::opacity())
        .motion(motion::SNAPPY)
        .on_press(|s: &mut State| s.accounts_open = false)
        .center()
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
            .fill(Color::BLACK)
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
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0xE6))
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
