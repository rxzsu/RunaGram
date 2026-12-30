use super::*;

pub fn reactions_modal(s: &State, t: Theme) -> El {
    let Some(data) = &s.chat.reactions_modal else {
        return el().size(0.0, 0.0);
    };
    let mut list = col().w_full().gap(4.0).px(12.0).py(10.0);
    if data.items.is_empty() {
        list = list.child(
            el().w_full()
                .py(28.0)
                .center()
                .child(
                    text("Список пуст")
                        .font(TextStyle::new(13.0, 400.0))
                        .color(t.text_secondary),
                ),
        );
    } else {
        for (i, item) in data.items.iter().enumerate() {
            let name = s
                .profile
                .user_names
                .get(&item.user_id)
                .filter(|n| !n.is_empty())
                .cloned()
                .unwrap_or_else(|| format!("ID {}", item.user_id));
            let time_str = if item.date > 0 {
                format::format_date_time(item.date)
            } else {
                String::new()
            };
            let uid = item.user_id;
            list = list.child(
                row()
                    .key(format!("rx-user-{i}-{uid}"))
                    .role("button")
                    .label(name.clone())
                    .w_full()
                    .px(10.0)
                    .py(8.0)
                    .gap(10.0)
                    .radius(10.0)
                    .center_y()
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
                    .on_press(move |s: &mut State| {
                        s.chat.reactions_modal = None;
                        s.open_profile_by_user_id(uid);
                    })
                    .child(
                        el().size(32.0, 32.0)
                            .radius(16.0)
                            .fill(tg_blue().alpha(0.22))
                            .center()
                            .child(
                                text(item.emoji.clone())
                                    .font(TextStyle::new(15.0, 500.0))
                                    .color(Color::WHITE),
                            ),
                    )
                    .child(
                        col().grow(1.0).shrink().min_w(0.0).gap(1.0).child(
                            text(name)
                                .font(TextStyle::new(13.0, 500.0))
                                .color(Color::WHITE)
                                .truncate(),
                        ),
                    )
                    .child(
                        text(time_str)
                            .font(TextStyle::new(11.5, 400.0))
                            .color(t.text_secondary),
                    ),
            );
        }
    }

    let card = col()
        .key("reactions-modal-card")
        .w(360.0)
        .max_h(480.0)
        .radius(16.0)
        .continuous_corners()
        .clip_rounded(16.0)
        .fill(Color::srgba_u8(0x15, 0x18, 0x20, 0xE6))
        .backdrop_blur(BackdropBlur::new(24.0).saturate(1.35))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
        .shadow(14.0, 36.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x6A))
        .on_press(|_: &mut State| {})
        .child(
            row()
                .w_full()
                .h(46.0)
                .px(14.0)
                .center_y()
                .justify_between()
                .border_sides([0.0, 0.0, 1.0, 0.0], Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
                .child(
                    text(data.title.clone())
                        .font(TextStyle::new(14.0, 600.0))
                        .color(Color::WHITE),
                )
                .child(
                    el().key("rx-modal-close")
                        .role("button")
                        .label("Закрыть список")
                        .size(26.0, 26.0)
                        .radius(13.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
                        .center()
                        .on_press(|s: &mut State| s.chat.reactions_modal = None)
                        .child(text("✕").font(type_::LABEL).color(t.text_secondary)),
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

    el().key("reactions-modal-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x66))
        .center()
        .on_press(|s: &mut State| s.chat.reactions_modal = None)
        .child(card)
}
