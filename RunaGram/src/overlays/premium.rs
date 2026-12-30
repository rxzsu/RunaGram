use super::*;

pub fn premium_showcase_modal(s: &State, t: Theme) -> El {
    let promos = &s.profile.premium_promos;
    let total = promos.len();
    let idx = s.profile.premium_showcase_idx.min(total.saturating_sub(1));
    let item = promos.get(idx);

    let header = row()
        .w_full()
        .justify_between()
        .center_y()
        .child(
            row()
                .gap(7.0)
                .center_y()
                .child(
                    el().size(22.0, 22.0)
                        .radius(11.0)
                        .fill(Color::srgba_u8(0x7C, 0x6F, 0xF7, 0x24))
                        .center()
                        .child(
                            text("★")
                                .font(TextStyle::new(12.0, 700.0))
                                .color(Color::srgb_u8(0xA9, 0x9F, 0xFF)),
                        ),
                )
                .child(
                    text("Telegram Premium")
                        .font(TextStyle::new(13.0, 600.0))
                        .color(t.text_secondary),
                ),
        )
        .child(
            el().key("premium-showcase-close")
                .role("button")
                .label("Закрыть обзор Premium")
                .size(28.0, 28.0)
                .radius(14.0)
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                .center()
                .on_press(|s: &mut State| s.close_premium_showcase())
                .child(text("✕").font(type_::LABEL).color(t.text_secondary)),
        );

    let video_frame = if let Some(it) = item {
        let cur_fid = it.video_file_id.unwrap_or(0);
        let inner = if let Some((pfid, player)) = &s.profile.premium_showcase_player
            && *pfid == cur_fid
        {
            el().key(format!("prem-video-{cur_fid}"))
                .w(300.0)
                .h(260.0)
                .radius(12.0)
                .clip_rounded(12.0)
                .video(player, SurfaceFit::Fit)
        } else if let Some(tp) = &it.thumb_path
            && let Some(dec) = s
                .media
                .images
                .get(tp, true)
                .or_else(|| s.media.images.get(tp, false))
        {
            el().w(300.0)
                .h(260.0)
                .radius(12.0)
                .clip_rounded(12.0)
                .pixels_fit(&dec.pixels, SurfaceFit::Fit)
        } else {
            el().center().child(
                text("Загрузка видео…")
                    .font(type_::LABEL)
                    .color(t.text_secondary),
            )
        };

        let mut frame = el()
            .w_full()
            .h(284.0)
            .radius(14.0)
            .clip_rounded(14.0)
            .fill(Color::srgb_u8(0x0E, 0x10, 0x16))
            .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
            .center()
            .child(inner);

        if total > 1 {
            frame = frame
                .child(
                    el().absolute(10.0, 124.0)
                        .key("prem-prev")
                        .role("button")
                        .label("Предыдущая функция")
                        .size(32.0, 32.0)
                        .radius(16.0)
                        .fill(Color::srgba_u8(0x15, 0x18, 0x1F, 0xCC))
                        .hover(Color::srgba_u8(0x23, 0x28, 0x33, 0xE6))
                        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
                        .center()
                        .on_press(|s: &mut State| s.step_premium_showcase(-1))
                        .child(text("‹").font(TextStyle::new(20.0, 600.0)).color(Color::WHITE)),
                )
                .child(
                    el().absolute(338.0, 124.0)
                        .key("prem-next")
                        .role("button")
                        .label("Следующая функция")
                        .size(32.0, 32.0)
                        .radius(16.0)
                        .fill(Color::srgba_u8(0x15, 0x18, 0x1F, 0xCC))
                        .hover(Color::srgba_u8(0x23, 0x28, 0x33, 0xE6))
                        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
                        .center()
                        .on_press(|s: &mut State| s.step_premium_showcase(1))
                        .child(text("›").font(TextStyle::new(20.0, 600.0)).color(Color::WHITE)),
                );
        }
        frame
    } else {
        el().w_full()
            .h(280.0)
            .radius(14.0)
            .fill(Color::srgb_u8(0x0E, 0x10, 0x16))
            .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
            .center()
            .child(
                text("Загрузка возможностей Telegram Premium…")
                    .font(type_::LABEL)
                    .color(t.text_secondary),
            )
    };

    let (title, desc) = item
        .map(|it| (it.title.clone(), it.description.clone()))
        .unwrap_or_else(|| ("Telegram Premium".into(), String::new()));

    let max_dots = 7usize;
    let dots_row = if total > 1 {
        let start = idx
            .saturating_sub(max_dots / 2)
            .min(total.saturating_sub(max_dots));
        let end = (start + max_dots).min(total);
        let mut r = row().gap(6.0).center_y();
        for i in start..end {
            let active = i == idx;
            r = r.child(
                el().key(format!("prem-dot-{i}"))
                    .role("button")
                    .label(format!("Слайд {}", i + 1))
                    .size(if active { 18.0 } else { 6.0 }, 6.0)
                    .radius(3.0)
                    .fill(if active {
                        Color::srgb_u8(0x7C, 0x6F, 0xF7)
                    } else {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x20)
                    })
                    .on_press(move |s: &mut State| {
                        s.profile.premium_showcase_idx = i;
                        s.sync_premium_showcase_player();
                    }),
            );
        }
        Some(
            row().w_full()
                .pt(4.0)
                .center()
                .gap(10.0)
                .child(r)
                .child(
                    el().px(7.0)
                        .h(18.0)
                        .radius(9.0)
                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07))
                        .center()
                        .child(
                            text(format!("{} / {total}", idx + 1))
                                .font(TextStyle::new(10.5, 600.0))
                                .color(t.text_secondary),
                        ),
                ),
        )
    } else {
        None
    };

    let cta_label = if !s.profile.premium_monthly_price.is_empty() {
        format!("Подключить за {}", s.profile.premium_monthly_price)
    } else {
        "Закрыть".into()
    };

    let mut body = col()
        .w_full()
        .px(12.0)
        .pt(6.0)
        .gap(8.0)
        .items_center()
        .child(
            text(title)
                .w(340.0)
                .font(TextStyle::new(20.0, 700.0))
                .color(t.text)
                .wrap(),
        );
    if !desc.is_empty() {
        body = body.child(
            text(desc)
                .w(340.0)
                .font(TextStyle::new(13.0, 400.0))
                .color(t.text_secondary)
                .wrap(),
        );
    }
    if let Some(d) = dots_row {
        body = body.child(d);
    }

    let card = col()
        .key("premium-showcase-card")
        .w(412.0)
        .padding(16.0)
        .gap(12.0)
        .radius(18.0)
        .continuous_corners()
        .fill(Color::srgb_u8(0x15, 0x18, 0x1F))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
        .shadow(16.0, 44.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x72))
        .on_press(|_: &mut State| {})
        .child(header)
        .child(video_frame)
        .child(body)
        .child(
            el().key("prem-showcase-cta")
                .role("button")
                .label(cta_label.clone())
                .w_full()
                .h(42.0)
                .mt(2.0)
                .radius(12.0)
                .fill(Color::srgb_u8(0x7C, 0x6F, 0xF7))
                .hover(Color::srgb_u8(0x8D, 0x82, 0xFA))
                .press_scale(0.97)
                .motion(motion::SNAPPY)
                .center()
                .on_press(|s: &mut State| {
                    s.close_premium_showcase();
                })
                .child(
                    text(cta_label)
                        .font(TextStyle::new(14.0, 700.0))
                        .color(Color::WHITE),
                ),
        );

    el().key("premium-showcase-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x72))
        .center()
        .on_press(|s: &mut State| s.close_premium_showcase())
        .child(card)
}
