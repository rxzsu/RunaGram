use super::*;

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
