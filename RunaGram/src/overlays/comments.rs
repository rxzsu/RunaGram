use super::*;

pub fn comments_modal(s: &State, t: Theme) -> El {
    let Some((thread_chat_id, _post_id, _tid, messages)) = &s.chat.comments_thread else {
        return el().size(0.0, 0.0);
    };
    let palette = [
        Color::srgb_u8(0xE1, 0x70, 0x76),
        Color::srgb_u8(0xEE, 0xA5, 0x62),
        Color::srgb_u8(0x7B, 0xC8, 0x62),
        Color::srgb_u8(0x65, 0xAA, 0xDD),
        Color::srgb_u8(0xA6, 0x95, 0xE7),
        Color::srgb_u8(0xEE, 0x7A, 0xAE),
    ];

    let mut list = col().w_full().gap(6.0).px(12.0).py(8.0);
    if messages.is_empty() {
        list = list.child(
            el().w_full().py(60.0).center().child(
                text("Комментарии загружаются или их пока нет…")
                    .font(type_::LABEL)
                    .color(t.text_secondary),
            ),
        );
    } else {
        for m in messages {
            let sender = s.sender_display_name(m);
            let ts = format::format_time(m.date);
            let sid = m.sender_user_id.or(m.sender_chat_id).unwrap_or(m.id);
            let name_color = palette[(sid.unsigned_abs() as usize) % palette.len()];
            let initial = sender
                .chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .to_string();
            let av_photo = m
                .sender_chat_id
                .and_then(|cid| s.sidebar.chats.get(&cid))
                .and_then(|c| c.photo_path.as_ref())
                .and_then(|p| s.media.images.get(p, true));
            let avatar = if let Some(dec) = av_photo {
                el().size(32.0, 32.0)
                    .radius(16.0)
                    .clip_rounded(16.0)
                    .pixels_fit(&dec.pixels, SurfaceFit::ScaleDown)
            } else {
                el().size(32.0, 32.0)
                    .radius(16.0)
                    .fill(name_color)
                    .center()
                    .child(
                        text(initial)
                            .font(TextStyle::new(13.0, 600.0))
                            .color(Color::WHITE),
                    )
            };
            let body_text = if m.text.is_empty() {
                m.media_kind.clone().unwrap_or_else(|| "Медиа".into())
            } else {
                m.text.clone()
            };
            list = list.child(
                row()
                    .w_full()
                    .gap(8.0)
                    .items_end()
                    .child(avatar)
                    .child(
                        col()
                            .max_w(460.0)
                            .px(12.0)
                            .py(7.0)
                            .gap(2.0)
                            .radius(12.0)
                            .fill(Color::srgba_u8(0x1E, 0x22, 0x2B, 0xEC))
                            .child(
                                text(sender)
                                    .font(TextStyle::new(12.0, 600.0))
                                    .color(name_color),
                            )
                            .child(
                                text(body_text)
                                    .font(TextStyle::new(13.0, 400.0))
                                    .color(t.text)
                                    .wrap(),
                            )
                            .child(
                                row().w_full().justify_end().child(
                                    text(ts)
                                        .font(TextStyle::new(10.5, 400.0))
                                        .color(t.text_secondary),
                                ),
                            ),
                    ),
            );
        }
    }

    let n = messages.len();
    let header_title = {
        let m10 = n % 10;
        let m100 = n % 100;
        let word = if m10 == 1 && m100 != 11 {
            "комментарий"
        } else if (2..=4).contains(&m10) && !(12..=14).contains(&m100) {
            "комментария"
        } else {
            "комментариев"
        };
        format!("{n} {word}")
    };
    let header_av = s
        .sidebar
        .chats
        .get(thread_chat_id)
        .and_then(|c| c.photo_path.as_ref())
        .and_then(|p| s.media.images.get(p, true))
        .map(|dec| {
            el().size(30.0, 30.0)
                .radius(15.0)
                .clip_rounded(15.0)
                .pixels_fit(&dec.pixels, SurfaceFit::ScaleDown)
        })
        .unwrap_or_else(|| {
            el().size(30.0, 30.0)
                .radius(15.0)
                .fill(tg_blue())
                .center()
                .child(text("💬").font(TextStyle::new(13.0, 500.0)).color(Color::WHITE))
        });

    // Which sender the next comment will be posted as (shown in the input placeholder).
    let sender_label = {
        let cur = s.profile.comment_sender_current.clone();
        let me_id = s.settings.me.as_ref().map(|m| m.id).unwrap_or(0);
        s.profile
            .comment_senders
            .iter()
            .enumerate()
            .find(|(i, snd)| match &cur {
                Some((k, id)) => &snd.kind == k && snd.id == *id,
                None => *i == 0,
            })
            .map(|(_, snd)| {
                if snd.kind == "chat" {
                    s.sidebar
                        .chats
                        .get(&snd.id)
                        .map(|c| c.title.clone())
                        .unwrap_or_else(|| "Канал".into())
                } else if snd.id == me_id {
                    "Я".to_string()
                } else {
                    s.profile
                        .user_names
                        .get(&snd.id)
                        .cloned()
                        .filter(|n| !n.is_empty())
                        .unwrap_or_else(|| format!("Пользователь {}", snd.id))
                }
            })
    };
    let comment_placeholder = match &sender_label {
        Some(lbl) if lbl != "Я" => format!("Комментарий от имени «{lbl}»…"),
        _ => "Написать комментарий…".to_string(),
    };

    // Sender selector: write as yourself or as the channel / anonymous admin.
    let sender_bar = if s.profile.comment_senders.len() > 1 {
        let me_id = s.settings.me.as_ref().map(|m| m.id).unwrap_or(0);
        let cur = s.profile.comment_sender_current.clone();
        let mut bar = row()
            .w_full()
            .px(12.0)
            .py(6.0)
            .gap(6.0)
            .center_y()
            .fill(Color::srgba_u8(0x16, 0x19, 0x20, 0xF0))
            .border_sides([0.0, 0.0, 1.0, 0.0], Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
            .child(
                text("От имени:")
                    .font(TextStyle::new(11.0, 400.0))
                    .color(t.text_secondary),
            );
        for (si, snd) in s.profile.comment_senders.iter().enumerate() {
            let kind = snd.kind.clone();
            let id = snd.id;
            let label = if kind == "chat" {
                s.sidebar
                    .chats
                    .get(&id)
                    .map(|c| c.title.clone())
                    .unwrap_or_else(|| "Канал".into())
            } else if id == me_id {
                "Я".to_string()
            } else {
                s.profile
                    .user_names
                    .get(&id)
                    .cloned()
                    .filter(|n| !n.is_empty())
                    .unwrap_or_else(|| format!("Пользователь {id}"))
            };
            let active = match &cur {
                Some((k, i)) => k == &kind && *i == id,
                None => si == 0,
            };
            let chat_for_sender = *thread_chat_id;
            bar = bar.child(
                el().key(format!("comment-sender-{si}"))
                    .role("button")
                    .label(format!("Отправитель: {label}"))
                    .h(26.0)
                    .px(10.0)
                    .radius(8.0)
                    .fill(if active {
                        tg_blue().alpha(0.28)
                    } else {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A)
                    })
                    .center()
                    .on_press(move |s: &mut State| {
                        s.choose_comment_sender(chat_for_sender, &kind, id)
                    })
                    .child(
                        text(label)
                            .font(TextStyle::new(11.0, 500.0))
                            .color(if active { tg_blue() } else { t.text }),
                    ),
            );
        }
        bar
    } else {
        el().size(0.0, 0.0)
    };

    let card = col()
        .key("comments-modal-card")
        .w(600.0)
        .h(680.0)
        .radius(18.0)
        .continuous_corners()
        .clip_rounded(18.0)
        .fill(Color::srgba_u8(0x11, 0x13, 0x18, 0xB8))
        .backdrop_blur(BackdropBlur::new(26.0).saturate(1.45).brightness(1.03))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
        .shadow(16.0, 42.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x70))
        .on_press(|_: &mut State| {})
        .child(
            row()
                .w_full()
                .h(52.0)
                .px(12.0)
                .gap(10.0)
                .center_y()
                .fill(Color::srgba_u8(0x18, 0x1B, 0x22, 0xF0))
                .border_sides([0.0, 0.0, 1.0, 0.0], Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
                .child(
                    el().key("comments-close")
                        .role("button")
                        .label("Закрыть комментарии")
                        .size(30.0, 30.0)
                        .radius(15.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
                        .center()
                        .child(
                            text("‹")
                                .font(TextStyle::new(20.0, 600.0))
                                .color(t.text_secondary),
                        )
                        .on_press(|s: &mut State| s.chat.comments_thread = None),
                )
                .child(header_av)
                .child(
                    text(header_title)
                        .font(TextStyle::new(14.5, 600.0))
                        .color(t.text),
                ),
        )
        .child(sender_bar)
        .child(
            col()
                .w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .scroll(rune::ScrollSpec::stick_bottom())
                .child(list),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .px(12.0)
                .py(10.0)
                .center_y()
                .fill(Color::srgba_u8(0x18, 0x1B, 0x22, 0xF0))
                .border_sides([1.0, 0.0, 0.0, 0.0], Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
                .child(
                    rune::text_input(&s.chat.comment_input, type_::BODY)
                        .selection_style(crate::state::selection_style())
                        .key("comment-input")
                        .label("Комментарий")
                        .placeholder(comment_placeholder, t.text_secondary)
                        .color(t.text)
                        .grow(1.0)
                        .shrink()
                        .h(38.0)
                        .px(14.0)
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
                        .size(38.0, 38.0)
                        .radius(19.0)
                        .fill(tg_blue())
                        .press_scale(0.94)
                        .motion(motion::SNAPPY)
                        .center()
                        .on_press(|s: &mut State| s.send_channel_comment())
                        .child(text("→").font(TextStyle::new(16.0, 700.0)).color(Color::WHITE)),
                ),
        );

    el().key("comments-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x72))
        .center()
        .on_press(|s: &mut State| s.chat.comments_thread = None)
        .child(card)
}
