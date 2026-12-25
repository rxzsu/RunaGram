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
    let is_out = msg.is_outgoing;
    let is_video = msg.media_kind.as_deref() == Some("video");
    let is_doc =
        !is_video && (msg.media_kind.as_deref() == Some("document") || msg.file_name.is_some());
    let has_photo =
        !is_doc && !is_video && (msg.photo_file_id.is_some() || msg.photo_path.is_some());
    let single_emoji = !has_photo
        && !is_doc
        && !is_video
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
        && msg.file_name.is_none();
    let video_only = is_video
        && msg.text.is_empty()
        && msg.reply_to_message_id.is_none();
    let media_only = photo_only || video_only;
    let photo_with_caption = has_photo && !photo_only;
    let bubble_fill = if is_out {
        Color::srgb_u8(0x1E, 0x5A, 0x8A)
    } else {
        Color::srgb_u8(0x1E, 0x20, 0x26)
    };
    let mut bubble = col()
        .key(format!("msg-{render_key}"))
        .max_w(480.0)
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
        bubble = bubble.clip_rounded(12.0);
    } else if emoji_only_animated {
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

    let ts = format::format_time(msg.date);
    let meta_font = rune::TextStyle::new(11.0, 400.0);
    let build_meta = || {
        let mut meta_row = row().gap(4.0).center_y();
        if !ts.is_empty() {
            meta_row = meta_row.child(text(ts.clone()).font(meta_font).color(if photo_only {
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xE6)
            } else {
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x7A)
            }));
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
        let (pw, ph, photo_el) = if let Some(path) = &msg.photo_path
            && let Some(decoded) = s.media.images.get(path, false)
        {
            let (pw, ph) = s.media.images.fit_size(path, 460.0, 440.0);
            let click_path = path.clone();
            let img = el()
                .size(pw, ph)
                .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
                .on_press(move |s: &mut State| {
                    s.media.lightbox_path = Some(click_path.clone());
                });
            (pw, ph, img)
        } else {
            let placeholder = el()
                .size(320.0, 220.0)
                .fill(Color::srgb_u8(0x28, 0x2B, 0x33))
                .center()
                .child(
                    text("Загрузка фото…")
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                );
            (320.0, 220.0, placeholder)
        };
        if photo_only {
            let mut frame = el()
                .size(pw, ph)
                .radius(12.0)
                .clip_rounded(12.0)
                .child(photo_el);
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
            bubble = bubble.child(photo_el);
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

    let mut body = if photo_with_caption {
        col().w_full().px(12.0).py(8.0).gap(4.0)
    } else {
        col().gap(4.0)
    };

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
        body = body.child(
            row()
                .key(format!("reply-quote-{render_key}"))
                .role("button")
                .label(format!("Ответ на сообщение от {quote_sender}"))
                .max_w(196.0)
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
                .child(el().w(2.5).h(26.0).radius(1.25).fill(accent))
                .child(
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

    if !is_video && let Some(fname) = &msg.file_name {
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
        let doc_meta = if fsize.is_empty() {
            ext.clone()
        } else {
            format!("{fsize} · {ext}")
        };
        body = body.child(
            row()
                .key(format!("doc-{render_key}"))
                .role("button")
                .label(format!("Открыть файл {fname}"))
                .gap(12.0)
                .center_y()
                .pr(6.0)
                .py(2.0)
                .radius(10.0)
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                .press_scale(0.98)
                .motion(motion::SNAPPY)
                .on_press(move |s: &mut State| {
                    s.open_document(doc_fid, doc_path.clone());
                })
                .child(
                    el().size(44.0, 44.0)
                        .radius(22.0)
                        .fill(badge_fill)
                        .center()
                        .child(text(ext).font(type_::LABEL).color(Color::WHITE)),
                )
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
        && !is_doc
        && !single_emoji
        && !emoji_only_animated
        && !msg.text.is_empty()
        && !msg.text.contains('\n')
        && msg.text.chars().count() <= 46
        && (!ts.is_empty() || is_out);

    if let Some(px) = animated_emoji_px {
        body = body.child(
            el().key(format!("anim-em-{render_key}"))
                .size(96.0, 96.0)
                .pixels_fit(px, SurfaceFit::Fit),
        );
    } else if single_emoji {
        body = body.child(text(msg.text.clone()).font(type_::TITLE).color(t.text));
    } else if inline_meta {
        body = body.child(
            row()
                .gap(8.0)
                .items_end()
                .child(
                    text(msg.text.clone())
                        .font(TextStyle::new(13.5, 400.0))
                        .color(t.text),
                )
                .child(build_meta()),
        );
    } else if !msg.text.is_empty() {
        body = body.child(
            text(msg.text.clone())
                .font(TextStyle::new(13.5, 400.0))
                .color(t.text),
        );
    } else if !has_photo && !is_video && msg.file_name.is_none() {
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

    if !media_only && !inline_meta && (!ts.is_empty() || is_out) {
        body = body.child(row().w_full().justify_end().child(build_meta()));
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
    block = block.child(bubble);

    if !msg.reactions.is_empty() {
        let mut rrow = row()
            .key(format!("reactions-{render_key}"))
            .gap(4.0)
            .justify_end();
        for r in &msg.reactions {
            let emoji = r.emoji.clone();
            let chosen = r.is_chosen;
            rrow = rrow.child(
                el().key(format!("rx-{render_key}-{}", r.emoji))
                    .role("button")
                    .label(format!("Реакция {}", r.emoji))
                    .h(24.0)
                    .px(8.0)
                    .gap(4.0)
                    .radius(12.0)
                    .fill(if chosen {
                        tg_blue().alpha(0.32)
                    } else {
                        Color::srgba_u8(0x1E, 0x20, 0x28, 0xE6)
                    })
                    .border(
                        1.0,
                        if chosen {
                            tg_blue().alpha(0.75)
                        } else {
                            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14)
                        },
                    )
                    .press_scale(0.9)
                    .motion(motion::SNAPPY)
                    .center()
                    .child(
                        if let Some(px) = s
                            .media
                            .animated_emoji_paths
                            .get(r.emoji.as_str())
                            .and_then(|p| s.media.emoji_anims.pixels(p))
                        {
                            el().size(18.0, 18.0).pixels_fit(px, SurfaceFit::Fit)
                        } else {
                            text(r.emoji.clone()).font(type_::LABEL).color(Color::WHITE)
                        },
                    )
                    .child(
                        text(r.count.to_string()).font(type_::LABEL).color(if chosen {
                            Color::WHITE
                        } else {
                            t.text_secondary
                        }),
                    )
                    .on_press(move |s: &mut State| {
                        s.toggle_reaction(chat_id, msg_id, &emoji);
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
    let (pw, ph, inner) = if let Some(path) = &msg.photo_path
        && let Some(decoded) = s.media.images.get(path, false)
    {
        let (pw, ph) = s.media.images.fit_size(path, 440.0, 300.0);
        (
            pw,
            ph,
            el().size(pw, ph).pixels_fit(&decoded.pixels, SurfaceFit::Fit),
        )
    } else {
        (
            400.0,
            225.0,
            el().size(400.0, 225.0).fill(Color::srgb_u8(0x16, 0x19, 0x21)),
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
                    text(
                        msg.duration
                            .filter(|d| *d > 0)
                            .map(|d| format!("{:02}:{:02}", d / 60, d % 60))
                            .unwrap_or_else(|| "Видео".into()),
                    )
                    .font(TextStyle::new(11.0, 600.0))
                    .color(Color::WHITE),
                ),
        )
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
