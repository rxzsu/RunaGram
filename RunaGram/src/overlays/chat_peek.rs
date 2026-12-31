use super::*;
use rune::ScrollSpec;

pub fn chat_peek_modal(s: &State, t: Theme) -> El {
    let Some(chat_id) = s.sidebar.peek_chat_id else {
        return el().size(0.0, 0.0);
    };
    let chat = s.sidebar.chats.get(&chat_id);
    let title = chat
        .map(|c| c.title.clone())
        .unwrap_or_else(|| "Чат".into());
    let av = if let Some(p) = chat.and_then(|c| c.photo_path.as_ref())
        && let Some(dec) = s
            .media
            .images
            .get(p, true)
            .or_else(|| s.media.images.get(p, false))
    {
        el().size(36.0, 36.0)
            .radius(18.0)
            .clip_rounded(18.0)
            .pixels_fit(&dec.pixels, SurfaceFit::ScaleDown)
    } else {
        let ch = title
            .chars()
            .next()
            .unwrap_or('?')
            .to_uppercase()
            .to_string();
        el().size(36.0, 36.0)
            .radius(18.0)
            .fill(tg_blue())
            .center()
            .child(text(ch).font(TextStyle::new(14.0, 700.0)).color(Color::WHITE))
    };

    let sub = if let Some(uid) = chat.and_then(|c| c.user_id)
        && let Some(st) = s.profile.user_statuses.get(&uid)
    {
        st.clone()
    } else if let Some(gp) = s.profile.group_full_profiles.get(&chat_id)
        && gp.member_count > 0
    {
        format!("{} подписчиков", gp.member_count)
    } else {
        "Предпросмотр".into()
    };

    let header_pill = row()
        .w(324.0)
        .h(52.0)
        .px(12.0)
        .gap(10.0)
        .radius(26.0)
        .fill(Color::srgba_u8(0x20, 0x24, 0x2E, 0xDC))
        .backdrop_blur(BackdropBlur::new(18.0).saturate(1.2))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
        .center_y()
        .child(av)
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .gap(1.0)
                .child(
                    text(title)
                        .font(TextStyle::new(14.5, 700.0))
                        .color(Color::WHITE)
                        .truncate(),
                )
                .child(
                    text(sub)
                        .font(TextStyle::new(11.5, 400.0))
                        .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x6A))
                        .truncate(),
                ),
        )
        .child(
            el().key("peek-open-inline")
                .role("button")
                .label("Открыть чат")
                .px(10.0)
                .h(26.0)
                .radius(13.0)
                .fill(tg_blue())
                .hover(tg_blue().alpha(0.88))
                .press_scale(0.95)
                .motion(motion::SNAPPY)
                .center()
                .on_press(move |s: &mut State| {
                    s.close_chat_peek();
                    s.select_chat(chat_id);
                })
                .child(
                    text("Открыть")
                        .font(TextStyle::new(11.5, 600.0))
                        .color(Color::WHITE),
                ),
        );

    let last_read_outbox = chat.map(|c| c.last_read_outbox_message_id).unwrap_or(0);
    let mut feed = col().w_full().pt(70.0).pb(14.0).px(8.0).gap(6.0);
    if let Some(list) = s.chat.messages.get(&chat_id)
        && !list.is_empty()
    {
        let start = list.len().saturating_sub(8);
        let mut prev_day: Option<String> = None;
        for m in &list[start..] {
            let day = format::format_date_label(m.date);
            if prev_day.as_deref() != Some(day.as_str()) {
                prev_day = Some(day.clone());
                feed = feed.child(
                    el().w_full().py(4.0).center().child(
                        el().px(10.0)
                            .h(22.0)
                            .radius(11.0)
                            .fill(Color::srgba_u8(0x18, 0x1C, 0x24, 0xCC))
                            .center()
                            .child(
                                text(day)
                                    .font(TextStyle::new(11.0, 500.0))
                                    .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xD8)),
                            ),
                    ),
                );
            }
            feed = feed.child(crate::bubble::message_bubble_block(
                s,
                t,
                chat_id,
                list,
                m,
                last_read_outbox,
                false,
            ));
        }
    } else {
        feed = feed.child(
            el().w_full().py(140.0).center().child(
                text("Загрузка сообщений…")
                    .font(type_::LABEL)
                    .color(t.text_secondary),
            ),
        );
    }

    let wp_path = s
        .media
        .chat_wallpaper_paths
        .get(&chat_id)
        .or(s.media.default_wallpaper_path.as_ref());
    let mut inner = el()
        .w(340.0)
        .h(480.0)
        .radius(20.0)
        .clip_rounded(20.0)
        .fill(Color::srgb_u8(0x0E, 0x10, 0x15));

    if let Some(p) = wp_path
        && let Some(dec) = s
            .media
            .images
            .get(p, false)
            .or_else(|| s.media.images.get(p, true))
    {
        inner = inner.child(
            el().absolute(0.0, 0.0)
                .w(340.0)
                .h(480.0)
                .opacity(0.65)
                .pixels_fit(&dec.pixels, SurfaceFit::ScaleDown)
                .a11y_hidden(),
        );
    }

    inner = inner
        .child(
            col()
                .w_full()
                .h_full()
                .scroll(ScrollSpec { stick_bottom: true })
                .child(feed),
        )
        .child(el().absolute(8.0, 8.0).child(header_pill));

    let card = el()
        .key("chat-peek-card")
        .w(340.0)
        .h(480.0)
        .radius(20.0)
        .continuous_corners()
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
        .shadow(18.0, 48.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x7A))
        .on_press(|_: &mut State| {})
        .child(inner);

    el().key("chat-peek-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x06, 0x08, 0x0C, 0x6E))
        .backdrop_blur(BackdropBlur::new(16.0).saturate(1.2))
        .center()
        .on_press(|s: &mut State| s.close_chat_peek())
        .child(card)
}
