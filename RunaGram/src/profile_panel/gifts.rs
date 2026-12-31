use super::*;
use super::tabs::empty_state;

fn format_compact_count(n: i32) -> String {
    if n >= 1_000_000 {
        format!("{}M", n / 1_000_000)
    } else if n >= 1_000 {
        format!("{}K", n / 1_000)
    } else {
        n.to_string()
    }
}

fn gift_filter_key(g: &GiftItem) -> String {
    if !g.is_upgraded {
        "__regular__".into()
    } else if !g.title.is_empty() {
        g.title.clone()
    } else {
        "__upgraded__".into()
    }
}

pub(super) fn gifts_grid(s: &State, t: Theme, chat_id: i64) -> El {
    let Some((_, list)) = s.profile.gifts.get(&chat_id) else {
        return empty_state("Подарков пока нет", t);
    };
    if list.is_empty() {
        return empty_state("Подарков пока нет", t);
    }

    // Build filter chips from the actual gifts of this chat.
    let mut chip_order: Vec<(Option<String>, String)> = vec![(None, "Все подарки".into())];
    let mut seen_titles = std::collections::HashSet::new();
    let mut has_regular = false;
    for g in list {
        if !g.is_upgraded {
            has_regular = true;
            continue;
        }
        if !g.title.is_empty() && seen_titles.insert(g.title.clone()) && chip_order.len() < 8 {
            chip_order.push((Some(g.title.clone()), g.title.clone()));
        }
    }
    if has_regular && chip_order.len() > 1 {
        chip_order.push((Some("__regular__".into()), "Не улучшенные".into()));
    }

    let active_filter = s
        .profile
        .gift_filter
        .as_deref()
        .filter(|f| chip_order.iter().any(|(k, _)| k.as_deref() == Some(*f)))
        .map(str::to_string);

    let filtered_indices: Vec<usize> = list
        .iter()
        .enumerate()
        .filter(|(_, g)| match active_filter.as_deref() {
            None => true,
            Some(f) => gift_filter_key(g) == f,
        })
        .map(|(i, _)| i)
        .collect();

    let mut wrapper = col().w_full().min_w(0.0).gap(10.0);
    if chip_order.len() > 1 {
        let mut chips_row = row().key("gift-filter-bar").w_full().gap(6.0).flex_wrap().center();
        for (idx, (key, label)) in chip_order.into_iter().enumerate() {
            let is_active = active_filter == key;
            let key_set = key.clone();
            chips_row = chips_row.child(
                el().key(format!("gfilter-{idx}"))
                    .role("button")
                    .label(label.clone())
                    .h(26.0)
                    .px(12.0)
                    .radius(13.0)
                    .fill(if is_active {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x13)
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover(if is_active {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x18)
                    } else {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07)
                    })
                    .press_scale(0.96)
                    .motion(motion::SNAPPY)
                    .center()
                    .on_press(move |s: &mut State| {
                        s.profile.gift_filter = key_set.clone();
                    })
                    .child(
                        text(label)
                            .font(TextStyle::new(12.0, if is_active { 600.0 } else { 400.0 }))
                            .color(if is_active {
                                t.text
                            } else {
                                t.text_secondary
                            }),
                    ),
            );
        }
        wrapper = wrapper.child(chips_row);
    }

    s.media.lottie.begin_visible_frame();
    let row_count = filtered_indices.len().div_ceil(5);
    let active_clone = active_filter.clone();
    let vgrid = col()
        .key(format!("gifts-vgrid-{chat_id}"))
        .w_full()
        .min_w(0.0)
        .gap(8.0)
        .growth(GrowthSpec::default())
        .virtual_rows(
            row_count,
            140.0,
            move |_s: &State, row_idx| format!("gift-row-{chat_id}-{row_idx}").into(),
            move |s: &State, row_idx| {
                let Some((_, list)) = s.profile.gifts.get(&chat_id) else {
                    return el().h(132.0);
                };
                let indices: Vec<usize> = list
                    .iter()
                    .enumerate()
                    .filter(|(_, g)| match active_clone.as_deref() {
                        None => true,
                        Some(f) => gift_filter_key(g) == f,
                    })
                    .map(|(i, _)| i)
                    .collect();
                let start = row_idx * 5;
                if start >= indices.len() {
                    return el().h(132.0);
                }
                let end = (start + 5).min(indices.len());
                let t = rune::tok::theme(true);
                let mut r = row().w_full().min_w(0.0).gap(8.0);
                for &orig_idx in &indices[start..end] {
                    r = r.child(gift_card(s, t, &list[orig_idx], orig_idx));
                }
                for _ in (end - start)..5 {
                    r = r.child(el().grow(1.0).shrink().min_w(0.0));
                }
                r
            },
        );
    wrapper.child(vgrid)
}

fn gift_card(s: &State, t: Theme, g: &GiftItem, idx: usize) -> El {
    if let Some(p) = &g.sticker_path {
        s.media.lottie.note_visible(p);
    }
    let visual = if let Some(p) = &g.sticker_path
        && let Some(pix) = s.media.lottie.pixels(p)
    {
        el().size(78.0, 78.0).pixels_fit(pix, SurfaceFit::ScaleDown)
    } else if let Some(p) = &g.thumb_path
        && let Some(decoded) = s.media.images.get(p, true).or_else(|| s.media.images.get(p, false))
    {
        el().size(78.0, 78.0)
            .radius(10.0)
            .clip_rounded(10.0)
            .pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown)
    } else {
        el().size(78.0, 78.0)
            .center()
            .child(text(g.emoji.clone()).font(TextStyle::new(40.0, 400.0)).color(t.text))
    };
    let live = g
        .sticker_path
        .as_ref()
        .is_some_and(|p| s.media.lottie.pixels(p).is_some());
    let visual = visual.key(if live {
        "gift-visual-live"
    } else {
        "gift-visual-static"
    });

    let mut card = col()
        .key(format!("gift-{idx}"))
        .role("button")
        .label(g.title.clone())
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h(132.0)
        .radius(10.0)
        .clip_rounded(10.0)
        .press_scale(0.96)
        .motion(motion::SNAPPY)
        .center()
        .on_press(move |s: &mut State| {
            s.profile.selected_gift = Some(idx);
        });
    if let (Some(c1), Some(c2)) = (g.backdrop_center_rgb, g.backdrop_edge_rgb) {
        let to_c = |rgb: u32| {
            Color::srgb_u8(
                ((rgb >> 16) & 0xFF) as u8,
                ((rgb >> 8) & 0xFF) as u8,
                (rgb & 0xFF) as u8,
            )
        };
        card = card.linear_gradient(std::f32::consts::PI, [(0.0, to_c(c1)), (1.0, to_c(c2))]);
    } else {
        card = card
            .fill(Color::srgb_u8(0x28, 0x2F, 0x3C))
            .hover(Color::srgb_u8(0x31, 0x39, 0x48));
    }

    // Subtle background pattern symbols for upgraded NFT gifts.
    if g.is_upgraded
        && let Some(sp) = &g.symbol_thumb_path
        && let Some(dec) = s.media.images.get(sp, true).or_else(|| s.media.images.get(sp, false))
    {
        for (px, py, sz, rot) in [
            (10.0, 20.0, 16.0, -0.35),
            (120.0, 48.0, 16.0, 0.28),
            (16.0, 96.0, 15.0, 0.22),
            (106.0, 100.0, 15.0, -0.25),
        ] {
            card = card.child(
                el().absolute(px, py)
                    .size(sz, sz)
                    .opacity(0.16)
                    .rotate(rot)
                    .pixels_fit(&dec.pixels, SurfaceFit::ScaleDown)
                    .a11y_hidden(),
            );
        }
    }

    // Top-left badge: NFT diamond for upgraded gifts, sender mini avatar or anon badge for regular gifts.
    if g.is_upgraded {
        card = card.child(
            el().absolute(6.0, 6.0)
                .size(16.0, 16.0)
                .radius(8.0)
                .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x26))
                .center()
                .a11y_hidden()
                .child(
                    text("◆")
                        .font(TextStyle::new(8.0, 700.0))
                        .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xDD)),
                ),
        );
    } else {
        let is_anon = g.is_private || (g.sender_user_id.is_none() && g.sender_chat_id.is_none());
        let badge = if is_anon {
            row()
                .absolute(6.0, 6.0)
                .h(20.0)
                .px(6.0)
                .gap(4.0)
                .radius(10.0)
                .fill(Color::srgba_u8(0x18, 0x1B, 0x22, 0xD0))
                .center_y()
                .a11y_hidden()
                .child(
                    text("?")
                        .font(TextStyle::new(10.0, 700.0))
                        .color(Color::srgba_u8(0xB8, 0xC0, 0xD0, 0xFF)),
                )
                .child(
                    text("Аноним")
                        .font(TextStyle::new(9.5, 600.0))
                        .color(Color::srgba_u8(0xB8, 0xC0, 0xD0, 0xFF)),
                )
        } else {
            let sender_id = g.sender_user_id.or(g.sender_chat_id).unwrap_or(0);
            let chat_opt = s.sidebar.chats.get(&sender_id);
            if let Some(ch) = chat_opt
                && let Some(p) = &ch.photo_path
                && let Some(dec) = s.media.images.get(p, true)
            {
                el().absolute(6.0, 6.0)
                    .size(20.0, 20.0)
                    .radius(10.0)
                    .clip_rounded(10.0)
                    .pixels_fit(&dec.pixels, SurfaceFit::ScaleDown)
                    .a11y_hidden()
            } else {
                let name = chat_opt
                    .map(|c| c.title.as_str())
                    .or_else(|| {
                        g.sender_user_id
                            .and_then(|uid| s.profile.user_names.get(&uid).map(String::as_str))
                    })
                    .unwrap_or("?");
                let init = name
                    .chars()
                    .next()
                    .unwrap_or('?')
                    .to_uppercase()
                    .to_string();
                let bg = crate::sidebar::peer_avatar_color(
                    sender_id,
                    chat_opt.map(|c| c.accent_color_id).unwrap_or(-1),
                );
                el().absolute(6.0, 6.0)
                    .size(20.0, 20.0)
                    .radius(10.0)
                    .fill(bg)
                    .center()
                    .a11y_hidden()
                    .child(
                        text(init)
                            .font(TextStyle::new(9.5, 700.0))
                            .color(Color::WHITE),
                    )
            }
        };
        card = card.child(badge);
    }

    let sale_gram = if g.resale_gram_amount > 0 {
        Some(g.resale_gram_amount as f64 / 1_000_000_000.0)
    } else if g.resale_gram_cent_price > 0 {
        Some(g.resale_gram_cent_price as f64 / 100.0)
    } else {
        None
    };
    let sale_stars = (g.resale_star_price > 0 && !g.resale_gram_only).then_some(g.resale_star_price);
    let is_for_sale = sale_gram.is_some() || sale_stars.is_some();

    // Top-right diagonal ribbon for upgraded NFT gifts ("продаётся" or supply count).
    if g.is_upgraded {
        let (ribbon_txt, ribbon_bg) = if is_for_sale {
            ("продаётся".to_string(), Color::srgb_u8(0x4C, 0xB9, 0x63))
        } else if g.total_upgraded_count > 0 {
            (
                format!("1 из {}", format_compact_count(g.total_upgraded_count)),
                Color::srgba_u8(0x00, 0x00, 0x00, 0x36),
            )
        } else if g.number > 0 {
            (
                format!("#{}", g.number),
                Color::srgba_u8(0x00, 0x00, 0x00, 0x36),
            )
        } else {
            ("NFT".into(), Color::srgba_u8(0x00, 0x00, 0x00, 0x36))
        };
        card = card.child(
            el().absolute(92.0, 14.0)
                .w(88.0)
                .h(18.0)
                .fill(ribbon_bg)
                .rotate(std::f32::consts::FRAC_PI_4)
                .center()
                .a11y_hidden()
                .child(
                    text(ribbon_txt)
                        .font(TextStyle::new(10.0, 700.0))
                        .color(Color::WHITE),
                ),
        );
    }

    card = card.child(visual);

    if let Some(grams) = sale_gram {
        let fmt_gram = {
            let n = grams.round() as i64;
            if (grams - n as f64).abs() < 0.001 {
                let s = n.to_string();
                let mut out = String::with_capacity(s.len() + s.len() / 3);
                for (i, ch) in s.chars().rev().enumerate() {
                    if i > 0 && i % 3 == 0 {
                        out.push(' ');
                    }
                    out.push(ch);
                }
                out.chars().rev().collect()
            } else {
                format!("{grams:.2}")
            }
        };
        card = card.child(
            el().absolute(0.0, 104.0).w_full().center().child(
                row()
                    .px(8.0)
                    .h(19.0)
                    .gap(4.0)
                    .radius(9.5)
                    .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x4E))
                    .center_y()
                    .child(super::icons::gram_gem_icon(11.0, Color::WHITE))
                    .child(
                        text(fmt_gram)
                            .font(TextStyle::new(10.5, 700.0))
                            .color(Color::WHITE),
                    ),
            ),
        );
    } else if let Some(stars) = sale_stars {
        card = card.child(
            el().absolute(0.0, 104.0).w_full().center().child(
                el().px(8.0)
                    .h(19.0)
                    .radius(9.5)
                    .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x4E))
                    .center()
                    .child(
                        text(format!("★ {stars}"))
                            .font(TextStyle::new(10.5, 700.0))
                            .color(Color::WHITE),
                    ),
            ),
        );
    } else if !g.is_upgraded && g.star_count > 0 {
        card = card.child(
            el().absolute(0.0, 104.0)
                .w_full()
                .center()
                .child(
                    el().px(8.0)
                        .h(18.0)
                        .radius(9.0)
                        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x42))
                        .center()
                        .child(
                            text(format!("★ {}", g.star_count))
                                .font(TextStyle::new(10.0, 600.0))
                                .color(Color::WHITE),
                        ),
                ),
        );
    }
    card
}
