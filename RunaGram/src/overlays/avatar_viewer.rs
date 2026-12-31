use super::*;

pub fn avatar_viewer_modal(s: &State) -> Option<El> {
    let viewer = s.profile.avatar_viewer.as_ref()?;
    let t = tok::theme(true);
    let chat = s.sidebar.chats.get(&viewer.chat_id);
    let photos = viewer
        .user_id
        .and_then(|uid| s.profile.profile_photos.get(&uid))
        .map(Vec::as_slice)
        .unwrap_or(&[]);

    let total = photos.len().max(1);
    let idx = viewer.index.min(total.saturating_sub(1));
    let current = photos.get(idx);

    let (badge_label, date_label) = if let Some(item) = current {
        let b = if item.video_file_id.is_some() || item.video_path.is_some() {
            Some("Видео")
        } else if item.is_emoji_sticker {
            Some("Эмодзи-аватар")
        } else {
            None
        };
        let d = if item.added_date > 0 {
            Some(format::format_date_label(item.added_date as i64))
        } else {
            None
        };
        (b, d)
    } else {
        (None, None)
    };

    let stage_size = 440.0;
    let main_visual = if let Some(item) = current
        && let Some(vp) = &item.video_path
        && let Some((cur_p, player)) = &viewer.video_player
        && cur_p == vp
    {
        el().key(format!("av-vid-{}", item.id))
            .size(stage_size, stage_size)
            .radius(24.0)
            .clip_rounded(24.0)
            .video(player, SurfaceFit::Fit)
    } else if let Some(item) = current
        && let Some(p) = &item.photo_path
        && let Some(dec) = s
            .media
            .images
            .get(p, false)
            .or_else(|| s.media.images.get(p, true))
    {
        el().key(format!("av-img-{}", item.id))
            .size(stage_size, stage_size)
            .radius(24.0)
            .clip_rounded(24.0)
            .pixels_fit(&dec.pixels, SurfaceFit::Fit)
    } else if let Some(ch) = chat
        && let Some(p) = &ch.photo_path
        && let Some(dec) = s
            .media
            .images
            .get(p, false)
            .or_else(|| s.media.images.get(p, true))
    {
        el().key("av-img-current")
            .size(stage_size, stage_size)
            .radius(24.0)
            .clip_rounded(24.0)
            .pixels_fit(&dec.pixels, SurfaceFit::Fit)
    } else {
        let initial = chat
            .and_then(|c| c.title.chars().next())
            .unwrap_or('?')
            .to_uppercase()
            .to_string();
        let bg = chat
            .map(|c| crate::sidebar::peer_avatar_color(c.id, c.accent_color_id))
            .unwrap_or_else(tg_blue);
        el().size(stage_size, stage_size)
            .radius(24.0)
            .fill(bg)
            .center()
            .child(
                text(initial)
                    .font(TextStyle::new(96.0, 700.0))
                    .color(Color::WHITE),
            )
    };

    let mut top_left = row().gap(8.0).center_y();
    if photos.len() > 1 {
        top_left = top_left.child(
            el().h(28.0)
                .px(10.0)
                .radius(14.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
                .center()
                .child(
                    text(format!("{} / {}", idx + 1, photos.len()))
                        .font(TextStyle::new(12.0, 600.0))
                        .color(Color::WHITE),
                ),
        );
    }
    if let Some(d) = date_label {
        top_left = top_left.child(
            text(d)
                .font(TextStyle::new(12.5, 500.0))
                .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xB8)),
        );
    }
    if let Some(b) = badge_label {
        top_left = top_left.child(
            el().h(24.0)
                .px(9.0)
                .radius(12.0)
                .fill(tg_blue().alpha(0.28))
                .border(1.0, tg_blue().alpha(0.5))
                .center()
                .child(
                    text(b)
                        .font(TextStyle::new(11.0, 600.0))
                        .color(Color::WHITE),
                ),
        );
    }

    let close_btn = el()
        .key("avatar-viewer-close")
        .role("button")
        .label("Закрыть просмотр аватара")
        .px(14.0)
        .h(34.0)
        .radius(17.0)
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1A))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x28))
        .press_scale(0.94)
        .motion(motion::INSTANT)
        .center()
        .on_press(|s: &mut State| s.close_avatar_viewer())
        .child(text("Esc  ·  Закрыть").font(type_::LABEL).color(Color::WHITE));

    let mut stage_row = row().gap(20.0).center();
    if photos.len() > 1 {
        let can_prev = idx > 0;
        let can_next = idx + 1 < photos.len();
        stage_row = stage_row.child(
            el().key("av-prev")
                .role("button")
                .label("Предыдущая аватарка")
                .size(44.0, 44.0)
                .radius(22.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, if can_prev { 0x18 } else { 0x06 }))
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, if can_prev { 0x28 } else { 0x06 }))
                .center()
                .on_press(move |s: &mut State| {
                    if can_prev {
                        s.step_avatar_viewer(-1);
                    }
                })
                .child(
                    text("‹")
                        .font(TextStyle::new(26.0, 500.0))
                        .color(if can_prev {
                            Color::WHITE
                        } else {
                            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x30)
                        }),
                ),
        );
        stage_row = stage_row.child(main_visual).child(
            el().key("av-next")
                .role("button")
                .label("Следующая аватарка")
                .size(44.0, 44.0)
                .radius(22.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, if can_next { 0x18 } else { 0x06 }))
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, if can_next { 0x28 } else { 0x06 }))
                .center()
                .on_press(move |s: &mut State| {
                    if can_next {
                        s.step_avatar_viewer(1);
                    }
                })
                .child(
                    text("›")
                        .font(TextStyle::new(26.0, 500.0))
                        .color(if can_next {
                            Color::WHITE
                        } else {
                            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x30)
                        }),
                ),
        );
    } else {
        stage_row = stage_row.child(main_visual);
    }

    let mut root = col()
        .key("avatar-viewer-overlay")
        .focusable(true)
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x0A, 0x0C, 0x12, 0x70))
        .backdrop_blur(BackdropBlur::new(26.0).saturate(1.2))
        .transition(Transition::opacity())
        .motion(motion::INSTANT)
        .on_press(|s: &mut State| s.close_avatar_viewer())
        .on_key(|s: &mut State, ev: &rune::KeyEvent, _tx: &mut rune::Tx| {
            match ev.key {
                rune::Key::Escape => {
                    s.close_avatar_viewer();
                    true
                }
                rune::Key::Left => {
                    s.step_avatar_viewer(-1);
                    true
                }
                rune::Key::Right => {
                    s.step_avatar_viewer(1);
                    true
                }
                _ => false,
            }
        })
        .child(
            row()
                .w_full()
                .h(60.0)
                .px(24.0)
                .center_y()
                .justify_between()
                .child(top_left)
                .child(close_btn),
        )
        .child(
            el().grow(1.0)
                .w_full()
                .center()
                .on_press(|_: &mut State| {})
                .child(stage_row),
        );

    if photos.len() > 1 {
        let mut strip = row().gap(8.0).padding(10.0).radius(14.0).fill(Color::srgba_u8(0x16, 0x19, 0x22, 0xC8));
        for (i, item) in photos.iter().take(12).enumerate() {
            let active = i == idx;
            let thumb = if let Some(p) = &item.photo_path
                && let Some(dec) = s
                    .media
                    .images
                    .get(p, true)
                    .or_else(|| s.media.images.get(p, false))
            {
                el().size(44.0, 44.0)
                    .radius(10.0)
                    .clip_rounded(10.0)
                    .pixels_fit(&dec.pixels, SurfaceFit::Fit)
            } else {
                el().size(44.0, 44.0)
                    .radius(10.0)
                    .fill(t.control_off)
                    .center()
                    .child(text("…").font(type_::LABEL).color(t.text_secondary))
            };
            strip = strip.child(
                el().key(format!("av-thumb-{i}"))
                    .role("button")
                    .label(format!("Аватарка {}", i + 1))
                    .size(48.0, 48.0)
                    .radius(12.0)
                    .border(
                        2.0,
                        if active {
                            tg_blue()
                        } else {
                            Color::TRANSPARENT
                        },
                    )
                    .center()
                    .on_press(move |s: &mut State| {
                        s.set_avatar_viewer_index(i);
                    })
                    .child(thumb),
            );
        }
        root = root.child(
            row()
                .key("av-strip-row")
                .w_full()
                .pb(22.0)
                .center()
                .on_press(|_: &mut State| {})
                .child(strip),
        );
    }

    Some(root)
}
