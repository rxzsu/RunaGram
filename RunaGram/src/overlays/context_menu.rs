use super::*;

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
                    el().size(20.0, 20.0).pixels_fit(px, SurfaceFit::ScaleDown)
                } else {
                    text(em).font(TextStyle::new(15.0, 400.0)).color(Color::WHITE)
                })
                .on_press(move |s: &mut State| {
                    s.toggle_reaction(chat_id, msg_id, em);
                    s.chat.context_menu = None;
                }),
        );
    }

    #[allow(clippy::type_complexity)]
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
        .backdrop_blur(BackdropBlur::new(26.0).saturate(1.6).brightness(1.04))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x22))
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
                tx.copy(&c_text);
            }),
        ));
        if msg_id > 0 {
            menu = menu.child(menu_item(
                "ctx-translate".into(),
                "Перевести",
                t.text,
                Box::new(move |s: &mut State, _tx: &mut rune::Tx| {
                    if let Some(td) = &s.td {
                        td.translate_message_text(chat_id, msg_id, "ru");
                    }
                    s.toast("Перевод сообщения…".into());
                }),
            ));
        }
    }
    if msg_id > 0 && msg.media_kind.as_deref() == Some("voice") {
        menu = menu.child(menu_item(
            "ctx-recognize-speech".into(),
            "Расшифровать голос",
            t.text,
            Box::new(move |s: &mut State, _tx: &mut rune::Tx| {
                if let Some(td) = &s.td {
                    td.recognize_speech(chat_id, msg_id);
                }
                s.toast("Запрос расшифровки отправлен…".into());
            }),
        ));
    }
    if msg_id > 0 && is_out && msg.poll.as_ref().is_some_and(|p| !p.is_closed) {
        menu = menu.child(menu_item(
            "ctx-stop-poll".into(),
            "Остановить опрос",
            t.text,
            Box::new(move |s: &mut State, _tx: &mut rune::Tx| {
                if let Some(td) = &s.td {
                    td.stop_poll(chat_id, msg_id);
                }
                s.toast("Опрос закрыт".into());
            }),
        ));
    }
    if msg_id > 0 {
        menu = menu.child(menu_item(
            "ctx-copy-link".into(),
            "Скопировать ссылку",
            t.text,
            Box::new(move |s: &mut State, _tx: &mut rune::Tx| {
                s.request_message_link(chat_id, msg_id);
            }),
        ));
        if is_out {
            menu = menu.child(menu_item(
                "ctx-viewers".into(),
                "Кто прочитал",
                t.text,
                Box::new(move |s: &mut State, _tx: &mut rune::Tx| {
                    if let Some(td) = &s.td {
                        td.get_message_viewers(chat_id, msg_id);
                    }
                }),
            ));
            menu = menu.child(menu_item(
                "ctx-read-date".into(),
                "Статус прочтения",
                t.text,
                Box::new(move |s: &mut State, _tx: &mut rune::Tx| {
                    s.request_message_read_date(chat_id, msg_id);
                }),
            ));
        }
        if !msg.reactions.is_empty() {
            menu = menu.child(menu_item(
                "ctx-added-rx".into(),
                "Кто отреагировал",
                t.text,
                Box::new(move |s: &mut State, _tx: &mut rune::Tx| {
                    if let Some(td) = &s.td {
                        td.get_message_added_reactions(chat_id, msg_id, 50);
                    }
                }),
            ));
        }
    }
    if msg_id > 0 {
        let sg = s
            .sidebar
            .chats
            .get(&chat_id)
            .is_some_and(|c| c.supergroup_id.is_some());
        if sg && (msg.sender_user_id.is_some() || msg.sender_chat_id.is_some()) {
            let suid = msg.sender_user_id.unwrap_or(0);
            let scid = msg.sender_chat_id.unwrap_or(0);
            menu = menu.child(menu_item(
                "ctx-del-sender".into(),
                "Удалить сообщения автора",
                Color::srgb_u8(0xF0, 0x7A, 0x72),
                Box::new(move |s: &mut State, _tx: &mut rune::Tx| {
                    s.delete_user_messages(chat_id, suid, scid);
                }),
            ));
        }
        let basic_or_private = s
            .sidebar
            .chats
            .get(&chat_id)
            .is_some_and(|c| c.supergroup_id.is_none());
        if basic_or_private && msg.date > 0 {
            let d = msg.date as i32;
            menu = menu.child(menu_item(
                "ctx-del-before".into(),
                "Удалить сообщения до этого",
                Color::srgb_u8(0xF0, 0x7A, 0x72),
                Box::new(move |s: &mut State, _tx: &mut rune::Tx| {
                    s.delete_messages_by_date(chat_id, 0, d);
                }),
            ));
            menu = menu.child(menu_item(
                "ctx-del-after".into(),
                "Удалить сообщения после этого",
                Color::srgb_u8(0xF0, 0x7A, 0x72),
                Box::new(move |s: &mut State, _tx: &mut rune::Tx| {
                    s.delete_messages_by_date(chat_id, d + 1, i32::MAX);
                }),
            ));
        }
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

pub fn chat_context_menu(s: &State, t: Theme) -> El {
    let Some((chat_id, raw_x, raw_y)) = s.sidebar.chat_context_menu else {
        return el().size(0.0, 0.0);
    };
    let Some(chat) = s.sidebar.chats.get(&chat_id) else {
        return el().size(0.0, 0.0);
    };
    let is_pinned = chat.is_pinned;
    let is_muted = chat.notif.muted();
    let is_unread = chat.unread_count > 0 || chat.is_marked_as_unread;
    let is_archived = chat.is_archived;

    let item = |key: String, label: &'static str, color: Color, on_press: Box<dyn Fn(&mut State)>| {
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
                s.sidebar.chat_context_menu = None;
            })
    };

    let menu = col()
        .key("chat-context-menu")
        .w(232.0)
        .padding(8.0)
        .gap(2.0)
        .radius(14.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0x16, 0x18, 0x20, 0xDC))
        .backdrop_blur(BackdropBlur::new(26.0).saturate(1.6).brightness(1.04))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x18))
        .shadow(14.0, 32.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x60))
        .on_press(|_: &mut State| {})
        .child(item(
            "chat-ctx-pin".into(),
            if is_pinned { "Открепить" } else { "Закрепить" },
            t.text,
            Box::new(move |s: &mut State| s.toggle_chat_pin(chat_id)),
        ))
        .child(item(
            "chat-ctx-mute".into(),
            if is_muted { "Включить звук" } else { "Без звука" },
            t.text,
            Box::new(move |s: &mut State| s.toggle_chat_notif_mute(chat_id)),
        ))
        .child(item(
            "chat-ctx-unread".into(),
            if is_unread {
                "Пометить прочитанным"
            } else {
                "Пометить непрочитанным"
            },
            t.text,
            Box::new(move |s: &mut State| s.toggle_chat_unread(chat_id)),
        ))
        .child(item(
            "chat-ctx-archive".into(),
            if is_archived { "Из архива" } else { "В архив" },
            t.text,
            Box::new(move |s: &mut State| s.toggle_chat_archive(chat_id)),
        ))
        .child(
            el().w_full()
                .h(1.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0D))
                .my(2.0),
        )
        .child(item(
            "chat-ctx-clear".into(),
            "Очистить историю",
            Color::srgb_u8(0xFF, 0x7E, 0x75),
            Box::new(move |s: &mut State| s.delete_chat_history_action(chat_id, false, false)),
        ))
        .child(item(
            "chat-ctx-delete".into(),
            "Удалить чат",
            Color::srgb_u8(0xFF, 0x5E, 0x55),
            Box::new(move |s: &mut State| s.delete_chat_history_action(chat_id, true, false)),
        ));

    let x = raw_x.clamp(12.0, 260.0);
    let y = (raw_y - 24.0).clamp(48.0, 420.0);
    el().key("chat-context-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .on_press(|s: &mut State| s.sidebar.chat_context_menu = None)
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
                .pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown)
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
