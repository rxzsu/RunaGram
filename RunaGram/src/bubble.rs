use crate::format;
use crate::state::{State, is_single_emoji, tg_blue};
use crate::tdlib::ChatMessage;
use rune::tok::{Theme, motion, type_};
use rune::{
    Color, El, LineCap, Shape, SurfaceFit, TextStyle, Transition, col, el, row, text,
};

pub fn message_bubble_block(
    s: &State,
    t: Theme,
    chat_id: i64,
    list: &[ChatMessage],
    msg: &ChatMessage,
    last_read_outbox: i64,
    is_search_match: bool,
) -> El {
    let msg_id = msg.id;
    let render_key = s.chat.stable_msg_keys.get(&msg_id).copied().unwrap_or(msg_id);
    if let Some(tt) = &msg.ton_transfer {
        let sender_name = s.sender_display_name(msg);
        let gram = (tt.amount as f64) / 1_000_000_000.0;
        let gram_str = if (gram - gram.round()).abs() < 0.001 {
            format!("{:.0}", gram)
        } else {
            format!("{:.2}", gram)
                .trim_end_matches('0')
                .trim_end_matches('.')
                .replace('.', ",")
        };
        let caption_top = if msg.is_outgoing {
            format!("Вы отправили {gram_str} GRAM")
        } else {
            format!("{sender_name} отправил(а) Вам {gram_str} GRAM")
        };
        let badge_text = if msg.is_outgoing {
            "отправлено"
        } else {
            "получено"
        };
        let amount_text = if msg.is_outgoing {
            format!("-{gram_str} GRAM")
        } else {
            format!("+{gram_str} GRAM")
        };
        // Format wallet address in crisp 4-character groups on 2 lines.
        let grouped_addr = {
            let chunks: Vec<String> = tt
                .peer_address
                .chars()
                .collect::<Vec<_>>()
                .chunks(4)
                .map(|c| c.iter().collect::<String>())
                .collect();
            if chunks.len() > 6 {
                let mid = chunks.len().div_ceil(2);
                format!("{}\n{}", chunks[..mid].join(" "), chunks[mid..].join(" "))
            } else {
                chunks.join(" ")
            }
        };
        let mut mono_span = rune::Span::new(0, grouped_addr.len());
        mono_span.mono = true;
        let diamond = el().size(38.0, 38.0).shape(
            Shape::new()
                // Top left facet
                .fill_svg(
                    "M19.0 3.0 L4.5 14.5 L19.0 16.2 Z",
                    Color::srgba_u8(0xE6, 0xF7, 0xFF, 0xFA),
                )
                // Top right facet
                .fill_svg(
                    "M19.0 3.0 L33.5 14.5 L19.0 16.2 Z",
                    Color::srgba_u8(0xB8, 0xE6, 0xFF, 0xF0),
                )
                // Bottom left facet
                .fill_svg(
                    "M4.5 14.5 L19.0 35.0 L19.0 16.2 Z",
                    Color::srgba_u8(0x9C, 0xDC, 0xFF, 0xE8),
                )
                // Bottom right facet
                .fill_svg(
                    "M33.5 14.5 L19.0 35.0 L19.0 16.2 Z",
                    Color::srgba_u8(0x64, 0xC2, 0xFF, 0xE0),
                ),
        );
        let copy_addr = tt.peer_address.clone();
        let card = el()
            .key(format!("ton-tx-card-{render_key}"))
            .role("button")
            .label("Скопировать адрес кошелька")
            .w(260.0)
            .radius(18.0)
            .continuous_corners()
            .clip_rounded(18.0)
            .linear_gradient(
                2.35,
                [
                    (0.0, Color::srgb_u8(0x20, 0xB2, 0xFF)),
                    (0.52, Color::srgb_u8(0x00, 0x7A, 0xF7)),
                    (1.0, Color::srgb_u8(0x00, 0x4E, 0xC4)),
                ],
            )
            .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x32))
            .shadow(10.0, 26.0, Color::srgba_u8(0x00, 0x40, 0xA8, 0x55))
            .press_scale(0.97)
            .motion(motion::SNAPPY)
            .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                tx.copy(&copy_addr);
                s.toast("Адрес кошелька скопирован".into());
            })
            // Subtle metallic sheen highlight circle in top-left.
            .child(
                el().absolute(-36.0, -44.0)
                    .size(160.0, 120.0)
                    .radius(80.0)
                    .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16)),
            )
            .child(
                col()
                    .w_full()
                    .px(16.0)
                    .pt(20.0)
                    .pb(16.0)
                    .gap(5.0)
                    .items_center()
                    .child(diamond)
                    .child(
                        text(amount_text)
                            .font(TextStyle::new(21.0, 700.0))
                            .color(Color::WHITE),
                    )
                    .child(
                        text(sender_name.to_uppercase())
                            .font(TextStyle::new(11.0, 700.0))
                            .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xE2)),
                    )
                    .child(
                        el().pt(2.0).child(
                            rune::rich(grouped_addr, vec![mono_span])
                                .font(TextStyle::new(9.5, 500.0))
                                .color(Color::srgba_u8(0xE8, 0xF5, 0xFF, 0xC8)),
                        ),
                    ),
            )
            .child(
                el().pin(None, Some(10.0), Some(10.0), None)
                    .px(9.0)
                    .py(3.5)
                    .radius(10.0)
                    .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x24))
                    .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x2A))
                    .child(
                        text(badge_text)
                            .font(TextStyle::new(10.0, 600.0))
                            .color(Color::WHITE),
                    ),
            );
        let mut wrap = col()
            .key(format!("msg-{render_key}"))
            .w_full()
            .py(6.0)
            .gap(6.0)
            .items_center()
            .child(
                el().px(12.0)
                    .py(4.0)
                    .radius(12.0)
                    .fill(Color::srgba_u8(0x14, 0x16, 0x1C, 0x99))
                    .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                    .child(
                        text(caption_top)
                            .font(TextStyle::new(12.0, 500.0))
                            .color(Color::WHITE),
                    ),
            )
            .child(card);
        if !tt.comment.is_empty() {
            wrap = wrap.child(
                el().px(10.0)
                    .py(3.0)
                    .radius(10.0)
                    .fill(Color::srgba_u8(0x14, 0x16, 0x1C, 0x80))
                    .child(
                        text(tt.comment.clone())
                            .font(TextStyle::new(11.5, 400.0))
                            .color(Color::WHITE),
                    ),
            );
        }
        return wrap;
    }
    if let Some(extra) = &msg.extra {
        use crate::tdlib::MessageExtra;
        let align = if msg.is_outgoing {
            row().w_full().justify_end()
        } else {
            row().w_full().justify_start()
        };
        let card = match extra {
            MessageExtra::Location {
                latitude,
                longitude,
                title,
                address,
            } => {
                let map_url = format!("https://maps.google.com/?q={latitude},{longitude}");
                let coords = format!("{latitude:.5}, {longitude:.5}");
                let mut c = col().w_full().gap(4.0).child(
                    text(if title.is_empty() {
                        "Геолокация".to_string()
                    } else {
                        title.clone()
                    })
                    .font(TextStyle::new(13.5, 600.0))
                    .color(Color::WHITE)
                    .wrap(),
                );
                if !address.is_empty() {
                    c = c.child(
                        text(address.clone())
                            .font(TextStyle::new(11.5, 400.0))
                            .color(t.text_secondary)
                            .wrap(),
                    );
                }
                c.child(
                    text(coords)
                        .font(TextStyle::new(11.0, 400.0))
                        .color(t.text_secondary),
                )
                .child(
                    el().key(format!("loc-open-{render_key}"))
                        .role("button")
                        .label("Открыть на карте")
                        .h(30.0)
                        .px(12.0)
                        .radius(8.0)
                        .fill(tg_blue().alpha(0.24))
                        .hover(tg_blue().alpha(0.36))
                        .center()
                        .on_press(move |_s: &mut State, tx: &mut rune::Tx| {
                            let _ = tx.open_url(&map_url);
                        })
                        .child(
                            text("Открыть на карте")
                                .font(TextStyle::new(11.5, 600.0))
                                .color(tg_blue()),
                        ),
                )
            }
            MessageExtra::Contact {
                phone_number,
                first_name,
                last_name,
                user_id,
            } => {
                let full = format!("{first_name} {last_name}").trim().to_string();
                let uid = *user_id;
                let mut c = col().w_full().gap(4.0).child(
                    text(if full.is_empty() {
                        "Контакт".to_string()
                    } else {
                        full
                    })
                    .font(TextStyle::new(13.5, 600.0))
                    .color(Color::WHITE)
                    .wrap(),
                );
                if !phone_number.is_empty() {
                    c = c.child(
                        text(phone_number.clone())
                            .font(TextStyle::new(12.0, 400.0))
                            .color(t.text_secondary),
                    );
                }
                if uid != 0 {
                    c = c.child(
                        el().key(format!("contact-open-{render_key}"))
                            .role("button")
                            .label("Написать контакту")
                            .h(30.0)
                            .px(12.0)
                            .radius(8.0)
                            .fill(tg_blue().alpha(0.24))
                            .hover(tg_blue().alpha(0.36))
                            .center()
                            .on_press(move |s: &mut State| {
                                if let Some(td) = &s.td {
                                    td.create_private_chat(uid);
                                }
                            })
                            .child(
                                text("Написать")
                                    .font(TextStyle::new(11.5, 600.0))
                                    .color(tg_blue()),
                            ),
                    );
                }
                c
            }
            MessageExtra::Dice { emoji, value } => col().w_full().gap(2.0).items_center().child(
                text(emoji.clone())
                    .font(TextStyle::new(56.0, 400.0))
                    .color(Color::WHITE),
            )
            .child(
                text(if *value > 0 {
                    format!("Значение: {value}")
                } else {
                    "Бросаем…".to_string()
                })
                .font(TextStyle::new(11.5, 500.0))
                .color(t.text_secondary),
            ),
            MessageExtra::Checklist { title, tasks } => {
                let done = tasks.iter().filter(|x| x.done).count();
                let mut c = col().w_full().gap(6.0).child(
                    text(title.clone())
                        .font(TextStyle::new(13.5, 600.0))
                        .color(Color::WHITE)
                        .wrap(),
                )
                .child(
                    text(format!("Выполнено {done} из {}", tasks.len()))
                        .font(TextStyle::new(11.0, 400.0))
                        .color(t.text_secondary),
                );
                for (ti, task) in tasks.iter().enumerate() {
                    c = c.child(
                        row()
                            .key(format!("chk-{render_key}-{ti}"))
                            .w_full()
                            .gap(6.0)
                            .child(
                                text(if task.done { "☑" } else { "☐" })
                                    .font(TextStyle::new(13.0, 500.0))
                                    .color(if task.done {
                                        tg_blue()
                                    } else {
                                        t.text_secondary
                                    }),
                            )
                            .child(
                                text(task.text.clone())
                                    .font(TextStyle::new(12.5, 400.0))
                                    .color(if task.done {
                                        t.text_secondary
                                    } else {
                                        t.text
                                    })
                                    .wrap(),
                            ),
                    );
                }
                c
            }
        };
        return align.key(format!("msg-{render_key}")).py(4.0).child(
            col().w(268.0)
                .padding(12.0)
                .gap(8.0)
                .radius(14.0)
                .continuous_corners()
                .fill(Color::srgba_u8(0x18, 0x1D, 0x26, 0xF0))
                .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                .child(card),
        );
    }
    if let Some(poll) = &msg.poll {
        let is_closed = poll.is_closed;
        let mut opts_col = col().w_full().gap(6.0);
        for (idx, opt) in poll.options.iter().enumerate() {
            let pct = opt.vote_percentage.clamp(0, 100);
            let chosen = opt.is_chosen;
            let bar_w = (pct as f32 / 100.0) * 244.0;
            opts_col = opts_col.child(
                el().key(format!("poll-opt-{render_key}-{idx}"))
                    .role("button")
                    .label(opt.text.clone())
                    .w_full()
                    .h(36.0)
                    .radius(9.0)
                    .clip_rounded(9.0)
                    .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06))
                    .border(
                        1.0,
                        if chosen {
                            tg_blue().alpha(0.75)
                        } else {
                            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0D)
                        },
                    )
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                    .on_press(move |s: &mut State| {
                        if !is_closed
                            && msg_id > 0
                            && let Some(td) = &s.td
                        {
                            td.set_poll_answer(chat_id, msg_id, vec![idx as i32]);
                        }
                    })
                    .child(
                        el().absolute(0.0, 0.0)
                            .w(bar_w)
                            .h(36.0)
                            .fill(if chosen {
                                tg_blue().alpha(0.32)
                            } else {
                                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E)
                            }),
                    )
                    .child(
                        row()
                            .w_full()
                            .h_full()
                            .px(10.0)
                            .justify_between()
                            .center_y()
                            .child(
                                text(if chosen {
                                    format!("✓ {}", opt.text)
                                } else {
                                    opt.text.clone()
                                })
                                .font(TextStyle::new(12.5, 500.0))
                                .color(Color::WHITE)
                                .truncate(),
                            )
                            .child(
                                text(format!("{pct}%"))
                                    .font(TextStyle::new(11.5, 600.0))
                                    .color(t.text_secondary),
                            ),
                    ),
            );
        }
        let meta = format!(
            "{} · {} голос.",
            if poll.is_closed {
                if poll.is_quiz { "Викторина закрыта" } else { "Опрос закрыт" }
            } else if poll.is_quiz {
                "Викторина"
            } else if poll.is_anonymous {
                "Анонимный опрос"
            } else {
                "Опрос"
            },
            poll.total_voter_count
        );
        let align = if msg.is_outgoing {
            row().w_full().justify_end()
        } else {
            row().w_full().justify_start()
        };
        return align.key(format!("msg-{render_key}")).py(4.0).child(
            col().w(268.0)
                .padding(12.0)
                .gap(8.0)
                .radius(14.0)
                .continuous_corners()
                .fill(Color::srgba_u8(0x18, 0x1D, 0x26, 0xF0))
                .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                .child(
                    text(poll.question.clone())
                        .font(TextStyle::new(13.5, 600.0))
                        .color(Color::WHITE)
                        .wrap(),
                )
                .child(opts_col)
                .child(
                    text(meta)
                        .font(TextStyle::new(11.0, 400.0))
                        .color(t.text_secondary),
                ),
        );
    }
    if let Some(gi) = &msg.gift_info {
        let sender_name = s.sender_display_name(msg);
        let from_label = if msg.is_outgoing || sender_name == "Вы" {
            "вас".to_string()
        } else {
            sender_name.clone()
        };
        let top_pill_text = if gi.star_count > 0 {
            if msg.is_outgoing {
                format!("Вы купили подарок стоимостью {} звёзд", gi.star_count)
            } else {
                format!("Подарок стоимостью {} звёзд", gi.star_count)
            }
        } else if gi.is_upgraded {
            "Улучшенный подарок".into()
        } else {
            "Подарок".into()
        };
        let title_text = if gi.is_upgraded && !gi.title.is_empty() {
            if gi.number > 0 {
                format!("{} #{}", gi.title, gi.number)
            } else {
                gi.title.clone()
            }
        } else {
            format!("Подарок от {from_label}")
        };
        let sub_text = if !gi.note.is_empty() && gi.note != "Подарок" {
            gi.note.clone()
        } else if gi.sell_star_count > 0 {
            format!("{sender_name} может добавить этот подарок в профиль или обменять на {} звёзд.", gi.sell_star_count)
        } else {
            format!("{sender_name} отправил(а) подарок.")
        };
        let visual = if msg.sticker_is_tgs
            && let Some(p) = &msg.sticker_path
            && let Some(px) = s.media.emoji_anims.pixels(p)
        {
            let replay_p = p.clone();
            el().key(format!("gift-msg-anim-{render_key}"))
                .size(104.0, 104.0)
                .press_scale(0.95)
                .motion(motion::SNAPPY)
                .on_press(move |s: &mut State| {
                    s.media.emoji_anims.replay(&replay_p);
                })
                .pixels_fit(px, SurfaceFit::ScaleDown)
        } else if let Some(p) = &msg.photo_path
            && let Some(decoded) = s.media.images.get(p, false)
        {
            el().size(104.0, 104.0).pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown)
        } else {
            el().size(96.0, 96.0)
                .center()
                .child(text("🎁").font(TextStyle::new(56.0, 400.0)).color(t.text))
        };
        let card = col()
            .key(format!("gift-msg-card-{render_key}"))
            .w(248.0)
            .px(18.0)
            .py(16.0)
            .gap(8.0)
            .radius(18.0)
            .continuous_corners()
            .fill(Color::srgba_u8(0x28, 0x2B, 0x33, 0xE2))
            .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
            .items_center()
            .child(visual)
            .child(
                text(title_text)
                    .font(TextStyle::new(15.5, 700.0))
                    .color(Color::WHITE),
            )
            .child(
                text(sub_text)
                    .font(TextStyle::new(12.5, 400.0))
                    .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xCC))
                    .wrap(),
            )
            .child(
                el().key(format!("gift-msg-more-{render_key}"))
                    .role("button")
                    .label("Подробнее о подарке")
                    .mt(4.0)
                    .px(18.0)
                    .h(32.0)
                    .radius(16.0)
                    .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1C))
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x28))
                    .press_scale(0.95)
                    .motion(motion::SNAPPY)
                    .center()
                    .on_press(|s: &mut State| {
                        s.profile.open = true;
                        s.profile.profile_tab = crate::tdlib::ProfileTab::Gifts;
                    })
                    .child(
                        text("Подробнее")
                            .font(TextStyle::new(13.0, 600.0))
                            .color(Color::WHITE),
                    ),
            );
        return col()
            .key(format!("msg-row-{render_key}"))
            .w_full()
            .gap(6.0)
            .items_center()
            .child(
                el().px(12.0)
                    .h(24.0)
                    .radius(12.0)
                    .fill(Color::srgba_u8(0x28, 0x2B, 0x33, 0xCC))
                    .center()
                    .child(
                        text(top_pill_text)
                            .font(TextStyle::new(11.5, 500.0))
                            .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xE6)),
                    ),
            )
            .child(card);
    }
    let is_channel_post = s.sidebar.chats.get(&chat_id).is_some_and(|c| c.is_channel);
    let channel_title = if is_channel_post {
        s.sidebar.chats.get(&chat_id).map(|c| c.title.clone()).unwrap_or_default()
    } else {
        String::new()
    };
    let is_out = msg.is_outgoing && !is_channel_post;
    if msg.media_kind.as_deref() == Some("service") && !msg.text.is_empty() {
        return row()
            .key(format!("svc-{render_key}"))
            .w_full()
            .py(4.0)
            .center()
            .child(
                el().max_w(420.0)
                    .px(12.0)
                    .py(5.0)
                    .radius(12.0)
                    .fill(Color::srgba_u8(0x16, 0x18, 0x20, 0xC8))
                    .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
                    .child(
                        text(msg.text.clone())
                            .font(TextStyle::new(11.5, 500.0))
                            .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xDD))
                            .wrap(),
                    ),
            );
    }
    let is_video_note = msg.media_kind.as_deref() == Some("video_note");
    let is_video = !is_video_note && msg.media_kind.as_deref() == Some("video");
    let is_gif = msg.media_kind.as_deref() == Some("gif");
    let is_voice = msg.media_kind.as_deref() == Some("voice");
    let is_sticker = msg.media_kind.as_deref() == Some("sticker");
    let is_doc = !is_video
        && !is_video_note
        && !is_gif
        && !is_voice
        && !is_sticker
        && (msg.media_kind.as_deref() == Some("document") || msg.file_name.is_some());
    let has_photo = !is_doc
        && !is_video
        && !is_video_note
        && !is_voice
        && !is_sticker
        && (msg.photo_file_id.is_some() || msg.photo_path.is_some());
    let single_emoji = !has_photo
        && !is_doc
        && !is_video
        && !is_video_note
        && !is_gif
        && !is_voice
        && !is_sticker
        && msg.reply_to_message_id.is_none()
        && is_single_emoji(&msg.text);
    let animated_emoji_px = if single_emoji {
        s.media
            .animated_emoji_paths
            .get(msg.text.trim())
            .and_then(|p| s.media.emoji_anims.pixels(p))
    } else {
        None
    };
    let emoji_only_animated = animated_emoji_px.is_some();
    let photo_only = has_photo
        && msg.text.is_empty()
        && msg.reply_to_message_id.is_none()
        && (is_gif || msg.file_name.is_none());
    let video_only = is_video
        && msg.text.is_empty()
        && msg.reply_to_message_id.is_none();
    let media_only = photo_only || video_only || is_video_note || is_sticker;
    let photo_with_caption = has_photo && !photo_only;
    let bubble_fill = if is_out {
        Color::srgb_u8(0x1E, 0x5A, 0x8A)
    } else {
        Color::srgb_u8(0x1E, 0x20, 0x26)
    };
    let mut bubble = col()
        .key(format!("msg-{render_key}"))
        .max_w(if photo_with_caption { 360.0 } else { 480.0 });
    let now_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    if !is_out && msg.date > 0 && now_secs - msg.date < 15 {
        const MSG_ENTER_BEATS: &[rune::Beat] = &[
            rune::Beat::new(0.0)
                .opacity(0.0)
                .scale(0.96)
                .translate(0.0, 8.0),
            rune::Beat::new(0.22)
                .opacity(1.0)
                .scale(1.0)
                .translate(0.0, 0.0)
                .easing(rune::Easing::EASE_OUT),
        ];
        bubble = bubble.sequence(rune::Sequence::new(MSG_ENTER_BEATS).release());
    }
    bubble = bubble
        .radius(12.0)
        .press_scale(0.985)
        .motion(motion::SNAPPY)
        .on_secondary_press(move |s: &mut State, pt: rune::PointerPress, _tx: &mut rune::Tx| {
            s.chat.context_menu = Some((chat_id, msg_id, pt.x, pt.y));
        });
    let is_reply_hl = s
        .chat
        .reply_highlight_msg
        .is_some_and(|(id, at)| id == msg_id && at.elapsed().as_secs_f32() < 1.6);
    if is_search_match || is_reply_hl {
        bubble = bubble.border(
            if is_reply_hl { 2.0 } else { 1.5 },
            if is_reply_hl {
                Color::srgb_u8(0x52, 0xC4, 0xFF)
            } else {
                tg_blue()
            },
        );
    }
    if media_only {
        if is_video_note {
            bubble = bubble.radius(100.0);
        } else if !is_sticker {
            bubble = bubble.clip_rounded(12.0);
        }
    } else if single_emoji || emoji_only_animated {
        bubble = bubble.px(4.0).py(2.0).gap(4.0);
    } else if photo_with_caption {
        bubble = bubble
            .clip_rounded(14.0)
            .gap(0.0)
            .fill(bubble_fill)
            .hover(if is_out {
                Color::srgb_u8(0x23, 0x67, 0x9C)
            } else {
                Color::srgb_u8(0x25, 0x28, 0x30)
            });
    } else {
        bubble = bubble
            .px(9.0)
            .py(5.0)
            .gap(3.0)
            .fill(bubble_fill)
            .hover(if is_out {
                Color::srgb_u8(0x23, 0x67, 0x9C)
            } else {
                Color::srgb_u8(0x25, 0x28, 0x30)
            });
    }

    if let Some(origin) = &msg.forward_origin {
        let (fwd_name, target_chat, target_user) = match origin {
            crate::tdlib::ForwardOrigin::User(uid) => {
                let n = s
                    .profile
                    .user_names
                    .get(uid)
                    .cloned()
                    .unwrap_or_else(|| format!("ID {uid}"));
                (n, None, Some(*uid))
            }
            crate::tdlib::ForwardOrigin::Chat(cid)
            | crate::tdlib::ForwardOrigin::Channel(cid) => {
                let n = s
                    .sidebar
                    .chats
                    .get(cid)
                    .map(|c| c.title.clone())
                    .unwrap_or_else(|| format!("Канал {cid}"));
                (n, Some(*cid), None)
            }
            crate::tdlib::ForwardOrigin::Hidden(name) => (name.clone(), None, None),
        };
        let clickable = target_chat.is_some() || target_user.is_some();
        let fwd_color = if is_out {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xE6)
        } else {
            tg_blue()
        };
        let fwd_photo_path = match origin {
            crate::tdlib::ForwardOrigin::Chat(cid)
            | crate::tdlib::ForwardOrigin::Channel(cid) => s
                .sidebar
                .chats
                .get(cid)
                .and_then(|c| c.photo_path.as_ref())
                .cloned(),
            crate::tdlib::ForwardOrigin::User(uid) => s
                .sidebar
                .chats
                .values()
                .find(|c| c.user_id == Some(*uid))
                .and_then(|c| c.photo_path.as_ref())
                .cloned(),
            crate::tdlib::ForwardOrigin::Hidden(_) => None,
        };
        let fwd_avatar = if let Some(p) = &fwd_photo_path
            && let Some(dec) = s
                .media
                .images
                .get(p, true)
                .or_else(|| s.media.images.get(p, false))
        {
            el().size(16.0, 16.0)
                .radius(8.0)
                .clip_rounded(8.0)
                .pixels_fit(&dec.pixels, SurfaceFit::ScaleDown)
        } else {
            let init = fwd_name
                .chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .to_string();
            el().size(16.0, 16.0)
                .radius(8.0)
                .fill(if is_out {
                    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x28)
                } else {
                    tg_blue().alpha(0.32)
                })
                .center()
                .child(
                    text(init)
                        .font(rune::TextStyle::new(9.5, 700.0))
                        .color(Color::WHITE),
                )
        };
        let mut fwd_el = col()
            .key(format!("fwd-{render_key}"))
            .px(if photo_only || photo_with_caption { 12.0 } else { 0.0 })
            .pt(if photo_only || photo_with_caption { 8.0 } else { 0.0 })
            .pb(if photo_with_caption { 6.0 } else { 2.0 })
            .gap(2.0)
            .child(
                text("Переслано от")
                    .font(rune::TextStyle::new(11.0, 500.0))
                    .color(if is_out {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xB8)
                    } else {
                        fwd_color.alpha(0.88)
                    }),
            )
            .child(
                row()
                    .gap(5.0)
                    .center_y()
                    .child(fwd_avatar)
                    .child(
                        text(fwd_name.clone())
                            .font(rune::TextStyle::new(12.5, 700.0))
                            .color(if clickable {
                                fwd_color
                            } else if is_out {
                                Color::WHITE
                            } else {
                                t.text
                            })
                            .truncate(),
                    ),
            );
        if clickable {
            fwd_el = fwd_el
                .role("button")
                .label(format!("Открыть {fwd_name}"))
                .radius(6.0)
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
                .on_press(move |s: &mut State| {
                    if let Some(cid) = target_chat {
                        s.select_chat(cid);
                        s.profile.open = true;
                        s.request_profile_data(cid);
                    } else if let Some(uid) = target_user {
                        if let Some(cid) = s
                            .sidebar
                            .chats
                            .values()
                            .find(|c| c.user_id == Some(uid))
                            .map(|c| c.id)
                        {
                            s.select_chat(cid);
                            s.profile.open = true;
                            s.request_profile_data(cid);
                        } else if let Some(td) = &s.td {
                            td.create_private_chat(uid);
                            s.profile.open = true;
                        }
                    }
                });
        }
        bubble = bubble.child(fwd_el);
    }

    let ts = format::format_time(msg.date);
    let meta_font = rune::TextStyle::new(11.0, 400.0);
    let build_meta = || {
        let mut meta_row = row().gap(5.0).center_y();
        let meta_color = if photo_only {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xE6)
        } else {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x7A)
        };
        if is_channel_post && msg.view_count > 0 {
            meta_row = meta_row.child(
                text(format!("👁 {}", format_compact_count(msg.view_count)))
                    .font(meta_font)
                    .color(meta_color),
            );
        }
        if is_channel_post {
            let sig = msg.author_signature.trim();
            if !sig.is_empty() {
                meta_row = meta_row.child(
                    text(format!("{sig},"))
                        .font(meta_font)
                        .color(meta_color),
                );
            }
        }
        if msg.edit_date > 0 {
            meta_row = meta_row.child(
                text("изменено").font(meta_font).color(meta_color),
            );
        }
        if !ts.is_empty() {
            meta_row = meta_row.child(text(ts.clone()).font(meta_font).color(meta_color));
        }
        if is_out {
            let sending = msg_id < 0;
            let read = msg_id > 0 && last_read_outbox >= msg_id;
            let check_color = if sending {
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x55)
            } else if read {
                if photo_only {
                    Color::srgb_u8(0x74, 0xD0, 0xFF)
                } else {
                    Color::srgba_u8(0xB8, 0xE6, 0xFF, 0xF5)
                }
            } else if photo_only {
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xE6)
            } else {
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xA8)
            };
            meta_row = meta_row.child(tg_checkmarks(read, check_color));
        }
        meta_row
    };

    if has_photo {
        let max_w = if photo_only { 460.0 } else { 340.0 };
        let max_h = if photo_only { 380.0 } else { 300.0 };
        let (pw, ph, photo_el) = if is_gif
            && let Some(player) = s.media.inline_videos.get(&msg_id)
        {
            let pw = 280.0_f32;
            let ph = 200.0_f32;
            let vid = el()
                .size(pw, ph)
                .video(player, SurfaceFit::Fill)
                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                    s.open_video_for_message(chat_id, msg_id, tx);
                });
            (pw, ph, vid)
        } else if let Some(path) = &msg.photo_path
            && let Some(decoded) = s.media.images.get(path, false)
        {
            let (pw, ph, fit) = s.media.images.adaptive_photo_size(path, max_w, max_h);
            let click_path = path.clone();
            let has_gif_video = msg.video_file_id.is_some();
            let is_hidden_media = (msg.has_spoiler || msg.self_destruct_seconds != 0)
                && !s.chat.revealed_media_spoilers.contains(&msg_id);
            let sd_secs = msg.self_destruct_seconds;
            let img = el()
                .size(pw, ph)
                .pixels_fit(&decoded.pixels, fit)
                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                    if is_hidden_media {
                        s.chat.revealed_media_spoilers.insert(msg_id);
                    } else if is_gif && has_gif_video {
                        s.open_video_for_message(chat_id, msg_id, tx);
                    } else {
                        s.media.lightbox_path = Some(click_path.clone());
                        tx.focus("lightbox-overlay", false);
                    }
                });
            let img = if is_hidden_media {
                let badge = if sd_secs < 0 {
                    "🔥 Одноразовое · Нажмите".to_string()
                } else if sd_secs > 0 {
                    format!("🔥 {sd_secs}с · Нажмите")
                } else {
                    "Спойлер · Нажмите".to_string()
                };
                el().size(pw, ph)
                    .child(img)
                    .child(
                        el().key(format!("media-spoiler-{msg_id}"))
                            .role("button")
                            .label(badge.clone())
                            .absolute(0.0, 0.0)
                            .w_full()
                            .h_full()
                            .backdrop_blur(rune::BackdropBlur::new(28.0).saturate(1.2))
                            .fill(Color::srgba_u8(0x10, 0x13, 0x1B, 0x7A))
                            .center()
                            .on_press(move |s: &mut State| {
                                s.chat.revealed_media_spoilers.insert(msg_id);
                            })
                            .child(
                                el().px(12.0)
                                    .h(30.0)
                                    .radius(15.0)
                                    .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x58))
                                    .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x20))
                                    .center()
                                    .child(
                                        text(badge)
                                            .font(TextStyle::new(11.5, 600.0))
                                            .color(Color::WHITE),
                                    ),
                            ),
                    )
            } else {
                img
            };
            (pw, ph, img)
        } else {
            let placeholder = el()
                .size(260.0, 190.0)
                .fill(Color::srgb_u8(0x28, 0x2B, 0x33))
                .center()
                .child(
                    text("Загрузка фото…")
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                );
            (260.0, 190.0, placeholder)
        };
        if photo_only {
            let mut frame = el()
                .size(pw, ph)
                .radius(12.0)
                .clip_rounded(12.0)
                .child(photo_el);
            if msg.via_bot_user_id != 0 {
                let bot_uid = msg.via_bot_user_id;
                let bot_handle = s
                    .chat
                    .inline_bot_cache
                    .iter()
                    .find(|(_, id)| **id == bot_uid)
                    .map(|(u, _)| u.clone())
                    .or_else(|| s.profile.user_identities.get(&bot_uid).map(|i| i.0.clone()))
                    .or_else(|| s.profile.user_names.get(&bot_uid).cloned())
                    .unwrap_or_else(|| format!("{bot_uid}"));
                let via_label = format!("via @{bot_handle}");
                frame = frame.child(
                    el().key(format!("via-bot-{msg_id}"))
                        .role("button")
                        .label(via_label.clone())
                        .absolute(8.0, 8.0)
                        .px(9.0)
                        .h(22.0)
                        .radius(11.0)
                        .fill(if is_out {
                            Color::srgba_u8(0x2A, 0x72, 0xDB, 0xE6)
                        } else {
                            Color::srgba_u8(0x00, 0x00, 0x00, 0x8A)
                        })
                        .center()
                        .on_press(move |s: &mut State| {
                            s.chat.composer = rune::TextEdit::new(format!("@{bot_handle} "));
                            s.maybe_query_inline_bot();
                        })
                        .child(
                            text(via_label)
                                .font(TextStyle::new(11.0, 600.0))
                                .color(Color::WHITE),
                        ),
                );
            }
            if is_gif {
                frame = frame.child(
                    el().absolute(8.0, 8.0)
                        .px(7.0)
                        .h(20.0)
                        .radius(10.0)
                        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x9E))
                        .center()
                        .child(
                            text("GIF")
                                .font(TextStyle::new(10.5, 700.0))
                                .color(Color::WHITE),
                        ),
                );
            }
            let upload_pct = if msg_id < 0 {
                Some(
                    msg.photo_file_id
                        .and_then(|fid| s.media.upload_progress.get(&fid).copied())
                        .unwrap_or(0.0),
                )
            } else {
                msg.photo_file_id
                    .and_then(|fid| s.media.upload_progress.get(&fid).copied())
            };
            if let Some(pct) = upload_pct {
                let pct_int = (pct * 100.0).round() as u32;
                let lbl = if pct_int > 0 {
                    format!("{pct_int}%")
                } else {
                    "…".into()
                };
                frame = frame.child(
                    el().absolute(0.0, 0.0)
                        .w_full()
                        .h_full()
                        .center()
                        .child(
                            el().size(48.0, 48.0)
                                .radius(24.0)
                                .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0xA8))
                                .border(2.0, tg_blue())
                                .center()
                                .child(
                                    text(lbl)
                                        .font(TextStyle::new(11.5, 600.0))
                                        .color(Color::WHITE),
                                ),
                        ),
                );
            }
            if !ts.is_empty() || is_out {
                frame = frame.child(
                    el().absolute(0.0, 0.0)
                        .w_full()
                        .h_full()
                        .padding(8.0)
                        .justify_end()
                        .items_end()
                        .child(
                            el().px(8.0)
                                .h(20.0)
                                .radius(10.0)
                                .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x8A))
                                .center()
                                .child(build_meta()),
                        ),
                );
            }
            bubble = bubble.child(frame);
        } else {
            bubble = bubble.child(
                el().w_full()
                    .h(ph)
                    .fill(Color::srgba_u8(0x0B, 0x0D, 0x12, 0xD0))
                    .center()
                    .child(photo_el),
            );
        }
    }

    if is_video {
        let mut frame = video_preview_block(s, chat_id, msg);
        if video_only && (!ts.is_empty() || is_out) {
            frame = frame.child(
                el().absolute(0.0, 0.0)
                    .w_full()
                    .h_full()
                    .padding(8.0)
                    .justify_end()
                    .items_end()
                    .child(
                        el().px(7.0)
                            .h(20.0)
                            .radius(10.0)
                            .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x8A))
                            .center()
                            .child(build_meta()),
                    ),
            );
        }
        bubble = bubble.child(frame);
    }

    if is_video_note {
        let expanded = s.media.expanded_video_note == Some(msg_id);
        let size = if expanded { 300.0 } else { 220.0 };
        let inner = if let Some(p) = s.media.inline_videos.get(&msg_id) {
            el().size(size, size).video(p, SurfaceFit::Fill)
        } else if let Some(path) = &msg.photo_path
            && let Some(decoded) = s.media.images.get(path, false)
        {
            el().size(size, size).pixels_fit(&decoded.pixels, SurfaceFit::Fill)
        } else {
            el().size(size, size)
                .fill(Color::srgb_u8(0x16, 0x19, 0x21))
                .center()
                .child(text("Кружок").font(type_::LABEL).color(t.text_secondary))
        };
        let total_s = msg.duration.unwrap_or(0).max(0) as f64;
        let (rem_s, progress) = if let Some(p) = s.media.inline_videos.get(&msg_id) {
            let dur = p.duration().unwrap_or(total_s).max(0.1);
            let cur = p.time().clamp(0.0, dur);
            ((dur - cur).max(0.0).ceil() as i32, (cur / dur) as f32)
        } else {
            (total_s as i32, 0.0)
        };
        let dur_lbl = format!("{:02}:{:02}", rem_s / 60, rem_s % 60);
        let time_lbl = format::format_time(msg.date);
        let vpath_click = msg.video_path.clone();
        let note_el = el()
            .key(format!("video-note-{msg_id}"))
            .size(size, size)
            .radius(size / 2.0)
            .clip_rounded(size / 2.0)
            .motion(motion::REFLOW)
            .role("button")
            .label(if expanded {
                "Свернуть видеосообщение"
            } else {
                "Развернуть видеосообщение со звуком"
            })
            .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                s.toggle_video_note_expand(chat_id, msg_id, vpath_click.clone());
                tx.animated();
            })
            .child(inner);
        let ring_size = size + 6.0;
        let ring_c = ring_size * 0.5;
        let ring_r = size * 0.5 + 1.5;
        let ring_el = {
            let track_d = format!(
                "M {cx} {cy} m -{r} 0 a {r} {r} 0 1 0 {d} 0 a {r} {r} 0 1 0 -{d} 0",
                cx = ring_c,
                cy = ring_c,
                r = ring_r,
                d = ring_r * 2.0,
            );
            let mut sh = Shape::new().stroke_svg(
                &track_d,
                2.0,
                LineCap::Round,
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1E),
            );
            if progress > 0.002 {
                let p = progress.clamp(0.0, 0.999);
                let start_ang = -std::f32::consts::FRAC_PI_2;
                let end_ang = start_ang + p * std::f32::consts::TAU;
                let sx = ring_c + ring_r * start_ang.cos();
                let sy = ring_c + ring_r * start_ang.sin();
                let ex = ring_c + ring_r * end_ang.cos();
                let ey = ring_c + ring_r * end_ang.sin();
                let large = if p > 0.5 { 1 } else { 0 };
                let arc_d = format!(
                    "M {sx:.2} {sy:.2} A {ring_r:.2} {ring_r:.2} 0 {large} 1 {ex:.2} {ey:.2}"
                );
                sh = sh.stroke_svg(&arc_d, 2.5, LineCap::Round, Color::WHITE);
            }
            el().absolute(-3.0, -3.0)
                .size(ring_size, ring_size)
                .motion(motion::REFLOW)
                .a11y_hidden()
                .shape(sh)
        };
        let mut dur_pill = row()
            .absolute(4.0, size - 24.0)
            .px(7.0)
            .h(20.0)
            .gap(5.0)
            .radius(10.0)
            .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x7A))
            .center_y()
            .child(
                text(dur_lbl)
                    .font(TextStyle::new(11.0, 600.0))
                    .color(Color::WHITE),
            );
        if !msg.is_content_opened {
            dur_pill = dur_pill.child(
                el().size(6.0, 6.0)
                    .radius(3.0)
                    .fill(if expanded { tg_blue() } else { Color::WHITE }),
            );
        }
        let mut note_wrap = el()
            .key(format!("video-note-wrap-{msg_id}"))
            .size(size, size)
            .motion(motion::REFLOW);
        if expanded {
            note_wrap = note_wrap.child(ring_el);
        }
        let note_wrap = note_wrap
            .child(note_el)
            .child(dur_pill)
            .child(
                el().absolute(size - 48.0, size - 24.0)
                    .px(7.0)
                    .h(20.0)
                    .radius(10.0)
                    .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x7A))
                    .center()
                    .child(
                        text(time_lbl)
                            .font(TextStyle::new(11.0, 500.0))
                            .color(Color::WHITE),
                    ),
            );
        bubble = bubble.child(note_wrap);
    }

    if is_sticker {
        let sticker_size = 156.0;
        let set_id = msg.sticker_set_id;
        let sticker_el = if msg.sticker_is_tgs
            && let Some(p) = &msg.sticker_path
            && let Some(px) = s.media.emoji_anims.pixels(p)
        {
            let replay_path = p.clone();
            el().key(format!("sticker-tgs-{render_key}"))
                .role("button")
                .label("Открыть набор стикеров")
                .size(sticker_size, sticker_size)
                .press_scale(0.95)
                .motion(motion::SNAPPY)
                .on_press(move |s: &mut State| {
                    s.media.emoji_anims.replay(&replay_path);
                    if let Some(id) = set_id {
                        s.open_sticker_set_modal(id);
                    }
                })
                .pixels_fit(px, SurfaceFit::ScaleDown)
        } else if let Some(p) = &msg.sticker_path
            && let Some(decoded) = s.media.images.get(p, false)
        {
            el().key(format!("sticker-img-{render_key}"))
                .role("button")
                .label("Открыть набор стикеров")
                .size(sticker_size, sticker_size)
                .press_scale(0.95)
                .motion(motion::SNAPPY)
                .on_press(move |s: &mut State| {
                    if let Some(id) = set_id {
                        s.open_sticker_set_modal(id);
                    }
                })
                .pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown)
        } else if let Some(p) = &msg.photo_path
            && let Some(decoded) = s.media.images.get(p, false)
        {
            el().size(sticker_size, sticker_size).pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown)
        } else {
            let em = if msg.text.is_empty() { "🙂" } else { msg.text.as_str() };
            el().size(96.0, 96.0)
                .center()
                .child(text(em.to_string()).font(TextStyle::new(48.0, 400.0)).color(t.text))
        };
        bubble = bubble.child(sticker_el);
    }

    let mut body = if photo_with_caption {
        col().w_full().px(12.0).py(8.0).gap(4.0)
    } else {
        col().gap(4.0)
    };

    if is_channel_post && !media_only && !channel_title.is_empty() {
        body = body.child(
            text(channel_title.clone())
                .font(TextStyle::new(12.5, 600.0))
                .color(tg_blue())
                .truncate(),
        );
    }

    if let Some(rid) = msg.reply_to_message_id {
        let target = list.iter().find(|m| m.id == rid);
        let quote_sender = target
            .map(|m| s.sender_display_name(m))
            .unwrap_or_else(|| "Сообщение".into());
        let quote_text = target
            .map(|m| {
                if !m.text.is_empty() {
                    m.text.clone()
                } else if let Some(fn_) = &m.file_name {
                    fn_.clone()
                } else {
                    match m.media_kind.as_deref() {
                        Some("photo") => "Фото".into(),
                        Some("video") => "Видео".into(),
                        Some("gif") => "GIF".into(),
                        Some("voice") => "Голосовое сообщение".into(),
                        Some("sticker") => "Стикер".into(),
                        Some(other) => other.to_string(),
                        None => "Сообщение".into(),
                    }
                }
            })
            .unwrap_or_else(|| "Перейти к сообщению".into());
        let accent = if is_out {
            Color::srgb_u8(0xA8, 0xE0, 0xFF)
        } else {
            tg_blue()
        };
        let quote_bg = if is_out {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12)
        } else {
            Color::srgba_u8(0x2A, 0xAB, 0xEE, 0x14)
        };
        let quote_hover = if is_out {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1E)
        } else {
            Color::srgba_u8(0x2A, 0xAB, 0xEE, 0x22)
        };
        let quote_thumb = list
            .iter()
            .find(|m| m.id == rid)
            .and_then(|m| m.photo_path.as_ref())
            .and_then(|p| s.media.images.get(p, false));
        let mut quote_row = row()
            .key(format!("reply-quote-{render_key}"))
            .role("button")
            .label(format!("Ответ на сообщение от {quote_sender}"))
            .max_w(220.0)
            .gap(6.0)
            .px(7.0)
            .py(3.5)
            .radius(6.0)
            .fill(quote_bg)
            .hover(quote_hover)
            .press_scale(0.97)
            .motion(motion::SNAPPY)
            .center_y()
            .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                s.jump_to_message(rid, tx);
            })
            .child(el().w(2.5).h(26.0).radius(1.25).fill(accent));
        if let Some(dec) = quote_thumb {
            quote_row = quote_row.child(
                el().size(28.0, 28.0)
                    .radius(5.0)
                    .clip_rounded(5.0)
                    .pixels_fit(&dec.pixels, SurfaceFit::Fill),
            );
        }
        body = body.child(
            quote_row.child(
                col()
                    .gap(0.5)
                    .shrink()
                    .child(
                        text(quote_sender)
                            .font(TextStyle::new(11.5, 600.0))
                            .color(accent)
                            .truncate(),
                    )
                    .child(
                        text(quote_text)
                            .font(TextStyle::new(11.5, 400.0))
                            .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xD2))
                            .truncate(),
                    ),
            ),
        );
    }

    if is_voice {
        let is_active = s
            .media
            .active_voice
            .as_ref()
            .is_some_and(|(cid, mid, _)| *cid == chat_id && *mid == msg_id);
        let is_playing = s
            .media
            .active_voice
            .as_ref()
            .is_some_and(|(cid, mid, p)| *cid == chat_id && *mid == msg_id && p.is_playing());
        let meta_dur = msg.duration.unwrap_or(0).max(0);
        let (cur_secs, play_dur) = if is_active {
            s.media
                .active_voice
                .as_ref()
                .map(|(_, _, p)| {
                    let sr = p.sample_rate().max(1) as f64;
                    let cur = p.frame_position() as f64 / sr;
                    let dur = p.duration().as_secs_f64();
                    (cur, dur)
                })
                .unwrap_or((0.0, 0.0))
        } else {
            (0.0, 0.0)
        };
        let dur_s = if play_dur > 0.1 { play_dur } else { meta_dur as f64 };
        let shown_s = if is_active {
            (cur_secs.floor() as i32).clamp(0, meta_dur.max(dur_s.ceil() as i32))
        } else {
            meta_dur
        };
        let dur_lbl = format!("{:02}:{:02}", shown_s / 60, shown_s % 60);
        let progress = if is_active && dur_s > 0.0 {
            (cur_secs / dur_s).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
        let rate = s.media.voice_rates.get(&msg_id).copied().unwrap_or(1.0);
        let rate_lbl = if (rate - 1.5).abs() < 0.05 {
            "1.5×"
        } else if (rate - 2.0).abs() < 0.05 {
            "2×"
        } else {
            "1×"
        };
        let bar_count = 24usize;
        let mut bars = row().gap(2.0).h(22.0).center_y();
        let base_bar = if is_out {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x55)
        } else {
            tg_blue().alpha(0.55)
        };
        for i in 0..bar_count {
            let amp = if !msg.waveform.is_empty() {
                let idx = (i * msg.waveform.len()) / bar_count;
                (msg.waveform[idx] as f32 / 31.0).clamp(0.18, 1.0)
            } else {
                0.35 + ((i * 7 % 5) as f32) * 0.12
            };
            let h = (amp * 20.0).max(4.0);
            // Continuous fill: each bar blends towards white as the playhead crosses it,
            // so the wave sweeps smoothly instead of jumping bar-by-bar.
            let bar_fill = if is_active {
                (progress * bar_count as f32 - i as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let bar_color = base_bar.mix(Color::WHITE, bar_fill);
            bars = bars.child(el().w(2.5).h(h).radius(1.25).fill(bar_color));
        }
        let play_btn = el()
            .key(format!("voice-play-{msg_id}"))
            .role("button")
            .label(if is_playing { "Пауза" } else { "Воспроизвести голосовое" })
            .size(38.0, 38.0)
            .radius(19.0)
            .fill(if is_out {
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x26)
            } else {
                tg_blue()
            })
            .press_scale(0.92)
            .motion(motion::SNAPPY)
            .center()
            .on_press(move |s: &mut State| s.toggle_voice_note(chat_id, msg_id))
            .child(if is_playing {
                row()
                    .gap(3.0)
                    .center()
                    .child(el().w(2.5).h(12.0).radius(1.25).fill(Color::WHITE))
                    .child(el().w(2.5).h(12.0).radius(1.25).fill(Color::WHITE))
            } else {
                el().size(13.0, 13.0).shape(Shape::new().stroke_svg(
                    "M3.0 1.5 L11.5 6.5 L3.0 11.5 Z",
                    1.6,
                    LineCap::Round,
                    Color::WHITE,
                ))
            });
        let speed_pill = el()
            .key(format!("voice-speed-{msg_id}"))
            .role("button")
            .label("Скорость голосового")
            .px(6.0)
            .h(18.0)
            .radius(9.0)
            .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x26))
            .center()
            .on_press(move |s: &mut State| s.cycle_voice_speed(msg_id))
            .child(
                text(rate_lbl)
                    .font(TextStyle::new(10.0, 600.0))
                    .color(Color::WHITE),
            );
        body = body.child(
            row()
                .key(format!("voice-{render_key}"))
                .gap(10.0)
                .pr(4.0)
                .py(2.0)
                .center_y()
                .child(play_btn)
                .child(
                    col()
                        .gap(4.0)
                        .child(bars)
                        .child({
                            let mut meta_row = row().gap(6.0).center_y().child(
                                text(dur_lbl)
                                    .font(TextStyle::new(11.0, 500.0))
                                    .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xB8)),
                            );
                            if !msg.is_content_opened {
                                meta_row = meta_row.child(
                                    el().size(6.0, 6.0)
                                        .radius(3.0)
                                        .fill(tg_blue()),
                                );
                            }
                            meta_row.child(speed_pill)
                        }),
                ),
        );
    }

    if !is_video && !is_video_note && !is_gif && !is_voice && !is_sticker && let Some(fname) = &msg.file_name {
        let fsize = msg
            .file_size
            .map(format::format_size)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Файл".into());
        let ext = fname
            .rsplit('.')
            .next()
            .filter(|e| e.len() <= 4 && !e.is_empty())
            .unwrap_or("FILE")
            .to_uppercase();
        let doc_fid = msg.photo_file_id;
        let doc_path = msg.photo_path.clone();
        let badge_fill = if is_out {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x26)
        } else {
            tg_blue()
        };
        let transfer = doc_fid.and_then(|fid| s.media.file_transfers.get(&fid).copied());
        let doc_meta = if let Some((_, cur, total)) = transfer {
            if total >= 1024 * 1024 {
                format!(
                    "{:.1} / {:.1} MB",
                    cur as f64 / (1024.0 * 1024.0),
                    total as f64 / (1024.0 * 1024.0)
                )
            } else if total > 0 {
                format!(
                    "{:.0} / {:.0} KB",
                    cur as f64 / 1024.0,
                    total as f64 / 1024.0
                )
            } else {
                format!("{:.1} MB", cur as f64 / (1024.0 * 1024.0))
            }
        } else if fsize.is_empty() {
            ext.clone()
        } else {
            format!("{fsize} · {ext}")
        };
        let doc_icon_el = if let Some((_, cur, total)) = transfer {
            let frac = if total > 0 {
                (cur as f32 / total as f32).clamp(0.04, 0.995)
            } else {
                0.15
            };
            let cx = 22.0_f32;
            let cy = 22.0_f32;
            let r = 18.0_f32;
            let start = -std::f32::consts::FRAC_PI_2;
            let sweep = frac * std::f32::consts::TAU;
            let end = start + sweep;
            let x0 = cx + r * start.cos();
            let y0 = cy + r * start.sin();
            let x1 = cx + r * end.cos();
            let y1 = cy + r * end.sin();
            let large = if sweep > std::f32::consts::PI { 1 } else { 0 };
            let arc_path = format!("M{x0:.2} {y0:.2} A{r:.1} {r:.1} 0 {large} 1 {x1:.2} {y1:.2}");
            let ring = Shape::new()
                .stroke_svg(
                    &arc_path,
                    2.6,
                    LineCap::Round,
                    Color::srgb_u8(0x2A, 0x9D, 0xF4),
                )
                .stroke_svg(
                    "M16.5 16.5 L27.5 27.5",
                    2.0,
                    LineCap::Round,
                    Color::srgb_u8(0x2A, 0x9D, 0xF4),
                )
                .stroke_svg(
                    "M27.5 16.5 L16.5 27.5",
                    2.0,
                    LineCap::Round,
                    Color::srgb_u8(0x2A, 0x9D, 0xF4),
                );
            el().size(44.0, 44.0)
                .radius(22.0)
                .fill(Color::WHITE)
                .shape(ring)
        } else {
            el().size(44.0, 44.0)
                .radius(22.0)
                .fill(badge_fill)
                .center()
                .child(text(ext).font(type_::LABEL).color(Color::WHITE))
        };
        let is_transferring = transfer.is_some();
        body = body.child(
            row()
                .key(format!("doc-{render_key}"))
                .role("button")
                .label(if is_transferring {
                    format!("Отменить загрузку {fname}")
                } else {
                    format!("Открыть файл {fname}")
                })
                .gap(12.0)
                .center_y()
                .pr(6.0)
                .py(2.0)
                .radius(10.0)
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                .press_scale(0.98)
                .motion(motion::SNAPPY)
                .on_press(move |s: &mut State| {
                    if is_transferring
                        && let Some(fid) = doc_fid
                    {
                        s.cancel_file_transfer(fid);
                    } else {
                        s.open_document(doc_fid, doc_path.clone());
                    }
                })
                .child(doc_icon_el)
                .child(
                    col()
                        .shrink()
                        .gap(2.0)
                        .child(
                            text(fname.clone())
                                .font(type_::LABEL)
                                .color(Color::WHITE)
                                .truncate(),
                        )
                        .child(text(doc_meta).font(type_::LABEL).color(if is_out {
                            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xB8)
                        } else {
                            t.text_secondary
                        })),
                ),
        );
    }

    let inline_meta = !photo_only
        && !has_photo
        && !is_video
        && !is_video_note
        && !is_voice
        && !is_sticker
        && !is_doc
        && !single_emoji
        && !emoji_only_animated
        && !msg.text.is_empty()
        && !msg.text.contains('\n')
        && msg.text.chars().count() <= 46
        && (!ts.is_empty() || is_out);

    let is_code_block = !msg.text.is_empty()
        && msg.entities.len() == 1
        && matches!(
            msg.entities[0].kind,
            crate::tdlib::EntityKind::Pre | crate::tdlib::EntityKind::Code
        )
        && msg.entities[0].offset == 0;
    let is_pure_spoiler = !msg.text.is_empty()
        && msg.entities.len() == 1
        && matches!(msg.entities[0].kind, crate::tdlib::EntityKind::Spoiler)
        && msg.entities[0].offset == 0
        && !s.chat.revealed_spoilers.contains(&(msg_id, 0));

    let msg_text_el = |fg: Color| {
        if is_code_block {
            let lang = crate::markdown::detect_code_language(&msg.text);
            let mut hl_spans = Vec::new();
            let mut base_mono = rune::Span::new(0, msg.text.len());
            base_mono.mono = true;
            hl_spans.push(base_mono);
            hl_spans.extend(crate::markdown::highlight_code_spans(&msg.text, lang));
            let copy_code = msg.text.clone();
            let bar_color = Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xCC);
            let code_bg = if is_out {
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14)
            } else {
                Color::srgba_u8(0x2A, 0xAB, 0xEE, 0x12)
            };
            let r = rune::rich(msg.text.clone(), hl_spans)
                .font(TextStyle::new(12.5, 400.0))
                .color(Color::WHITE);
            row()
                .key(format!("code-card-{render_key}"))
                .gap(8.0)
                .px(10.0)
                .py(7.0)
                .radius(8.0)
                .fill(code_bg)
                .child(el().w(2.5).h_full().min_h(34.0).radius(1.25).fill(bar_color))
                .child(
                    col()
                        .gap(4.0)
                        .grow(1.0)
                        .shrink()
                        .child(
                            row()
                                .w_full()
                                .justify_between()
                                .center_y()
                                .gap(16.0)
                                .child(
                                    text(lang)
                                        .font(TextStyle::new(11.5, 600.0))
                                        .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xE6)),
                                )
                                .child(
                                    el().key(format!("code-copy-{render_key}"))
                                        .role("button")
                                        .label("Копировать код")
                                        .px(4.0)
                                        .py(1.0)
                                        .radius(4.0)
                                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x18))
                                        .on_press(move |_s: &mut State, tx: &mut rune::Tx| {
                                            tx.copy(&copy_code);
                                        })
                                        .child(
                                            text("</>")
                                                .font(TextStyle::new(11.0, 600.0))
                                                .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xD2)),
                                        ),
                                ),
                        )
                        .child(r),
                )
        } else if is_pure_spoiler {
            let pw = (msg.text.chars().count() as f32 * 6.5).clamp(46.0, 220.0);
            let ph = 18.0f32;
            let frame = s.chat.spoiler_frame;
            let mut shape = Shape::new();
            let count = ((pw / 2.2) as usize).clamp(22, 95);
            for i in 0..count {
                let seed = (i as u32).wrapping_mul(2654435761) ^ (msg_id as u32);
                let x = ((seed & 0xFFFF) as f32 / 65535.0) * (pw - 2.0) + 1.0;
                let y = (((seed >> 16) & 0xFFFF) as f32 / 65535.0) * (ph - 2.0) + 1.0;
                let wave = ((i + frame as usize * 3) % 5) as f32;
                let alpha = (0.28 + (wave / 4.0) * 0.72).clamp(0.25, 1.0);
                let rad = if i % 4 == 0 { 1.45 } else { 0.95 };
                let dot_c = Color::srgba_u8(0xFF, 0xFF, 0xFF, (alpha * 255.0) as u8);
                shape = shape.stroke_svg(
                    &format!("M{x:.1} {y:.1} L{:.1} {y:.1}", x + 0.1),
                    rad * 2.0,
                    LineCap::Round,
                    dot_c,
                );
            }
            el().key(format!("spoiler-dots-{render_key}"))
                .role("button")
                .label("Показать спойлер")
                .size(pw, ph)
                .on_press(move |s: &mut State| {
                    s.chat.revealed_spoilers.insert((msg_id, 0));
                })
                .shape(shape)
        } else if !msg.entities.is_empty() {
            let lp_has_iv = msg
                .link_preview
                .as_ref()
                .is_some_and(|lp| lp.instant_view_version > 0);
            let has_quote = msg.entities.iter().any(|e| {
                matches!(
                    e.kind,
                    crate::tdlib::EntityKind::BlockQuote
                        | crate::tdlib::EntityKind::ExpandableBlockQuote
                )
            });
            let build_rich = |slice_text: &str, slice_entities: &[crate::tdlib::TextEntity]| {
                let (display_text, spans, links) = crate::markdown::entities_to_rich(
                    msg_id,
                    slice_text,
                    slice_entities,
                    tg_blue(),
                    fg,
                    &s.chat.revealed_spoilers,
                    s.chat.spoiler_frame,
                );
                let mut r = rune::rich(display_text.clone(), spans)
                    .font(TextStyle::new(13.5, 400.0))
                    .color(fg);
                r = attach_custom_emoji_images(
                    s,
                    r,
                    slice_text,
                    slice_entities,
                    display_text.len(),
                );
                if !links.is_empty() {
                    for lk in links {
                        r = r.link(lk);
                    }
                    r = r.on_link(move |s: &mut State, id: &str, tx: &mut rune::Tx| {
                        if let Some(url) = id.strip_prefix("url:") {
                            if (lp_has_iv
                                || url.contains("telegra.ph/")
                                || url.contains("graph.org/"))
                                && let Some(td) = &s.td
                            {
                                td.get_web_page_instant_view(url);
                                s.toast("Загрузка Instant View…".into());
                            } else if crate::state::is_message_link(url) {
                                s.open_message_link(url);
                            } else {
                                let _ = tx.open_url(url);
                            }
                        } else if let Some(clean) = id.strip_prefix("mention:") {
                            s.open_profile_by_username(clean);
                        } else if let Some(uid) = id
                            .strip_prefix("user:")
                            .and_then(|v| v.parse::<i64>().ok())
                        {
                            s.open_profile_by_user_id(uid);
                        } else if let Some(tag) = id.strip_prefix("hashtag:") {
                            s.chat.chat_search_open = true;
                            s.chat.chat_search_input = rune::TextEdit::new(tag);
                            s.run_chat_search();
                            s.step_chat_search(0, tx);
                        } else if let Some(rest) = id.strip_prefix("spoiler:")
                            && let Some((mid, off)) = rest.split_once(':')
                            && let (Ok(mid), Ok(off)) = (mid.parse::<i64>(), off.parse::<usize>())
                        {
                            s.chat.revealed_spoilers.insert((mid, off));
                        }
                    });
                }
                r
            };
            if !has_quote {
                build_rich(&msg.text, &msg.entities)
            } else {
                let mut quotes: Vec<(usize, usize, bool)> = msg
                    .entities
                    .iter()
                    .filter(|e| {
                        matches!(
                            e.kind,
                            crate::tdlib::EntityKind::BlockQuote
                                | crate::tdlib::EntityKind::ExpandableBlockQuote
                        )
                    })
                    .map(|e| {
                        (
                            e.offset,
                            e.offset + e.length,
                            matches!(e.kind, crate::tdlib::EntityKind::ExpandableBlockQuote),
                        )
                    })
                    .collect();
                quotes.sort_by_key(|r| r.0);
                let total_u16 = msg.text.encode_utf16().count();
                let mut parts: Vec<(usize, usize, bool, bool)> = Vec::new();
                let mut cur = 0usize;
                for (qs, qe, is_exp) in quotes {
                    let qs = qs.min(total_u16);
                    let qe = qe.min(total_u16);
                    if qs > cur {
                        parts.push((cur, qs, false, false));
                    }
                    if qe > qs {
                        parts.push((qs, qe, true, is_exp));
                    }
                    cur = cur.max(qe);
                }
                if cur < total_u16 {
                    parts.push((cur, total_u16, false, false));
                }
                let mut out_col = col().w_full().gap(4.0);
                for (ps, pe, is_q, is_expandable) in parts {
                    let b_start = crate::markdown::utf16_to_utf8_offset(&msg.text, ps);
                    let b_end = crate::markdown::utf16_to_utf8_offset(&msg.text, pe);
                    if b_end <= b_start {
                        continue;
                    }
                    let raw_slice = &msg.text[b_start..b_end];
                    let trimmed = raw_slice.trim_matches('\n');
                    if trimmed.is_empty() {
                        continue;
                    }
                    let leading_u16 =
                        raw_slice[..raw_slice.len() - raw_slice.trim_start_matches('\n').len()]
                            .encode_utf16()
                            .count();
                    let adj_start = ps + leading_u16;
                    let adj_end = adj_start + trimmed.encode_utf16().count();
                    let sub_entities: Vec<crate::tdlib::TextEntity> = msg
                        .entities
                        .iter()
                        .filter(|e| {
                            !matches!(
                                e.kind,
                                crate::tdlib::EntityKind::BlockQuote
                                    | crate::tdlib::EntityKind::ExpandableBlockQuote
                            ) && e.offset >= adj_start
                                && e.offset + e.length <= adj_end
                        })
                        .map(|e| crate::tdlib::TextEntity {
                            offset: e.offset - adj_start,
                            length: e.length,
                            kind: e.kind.clone(),
                        })
                        .collect();
                    let is_expanded = !is_expandable
                        || s.chat.expanded_quotes.contains(&(msg_id, adj_start));
                    let can_collapse = is_expandable && trimmed.chars().count() > 140;
                    let rich_el = if can_collapse && !is_expanded {
                        let preview: String = trimmed.chars().take(140).collect();
                        text(format!("{preview}…"))
                            .font(type_::BODY)
                            .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xEB))
                            .wrap()
                    } else {
                        build_rich(trimmed, &sub_entities)
                    };
                    if is_q {
                        let mut quote_card = el()
                            .w_full()
                            .radius(8.0)
                            .clip_rounded(8.0)
                            .fill(Color::srgba_u8(0x2A, 0x9D, 0xF4, 0x16))
                            .child(
                                row()
                                    .w_full()
                                    .gap(8.0)
                                    .pr(10.0)
                                    .items_stretch()
                                    .child(el().w(3.0).min_h(24.0).fill(tg_blue()))
                                    .child(
                                        el().grow(1.0)
                                            .shrink()
                                            .min_w(0.0)
                                            .py(6.0)
                                            .child(rich_el),
                                    )
                                    .child(
                                        text(if can_collapse {
                                            if is_expanded { "⌃" } else { "⌄" }
                                        } else {
                                            "”"
                                        })
                                        .font(TextStyle::new(
                                            if can_collapse { 15.0 } else { 18.0 },
                                            700.0,
                                        ))
                                        .color(tg_blue().alpha(0.8))
                                        .pt(2.0),
                                    ),
                            );
                        if can_collapse {
                            quote_card = quote_card
                                .key(format!("exp-q-{render_key}-{adj_start}"))
                                .role("button")
                                .label(if is_expanded {
                                    "Свернуть цитату"
                                } else {
                                    "Развернуть цитату"
                                })
                                .hover(Color::srgba_u8(0x2A, 0x9D, 0xF4, 0x22))
                                .on_press(move |s: &mut State| {
                                    let k = (msg_id, adj_start);
                                    if !s.chat.expanded_quotes.remove(&k) {
                                        s.chat.expanded_quotes.insert(k);
                                    }
                                });
                        }
                        out_col = out_col.child(quote_card);
                    } else {
                        out_col = out_col.child(rich_el);
                    }
                }
                out_col
            }
        } else {
            text(msg.text.clone())
                .font(TextStyle::new(13.5, 400.0))
                .color(fg)
                .wrap()
        }
    };

    if let Some(px) = animated_emoji_px {
        let replay_path = s
            .media
            .animated_emoji_paths
            .get(msg.text.trim())
            .cloned();
        let mut anim_el = el()
            .key(format!("anim-em-{render_key}"))
            .role("button")
            .label("Повторить анимацию эмодзи")
            .size(128.0, 128.0)
            .press_scale(0.94)
            .motion(motion::SNAPPY)
            .pixels_fit(px, SurfaceFit::ScaleDown);
        if let Some(p) = replay_path {
            anim_el = anim_el.on_press(move |s: &mut State| {
                s.media.emoji_anims.replay(&p);
            });
        }
        body = body.child(anim_el);
    } else if single_emoji {
        body = body.child(
            text(msg.text.clone())
                .font(TextStyle::new(72.0, 400.0))
                .color(t.text),
        );
    } else if inline_meta {
        body = body.child(
            row()
                .gap(8.0)
                .items_end()
                .child(msg_text_el(t.text))
                .child(build_meta()),
        );
    } else if !msg.text.is_empty() && !is_sticker {
        body = body.child(msg_text_el(t.text));
    } else if !has_photo && !is_video && !is_video_note && !is_gif && !is_voice && !is_sticker && msg.file_name.is_none() {
        let fallback = msg
            .media_kind
            .clone()
            .unwrap_or_else(|| "Сообщение".into());
        body = body.child(
            text(fallback)
                .font(TextStyle::new(13.5, 400.0))
                .color(t.text),
        );
    }

    if let Some(lp) = &msg.link_preview {
        let accent = if is_out {
            Color::srgb_u8(0xA8, 0xE0, 0xFF)
        } else {
            tg_blue()
        };
        let lp_bg = if is_out {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12)
        } else {
            Color::srgba_u8(0x2A, 0xAB, 0xEE, 0x10)
        };
        let mut lp_col = col().gap(3.0).grow(1.0).shrink();
        if !lp.site_name.is_empty() {
            lp_col = lp_col.child(
                text(lp.site_name.clone())
                    .font(TextStyle::new(11.5, 600.0))
                    .color(accent)
                    .truncate(),
            );
        }
        if !lp.title.is_empty() {
            lp_col = lp_col.child(
                text(lp.title.clone())
                    .font(TextStyle::new(12.5, 600.0))
                    .color(t.text)
                    .truncate(),
            );
        }
        if !lp.description.is_empty() {
            lp_col = lp_col.child(
                text(lp.description.clone())
                    .font(TextStyle::new(12.0, 400.0))
                    .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xCC))
                    .wrap(),
            );
        }
        if let Some(p) = &lp.photo_path
            && let Some(decoded) = s.media.images.get(p, false)
        {
            let (lw, lh, _) = s.media.images.adaptive_photo_size(p, 380.0, 210.0);
            lp_col = lp_col.child(
                el().mt(3.0)
                    .size(lw, lh)
                    .radius(8.0)
                    .clip_rounded(8.0)
                    .pixels_fit(&decoded.pixels, SurfaceFit::Fill),
            );
        }
        if lp.is_upgraded_gift {
            lp_col = lp_col.child(
                el().mt(4.0)
                    .w_full()
                    .h(30.0)
                    .radius(7.0)
                    .fill(Color::srgba_u8(0x9C, 0x6A, 0xDE, 0x35))
                    .border(1.0, Color::srgba_u8(0xC7, 0xA4, 0xFF, 0x65))
                    .center()
                    .child(
                        text("ПОКАЗАТЬ ПОДАРОК")
                            .font(TextStyle::new(11.0, 700.0))
                            .color(Color::srgb_u8(0xE8, 0xD8, 0xFF)),
                    ),
            );
        }
        let open_url = lp.url.clone();
        let has_iv = lp.instant_view_version > 0
            || open_url.contains("telegra.ph/")
            || open_url.contains("graph.org/");
        body = body.child(
            row()
                .key(format!("link-preview-{render_key}"))
                .role("button")
                .label(format!("Открыть {}", lp.site_name))
                .max_w(400.0)
                .mt(2.0)
                .gap(8.0)
                .px(8.0)
                .py(6.0)
                .radius(8.0)
                .fill(if lp.is_upgraded_gift {
                    Color::srgba_u8(0x52, 0x2F, 0x7A, 0x55)
                } else {
                    lp_bg
                })
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1A))
                .motion(motion::SNAPPY)
                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                    if has_iv && let Some(td) = &s.td {
                        td.get_web_page_instant_view(&open_url);
                        s.toast("Загрузка Instant View…".into());
                    } else if crate::state::is_message_link(&open_url) {
                        s.open_message_link(&open_url);
                    } else {
                        let _ = tx.open_url(&open_url);
                    }
                })
                .child(
                    el().w(2.5)
                        .h_full()
                        .min_h(32.0)
                        .radius(1.25)
                        .fill(if lp.is_upgraded_gift {
                            Color::srgb_u8(0xC7, 0xA4, 0xFF)
                        } else {
                            accent
                        }),
                )
                .child(lp_col),
        );
    }

    if !msg.rich_tables.is_empty() {
        for (ti, table_rows) in msg.rich_tables.iter().enumerate() {
            let mut tbl = col()
                .key(format!("rtbl-{render_key}-{ti}"))
                .w_full()
                .mt(4.0)
                .radius(8.0)
                .clip_rounded(8.0)
                .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16));
            for (ri, rcells) in table_rows.iter().enumerate() {
                let mut trow = row()
                    .w_full()
                    .fill(if ri % 2 == 0 {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07)
                    } else {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x02)
                    });
                if ri > 0 {
                    trow = trow.border_sides(
                        [1.0, 0.0, 0.0, 0.0],
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E),
                    );
                }
                for (ci, cell) in rcells.iter().enumerate() {
                    let is_key = ci == 0 && rcells.len() >= 2;
                    let is_linkish = !is_key
                        && (cell.starts_with('@')
                            || cell.starts_with("http")
                            || cell.contains(".ton")
                            || cell.starts_with("UQ")
                            || cell.starts_with("EQ"));
                    let mut cbox = el()
                        .grow(if is_key { 0.85 } else { 1.15 })
                        .shrink()
                        .min_w(0.0)
                        .px(9.0)
                        .py(6.0);
                    if ci > 0 {
                        cbox = cbox.border_sides(
                            [0.0, 0.0, 0.0, 1.0],
                            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E),
                        );
                    }
                    cbox = cbox.child(
                        text(cell.clone())
                            .font(TextStyle::new(
                                12.0,
                                if is_key { 500.0 } else { 400.0 },
                            ))
                            .color(if is_linkish {
                                tg_blue()
                            } else if is_key {
                                t.text_secondary
                            } else {
                                Color::WHITE
                            })
                            .wrap(),
                    );
                    trow = trow.child(cbox);
                }
                tbl = tbl.child(trow);
            }
            body = body.child(tbl);
        }
    }

    if !media_only && !inline_meta && (!ts.is_empty() || is_out) {
        body = body.child(row().w_full().justify_end().child(build_meta()));
    }
    if is_channel_post {
        let comment_lbl = if msg.reply_count > 0 {
            format_comments_count(msg.reply_count)
        } else {
            "Прокомментировать".into()
        };
        let avatar_stack = if !msg.recent_replier_ids.is_empty() {
            let count = msg.recent_replier_ids.len().min(3);
            let av_size = 18.0_f32;
            let step = 12.0_f32;
            let total_w = av_size + step * (count.saturating_sub(1) as f32);
            let mut st = el().size(total_w, av_size);
            for (idx, &rid) in msg.recent_replier_ids.iter().take(3).enumerate().rev() {
                let x = (idx as f32) * step;
                let photo = s
                    .sidebar
                    .chats
                    .get(&rid)
                    .and_then(|c| c.photo_path.as_ref())
                    .and_then(|p| s.media.images.get(p, true));
                let palette = [
                    Color::srgb_u8(0xE1, 0x70, 0x76),
                    Color::srgb_u8(0xEE, 0xA5, 0x62),
                    Color::srgb_u8(0x7B, 0xC8, 0x62),
                    Color::srgb_u8(0x65, 0xAA, 0xDD),
                    Color::srgb_u8(0xA6, 0x95, 0xE7),
                    Color::srgb_u8(0xEE, 0x7A, 0xAE),
                ];
                let tint = palette[(rid.unsigned_abs() as usize) % palette.len()];
                let av = if let Some(dec) = photo {
                    el().size(av_size - 2.0, av_size - 2.0)
                        .radius((av_size - 2.0) / 2.0)
                        .clip_rounded((av_size - 2.0) / 2.0)
                        .pixels_fit(&dec.pixels, SurfaceFit::ScaleDown)
                } else {
                    let initial = s
                        .sidebar
                        .chats
                        .get(&rid)
                        .and_then(|c| c.title.chars().next())
                        .or_else(|| {
                            s.profile
                                .user_names
                                .get(&rid)
                                .and_then(|n| n.chars().next())
                        })
                        .unwrap_or('•')
                        .to_uppercase()
                        .to_string();
                    el().size(av_size - 2.0, av_size - 2.0)
                        .radius((av_size - 2.0) / 2.0)
                        .fill(tint)
                        .center()
                        .child(
                            text(initial)
                                .font(TextStyle::new(8.5, 700.0))
                                .color(Color::WHITE),
                        )
                };
                st = st.child(
                    el().absolute(x, 0.0)
                        .size(av_size, av_size)
                        .radius(av_size / 2.0)
                        .fill(bubble_fill)
                        .center()
                        .child(av),
                );
            }
            st
        } else {
            text("💬").font(TextStyle::new(12.0, 400.0)).color(tg_blue())
        };
        let comment_bar = row()
            .key(format!("ch-comment-{render_key}"))
            .role("button")
            .label("Прокомментировать публикацию")
            .w_full()
            .h(32.0)
            .px(4.0)
            .pt(4.0)
            .gap(6.0)
            .center_y()
            .justify_between()
            .border_sides([1.0, 0.0, 0.0, 0.0], Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06))
            .on_press(move |s: &mut State| s.open_channel_comments(chat_id, msg_id))
            .child(
                row()
                    .gap(6.0)
                    .center_y()
                    .child(avatar_stack)
                    .child(
                        text(comment_lbl)
                            .font(TextStyle::new(12.5, 500.0))
                            .color(tg_blue()),
                    ),
            )
            .child(text("›").font(TextStyle::new(15.0, 500.0)).color(tg_blue().alpha(0.7)));
        body = body.child(comment_bar);
    }
    if !media_only {
        bubble = bubble.child(body);
    }

    // OpenCode-style single-spring arrival (`arrives_whole()` + `tx.launch_rising`).
    let mut block = col()
        .key(format!("msg-block-{render_key}"))
        .gap(4.0)
        .arrives_whole();
    if !is_out {
        block = block
            .transition(Transition::opacity())
            .motion(motion::SNAPPY);
    }
    block = block.child(if is_channel_post {
        row()
            .gap(6.0)
            .items_end()
            .child(bubble)
            .child(
                el().key(format!("ch-fwd-{render_key}"))
                    .role("button")
                    .label("Переслать пост")
                    .size(28.0, 28.0)
                    .radius(14.0)
                    .fill(Color::srgba_u8(0x16, 0x18, 0x20, 0xB8))
                    .hover(Color::srgba_u8(0x2A, 0xAB, 0xEE, 0x35))
                    .press_scale(0.9)
                    .motion(motion::SNAPPY)
                    .center()
                    .on_press(move |s: &mut State| {
                        s.chat.forward_draft = Some((chat_id, vec![msg_id]));
                    })
                    .child(
                        el().size(13.0, 13.0).shape(Shape::new().stroke_svg(
                            "M3.0 9.5 Q4.0 4.5 10.5 4.5 L8.0 2.0 M10.5 4.5 L8.0 7.0",
                            1.5,
                            LineCap::Round,
                            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xCC),
                        )),
                    ),
            )
    } else {
        bubble
    });

    if !msg.reply_markup.is_empty() {
        use crate::tdlib::{InlineButtonAction, InlineButtonStyle};
        let mut kb_col = col()
            .key(format!("ikb-{render_key}"))
            .max_w(460.0)
            .w_full()
            .gap(4.0);
        for (ri, rbtns) in msg.reply_markup.iter().enumerate() {
            let mut kb_row = row().w_full().gap(4.0);
            for (bi, btn) in rbtns.iter().enumerate() {
                let (bg, border, fg) = match btn.style {
                    InlineButtonStyle::Primary => (
                        Color::srgba_u8(0x2F, 0x80, 0xD8, 0xF0),
                        Color::srgba_u8(0x6C, 0xB2, 0xFF, 0x60),
                        Color::WHITE,
                    ),
                    InlineButtonStyle::Success => (
                        Color::srgba_u8(0x3A, 0x8A, 0x3E, 0xF0),
                        Color::srgba_u8(0x70, 0xD0, 0x74, 0x55),
                        Color::WHITE,
                    ),
                    InlineButtonStyle::Danger => (
                        Color::srgba_u8(0x9E, 0x34, 0x36, 0xF0),
                        Color::srgba_u8(0xE0, 0x6C, 0x6E, 0x55),
                        Color::WHITE,
                    ),
                    InlineButtonStyle::Link => (
                        Color::srgba_u8(0x1E, 0x3A, 0x56, 0xE6),
                        Color::srgba_u8(0x2A, 0xAB, 0xEE, 0x50),
                        Color::srgb_u8(0x74, 0xD0, 0xFF),
                    ),
                    InlineButtonStyle::Default => (
                        Color::srgba_u8(0x1E, 0x24, 0x2E, 0xDC),
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16),
                        Color::WHITE,
                    ),
                };
                let is_ext = matches!(
                    btn.action,
                    InlineButtonAction::Url(_) | InlineButtonAction::WebApp(_)
                );
                let action = btn.action.clone();
                let btn_label = btn.text.clone();
                let mut inner = row().w_full().h_full().center().px(8.0).gap(4.0).child(
                    text(btn.text.clone())
                        .font(TextStyle::new(12.5, 500.0))
                        .color(fg)
                        .truncate(),
                );
                if is_ext {
                    inner = inner.child(
                        el().absolute(0.0, 0.0)
                            .w_full()
                            .h_full()
                            .px(6.0)
                            .py(3.0)
                            .justify_end()
                            .items_start()
                            .child(
                                text("↗")
                                    .font(TextStyle::new(10.0, 600.0))
                                    .color(fg.alpha(0.75)),
                            ),
                    );
                }
                kb_row = kb_row.child(
                    el().key(format!("ikb-{render_key}-{ri}-{bi}"))
                        .role("button")
                        .label(btn_label)
                        .grow(1.0)
                        .shrink()
                        .min_w(0.0)
                        .h(34.0)
                        .radius(9.0)
                        .continuous_corners()
                        .fill(bg)
                        .border(1.0, border)
                        .hover(bg.alpha(0.92))
                        .press_scale(0.97)
                        .motion(motion::SNAPPY)
                        .on_press(move |s: &mut State, tx: &mut rune::Tx| match &action {
                            InlineButtonAction::Url(u) => {
                                if crate::state::is_message_link(u) {
                                s.open_message_link(u);
                            } else {
                                let _ = tx.open_url(u);
                            }
                            }
                            InlineButtonAction::WebApp(u) => {
                                crate::miniapp::open(u);
                            }
                            InlineButtonAction::Callback(data) => {
                                if let Some(td) = &s.td {
                                    td.get_callback_query_answer(chat_id, msg_id, data);
                                }
                            }
                            InlineButtonAction::CopyText(txt) => {
                                tx.copy(txt);
                                s.toast("Скопировано".into());
                            }
                            InlineButtonAction::None => {}
                        })
                        .child(inner),
                );
            }
            kb_col = kb_col.child(kb_row);
        }
        block = block.child(kb_col);
    }

    if !msg.reactions.is_empty() {
        let mut rrow = row()
            .key(format!("reactions-{render_key}"))
            .max_w(460.0)
            .gap(4.0)
            .flex_wrap();
        if is_out {
            rrow = rrow.justify_end();
        }
        for r in &msg.reactions {
            let emoji = r.emoji.clone();
            let chosen = r.is_chosen;
            let is_paid = r.is_paid;
            let is_ce = r.custom_emoji_id.is_some();
            let pill_fill = if is_paid {
                Color::srgba_u8(0x5A, 0x42, 0x10, 0xE6)
            } else if chosen {
                tg_blue().alpha(0.32)
            } else {
                Color::srgba_u8(0x1E, 0x20, 0x28, 0xE6)
            };
            let pill_border = if is_paid {
                Color::srgba_u8(0xFF, 0xC8, 0x3D, 0x85)
            } else if chosen {
                tg_blue().alpha(0.75)
            } else {
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14)
            };
            let count_color = if is_paid {
                Color::srgb_u8(0xFF, 0xD2, 0x57)
            } else if chosen {
                Color::WHITE
            } else {
                t.text_secondary
            };
            let ce_px = r.custom_emoji_id.and_then(|ce_id| {
                s.media.custom_emoji_paths.get(&ce_id).and_then(|p| {
                    s.media
                        .emoji_anims
                        .pixels(p)
                        .or_else(|| s.media.images.get(p, false).map(|d| &d.pixels))
                })
            });
            let icon_el = if is_paid {
                text("★")
                    .font(TextStyle::new(13.0, 700.0))
                    .color(Color::srgb_u8(0xFF, 0xC8, 0x3D))
            } else if let Some(px) = ce_px {
                el().size(18.0, 18.0).pixels_fit(px, SurfaceFit::ScaleDown)
            } else if let Some(px) = s
                .media
                .animated_emoji_paths
                .get(r.emoji.as_str())
                .and_then(|p| s.media.emoji_anims.pixels(p))
            {
                el().size(18.0, 18.0).pixels_fit(px, SurfaceFit::ScaleDown)
            } else if let Some(px) = s.media.emoji_atlas.get(&r.emoji) {
                el().size(17.0, 17.0).pixels_fit(&px, SurfaceFit::ScaleDown)
            } else if is_ce {
                text("✦")
                    .font(TextStyle::new(13.0, 600.0))
                    .color(tg_blue())
            } else {
                text(crate::emoji_atlas::normalize_vs16(&r.emoji))
                    .font(type_::LABEL)
                    .color(Color::WHITE)
            };
            rrow = rrow.child(
                el().key(format!("rx-{render_key}-{}", r.emoji))
                    .role("button")
                    .label(if is_paid {
                        "Платная реакция".into()
                    } else {
                        format!("Реакция {}", r.emoji)
                    })
                    .h(24.0)
                    .px(8.0)
                    .gap(4.0)
                    .radius(12.0)
                    .fill(pill_fill)
                    .border(1.0, pill_border)
                    .press_scale(0.9)
                    .motion(motion::SNAPPY)
                    .center()
                    .child(icon_el)
                    .child(
                        text(format_compact_count(r.count))
                            .font(type_::LABEL)
                            .color(count_color),
                    )
                    .on_press(move |s: &mut State| {
                        if !is_paid && !is_ce {
                            s.toggle_reaction(chat_id, msg_id, &emoji);
                        }
                    }),
            );
        }
        block = block.child(if is_out {
            row().w_full().justify_end().child(rrow)
        } else {
            row().w_full().child(rrow)
        });
    }

    if is_out {
        row()
            .key(format!("msg-row-{render_key}"))
            .w_full()
            .justify_end()
            .child(block)
    } else {
        row()
            .key(format!("msg-row-{render_key}"))
            .w_full()
            .child(block)
    }
}

fn video_preview_block(s: &State, chat_id: i64, msg: &ChatMessage) -> El {
    let msg_id = msg.id;
    let dur = msg
        .duration
        .filter(|d| *d > 0)
        .map(|d| format!("{:02}:{:02}", d / 60, d % 60));
    let size_lbl = msg
        .file_size
        .map(format::format_size)
        .filter(|s| !s.is_empty());
    let meta_lbl = match (dur, size_lbl) {
        (Some(d), Some(sz)) => format!("{d} · {sz}"),
        (Some(d), None) => d,
        (None, Some(sz)) => sz,
        (None, None) => "Видео".into(),
    };
    let (pw, ph, inner) = if let Some(p) = s.media.inline_videos.get(&msg_id) {
        let (pw, ph) = if let Some(path) = &msg.photo_path {
            let (w, h, _) = s.media.images.adaptive_photo_size(path, 420.0, 290.0);
            (w, h)
        } else {
            (320.0, 190.0)
        };
        (pw, ph, el().size(pw, ph).video(p, SurfaceFit::Fill))
    } else if let Some(path) = &msg.photo_path
        && let Some(decoded) = s.media.images.get(path, false)
    {
        let (pw, ph, fit) = s.media.images.adaptive_photo_size(path, 420.0, 290.0);
        (
            pw,
            ph,
            el().size(pw, ph).pixels_fit(&decoded.pixels, fit),
        )
    } else {
        (
            320.0,
            190.0,
            el().size(320.0, 190.0).fill(Color::srgb_u8(0x16, 0x19, 0x21)),
        )
    };
    let playing_here = s.video_overlay.as_ref().is_some_and(|v| {
        v.chat_id == chat_id
            && v.message_id == msg_id
            && v.player.as_ref().is_some_and(|p| p.is_playing())
    });
    let meta_lbl = if playing_here {
        format!("Играет · {meta_lbl}")
    } else {
        meta_lbl
    };
    let pill_lbl = if let Some(p) = s.media.inline_videos.get(&msg_id) {
        let total_s = msg.duration.unwrap_or(0).max(0) as f64;
        let dur = p.duration().unwrap_or(total_s);
        let rem = (dur - p.time()).max(0.0).ceil() as i32;
        format!("{:02}:{:02}", rem / 60, rem % 60)
    } else {
        msg.duration
            .filter(|d| *d > 0)
            .map(|d| format!("{:02}:{:02}", d / 60, d % 60))
            .unwrap_or_else(|| "Видео".into())
    };
    el()
        .key(format!("video-preview-{msg_id}"))
        .size(pw, ph)
        .radius(14.0)
        .clip_rounded(14.0)
        .fill(Color::srgb_u8(0x14, 0x17, 0x1E))
        .role("button")
        .label(format!("Смотреть видео {meta_lbl}"))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
        .motion(motion::SNAPPY)
        .on_press(move |s: &mut State, tx: &mut rune::Tx| {
            s.open_video_for_message(chat_id, msg_id, tx);
        })
        .child(inner)
        .child(
            el()
                .absolute(8.0, 8.0)
                .px(7.0)
                .h(20.0)
                .radius(10.0)
                .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x8A))
                .center()
                .child(
                    text(pill_lbl)
                        .font(TextStyle::new(11.0, 600.0))
                        .color(Color::WHITE),
                ),
        )
}

fn attach_custom_emoji_images(
    s: &State,
    mut r: El,
    raw_text: &str,
    entities: &[crate::tdlib::TextEntity],
    display_len: usize,
) -> El {
    // Only safe when display string length matches raw UTF-8 length (no spoiler substitution shift).
    if display_len != raw_text.len() {
        return r;
    }
    for ent in entities {
        if let crate::tdlib::EntityKind::CustomEmoji(ce_id) = ent.kind
            && let Some(p) = s.media.custom_emoji_paths.get(&ce_id)
        {
            let px_opt = s
                .media
                .emoji_anims
                .pixels(p)
                .or_else(|| s.media.images.get(p, false).map(|d| &d.pixels));
            if let Some(px) = px_opt {
                let start = crate::markdown::utf16_to_utf8_offset(raw_text, ent.offset);
                let end = crate::markdown::utf16_to_utf8_offset(raw_text, ent.offset + ent.length);
                if end > start && end <= display_len {
                    r = r.inline_image(
                        start..end,
                        rune::InlineImage::new(px.clone(), 17.0, 13.5, 3.5),
                    );
                }
            }
        }
    }
    r
}

pub fn tg_checkmarks(read: bool, color: Color) -> El {
    let w = if read { 16.0 } else { 12.0 };
    let s = if read {
        Shape::new()
            .stroke_svg("M1.5 6.4 L4.5 9.4 L10.0 3.0", 1.45, LineCap::Round, color)
            .stroke_svg("M5.6 6.4 L8.6 9.4 L14.4 3.0", 1.45, LineCap::Round, color)
    } else {
        Shape::new().stroke_svg("M1.5 6.4 L4.5 9.4 L10.2 3.0", 1.45, LineCap::Round, color)
    };
    el().size(w, 12.0).shape(s)
}

/// Renders a grouped Telegram media album (`media_album_id != 0`) as a single collage bubble.
pub fn album_bubble_block(
    s: &State,
    t: Theme,
    chat_id: i64,
    group: &[&ChatMessage],
    last_read_outbox: i64,
) -> El {
    let Some(first) = group.first() else {
        return el().size(0.0, 0.0);
    };
    let last = group.last().copied().unwrap_or(first);
    let is_channel_post = s.sidebar.chats.get(&chat_id).is_some_and(|c| c.is_channel);
    let is_out = first.is_outgoing && !is_channel_post;
    let render_key = s
        .chat
        .stable_msg_keys
        .get(&first.id)
        .copied()
        .unwrap_or(first.id);
    let total_w = 432.0f32;
    let gap = 3.0f32;

    let render_tile = |m: &ChatMessage, w: f32, h: f32| -> El {
        let mid = m.id;
        let is_hidden = (m.has_spoiler || m.self_destruct_seconds != 0)
            && !s.chat.revealed_media_spoilers.contains(&mid);
        if let Some(p) = &m.photo_path
            && let Some(decoded) = s.media.images.get(p, false)
        {
            let click_p = p.clone();
            let base = el()
                .key(format!("album-tile-{mid}"))
                .size(w, h)
                .clip_rounded(6.0)
                .pixels_fit(&decoded.pixels, SurfaceFit::Fill)
                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                    if is_hidden {
                        s.chat.revealed_media_spoilers.insert(mid);
                    } else {
                        s.media.lightbox_path = Some(click_p.clone());
                        tx.focus("lightbox-overlay", false);
                    }
                });
            if is_hidden {
                el().key(format!("album-spoiler-{mid}"))
                    .size(w, h)
                    .clip_rounded(6.0)
                    .child(base)
                    .child(
                        el().role("button")
                            .label("Показать спойлер")
                            .absolute(0.0, 0.0)
                            .w_full()
                            .h_full()
                            .backdrop_blur(rune::BackdropBlur::new(26.0))
                            .fill(Color::srgba_u8(0x10, 0x13, 0x1B, 0x78))
                            .center()
                            .on_press(move |s: &mut State| {
                                s.chat.revealed_media_spoilers.insert(mid);
                            })
                            .child(
                                text("Спойлер")
                                    .font(TextStyle::new(11.0, 600.0))
                                    .color(Color::WHITE),
                            ),
                    )
            } else {
                base
            }
        } else {
            el().key(format!("album-tile-{mid}"))
                .size(w, h)
                .radius(6.0)
                .fill(Color::srgb_u8(0x28, 0x2B, 0x33))
                .center()
                .child(text("…").font(type_::LABEL).color(t.text_secondary))
        }
    };

    let n = group.len();
    let album_key = if first.media_album_id != 0 {
        first.media_album_id
    } else {
        first.id
    };
    let default_carousel = n >= 4;
    let is_carousel = *s
        .chat
        .album_carousel_mode
        .get(&album_key)
        .unwrap_or(&default_carousel);
    let media_block = if is_carousel && n >= 2 {
        let cur_idx = (*s.chat.album_carousel_index.get(&album_key).unwrap_or(&0)).min(n - 1);
        let cur_msg = group[cur_idx];
        let slide_h = 360.0f32;
        let base_slide = render_tile(cur_msg, total_w, slide_h);

        let mut stack = el()
            .key(format!("album-carousel-{render_key}"))
            .size(total_w, slide_h)
            .clip_rounded(6.0)
            .child(base_slide);

        // Top-left counter pill (e.g. "1 / 5")
        stack = stack.child(
            el().absolute(10.0, 10.0)
                .px(8.0)
                .h(22.0)
                .radius(11.0)
                .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x58))
                .center()
                .child(
                    text(format!("{} / {}", cur_idx + 1, n))
                        .font(TextStyle::new(11.0, 600.0))
                        .color(Color::WHITE),
                ),
        );

        // Top-right toggle back to collage grid
        stack = stack.child(
            el().key(format!("album-mode-grid-{render_key}"))
                .role("button")
                .label("Показать коллажем")
                .pin(Some(10.0), Some(10.0), None, None)
                .size(26.0, 26.0)
                .radius(13.0)
                .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x58))
                .hover(Color::srgba_u8(0x00, 0x00, 0x00, 0x7A))
                .center()
                .on_press(move |s: &mut State| {
                    s.chat.album_carousel_mode.insert(album_key, false);
                })
                .child(text("⊞").font(TextStyle::new(13.0, 600.0)).color(Color::WHITE)),
        );

        // Left arrow button
        if cur_idx > 0 {
            let prev_idx = cur_idx - 1;
            stack = stack.child(
                el().key(format!("album-prev-{render_key}"))
                    .role("button")
                    .label("Предыдущее фото")
                    .absolute(8.0, (slide_h - 44.0) * 0.5)
                    .size(28.0, 44.0)
                    .radius(8.0)
                    .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x4E))
                    .hover(Color::srgba_u8(0x00, 0x00, 0x00, 0x78))
                    .center()
                    .on_press(move |s: &mut State| {
                        s.chat.album_carousel_index.insert(album_key, prev_idx);
                    })
                    .child(
                        text("‹")
                            .font(TextStyle::new(22.0, 600.0))
                            .color(Color::WHITE),
                    ),
            );
        }

        // Right arrow button
        if cur_idx + 1 < n {
            let next_idx = cur_idx + 1;
            stack = stack.child(
                el().key(format!("album-next-{render_key}"))
                    .role("button")
                    .label("Следующее фото")
                    .absolute(total_w - 36.0, (slide_h - 44.0) * 0.5)
                    .size(28.0, 44.0)
                    .radius(8.0)
                    .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x4E))
                    .hover(Color::srgba_u8(0x00, 0x00, 0x00, 0x78))
                    .center()
                    .on_press(move |s: &mut State| {
                        s.chat.album_carousel_index.insert(album_key, next_idx);
                    })
                    .child(
                        text("›")
                            .font(TextStyle::new(22.0, 600.0))
                            .color(Color::WHITE),
                    ),
            );
        }

        // Bottom dots indicator
        let mut dots = row()
            .gap(5.0)
            .px(8.0)
            .py(4.0)
            .radius(9.0)
            .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x42))
            .center_y();
        for di in 0..n {
            let active = di == cur_idx;
            dots = dots.child(
                el().key(format!("album-dot-{render_key}-{di}"))
                    .role("button")
                    .label(format!("Фото {}", di + 1))
                    .size(if active { 14.0 } else { 6.0 }, 6.0)
                    .radius(3.0)
                    .fill(if active {
                        Color::WHITE
                    } else {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x5A)
                    })
                    .on_press(move |s: &mut State| {
                        s.chat.album_carousel_index.insert(album_key, di);
                    }),
            );
        }
        stack = stack.child(
            row()
                .w(total_w)
                .absolute(0.0, slide_h - 24.0)
                .justify_center()
                .child(dots),
        );
        stack
    } else {
        let mut collage = col().w(total_w).gap(gap);
        if n == 2 {
            let tw = (total_w - gap) * 0.5;
            collage = collage.child(
                row()
                    .w(total_w)
                    .gap(gap)
                    .child(render_tile(group[0], tw, 240.0))
                    .child(render_tile(group[1], tw, 240.0)),
            );
        } else if n == 3 {
            let tw = (total_w - gap) * 0.5;
            collage = collage
                .child(render_tile(group[0], total_w, 250.0))
                .child(
                    row()
                        .w(total_w)
                        .gap(gap)
                        .child(render_tile(group[1], tw, 175.0))
                        .child(render_tile(group[2], tw, 175.0)),
                );
        } else {
            let tw = (total_w - gap) * 0.5;
            let mut idx = 0usize;
            if n % 2 == 1 {
                collage = collage.child(render_tile(group[0], total_w, 220.0));
                idx = 1;
            }
            while idx + 1 < n {
                collage = collage.child(
                    row()
                        .w(total_w)
                        .gap(gap)
                        .child(render_tile(group[idx], tw, 170.0))
                        .child(render_tile(group[idx + 1], tw, 170.0)),
                );
                idx += 2;
            }
        }
        if n >= 2 {
            el().key(format!("album-collage-wrap-{render_key}"))
                .w(total_w)
                .child(collage)
                .child(
                    el().key(format!("album-mode-carousel-{render_key}"))
                        .role("button")
                        .label("Листать стрелками")
                        .pin(Some(10.0), Some(10.0), None, None)
                        .size(26.0, 26.0)
                        .radius(13.0)
                        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x58))
                        .hover(Color::srgba_u8(0x00, 0x00, 0x00, 0x7A))
                        .center()
                        .on_press(move |s: &mut State| {
                            s.chat.album_carousel_mode.insert(album_key, true);
                        })
                        .child(text("‹›").font(TextStyle::new(12.0, 700.0)).color(Color::WHITE)),
                )
        } else {
            collage
        }
    };

    let caption_msg = group.iter().find(|m| !m.text.is_empty()).copied();
    let ts = format::format_time(last.date);
    let meta_color = Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x8A);
    let meta_font = TextStyle::new(11.0, 400.0);
    let mut meta_row = row().gap(5.0).center_y();
    let views = group.iter().map(|m| m.view_count).max().unwrap_or(0);
    if is_channel_post && views > 0 {
        meta_row = meta_row.child(text(format!("👁 {views}")).font(meta_font).color(meta_color));
    }
    if !ts.is_empty() {
        meta_row = meta_row.child(text(ts).font(meta_font).color(meta_color));
    }
    if is_out {
        let read = last.id > 0 && last_read_outbox >= last.id;
        meta_row = meta_row.child(tg_checkmarks(read, meta_color));
    }

    let bubble_fill = if is_out {
        Color::srgb_u8(0x1E, 0x5A, 0x8A)
    } else {
        Color::srgb_u8(0x1E, 0x20, 0x26)
    };
    let mut bubble = col()
        .key(format!("album-{render_key}"))
        .w(total_w)
        .radius(14.0)
        .clip_rounded(14.0)
        .fill(bubble_fill)
        .child(media_block);

    let mut footer = col().w_full().px(10.0).py(7.0).gap(5.0);
    if let Some(cm) = caption_msg {
        if !cm.entities.is_empty() {
            let (display_text, spans, links) = crate::markdown::entities_to_rich(
                cm.id,
                &cm.text,
                &cm.entities,
                tg_blue(),
                t.text,
                &s.chat.revealed_spoilers,
                s.chat.spoiler_frame,
            );
            let mut r = rune::rich(display_text.clone(), spans)
                .font(TextStyle::new(13.5, 400.0))
                .color(t.text);
            r = attach_custom_emoji_images(s, r, &cm.text, &cm.entities, display_text.len());
            if !links.is_empty() {
                for lk in links {
                    r = r.link(lk);
                }
                r = r.on_link(|s: &mut State, id: &str, tx: &mut rune::Tx| {
                    if let Some(url) = id.strip_prefix("url:") {
                        if crate::state::is_message_link(url) {
                            s.open_message_link(url);
                        } else {
                            let _ = tx.open_url(url);
                        }
                    } else if let Some(clean) = id.strip_prefix("mention:") {
                        s.open_profile_by_username(clean);
                    } else if let Some(uid) = id
                        .strip_prefix("user:")
                        .and_then(|v| v.parse::<i64>().ok())
                    {
                        s.open_profile_by_user_id(uid);
                    } else if let Some(rest) = id.strip_prefix("spoiler:")
                        && let Some((mid, off)) = rest.split_once(':')
                        && let (Ok(mid), Ok(off)) = (mid.parse::<i64>(), off.parse::<usize>())
                    {
                        s.chat.revealed_spoilers.insert((mid, off));
                    }
                });
            }
            footer = footer.child(r);
        } else {
            footer = footer.child(
                text(cm.text.clone())
                    .font(TextStyle::new(13.5, 400.0))
                    .color(t.text)
                    .wrap(),
            );
        }
    }
    footer = footer.child(row().w_full().justify_end().child(meta_row));

    if is_channel_post {
        let post_id = first.id;
        let reply_count = group.iter().map(|m| m.reply_count).max().unwrap_or(0);
        let comment_lbl = if reply_count > 0 {
            format!("{reply_count} коммент.")
        } else {
            "Прокомментировать".into()
        };
        footer = footer.child(
            row()
                .key(format!("album-comment-{render_key}"))
                .role("button")
                .label("Прокомментировать публикацию")
                .w_full()
                .h(30.0)
                .pt(4.0)
                .center_y()
                .justify_between()
                .border_sides([1.0, 0.0, 0.0, 0.0], Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                .on_press(move |s: &mut State| s.open_channel_comments(chat_id, post_id))
                .child(
                    row()
                        .gap(6.0)
                        .center_y()
                        .child(text("💬").font(TextStyle::new(12.0, 400.0)).color(tg_blue()))
                        .child(
                            text(comment_lbl)
                                .font(TextStyle::new(12.5, 500.0))
                                .color(tg_blue()),
                        ),
                )
                .child(text("›").font(TextStyle::new(15.0, 500.0)).color(tg_blue().alpha(0.7))),
        );
    }
    bubble = bubble.child(footer);

    let wrapped = if is_channel_post {
        let fwd_ids: Vec<i64> = group.iter().map(|m| m.id).collect();
        row()
            .gap(6.0)
            .items_end()
            .child(bubble)
            .child(
                el().key(format!("album-fwd-{render_key}"))
                    .role("button")
                    .label("Переслать альбом")
                    .size(28.0, 28.0)
                    .radius(14.0)
                    .fill(Color::srgba_u8(0x16, 0x18, 0x20, 0xB8))
                    .hover(Color::srgba_u8(0x2A, 0xAB, 0xEE, 0x35))
                    .center()
                    .on_press(move |s: &mut State| {
                        s.chat.forward_draft = Some((chat_id, fwd_ids.clone()));
                    })
                    .child(
                        el().size(13.0, 13.0).shape(Shape::new().stroke_svg(
                            "M3.0 9.5 Q4.0 4.5 10.5 4.5 L8.0 2.0 M10.5 4.5 L8.0 7.0",
                            1.5,
                            LineCap::Round,
                            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xCC),
                        )),
                    ),
            )
    } else {
        bubble
    };

    if is_out {
        row()
            .key(format!("album-row-{render_key}"))
            .w_full()
            .justify_end()
            .child(wrapped)
    } else {
        row()
            .key(format!("album-row-{render_key}"))
            .w_full()
            .child(wrapped)
    }
}

fn format_compact_count(n: i32) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f32 / 1_000_000.0)
    } else if n >= 10_000 {
        format!("{:.1}K", n as f32 / 1_000.0)
    } else if n >= 1_000 {
        let k = n as f32 / 1_000.0;
        let s = format!("{k:.1}");
        format!("{}K", s.trim_end_matches(".0"))
    } else {
        n.to_string()
    }
}

fn format_comments_count(n: i32) -> String {
    let abs = n.unsigned_abs();
    let rem100 = abs % 100;
    let rem10 = abs % 10;
    let word = if (11..=14).contains(&rem100) {
        "комментариев"
    } else if rem10 == 1 {
        "комментарий"
    } else if (2..=4).contains(&rem10) {
        "комментария"
    } else {
        "комментариев"
    };
    let s = n.to_string();
    let mut spaced = String::with_capacity(s.len() + 2);
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            spaced.push(' ');
        }
        spaced.push(ch);
    }
    format!("{spaced} {word}")
}
