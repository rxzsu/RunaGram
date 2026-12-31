use super::*;
use crate::tdlib::{AvailableGiftItem, PremiumGiftOption, ResoldGiftItem};
use rune::{ScrollSpec, text_input};

fn format_stars(n: i64) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

fn rgb_to_color(rgb: u32) -> Color {
    Color::srgb_u8(
        ((rgb >> 16) & 0xFF) as u8,
        ((rgb >> 8) & 0xFF) as u8,
        (rgb & 0xFF) as u8,
    )
}

fn format_rarity(pm: i32) -> String {
    if pm <= 0 {
        String::new()
    } else if pm % 10 == 0 {
        format!("{}%", pm / 10)
    } else {
        format!("{:.1}%", pm as f32 / 10.0)
    }
}

fn gift_visual_raw(
    s: &State,
    sticker_path: Option<&std::path::PathBuf>,
    thumb_path: Option<&std::path::PathBuf>,
    emoji: &str,
    size: f32,
    t: Theme,
) -> El {
    if let Some(p) = sticker_path {
        s.media.lottie.note_visible(p);
    }
    let visual = if let Some(p) = sticker_path
        && let Some(pix) = s.media.lottie.pixels(p)
    {
        el().size(size, size).pixels_fit(pix, SurfaceFit::ScaleDown)
    } else if let Some(p) = sticker_path
        && s.media.lottie.is_raster_failed(p)
        && let Some(ctrl) = s.media.lottie.control(p)
    {
        el().size(size, size)
            .child(lottie_fit(&ctrl, VectorFit::Contain).w_full().h_full())
    } else if let Some(p) = thumb_path
        && let Some(decoded) = s
            .media
            .images
            .get(p, true)
            .or_else(|| s.media.images.get(p, false))
    {
        el().size(size, size)
            .radius(10.0)
            .clip_rounded(10.0)
            .pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown)
    } else {
        let font_sz = (size * 0.52).round();
        el().size(size, size).center().child(
            text(emoji.to_string())
                .font(TextStyle::new(font_sz, 400.0))
                .color(t.text),
        )
    };
    let live = sticker_path.is_some_and(|p| s.media.lottie.pixels(p).is_some());
    visual.key(if live {
        "shop-gift-live"
    } else {
        "shop-gift-static"
    })
}

fn gift_visual(s: &State, g: &AvailableGiftItem, size: f32, t: Theme) -> El {
    gift_visual_raw(
        s,
        g.sticker_path.as_ref(),
        g.thumb_path.as_ref(),
        &g.emoji,
        size,
        t,
    )
}

fn recipient_info(s: &State, user_id: i64) -> (String, Option<std::path::PathBuf>) {
    let chat = s
        .sidebar
        .chats
        .values()
        .find(|c| c.user_id == Some(user_id));
    let name = s
        .profile
        .user_names
        .get(&user_id)
        .cloned()
        .or_else(|| chat.map(|c| c.title.clone()))
        .unwrap_or_else(|| "пользователю".into());
    let photo = chat.and_then(|c| c.photo_path.clone());
    (name, photo)
}

fn recipient_header(name: &str, photo: Option<&std::path::PathBuf>, s: &State, t: Theme) -> El {
    let av_size = 72.0;
    let avatar = if let Some(p) = photo
        && let Some(dec) = s
            .media
            .images
            .get(p, true)
            .or_else(|| s.media.images.get(p, false))
    {
        el().size(av_size, av_size)
            .radius(av_size * 0.5)
            .clip_rounded(av_size * 0.5)
            .pixels_fit(&dec.pixels, SurfaceFit::ScaleDown)
    } else {
        let ch = name
            .chars()
            .next()
            .unwrap_or('?')
            .to_uppercase()
            .to_string();
        el().size(av_size, av_size)
            .radius(av_size * 0.5)
            .fill(tg_blue())
            .center()
            .child(text(ch).font(TextStyle::new(26.0, 700.0)).color(Color::WHITE))
    };

    col()
        .w_full()
        .gap(8.0)
        .child(row().w_full().center().child(avatar))
        .child(
            row().w_full().center().child(
                text("Отправить подарок")
                    .font(TextStyle::new(19.0, 700.0))
                    .color(t.text),
            ),
        )
        .child(
            row().w_full().center().child(
                text(format!(
                    "Подарите {name} обычный подарок или коллекционный NFT с маркета."
                ))
                .w(340.0)
                .font(TextStyle::new(12.5, 400.0))
                .color(t.text_secondary)
                .wrap(),
            ),
        )
}

fn gift_tile(s: &State, t: Theme, g: &AvailableGiftItem) -> El {
    let gid = g.id;
    let is_market = g.resale_count > 0;
    let price_txt = if is_market {
        let base = if g.min_resale_star_count > 0 {
            g.min_resale_star_count
        } else {
            g.star_count
        };
        format!("★ {}+", format_stars(base))
    } else {
        format!("★ {}", format_stars(g.star_count))
    };

    let mut tile = col()
        .key(format!("shop-gift-{gid}"))
        .role("button")
        .label(format!("{} — {price_txt}", g.title))
        .w(128.0)
        .h(136.0)
        .radius(12.0)
        .clip_rounded(12.0)
        .fill(Color::srgb_u8(0x1E, 0x22, 0x2A))
        .hover(Color::srgb_u8(0x26, 0x2B, 0x35))
        .border(
            1.0,
            if is_market {
                Color::srgba_u8(0x4C, 0xB9, 0x63, 0x30)
            } else {
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08)
            },
        )
        .press_scale(0.96)
        .motion(motion::SNAPPY)
        .items_center()
        .justify_between()
        .pt(12.0)
        .pb(10.0)
        .on_press(move |s: &mut State| {
            if is_market {
                s.open_resale_marketplace(gid);
            } else {
                s.profile.gift_shop_selected = Some(gid);
            }
        });

    if is_market {
        tile = tile.child(
            el().absolute(6.0, 6.0)
                .px(6.0)
                .h(16.0)
                .radius(8.0)
                .fill(Color::srgba_u8(0x4C, 0xB9, 0x63, 0x22))
                .center()
                .a11y_hidden()
                .child(
                    text("NFT")
                        .font(TextStyle::new(9.0, 700.0))
                        .color(Color::srgb_u8(0x6E, 0xD9, 0x84)),
                ),
        );
    } else if g.is_new {
        tile = tile.child(
            el().absolute(6.0, 6.0)
                .px(6.0)
                .h(16.0)
                .radius(8.0)
                .fill(tg_blue().alpha(0.22))
                .center()
                .a11y_hidden()
                .child(
                    text("NEW")
                        .font(TextStyle::new(9.0, 700.0))
                        .color(tg_blue()),
                ),
        );
    }

    tile.child(gift_visual(s, g, 78.0, t)).child(
        el().px(10.0)
            .h(22.0)
            .radius(11.0)
            .fill(if is_market {
                Color::srgba_u8(0x4C, 0xB9, 0x63, 0x16)
            } else {
                Color::srgba_u8(0xFF, 0xB8, 0x20, 0x16)
            })
            .center()
            .child(
                text(price_txt)
                    .font(TextStyle::new(11.5, 700.0))
                    .color(if is_market {
                        Color::srgb_u8(0x8E, 0xE6, 0xA0)
                    } else {
                        Color::srgb_u8(0xFF, 0xC8, 0x3D)
                    }),
            ),
    )
}

fn resale_lot_tile(s: &State, t: Theme, g: &ResoldGiftItem) -> El {
    let gname = g.name.clone();
    let accent = g
        .backdrop_center_rgb
        .map(rgb_to_color)
        .unwrap_or(tg_blue());
    let price_txt = if g.gram_only && g.gram_cent_price > 0 {
        format!("{:.2} GRAM", g.gram_cent_price as f64 / 100.0)
    } else {
        format!("★ {}", format_stars(g.star_price))
    };

    let top_row = row()
        .w_full()
        .px(8.0)
        .justify_between()
        .center_y()
        .child(
            text(format!("#{}", g.number))
                .font(TextStyle::new(10.5, 600.0))
                .color(t.text_secondary),
        )
        .child(el().size(8.0, 8.0).radius(4.0).fill(accent));

    col()
        .key(format!("resale-lot-{}", g.name))
        .role("button")
        .label(format!("{} #{} — {price_txt}", g.title, g.number))
        .w(128.0)
        .h(152.0)
        .radius(12.0)
        .fill(Color::srgb_u8(0x1E, 0x22, 0x2A))
        .hover(Color::srgb_u8(0x26, 0x2B, 0x35))
        .border(1.0, accent.alpha(0.32))
        .press_scale(0.96)
        .motion(motion::SNAPPY)
        .items_center()
        .justify_between()
        .pt(8.0)
        .pb(9.0)
        .on_press(move |s: &mut State| {
            s.profile.gift_shop_resale_selected = Some(gname.clone());
        })
        .child(top_row)
        .child(gift_visual_raw(
            s,
            g.sticker_path.as_ref(),
            g.thumb_path.as_ref(),
            &g.emoji,
            72.0,
            t,
        ))
        .child(
            col()
                .w_full()
                .px(6.0)
                .gap(4.0)
                .items_center()
                .child(
                    text(g.model_name.clone())
                        .font(TextStyle::new(10.5, 500.0))
                        .color(t.text_secondary)
                        .truncate(),
                )
                .child(
                    el().px(9.0)
                        .h(20.0)
                        .radius(10.0)
                        .fill(Color::srgba_u8(0xFF, 0xB8, 0x20, 0x16))
                        .center()
                        .child(
                            text(price_txt)
                                .font(TextStyle::new(11.0, 700.0))
                                .color(Color::srgb_u8(0xFF, 0xC8, 0x3D)),
                        ),
                ),
        )
}

fn spec_row(label: &str, name: &str, rarity_pm: i32, dot: Option<Color>, t: Theme, top: bool) -> El {
    let mut val = row().gap(6.0).center_y();
    if let Some(c) = dot {
        val = val.child(el().size(9.0, 9.0).radius(4.5).fill(c));
    }
    val = val.child(
        text(name.to_string())
            .font(TextStyle::new(12.5, 500.0))
            .color(t.text),
    );
    let pct = format_rarity(rarity_pm);
    if !pct.is_empty() {
        val = val.child(
            el().px(6.0)
                .h(18.0)
                .radius(9.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x09))
                .center()
                .child(
                    text(pct)
                        .font(TextStyle::new(10.0, 600.0))
                        .color(t.text_secondary),
                ),
        );
    }

    let r = row()
        .w_full()
        .h(36.0)
        .px(12.0)
        .justify_between()
        .center_y()
        .child(
            text(label.to_string())
                .font(TextStyle::new(12.0, 400.0))
                .color(t.text_secondary),
        )
        .child(val);
    if top {
        col()
            .w_full()
            .child(
                el().w_full()
                    .h(1.0)
                    .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A)),
            )
            .child(r)
    } else {
        r
    }
}

fn format_fiat(currency: &str, amount: i64) -> String {
    let whole = amount as f64 / 100.0;
    match currency {
        "RUB" => format!("{whole:.0} ₽"),
        "USD" => format!("${whole:.2}"),
        "EUR" => format!("€{whole:.2}"),
        "XTR" => format!("★ {amount}"),
        "" => String::new(),
        other => format!("{whole:.2} {other}"),
    }
}

fn month_label(months: i32) -> String {
    match months {
        1 => "1 месяц".into(),
        2..=4 => format!("{months} месяца"),
        _ => format!("{months} месяцев"),
    }
}

fn premium_section(s: &State, t: Theme) -> Option<El> {
    if s.profile.premium_gift_options.is_empty() {
        return None;
    }
    let mut cards = row().w_full().gap(8.0);
    for opt in s.profile.premium_gift_options.iter().take(3) {
        let months = opt.month_count;
        let fiat = format_fiat(&opt.currency, opt.amount);
        let mut card = col()
            .key(format!("prem-opt-{months}"))
            .role("button")
            .label(format!("Подарить Premium на {}", month_label(months)))
            .w(128.0)
            .h(146.0)
            .radius(12.0)
            .fill(Color::srgb_u8(0x1E, 0x22, 0x2A))
            .hover(Color::srgb_u8(0x26, 0x2B, 0x35))
            .border(1.0, Color::srgba_u8(0x7C, 0x6F, 0xF7, 0x35))
            .press_scale(0.96)
            .motion(motion::SNAPPY)
            .items_center()
            .justify_between()
            .pt(10.0)
            .pb(9.0)
            .on_press(move |s: &mut State| {
                s.profile.gift_shop_premium_selected = Some(months);
            });

        if opt.discount_percentage > 0 {
            card = card.child(
                el().absolute(6.0, 6.0)
                    .px(6.0)
                    .h(16.0)
                    .radius(8.0)
                    .fill(Color::srgba_u8(0x7C, 0x6F, 0xF7, 0x2A))
                    .center()
                    .a11y_hidden()
                    .child(
                        text(format!("-{}%", opt.discount_percentage))
                            .font(TextStyle::new(9.5, 700.0))
                            .color(Color::srgb_u8(0xB8, 0xAE, 0xFF)),
                    ),
            );
        }

        card = card
            .child(gift_visual_raw(
                s,
                opt.sticker_path.as_ref(),
                opt.thumb_path.as_ref(),
                "⭐",
                56.0,
                t,
            ))
            .child(
                col()
                    .gap(2.0)
                    .items_center()
                    .child(
                        text(month_label(months))
                            .font(TextStyle::new(12.0, 700.0))
                            .color(t.text),
                    )
                    .child(if !fiat.is_empty() {
                        text(fiat)
                            .font(TextStyle::new(10.5, 500.0))
                            .color(t.text_secondary)
                    } else {
                        text("Premium")
                            .font(TextStyle::new(10.5, 500.0))
                            .color(t.text_secondary)
                    })
                    .child(
                        el().px(8.0)
                            .h(18.0)
                            .radius(9.0)
                            .fill(Color::srgba_u8(0xFF, 0xB8, 0x20, 0x16))
                            .center()
                            .child(
                                text(format!("★ {}", format_stars(opt.star_count)))
                                    .font(TextStyle::new(10.5, 700.0))
                                    .color(Color::srgb_u8(0xFF, 0xC8, 0x3D)),
                            ),
                    ),
            );
        cards = cards.child(card);
    }

    Some(
        col()
            .w_full()
            .gap(8.0)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .center_y()
                    .child(
                        text("Подарить Premium")
                            .font(TextStyle::new(13.5, 700.0))
                            .color(t.text),
                    )
                    .child(
                        el().key("prem-about-link")
                            .role("button")
                            .label("Подробнее о Premium")
                            .px(6.0)
                            .py(2.0)
                            .radius(6.0)
                            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                            .on_press(|s: &mut State| s.open_premium_showcase())
                            .child(
                                text("Подробнее о Premium ›")
                                    .font(TextStyle::new(12.0, 500.0))
                                    .color(tg_blue()),
                            ),
                    ),
            )
            .child(cards),
    )
}

fn confirm_premium_view(
    s: &State,
    t: Theme,
    opt: &PremiumGiftOption,
    user_id: i64,
    name: &str,
) -> El {
    let months = opt.month_count;
    let stars = opt.star_count;
    let fiat = format_fiat(&opt.currency, opt.amount);

    col()
        .w_full()
        .gap(12.0)
        .items_center()
        .child(
            el().size(120.0, 120.0)
                .radius(20.0)
                .fill(Color::srgb_u8(0x1E, 0x22, 0x2A))
                .border(1.5, Color::srgba_u8(0x7C, 0x6F, 0xF7, 0x45))
                .center()
                .child(gift_visual_raw(
                    s,
                    opt.sticker_path.as_ref(),
                    opt.thumb_path.as_ref(),
                    "⭐",
                    92.0,
                    t,
                )),
        )
        .child(
            col()
                .gap(3.0)
                .items_center()
                .child(
                    text(format!("Telegram Premium · {}", month_label(months)))
                        .font(TextStyle::new(17.0, 700.0))
                        .color(t.text),
                )
                .child(
                    text(if fiat.is_empty() {
                        format!("Для {name}")
                    } else {
                        format!("Для {name} · обычно {fiat}")
                    })
                    .font(TextStyle::new(12.5, 500.0))
                    .color(t.text_secondary),
                ),
        )
        .child(
            text_input(&s.profile.gift_shop_note, type_::BODY)
                .selection_style(crate::state::selection_style())
                .key("prem-gift-note")
                .label("Подпись к подарку Premium")
                .placeholder("Сообщение к подарку (необязательно)…", t.text_secondary)
                .color(t.text)
                .w_full()
                .h(38.0)
                .px(12.0)
                .radius(10.0)
                .fill(Color::srgb_u8(0x1E, 0x22, 0x2A))
                .on_edit(|s: &mut State| &mut s.profile.gift_shop_note),
        )
        .child(
            el().key("prem-gift-confirm")
                .role("button")
                .label("Подарить Premium за звёзды")
                .w_full()
                .h(42.0)
                .radius(12.0)
                .fill(if stars > 0 {
                    Color::srgb_u8(0x7C, 0x6F, 0xF7)
                } else {
                    Color::srgb_u8(0x2B, 0x30, 0x3A)
                })
                .hover(if stars > 0 {
                    Color::srgb_u8(0x8D, 0x82, 0xFA)
                } else {
                    Color::srgb_u8(0x2B, 0x30, 0x3A)
                })
                .press_scale(0.97)
                .motion(motion::SNAPPY)
                .center()
                .on_press(move |s: &mut State| {
                    if stars <= 0 {
                        s.toast("Этот вариант недоступен для оплаты звёздами.".into());
                        return;
                    }
                    let note = s.profile.gift_shop_note.text.clone();
                    if let Some(td) = &s.td {
                        td.get_premium_gift_payment_form(user_id, stars, months, &note);
                    }
                })
                .child(
                    text(format!("Подарить за ★ {}", format_stars(stars)))
                        .font(TextStyle::new(14.0, 700.0))
                        .color(Color::WHITE),
                ),
        )
}

fn confirm_resold_view(s: &State, t: Theme, g: &ResoldGiftItem, user_id: i64, name: &str) -> El {
    let accent = g
        .backdrop_center_rgb
        .map(rgb_to_color)
        .unwrap_or(tg_blue());
    let gname = g.name.clone();
    let star_price = g.star_price;
    let gram_cent_price = g.gram_cent_price;
    let gram_amount = g.gram_amount;
    let on_chain = g.uses_on_chain_resale;
    let prefer_gram = s.profile.gift_shop_resale_currency == 1 || g.gram_only;
    let mode: u8 = if on_chain && gram_amount > 0 {
        2
    } else if prefer_gram && gram_cent_price > 0 {
        1
    } else if !g.gram_only && star_price > 0 {
        0
    } else if gram_cent_price > 0 {
        1
    } else {
        3
    };
    let btn_label = match mode {
        0 => format!("Купить и отправить за ★ {}", format_stars(star_price)),
        1 => format!(
            "Купить и отправить за {:.2} GRAM",
            gram_cent_price as f64 / 100.0
        ),
        2 => format!(
            "Запросить ончейн-счёт ({:.2} GRAM)",
            gram_amount as f64 / 1_000_000_000.0
        ),
        _ => "Недоступно для покупки".into(),
    };
    let enabled = mode != 3;

    let mut specs = col()
        .w_full()
        .radius(12.0)
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
        .fill(Color::srgb_u8(0x1E, 0x22, 0x2A));
    let mut first = true;
    if !g.model_name.is_empty() {
        specs = specs.child(spec_row("Модель", &g.model_name, g.model_rarity_pm, None, t, !first));
        first = false;
    }
    if !g.backdrop_name.is_empty() {
        specs = specs.child(spec_row(
            "Фон",
            &g.backdrop_name,
            g.backdrop_rarity_pm,
            Some(accent),
            t,
            !first,
        ));
        first = false;
    }
    if !g.symbol_name.is_empty() {
        specs = specs.child(spec_row("Узор", &g.symbol_name, g.symbol_rarity_pm, None, t, !first));
    }

    col()
        .w_full()
        .gap(12.0)
        .items_center()
        .child(
            el().size(128.0, 128.0)
                .radius(20.0)
                .fill(Color::srgb_u8(0x1E, 0x22, 0x2A))
                .border(1.5, accent.alpha(0.45))
                .center()
                .child(gift_visual_raw(
                    s,
                    g.sticker_path.as_ref(),
                    g.thumb_path.as_ref(),
                    &g.emoji,
                    104.0,
                    t,
                )),
        )
        .child(
            col()
                .gap(2.0)
                .items_center()
                .child(
                    text(format!("{} #{}", g.title, g.number))
                        .font(TextStyle::new(18.0, 700.0))
                        .color(t.text),
                )
                .child(
                    text(format!("Для {name} · перепродажа NFT"))
                        .font(TextStyle::new(12.5, 500.0))
                        .color(t.text_secondary),
                ),
        )
        .child(specs)
        .child(
            text_input(&s.profile.gift_shop_note, type_::BODY)
                .selection_style(crate::state::selection_style())
                .key("resale-gift-note")
                .label("Подпись к подарку")
                .placeholder("Сообщение к подарку (необязательно)…", t.text_secondary)
                .color(t.text)
                .w_full()
                .h(38.0)
                .px(12.0)
                .radius(10.0)
                .fill(Color::srgb_u8(0x1E, 0x22, 0x2A))
                .on_edit(|s: &mut State| &mut s.profile.gift_shop_note),
        )
        .child(
            row()
                .key("resale-gift-anon")
                .role("button")
                .label("Скрыть моё имя")
                .w_full()
                .px(12.0)
                .h(36.0)
                .radius(10.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x04))
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                .justify_between()
                .center_y()
                .on_press(|s: &mut State| s.profile.gift_shop_anon = !s.profile.gift_shop_anon)
                .child(
                    text("Скрыть моё имя (анонимно)")
                        .font(TextStyle::new(12.5, 500.0))
                        .color(t.text),
                )
                .child(
                    el().size(18.0, 18.0)
                        .radius(5.0)
                        .fill(if s.profile.gift_shop_anon {
                            tg_blue()
                        } else {
                            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12)
                        })
                        .center()
                        .child(
                            text(if s.profile.gift_shop_anon { "✓" } else { "" })
                                .font(TextStyle::new(11.0, 700.0))
                                .color(Color::WHITE),
                        ),
                ),
        )
        .child(
            el().key("resale-gift-confirm-buy")
                .role("button")
                .label("Купить и отправить NFT")
                .w_full()
                .h(42.0)
                .radius(12.0)
                .fill(if enabled {
                    tg_blue()
                } else {
                    Color::srgb_u8(0x2B, 0x30, 0x3A)
                })
                .hover(if enabled {
                    tg_blue().alpha(0.88)
                } else {
                    Color::srgb_u8(0x2B, 0x30, 0x3A)
                })
                .press_scale(0.97)
                .motion(motion::SNAPPY)
                .center()
                .on_press(move |s: &mut State| {
                    let note = s.profile.gift_shop_note.text.clone();
                    let is_private = s.profile.gift_shop_anon;
                    match mode {
                        0 => {
                            if let Some(td) = &s.td {
                                td.send_resold_gift(&gname, user_id, star_price, &note, is_private);
                            }
                        }
                        1 => {
                            if let Some(td) = &s.td {
                                td.send_resold_gift_gram(
                                    &gname,
                                    user_id,
                                    gram_cent_price,
                                    &note,
                                    is_private,
                                );
                            }
                        }
                        2 => {
                            if let Some(td) = &s.td {
                                td.get_gift_on_chain_purchase_transaction(
                                    &gname,
                                    user_id,
                                    gram_amount,
                                    &note,
                                    is_private,
                                );
                            }
                        }
                        _ => s.toast("Этот лот сейчас недоступен для покупки.".into()),
                    }
                })
                .child(
                    text(btn_label)
                        .font(TextStyle::new(13.5, 700.0))
                        .color(if enabled {
                            Color::WHITE
                        } else {
                            t.text_secondary
                        }),
                ),
        )
}

fn confirm_view(s: &State, t: Theme, g: &AvailableGiftItem, user_id: i64, name: &str) -> El {
    let gid = g.id;
    let price = g.star_count;
    let title = if g.title.is_empty() || g.title == "Подарок" {
        format!("Подарок {}", g.emoji)
    } else {
        g.title.clone()
    };

    let mut body = col()
        .w_full()
        .gap(12.0)
        .child(
            row().w_full().center().child(
                el().size(144.0, 144.0)
                    .radius(22.0)
                    .fill(Color::srgb_u8(0x1C, 0x20, 0x29))
                    .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
                    .center()
                    .child(gift_visual(s, g, 118.0, t)),
            ),
        )
        .child(
            col()
                .w_full()
                .gap(4.0)
                .child(
                    row().w_full().center().child(
                        text(title)
                            .font(TextStyle::new(19.0, 700.0))
                            .color(t.text),
                    ),
                )
                .child(
                    row().w_full().center().child(
                        text(format!("Для {name}"))
                            .font(TextStyle::new(13.0, 500.0))
                            .color(t.text_secondary),
                    ),
                ),
        );

    if g.default_sell_star_count > 0 {
        body = body.child(
            row().w_full().center().child(
                text(format!(
                    "Получатель может добавить подарок в профиль или обменять на {} звёзд.",
                    format_stars(g.default_sell_star_count)
                ))
                .w(340.0)
                .font(TextStyle::new(12.5, 400.0))
                .color(t.text_secondary)
                .wrap(),
            ),
        );
    }

    if let (Some(rem), Some(total)) = (g.remaining_count, g.total_count)
        && total > 0
    {
        body = body.child(
            row().w_full().center().child(
                el().px(10.0)
                    .h(22.0)
                    .radius(11.0)
                    .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                    .center()
                    .child(
                        text(format!(
                            "Осталось {} из {}",
                            format_stars(rem as i64),
                            format_stars(total as i64)
                        ))
                        .font(TextStyle::new(11.0, 500.0))
                        .color(t.text_secondary),
                    ),
            ),
        );
    }

    body.child(
        row()
            .w_full()
            .h(42.0)
            .px(12.0)
            .radius(12.0)
            .fill(Color::srgb_u8(0x1C, 0x20, 0x29))
            .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x09))
            .center_y()
            .child(
                text_input(&s.profile.gift_shop_note, type_::BODY)
                    .selection_style(crate::state::selection_style())
                    .key("gift-shop-note")
                    .label("Подпись к подарку")
                    .placeholder("Сообщение к подарку (необязательно)…", t.text_secondary)
                    .color(t.text)
                    .w_full()
                    .on_edit(|s: &mut State| &mut s.profile.gift_shop_note),
            ),
    )
    .child(
        row()
            .key("gift-shop-anon")
            .role("button")
            .label("Скрыть моё имя")
            .w_full()
            .px(12.0)
            .h(42.0)
            .radius(12.0)
            .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x04))
            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
            .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06))
            .justify_between()
            .center_y()
            .on_press(|s: &mut State| s.profile.gift_shop_anon = !s.profile.gift_shop_anon)
            .child(
                text("Скрыть моё имя (анонимно)")
                    .font(TextStyle::new(13.0, 500.0))
                    .color(t.text),
            )
            .child(
                el().w(36.0)
                    .h(20.0)
                    .radius(10.0)
                    .px(2.0)
                    .fill(if s.profile.gift_shop_anon {
                        tg_blue()
                    } else {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16)
                    })
                    .child({
                        let r = row().w_full().h_full().center_y();
                        let knob = el().size(16.0, 16.0).radius(8.0).fill(Color::WHITE);
                        if s.profile.gift_shop_anon {
                            r.justify_end().child(knob)
                        } else {
                            r.child(knob)
                        }
                    }),
            ),
    )
    .child(
        el().key("gift-shop-confirm-send")
            .role("button")
            .label("Отправить подарок")
            .w_full()
            .h(42.0)
            .radius(12.0)
            .fill(tg_blue())
            .hover(tg_blue().alpha(0.88))
            .press_scale(0.97)
            .motion(motion::SNAPPY)
            .center()
            .on_press(move |s: &mut State| {
                let note = s.profile.gift_shop_note.text.clone();
                if let Some(td) = &s.td {
                    td.send_gift(gid, user_id, &note, s.profile.gift_shop_anon);
                }
                s.profile.gift_shop_user = None;
                s.profile.gift_shop_selected = None;
                s.profile.gift_shop_note = rune::TextEdit::new("");
                s.toast("Подарок отправлен!".into());
            })
            .child(
                text(format!("Отправить за ★ {}", format_stars(price)))
                    .font(TextStyle::new(14.0, 700.0))
                    .color(Color::WHITE),
            ),
    )
}

fn resale_marketplace_view(s: &State, t: Theme, gift_id: i64, close_btn: El) -> El {
    let collection_title = s
        .profile
        .available_gifts
        .iter()
        .find(|g| g.id == gift_id)
        .map(|g| g.title.clone())
        .unwrap_or_else(|| "Маркет NFT".into());

    let sort_label = match s.profile.gift_shop_resale_order {
        1 => "Номер ↑",
        2 => "Недавно",
        _ => "Цена ↑",
    };

    let total_txt = if s.profile.gift_shop_resale_total > 0 {
        format!("{} предложений", format_stars(s.profile.gift_shop_resale_total as i64))
    } else if s.profile.gift_shop_resale_loading {
        "Загрузка предложений…".into()
    } else {
        "Маркет перепродажи".into()
    };

    let top_bar = row()
        .w_full()
        .justify_between()
        .center_y()
        .child(
            row().gap(8.0).center_y().child(
                el().key("resale-back")
                    .role("button")
                    .label("Назад к каталогу")
                    .size(30.0, 30.0)
                    .radius(15.0)
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
                    .center()
                    .on_press(|s: &mut State| {
                        s.profile.gift_shop_resale_gift_id = None;
                        s.profile.gift_shop_resale_selected = None;
                        s.profile.gift_shop_resale_items.clear();
                    })
                    .child(
                        text("←")
                            .font(TextStyle::new(15.0, 600.0))
                            .color(t.text_secondary),
                    ),
            )
            .child(
                col().gap(1.0).child(
                    text(collection_title)
                        .font(TextStyle::new(16.0, 700.0))
                        .color(t.text),
                )
                .child(
                    text(total_txt)
                        .font(TextStyle::new(11.5, 400.0))
                        .color(t.text_secondary),
                ),
            ),
        )
        .child(close_btn);

    let filter_bar = row()
        .w_full()
        .gap(8.0)
        .center_y()
        .child(
            text_input(&s.profile.gift_shop_resale_query, type_::BODY)
                .selection_style(crate::state::selection_style())
                .key("resale-search")
                .label("Поиск по модели, фону или узору")
                .placeholder("Модель, фон или узор…", t.text_secondary)
                .color(t.text)
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .h(32.0)
                .px(10.0)
                .radius(9.0)
                .fill(Color::srgb_u8(0x1E, 0x22, 0x2A))
                .on_edit(|s: &mut State| &mut s.profile.gift_shop_resale_query)
                .on_submit(|s: &mut State, _tx: &mut _| {
                    s.reload_resale_marketplace(false);
                }),
        )
        .child(
            el().key("resale-sort")
                .role("button")
                .label("Сменить сортировку")
                .h(32.0)
                .px(10.0)
                .radius(9.0)
                .fill(Color::srgb_u8(0x1E, 0x22, 0x2A))
                .hover(Color::srgb_u8(0x26, 0x2B, 0x35))
                .center()
                .on_press(|s: &mut State| {
                    s.profile.gift_shop_resale_order = (s.profile.gift_shop_resale_order + 1) % 3;
                    s.reload_resale_marketplace(false);
                })
                .child(
                    text(sort_label)
                        .font(TextStyle::new(12.0, 600.0))
                        .color(t.text),
                ),
        );

    let mut grid = col().w_full().gap(8.0);
    if s.profile.gift_shop_resale_items.is_empty() {
        let msg = if s.profile.gift_shop_resale_loading {
            "Загрузка предложений с маркета…"
        } else {
            "Ничего не найдено"
        };
        grid = grid.child(
            el().py(40.0).center().child(
                text(msg)
                    .font(type_::LABEL)
                    .color(t.text_secondary),
            ),
        );
    } else {
        for chunk in s.profile.gift_shop_resale_items.chunks(3) {
            let mut r = row().w_full().gap(8.0);
            for item in chunk {
                r = r.child(resale_lot_tile(s, t, item));
            }
            for _ in chunk.len()..3 {
                r = r.child(el().w(128.0).h(152.0));
            }
            grid = grid.child(r);
        }
        if !s.profile.gift_shop_resale_offset.is_empty() {
            grid = grid.child(
                el().key("resale-load-more")
                    .role("button")
                    .label("Показать ещё")
                    .w_full()
                    .h(36.0)
                    .radius(10.0)
                    .fill(Color::srgb_u8(0x1E, 0x22, 0x2A))
                    .hover(Color::srgb_u8(0x26, 0x2B, 0x35))
                    .center()
                    .on_press(|s: &mut State| {
                        s.reload_resale_marketplace(true);
                    })
                    .child(
                        text(if s.profile.gift_shop_resale_loading {
                            "Загрузка…"
                        } else {
                            "Показать ещё"
                        })
                        .font(TextStyle::new(12.5, 600.0))
                        .color(tg_blue()),
                    ),
            );
        }
    }

    let cur = s.profile.gift_shop_resale_currency;
    let currency_bar = row().w_full().gap(6.0).center_y().children(
        [(0u8, "★ Stars"), (1u8, "GRAM"), (2u8, "Все")]
            .into_iter()
            .map(|(code, lbl)| {
                let active = cur == code;
                el().key(format!("resale-cur-{code}"))
                    .role("button")
                    .label(lbl)
                    .h(26.0)
                    .px(11.0)
                    .radius(13.0)
                    .fill(if active {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x13)
                    } else {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x04)
                    })
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0D))
                    .center()
                    .on_press(move |s: &mut State| {
                        if s.profile.gift_shop_resale_currency != code {
                            s.profile.gift_shop_resale_currency = code;
                            s.reload_resale_marketplace(false);
                        }
                    })
                    .child(
                        text(lbl)
                            .font(TextStyle::new(11.5, if active { 600.0 } else { 500.0 }))
                            .color(if active { t.text } else { t.text_secondary }),
                    )
            }),
    );

    col()
        .w_full()
        .h(580.0)
        .min_h(0.0)
        .gap(10.0)
        .child(top_bar)
        .child(filter_bar)
        .child(currency_bar)
        .child(
            col()
                .w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .scroll(ScrollSpec { stick_bottom: false })
                .child(grid),
        )
}

pub fn gift_shop_modal(s: &State, t: Theme) -> El {
    let Some(user_id) = s.profile.gift_shop_user else {
        return el().size(0.0, 0.0);
    };
    let (name, photo) = recipient_info(s, user_id);
    s.media.lottie.begin_visible_frame();

    let close_btn = el()
        .key("gift-shop-close")
        .role("button")
        .label("Закрыть магазин подарков")
        .size(30.0, 30.0)
        .radius(15.0)
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
        .center()
        .on_press(|s: &mut State| {
            s.profile.gift_shop_user = None;
            s.profile.gift_shop_selected = None;
            s.profile.gift_shop_resale_gift_id = None;
            s.profile.gift_shop_resale_selected = None;
        })
        .child(text("✕").font(type_::LABEL).color(t.text_secondary));

    let selected_premium = s.profile.gift_shop_premium_selected.and_then(|m| {
        s.profile
            .premium_gift_options
            .iter()
            .find(|o| o.month_count == m)
    });

    let selected_resold = s.profile.gift_shop_resale_selected.as_deref().and_then(|n| {
        s.profile
            .gift_shop_resale_items
            .iter()
            .find(|g| g.name == n)
    });

    let selected_regular = s
        .profile
        .gift_shop_selected
        .and_then(|gid| s.profile.available_gifts.iter().find(|g| g.id == gid));

    let card_inner = if let Some(opt) = selected_premium {
        let top_bar = row()
            .w_full()
            .justify_between()
            .center_y()
            .child(
                el().key("prem-confirm-back")
                    .role("button")
                    .label("Назад к каталогу")
                    .px(10.0)
                    .h(30.0)
                    .radius(15.0)
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
                    .center()
                    .on_press(|s: &mut State| s.profile.gift_shop_premium_selected = None)
                    .child(
                        text("← Назад")
                            .font(TextStyle::new(13.0, 500.0))
                            .color(t.text_secondary),
                    ),
            )
            .child(close_btn);

        col()
            .w_full()
            .gap(12.0)
            .child(top_bar)
            .child(confirm_premium_view(s, t, opt, user_id, &name))
    } else if let Some(g) = selected_resold {
        let top_bar = row()
            .w_full()
            .justify_between()
            .center_y()
            .child(
                el().key("resale-confirm-back")
                    .role("button")
                    .label("Назад к списку NFT")
                    .px(10.0)
                    .h(30.0)
                    .radius(15.0)
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
                    .center()
                    .on_press(|s: &mut State| s.profile.gift_shop_resale_selected = None)
                    .child(
                        text("← Назад")
                            .font(TextStyle::new(13.0, 500.0))
                            .color(t.text_secondary),
                    ),
            )
            .child(close_btn);

        col()
            .w_full()
            .gap(12.0)
            .child(top_bar)
            .child(confirm_resold_view(s, t, g, user_id, &name))
    } else if let Some(gift_id) = s.profile.gift_shop_resale_gift_id {
        resale_marketplace_view(s, t, gift_id, close_btn)
    } else if let Some(g) = selected_regular {
        let top_bar = row()
            .w_full()
            .justify_between()
            .center_y()
            .child(
                el().key("gift-shop-back")
                    .role("button")
                    .label("Назад к каталогу")
                    .px(10.0)
                    .h(30.0)
                    .radius(15.0)
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
                    .center()
                    .on_press(|s: &mut State| s.profile.gift_shop_selected = None)
                    .child(
                        text("← Назад")
                            .font(TextStyle::new(13.0, 500.0))
                            .color(t.text_secondary),
                    ),
            )
            .child(close_btn);

        col()
            .w_full()
            .gap(12.0)
            .child(top_bar)
            .child(confirm_view(s, t, g, user_id, &name))
    } else {
        let tab = s.profile.gift_shop_tab;
        let filtered: Vec<&AvailableGiftItem> = s
            .profile
            .available_gifts
            .iter()
            .filter(|g| {
                if tab == 1 {
                    g.resale_count > 0 || g.total_count.is_some()
                } else {
                    true
                }
            })
            .collect();

        let tabs_row = row()
            .key("gift-shop-tabs")
            .w_full()
            .gap(6.0)
            .center()
            .child(
                el().key("gift-shop-tab-all")
                    .role("button")
                    .label("Все подарки")
                    .h(28.0)
                    .px(14.0)
                    .radius(14.0)
                    .fill(if tab == 0 {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12)
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0B))
                    .center()
                    .on_press(|s: &mut State| s.profile.gift_shop_tab = 0)
                    .child(
                        text("Все")
                            .font(TextStyle::new(12.5, if tab == 0 { 600.0 } else { 500.0 }))
                            .color(if tab == 0 { t.text } else { t.text_secondary }),
                    ),
            )
            .child(
                el().key("gift-shop-tab-collectible")
                    .role("button")
                    .label("Коллекционные подарки")
                    .h(28.0)
                    .px(14.0)
                    .radius(14.0)
                    .fill(if tab == 1 {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12)
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0B))
                    .center()
                    .on_press(|s: &mut State| s.profile.gift_shop_tab = 1)
                    .child(
                        text("Коллекционные NFT")
                            .font(TextStyle::new(12.5, if tab == 1 { 600.0 } else { 500.0 }))
                            .color(if tab == 1 { t.text } else { t.text_secondary }),
                    ),
            );

        let mut grid = col().w_full().gap(8.0);
        if s.profile.available_gifts.is_empty() {
            grid = grid.child(
                el().py(32.0).center().child(
                    text("Загрузка каталога подарков…")
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                ),
            );
        } else if filtered.is_empty() {
            grid = grid.child(
                el().py(32.0).center().child(
                    text("В этой категории пока пусто")
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                ),
            );
        } else {
            for chunk in filtered.chunks(3) {
                let mut r = row().w_full().gap(8.0);
                for g in chunk {
                    r = r.child(gift_tile(s, t, g));
                }
                for _ in chunk.len()..3 {
                    r = r.child(el().w(128.0).h(136.0));
                }
                grid = grid.child(r);
            }
        }

        let mut scroll_content = col()
            .w_full()
            .gap(12.0)
            .child(recipient_header(&name, photo.as_ref(), s, t));
        if let Some(prem) = premium_section(s, t) {
            scroll_content = scroll_content.child(prem);
        }
        let scroll_content = scroll_content
            .child(tabs_row)
            .child(grid);

        col()
            .w_full()
            .h(580.0)
            .min_h(0.0)
            .child(
                col()
                    .w_full()
                    .grow(1.0)
                    .shrink()
                    .min_h(0.0)
                    .scroll(ScrollSpec { stick_bottom: false })
                    .child(scroll_content),
            )
            .child(el().absolute(370.0, 0.0).child(close_btn))
    };

    let card = col()
        .key("gift-shop-modal")
        .w(432.0)
        .max_h(640.0)
        .padding(16.0)
        .radius(18.0)
        .continuous_corners()
        .fill(Color::srgb_u8(0x15, 0x18, 0x1F))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
        .shadow(16.0, 44.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x6E))
        .on_press(|_: &mut State| {})
        .child(card_inner);

    el().key("gift-shop-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x66))
        .center()
        .on_press(|s: &mut State| {
            s.profile.gift_shop_user = None;
            s.profile.gift_shop_selected = None;
            s.profile.gift_shop_resale_gift_id = None;
            s.profile.gift_shop_resale_selected = None;
        })
        .child(card)
}
