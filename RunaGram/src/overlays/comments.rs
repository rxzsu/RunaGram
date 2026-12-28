use super::*;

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
