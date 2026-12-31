use super::*;

fn format_fragment_date(ts: i64) -> String {
    if ts <= 0 {
        return String::new();
    }
    let dt = format::format_date_time(ts);
    // Keep just the date part if format_date_time includes time.
    dt.split(',').next().unwrap_or(&dt).trim().to_string()
}

fn format_fiat_amount(currency: &str, amount: i64) -> String {
    if amount <= 0 || currency.is_empty() {
        return String::new();
    }
    let v = amount as f64 / 100.0;
    match currency {
        "USD" => format!("{v:.2} $"),
        "EUR" => format!("{v:.2} €"),
        "RUB" => format!("{v:.2} ₽"),
        other => format!("{v:.2} {other}"),
    }
}

fn build_winding_at_svg(progress: f32) -> String {
    use std::fmt::Write;
    let cx = 46.0_f32;
    let cy = 46.0_f32;
    let mut pts: Vec<(f32, f32)> = Vec::with_capacity(96);

    // Phase 1: inner "a" loop (counter-clockwise circle, radius 11.5).
    let inner_r = 11.5_f32;
    let inner_steps = 32usize;
    for i in 0..=inner_steps {
        let a = -0.25 + (i as f32 / inner_steps as f32) * std::f32::consts::TAU;
        pts.push((cx + inner_r * a.cos(), cy + inner_r * a.sin()));
    }

    // Phase 2: short dip/tail on right side connecting into the outer spiral.
    let outer_start = (cx + inner_r * (-0.25_f32).cos(), cy + inner_r * (-0.25_f32).sin());
    let connect_steps = 10usize;
    for i in 1..=connect_steps {
        let f = i as f32 / connect_steps as f32;
        let x = outer_start.0 + f * 10.5;
        let y = outer_start.1 + (1.0 - (f * std::f32::consts::FRAC_PI_2).cos()) * 8.0;
        pts.push((x, y));
    }

    // Phase 3: outer "@" spiral wrapping around the top, left, and bottom.
    let spiral_steps = 56usize;
    let start_angle = 0.25_f32;
    let end_angle = -std::f32::consts::TAU * 0.90;
    for i in 1..=spiral_steps {
        let f = i as f32 / spiral_steps as f32;
        let a = start_angle + (end_angle - start_angle) * f;
        let r = 21.5 + f * 2.5;
        pts.push((cx + r * a.cos(), cy + r * a.sin()));
    }

    let count = ((pts.len() as f32) * progress.clamp(0.02, 1.0)).round() as usize;
    let count = count.max(2).min(pts.len());
    let mut d = String::with_capacity(count * 16);
    for (i, (x, y)) in pts[..count].iter().enumerate() {
        if i == 0 {
            let _ = write!(d, "M{x:.1} {y:.1}");
        } else {
            let _ = write!(d, " L{x:.1} {y:.1}");
        }
    }
    d
}

pub fn collectible_modal(s: &State, t: Theme) -> El {
    let Some(data) = &s.profile.collectible_modal else {
        return el().size(0.0, 0.0);
    };

    // Unigram-style smooth stroke draw-in (the "@" winds itself into a spiral).
    let elapsed = s
        .profile
        .collectible_spin_start
        .map_or(1.0, |st| st.elapsed().as_secs_f32());
    let duration = 1.15_f32;
    let p = (elapsed / duration).clamp(0.0, 1.0);
    let eased = 1.0 - (1.0 - p).powi(3);
    let pop_scale = if p < 1.0 {
        0.92 + 0.08 * eased
    } else {
        1.0
    };

    let coin_inner = if data.is_username {
        let path_d = build_winding_at_svg(eased);
        let shape = Shape::new()
            .view_box(92.0, 92.0)
            .stroke_svg(&path_d, 6.2, LineCap::Round, Color::WHITE);
        el().size(92.0, 92.0).shape(shape).a11y_hidden()
    } else {
        text("#")
            .font(TextStyle::new(50.0, 700.0))
            .color(Color::WHITE)
    };

    let coin = el()
        .key("collectible-coin")
        .role("button")
        .label("Повторить анимацию значка")
        .size(92.0, 92.0)
        .radius(46.0)
        .fill(Color::srgb_u8(0x64, 0xA8, 0xEE))
        .border(2.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x26))
        .scale(pop_scale)
        .center()
        .on_press(|s: &mut State| {
            s.profile.collectible_spin_start = Some(std::time::Instant::now());
        })
        .child(coin_inner);

    let chat = s.sidebar.chats.get(&data.chat_id);
    let owner_name = chat
        .map(|c| c.title.clone())
        .unwrap_or_else(|| "Пользователь".into());
    let owner_av = if let Some(p) = chat.and_then(|c| c.photo_path.as_ref())
        && let Some(dec) = s
            .media
            .images
            .get(p, true)
            .or_else(|| s.media.images.get(p, false))
    {
        el().size(22.0, 22.0)
            .radius(11.0)
            .clip_rounded(11.0)
            .pixels_fit(&dec.pixels, SurfaceFit::ScaleDown)
    } else {
        let ch = owner_name
            .chars()
            .next()
            .unwrap_or('?')
            .to_uppercase()
            .to_string();
        el().size(22.0, 22.0)
            .radius(11.0)
            .fill(tg_blue())
            .center()
            .child(text(ch).font(TextStyle::new(10.5, 700.0)).color(Color::WHITE))
    };

    let display_val = if data.is_username {
        format!("@{}", data.value)
    } else {
        data.value.clone()
    };
    let headline = if data.is_username {
        format!("{display_val} — коллекционное имя пользователя, принадлежащее")
    } else {
        format!("{display_val} — коллекционный номер, принадлежащий")
    };

    let frag_url = data.url.clone();
    let copy_link = if data.is_username {
        format!("https://t.me/{}", data.value)
    } else {
        data.url.clone()
    };

    let crypto_val = if data.cryptocurrency_amount > 0 {
        let divisor = match data.cryptocurrency.as_str() {
            "TON" | "GRAM" => 1_000_000_000.0,
            _ => 100.0,
        };
        let v = data.cryptocurrency_amount as f64 / divisor;
        if (v - v.round()).abs() < 0.001 {
            format!("{:.0}", v.round())
        } else {
            format!("{v:.2}")
        }
    } else {
        String::new()
    };
    let fiat_str = format_fiat_amount(&data.currency, data.amount);
    let date_str = format_fragment_date(data.purchase_date);

    let info_block = if data.loaded && !crypto_val.is_empty() {
        let mut r = row()
            .w_full()
            .center()
            .gap(4.0)
            .flex_wrap()
            .child(
                text(format!("Приобретено на Fragment {date_str} за"))
                    .font(TextStyle::new(12.5, 400.0))
                    .color(t.text_secondary),
            )
            .child(crate::profile_panel::gram_gem_icon(13.0, tg_blue()))
            .child(
                text(crypto_val)
                    .font(TextStyle::new(12.5, 700.0))
                    .color(t.text),
            );
        if !fiat_str.is_empty() {
            r = r.child(
                text(format!("({fiat_str})"))
                    .font(TextStyle::new(12.5, 400.0))
                    .color(t.text_secondary),
            );
        }
        r
    } else if data.loaded {
        row().w_full().center().child(
            text("Это коллекционное имя зарегистрировано на Fragment.")
                .w(290.0)
                .font(TextStyle::new(12.5, 400.0))
                .color(t.text_secondary)
                .wrap(),
        )
    } else {
        row().w_full().center().child(
            text("Загрузка данных с Fragment…")
                .font(TextStyle::new(12.5, 400.0))
                .color(t.text_secondary),
        )
    };

    let card = col()
        .key("collectible-modal-card")
        .w(348.0)
        .padding(20.0)
        .gap(14.0)
        .radius(18.0)
        .continuous_corners()
        .fill(Color::srgb_u8(0x16, 0x19, 0x20))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
        .shadow(16.0, 44.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x72))
        .on_press(|_: &mut State| {})
        .child(
            row().w_full().justify_end().child(
                el().key("collectible-close")
                    .role("button")
                    .label("Закрыть")
                    .size(28.0, 28.0)
                    .radius(14.0)
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                    .center()
                    .on_press(|s: &mut State| s.close_collectible_modal())
                    .child(text("✕").font(type_::LABEL).color(t.text_secondary)),
            ),
        )
        .child(row().w_full().center().child(coin))
        .child(
            col()
                .w_full()
                .gap(8.0)
                .child(
                    row().w_full().center().child(
                        text(headline)
                            .w(296.0)
                            .font(TextStyle::new(17.5, 700.0))
                            .color(t.text)
                            .wrap(),
                    ),
                )
                .child(
                    row().w_full().center().child(
                        row()
                            .h(28.0)
                            .pl(4.0)
                            .pr(10.0)
                            .gap(6.0)
                            .radius(14.0)
                            .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                            .center_y()
                            .child(owner_av)
                            .child(
                                text(owner_name)
                                    .font(TextStyle::new(12.5, 600.0))
                                    .color(Color::srgb_u8(0xD8, 0xA4, 0x6E)),
                            ),
                    ),
                ),
        )
        .child(info_block)
        .child(
            el().key("collectible-more-btn")
                .role("button")
                .label("Подробнее на Fragment")
                .w_full()
                .h(40.0)
                .radius(11.0)
                .fill(tg_blue())
                .hover(tg_blue().alpha(0.88))
                .press_scale(0.97)
                .motion(motion::SNAPPY)
                .center()
                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                    if !frag_url.is_empty() {
                        let _ = tx.open_url(&frag_url);
                    } else {
                        s.toast("Ссылка Fragment недоступна".into());
                    }
                })
                .child(
                    text("Подробнее")
                        .font(TextStyle::new(13.5, 700.0))
                        .color(Color::WHITE),
                ),
        )
        .child(
            row().w_full().center().child(
                el().key("collectible-copy-btn")
                    .role("button")
                    .label("Копировать ссылку")
                    .px(12.0)
                    .h(28.0)
                    .radius(8.0)
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07))
                    .center()
                    .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                        tx.copy(&copy_link);
                        s.toast("Ссылка скопирована".into());
                    })
                    .child(
                        text("Копировать ссылку")
                            .font(TextStyle::new(13.0, 500.0))
                            .color(tg_blue()),
                    ),
            ),
        );

    el().key("collectible-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x6A))
        .backdrop_blur(BackdropBlur::new(14.0))
        .center()
        .on_press(|s: &mut State| s.close_collectible_modal())
        .child(card)
}
