use super::*;

pub fn gift_modal(s: &State, chat_id: i64, idx: usize) -> Option<El> {
    let t = tok::theme(true);
    let (_, list) = s.profile.gifts.get(&chat_id)?;
    let g = list.get(idx)?;

    let visual = if let Some(p) = &g.sticker_path
        && let Some(pix) = s.media.lottie.pixels(p)
    {
        el().size(120.0, 120.0).pixels_fit(pix, SurfaceFit::ScaleDown)
    } else if let Some(p) = &g.sticker_path
        && s.media.lottie.is_raster_failed(p)
        && let Some(ctrl) = s.media.lottie.control(p)
    {
        el().size(120.0, 120.0)
            .child(lottie_fit(&ctrl, VectorFit::Contain).w_full().h_full())
    } else if let Some(p) = &g.thumb_path
        && let Some(decoded) = s.media.images.get(p, true).or_else(|| s.media.images.get(p, false))
    {
        el().size(120.0, 120.0)
            .radius(16.0)
            .clip_rounded(16.0)
            .pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown)
    } else {
        el().size(120.0, 120.0)
            .center()
            .child(text(g.emoji.clone()).font(type_::TITLE).color(t.text))
    };

    let title = if g.is_upgraded && g.number > 0 {
        format!("{} #{}", g.title, g.number)
    } else {
        g.title.clone()
    };

    let is_anon = g.is_private || (g.sender_user_id.is_none() && g.sender_chat_id.is_none());
    let sender_row = if is_anon {
        row()
            .gap(8.0)
            .center_y()
            .child(
                el().size(24.0, 24.0)
                    .radius(12.0)
                    .fill(tg_blue())
                    .center()
                    .child(text("?").font(type_::LABEL).color(Color::WHITE)),
            )
            .child(text("Аноним").font(type_::BODY).color(tg_blue()))
    } else if let Some(uid) = g.sender_user_id {
        let name = s
            .profile
            .user_names
            .get(&uid)
            .cloned()
            .unwrap_or_else(|| "Пользователь".into());
        let avatar_path = s
            .sidebar
            .chats
            .values()
            .find(|c| c.user_id == Some(uid))
            .and_then(|c| c.photo_path.as_ref());
        let avatar = if let Some(p) = avatar_path
            && let Some(decoded) = s.media.images.get(p, true)
        {
            el().size(24.0, 24.0)
                .radius(12.0)
                .clip_rounded(12.0)
                .pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown)
        } else {
            let ch = name
                .chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .to_string();
            el().size(24.0, 24.0)
                .radius(12.0)
                .fill(tg_blue())
                .center()
                .child(text(ch).font(type_::LABEL).color(Color::WHITE))
        };
        row()
            .role("button")
            .label(format!("Открыть профиль {name}"))
            .gap(8.0)
            .px(6.0)
            .py(2.0)
            .radius(8.0)
            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
            .center_y()
            .on_press(move |s: &mut State| s.open_profile_by_user_id(uid))
            .child(avatar)
            .child(text(name).font(type_::BODY).color(tg_blue()).truncate())
    } else {
        let cid = g.sender_chat_id.unwrap_or(0);
        let name = s
            .sidebar
            .chats
            .get(&cid)
            .map(|c| c.title.clone())
            .unwrap_or_else(|| "Чат".into());
        let avatar = if let Some(p) = s.sidebar.chats.get(&cid).and_then(|c| c.photo_path.as_ref())
            && let Some(decoded) = s.media.images.get(p, true)
        {
            el().size(24.0, 24.0)
                .radius(12.0)
                .clip_rounded(12.0)
                .pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown)
        } else {
            let ch = name
                .chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .to_string();
            el().size(24.0, 24.0)
                .radius(12.0)
                .fill(tg_blue())
                .center()
                .child(text(ch).font(type_::LABEL).color(Color::WHITE))
        };
        row()
            .role("button")
            .label(format!("Открыть профиль {name}"))
            .gap(8.0)
            .px(6.0)
            .py(2.0)
            .radius(8.0)
            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
            .center_y()
            .on_press(move |s: &mut State| s.open_profile_by_chat(cid))
            .child(avatar)
            .child(text(name).font(type_::BODY).color(tg_blue()).truncate())
    };

    let rarity_row = |name: &str, pm: i32| -> El {
        let mut r = row().gap(6.0).center_y().child(
            text(name.to_string())
                .font(type_::BODY)
                .color(t.text),
        );
        if pm > 0 {
            let pct = if pm % 10 == 0 {
                format!("{}%", pm / 10)
            } else {
                format!("{:.1}%", pm as f32 / 10.0)
            };
            r = r.child(
                el().px(6.0)
                    .h(18.0)
                    .radius(9.0)
                    .fill(tg_blue().alpha(0.22))
                    .center()
                    .child(
                        text(pct)
                            .font(TextStyle::new(10.5, 600.0))
                            .color(tg_blue()),
                    ),
            );
        }
        r
    };

    let mut info_rows: Vec<(&str, El)> = Vec::new();

    if !g.owner_address.is_empty() {
        let short_addr = if g.owner_address.len() > 22 {
            format!("{}…{}", &g.owner_address[..12], &g.owner_address[g.owner_address.len() - 6..])
        } else {
            g.owner_address.clone()
        };
        info_rows.push((
            "Владелец",
            text(short_addr)
                .font(TextStyle::new(12.5, 500.0))
                .color(t.text)
                .truncate(),
        ));
    } else if !g.owner_name.is_empty() {
        info_rows.push((
            "Владелец",
            text(g.owner_name.clone()).font(type_::BODY).color(t.text),
        ));
    }

    info_rows.push((if g.is_upgraded { "Telegram" } else { "От" }, sender_row));

    if !g.model_name.is_empty() {
        info_rows.push(("Модель", rarity_row(&g.model_name, g.model_rarity_pm)));
    }
    if !g.backdrop_name.is_empty() {
        info_rows.push(("Фон", rarity_row(&g.backdrop_name, g.backdrop_rarity_pm)));
    }
    if !g.symbol_name.is_empty() {
        info_rows.push(("Узор", rarity_row(&g.symbol_name, g.symbol_rarity_pm)));
    }
    if g.value_amount > 0 && !g.value_currency.is_empty() {
        let amount_str = format!("~{:.2} {}", g.value_amount as f64 / 100.0, g.value_currency);
        info_rows.push(("Ценность", text(amount_str).font(type_::BODY).color(t.text)));
    }
    if g.total_upgraded_count > 0 && g.max_upgraded_count > 0 {
        info_rows.push((
            "Количество",
            text(format!(
                "{} / {} выпущен",
                g.total_upgraded_count, g.max_upgraded_count
            ))
            .font(type_::BODY)
            .color(t.text),
        ));
    }

    let date_str = format::format_date_time(g.date);
    if !date_str.is_empty() && !g.is_upgraded {
        info_rows.push(("Дата", text(date_str).font(type_::BODY).color(t.text)));
    }

    if g.star_count > 0 {
        info_rows.push((
            "Стоимость",
            text(format!("★ {}", g.star_count))
                .font(type_::BODY)
                .color(t.text),
        ));
    }

    if !g.text.is_empty() {
        info_rows.push((
            "Сообщение",
            text(g.text.clone()).font(type_::BODY).color(t.text),
        ));
    }

    let mut table = col()
        .w_full()
        .radius(12.0)
        .clip_rounded(12.0)
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
        .fill(Color::srgba_u8(0x16, 0x18, 0x20, 0xF0));
    for (idx, (label, val)) in info_rows.into_iter().enumerate() {
        table = table.child(gift_info_row(label, val, t, idx > 0));
    }

    let rgb_to_color = |rgb: u32| {
        Color::srgb_u8(
            ((rgb >> 16) & 0xFF) as u8,
            ((rgb >> 8) & 0xFF) as u8,
            (rgb & 0xFF) as u8,
        )
    };
    let mut header_hero = col()
        .w_full()
        .px(20.0)
        .pt(14.0)
        .pb(18.0)
        .gap(6.0)
        .items_center();
    if let (Some(c1), Some(c2)) = (g.backdrop_center_rgb, g.backdrop_edge_rgb) {
        header_hero = header_hero.linear_gradient(
            std::f32::consts::PI,
            [(0.0, rgb_to_color(c1)), (1.0, rgb_to_color(c2))],
        );
    }
    if let Some(sp) = &g.symbol_thumb_path
        && let Some(dec) = s.media.images.get(sp, true).or_else(|| s.media.images.get(sp, false))
    {
        for (px, py, sz, rot) in [
            (28.0, 26.0, 26.0, -0.35),
            (318.0, 28.0, 28.0, 0.30),
            (64.0, 106.0, 24.0, 0.25),
            (286.0, 114.0, 26.0, -0.28),
            (24.0, 178.0, 24.0, 0.22),
            (324.0, 182.0, 22.0, -0.30),
            (116.0, 32.0, 22.0, -0.20),
            (242.0, 36.0, 22.0, 0.20),
        ] {
            header_hero = header_hero.child(
                el().absolute(px, py)
                    .size(sz, sz)
                    .opacity(0.18)
                    .rotate(rot)
                    .pixels_fit(&dec.pixels, SurfaceFit::ScaleDown)
                    .a11y_hidden(),
            );
        }
    }
    header_hero = header_hero
        .child(
            row().w_full().justify_end().child(
                el().key("gift-modal-close")
                    .role("button")
                    .label("Закрыть")
                    .size(28.0, 28.0)
                    .radius(14.0)
                    .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x28))
                    .hover(Color::srgba_u8(0x00, 0x00, 0x00, 0x40))
                    .center()
                    .child(text("✕").font(type_::LABEL).color(Color::WHITE))
                    .on_press(|s: &mut State| s.profile.selected_gift = None),
            ),
        )
        .child(visual)
        .child(
            text(title)
                .font(TextStyle::new(20.0, 700.0))
                .color(Color::WHITE),
        );
    if !g.model_name.is_empty() {
        header_hero = header_hero.child(
            text(g.model_name.clone())
                .font(TextStyle::new(13.0, 500.0))
                .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xD8)),
        );
    }

    let on_sale_gram = if g.resale_gram_amount > 0 {
        Some(g.resale_gram_amount as f64 / 1_000_000_000.0)
    } else if g.resale_gram_cent_price > 0 {
        Some(g.resale_gram_cent_price as f64 / 100.0)
    } else {
        None
    };
    let on_sale_stars = (g.resale_star_price > 0 && !g.resale_gram_only).then_some(g.resale_star_price);
    if let Some(grams) = on_sale_gram {
        let gtxt = if (grams - grams.round()).abs() < 0.001 {
            format!("{:.0}", grams.round())
        } else {
            format!("{grams:.2}")
        };
        header_hero = header_hero.child(
            row()
                .px(10.0)
                .h(22.0)
                .gap(4.0)
                .radius(11.0)
                .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x38))
                .center_y()
                .child(text("В продаже за").font(TextStyle::new(11.5, 600.0)).color(Color::WHITE))
                .child(crate::profile_panel::gram_gem_icon(12.0, Color::WHITE))
                .child(text(gtxt).font(TextStyle::new(11.5, 700.0)).color(Color::WHITE)),
        );
    } else if let Some(st) = on_sale_stars {
        header_hero = header_hero.child(
            el().px(10.0)
                .h(22.0)
                .radius(11.0)
                .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x38))
                .center()
                .child(
                    text(format!("В продаже за ★ {st}"))
                        .font(TextStyle::new(11.5, 700.0))
                        .color(Color::WHITE),
                ),
        );
    }

    let mut inner_col = col()
        .w_full()
        .shrink()
        .min_h(0.0)
        .scroll(rune::ScrollSpec::default())
        .px(16.0)
        .py(14.0)
        .gap(10.0)
        .child(table);
    if !g.gift_address.is_empty() {
        let ton_url = format!("https://tonviewer.com/{}", g.gift_address);
        inner_col = inner_col.child(
            row()
                .w_full()
                .center()
                .gap(4.0)
                .child(
                    text("Подарок хранится в блокчейне TON.")
                        .font(TextStyle::new(11.5, 400.0))
                        .color(t.text_secondary),
                )
                .child(
                    el().key("gift-tonviewer-link")
                        .role("button")
                        .label("Посмотреть в блокчейне TON")
                        .on_press(move |_s: &mut State, tx: &mut rune::Tx| {
                            let _ = tx.open_url(&ton_url);
                        })
                        .child(
                            text("Посмотреть ›")
                                .font(TextStyle::new(11.5, 600.0))
                                .color(tg_blue()),
                        ),
                ),
        );
    }

    let slug_name = g.slug_name.clone();
    let uses_on_chain = g.uses_on_chain_resale;
    let gram_amt = g.resale_gram_amount;
    let gram_cent = g.resale_gram_cent_price;
    let star_price = g.resale_star_price;
    let gram_only = g.resale_gram_only;

    let footer_btn = if let Some(grams) = on_sale_gram
        && !slug_name.is_empty()
    {
        let gtxt = if (grams - grams.round()).abs() < 0.001 {
            format!("{:.0} GRAM", grams.round())
        } else {
            format!("{grams:.2} GRAM")
        };
        let buy_lbl = format!("Купить за {gtxt}");
        el().key("gift-modal-buy-gram")
            .role("button")
            .label(buy_lbl)
            .w_full()
            .h(38.0)
            .radius(10.0)
            .fill(tg_blue())
            .hover(tg_blue().alpha(0.88))
            .press_scale(0.97)
            .motion(motion::SNAPPY)
            .center()
            .on_press(move |s: &mut State| {
                let Some(me_id) = s.settings.me.as_ref().map(|m| m.id) else {
                    s.toast("Войдите в аккаунт для покупки.".into());
                    return;
                };
                if uses_on_chain && gram_amt > 0 {
                    if let Some(td) = &s.td {
                        td.get_gift_on_chain_purchase_transaction(
                            &slug_name, me_id, gram_amt, "", false,
                        );
                    }
                    s.toast("Запрос ончейн-счёта TON…".into());
                } else if gram_cent > 0 {
                    if let Some(td) = &s.td {
                        td.send_resold_gift_gram(&slug_name, me_id, gram_cent, "", false);
                    }
                } else if !gram_only
                    && star_price > 0
                    && let Some(td) = &s.td
                {
                    td.send_resold_gift(&slug_name, me_id, star_price, "", false);
                }
            })
            .child(
                row()
                    .gap(5.0)
                    .center_y()
                    .child(text("Купить за").font(TextStyle::new(13.5, 600.0)).color(Color::WHITE))
                    .child(crate::profile_panel::gram_gem_icon(14.0, Color::WHITE))
                    .child(text(gtxt).font(TextStyle::new(13.5, 700.0)).color(Color::WHITE)),
            )
    } else if let Some(st) = on_sale_stars
        && !slug_name.is_empty()
    {
        let buy_lbl = format!("Купить за ★ {st}");
        el().key("gift-modal-buy-stars")
            .role("button")
            .label(buy_lbl.clone())
            .w_full()
            .h(38.0)
            .radius(10.0)
            .fill(tg_blue())
            .hover(tg_blue().alpha(0.88))
            .press_scale(0.97)
            .motion(motion::SNAPPY)
            .center()
            .on_press(move |s: &mut State| {
                let Some(me_id) = s.settings.me.as_ref().map(|m| m.id) else {
                    s.toast("Войдите в аккаунт для покупки.".into());
                    return;
                };
                if let Some(td) = &s.td {
                    td.send_resold_gift(&slug_name, me_id, st, "", false);
                }
            })
            .child(text(buy_lbl).font(TextStyle::new(13.5, 600.0)).color(Color::WHITE))
    } else {
        el().key("gift-modal-ok")
            .role("button")
            .label("OK")
            .w_full()
            .h(38.0)
            .radius(10.0)
            .fill(tg_blue())
            .hover(tg_blue().alpha(0.88))
            .press_scale(0.97)
            .motion(motion::SNAPPY)
            .center()
            .child(text("OK").font(type_::BODY).color(Color::WHITE))
            .on_press(|s: &mut State| s.profile.selected_gift = None)
    };

    let card = col()
        .key("gift-modal-card")
        .w(376.0)
        .max_h(640.0)
        .radius(18.0)
        .clip_rounded(18.0)
        .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
        .shadow(16.0, 44.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x66))
        .transition(Transition::scale(0.92).combined(Transition::opacity()))
        .motion(motion::SNAPPY)
        .on_press(|_s: &mut State| {})
        .child(header_hero)
        .child(inner_col)
        .child(
            el().w_full()
                .px(16.0)
                .py(12.0)
                .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x18))
                .child(footer_btn),
        );

    Some(
        el().key("gift-modal-backdrop")
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0xA8))
            .transition(Transition::opacity())
            .motion(motion::SNAPPY)
            .center()
            .on_press(|s: &mut State| s.profile.selected_gift = None)
            .child(card),
    )
}

fn gift_info_row(label: &str, value: El, t: Theme, top_border: bool) -> El {
    let r = row()
        .w_full()
        .min_h(40.0)
        .child(
            el().w(104.0)
                .px(12.0)
                .py(8.0)
                .center_y()
                .child(text(label.to_string()).font(type_::LABEL).color(t.text_secondary)),
        )
        .child(
            el().w(1.0)
                .h_full()
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E)),
        )
        .child(
            el().grow(1.0)
                .shrink()
                .min_w(0.0)
                .px(12.0)
                .py(8.0)
                .center_y()
                .child(value),
        );
    if top_border {
        col()
            .w_full()
            .child(
                el().w_full()
                    .h(1.0)
                    .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E)),
            )
            .child(r)
    } else {
        r
    }
}
