use super::*;
use rune::ScrollSpec;

pub fn scheduled_modal(s: &State, t: Theme) -> El {
    let Some(chat_id) = s.chat.selected_chat else {
        return el().size(0.0, 0.0);
    };
    let msgs = s.chat.scheduled_messages.get(&chat_id);
    let mut list = col().w_full().gap(6.0);
    match msgs {
        None => {
            list = list.child(
                el().py(14.0).center().child(
                    text("Загрузка…")
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                ),
            );
        }
        Some(items) if items.is_empty() => {
            list = list.child(
                el().py(14.0).center().child(
                    text("Нет отложенных сообщений")
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                ),
            );
        }
        Some(items) => {
            for m in items {
                let preview = if m.text.is_empty() {
                    m.media_kind
                        .clone()
                        .unwrap_or_else(|| "Сообщение".into())
                } else {
                    m.text.clone()
                };
                list = list.child(
                    row()
                        .key(format!("sched-msg-{}", m.id))
                        .w_full()
                        .padding(10.0)
                        .gap(8.0)
                        .radius(10.0)
                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06))
                        .center_y()
                        .child(
                            col()
                                .grow(1.0)
                                .shrink()
                                .gap(2.0)
                                .child(
                                    text(preview)
                                        .font(TextStyle::new(13.0, 400.0))
                                        .color(t.text)
                                        .truncate(),
                                )
                                .child(
                                    text(format::format_chat_time(m.date))
                                        .font(TextStyle::new(11.0, 500.0))
                                        .color(tg_blue()),
                                ),
                        ),
                );
            }
        }
    }

    let quick_btn = |key: &'static str, label: &'static str, delay: i64| {
        el().key(key)
            .role("button")
            .label(label)
            .h(32.0)
            .px(12.0)
            .radius(16.0)
            .fill(tg_blue().alpha(0.22))
            .border(1.0, tg_blue().alpha(0.5))
            .hover(tg_blue().alpha(0.35))
            .press_scale(0.95)
            .motion(motion::SNAPPY)
            .center()
            .on_press(move |s: &mut State| {
                s.schedule_current_message(delay);
            })
            .child(text(label).font(TextStyle::new(12.0, 600.0)).color(Color::WHITE))
    };

    let card = col()
        .key("scheduled-modal")
        .w(400.0)
        .max_h(480.0)
        .padding(16.0)
        .gap(12.0)
        .radius(18.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0x16, 0x18, 0x20, 0xE6))
        .backdrop_blur(BackdropBlur::new(24.0).saturate(1.4).brightness(1.02))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x18))
        .shadow(16.0, 40.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x66))
        .on_press(|_: &mut State| {})
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(
                    text("Отложенные сообщения")
                        .font(TextStyle::new(15.5, 700.0))
                        .color(t.text),
                )
                .child(
                    el().key("scheduled-close-btn")
                        .role("button")
                        .label("Закрыть отложенные сообщения")
                        .size(28.0, 28.0)
                        .radius(14.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| s.chat.scheduled_open = false)
                        .child(text("✕").font(type_::LABEL).color(t.text_secondary)),
                ),
        )
        .child(
            col().w_full()
                .gap(6.0)
                .child(
                    text("Отправить текст из поля ввода через:")
                        .font(TextStyle::new(11.5, 500.0))
                        .color(t.text_secondary),
                )
                .child(
                    row()
                        .w_full()
                        .gap(6.0)
                        .child(quick_btn("sched-10m", "10 мин", 600))
                        .child(quick_btn("sched-1h", "1 час", 3600))
                        .child(quick_btn("sched-1d", "1 день", 86400)),
                ),
        )
        .child(
            col().w_full()
                .grow(1.0)
                .shrink()
                .min_h(100.0)
                .max_h(260.0)
                .scroll(ScrollSpec { stick_bottom: false })
                .child(list),
        );

    el().key("scheduled-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x55))
        .center()
        .on_press(|s: &mut State| s.chat.scheduled_open = false)
        .child(card)
}

pub fn status_toast_pill(s: &State) -> Option<El> {
    let (msg, at) = s.chat.status_toast.as_ref()?;
    if at.elapsed().as_secs_f32() > 4.0 {
        return None;
    }
    Some(
        el().key("status-toast")
            .pin(None, None, None, Some(72.0))
            .w_full()
            .center()
            .child(
                row()
                    .max_w(460.0)
                    .px(16.0)
                    .py(9.0)
                    .radius(18.0)
                    .fill(Color::srgba_u8(0x18, 0x1B, 0x24, 0xF0))
                    .backdrop_blur(BackdropBlur::new(18.0))
                    .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1A))
                    .shadow(8.0, 20.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x50))
                    .child(
                        text(msg.clone())
                            .max_w(420.0)
                            .font(TextStyle::new(12.5, 500.0))
                            .color(Color::WHITE)
                            .wrap(),
                    ),
            ),
    )
}
