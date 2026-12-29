use super::*;
use super::icons::star_icon;

#[inline]
fn star_gold() -> Color {
    Color::srgb_u8(0xFF, 0xC8, 0x3D)
}

#[inline]
fn star_glow() -> Color {
    Color::srgba_u8(0xFF, 0xC1, 0x07, 0x1A)
}

pub(super) fn stars_detail(s: &State, t: Theme) -> El {
    let gold = star_gold();
    let glow = star_glow();
    let whole = s.settings.star_count;
    let nano = s.settings.nanostar_count;
    let bal_str = if !s.settings.star_count_loaded {
        "—".into()
    } else if nano > 0 {
        let frac = (nano / 100_000_000).clamp(1, 9);
        format!("{whole},{frac}")
    } else {
        whole.to_string()
    };

    let hero = col()
        .w_full()
        .pt(6.0)
        .pb(4.0)
        .gap(8.0)
        .items_center()
        .child(
            el().size(68.0, 68.0)
                .radius(34.0)
                .fill(glow)
                .border(1.0, Color::srgba_u8(0xFF, 0xC8, 0x3D, 0x2E))
                .center()
                .child(star_icon(40.0, gold)),
        )
        .child(
            text("Звёзды Telegram")
                .font(TextStyle::new(17.0, 700.0))
                .color(t.text),
        )
        .child(
            text("Для подарков и услуг в Telegram")
                .font(SMALL_12)
                .color(t.text_secondary),
        );

    let balance_card = col()
        .w_full()
        .padding(16.0)
        .gap(10.0)
        .radius(16.0)
        .continuous_corners()
        .fill(card_bg())
        .border_gradient(1.0, card_top_border(), card_bottom_border())
        .items_center()
        .child(
            col()
                .gap(2.0)
                .items_center()
                .child(
                    row()
                        .gap(6.0)
                        .center_y()
                        .child(star_icon(22.0, gold))
                        .child(
                            text(bal_str)
                                .font(TextStyle::new(26.0, 700.0))
                                .color(t.text),
                        ),
                )
                .child(text("Ваш баланс").font(SMALL_12).color(t.text_secondary)),
        )
        .child(
            el().key("stars-buy-btn")
                .role("button")
                .label("Купить звёзды")
                .w_full()
                .h(38.0)
                .radius(11.0)
                .continuous_corners()
                .fill(tg_blue())
                .hover(tg_blue().alpha(0.88))
                .press_scale(0.97)
                .motion(motion::SNAPPY)
                .center()
                .on_press(|s: &mut State| {
                    s.settings.status = "Покупка звёзд доступна в официальном клиенте".into();
                })
                .child(text("Купить звёзды").font(BTN_13).color(Color::WHITE)),
        );

    let filter_pill = |dir: u8, label: &'static str| {
        let active = s.settings.star_filter == dir;
        el().key(format!("stars-filter-{dir}"))
            .role("button")
            .label(label)
            .grow(1.0)
            .shrink()
            .h(28.0)
            .radius(9.0)
            .fill(if active {
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16)
            } else {
                Color::TRANSPARENT
            })
            .hover(if active {
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1A)
            } else {
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08)
            })
            .press_scale(0.96)
            .motion(motion::SNAPPY)
            .center()
            .on_press(move |s: &mut State| s.set_star_filter(dir))
            .child(
                text(label)
                    .font(TextStyle::new(11.5, if active { 600.0 } else { 500.0 }))
                    .color(if active { t.text } else { t.text_secondary }),
            )
    };

    let filters = row()
        .w_full()
        .padding(3.0)
        .gap(2.0)
        .radius(12.0)
        .fill(input_bg())
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
        .child(filter_pill(0, "Все"))
        .child(filter_pill(1, "Плюс"))
        .child(filter_pill(2, "Минус"));

    let mut tx_rows: Vec<El> = Vec::new();
    if !s.settings.star_txs_loaded {
        tx_rows.push(
            row()
                .w_full()
                .h(48.0)
                .px(14.0)
                .center_y()
                .child(
                    text("Загрузка операций…")
                        .font(BODY_13)
                        .color(t.text_secondary),
                ),
        );
    } else if s.settings.star_txs.is_empty() {
        tx_rows.push(
            row()
                .w_full()
                .h(48.0)
                .px(14.0)
                .center_y()
                .child(
                    text("Операций пока нет")
                        .font(BODY_13)
                        .color(t.text_secondary),
                ),
        );
    } else {
        for tx in &s.settings.star_txs {
            let positive = tx.star_count > 0 || (tx.star_count == 0 && tx.nanostar_count > 0);
            let amt = if tx.star_count > 0 {
                format!("+{}", tx.star_count)
            } else {
                tx.star_count.to_string()
            };
            let amt_color = if positive {
                Color::srgb_u8(0x34, 0xC7, 0x59)
            } else {
                Color::srgb_u8(0xFF, 0x69, 0x61)
            };
            let badge_bg = if positive {
                Color::srgba_u8(0x34, 0xC7, 0x59, 0x1A)
            } else {
                Color::srgba_u8(0xFF, 0x69, 0x61, 0x1A)
            };
            tx_rows.push(
                row()
                    .key(format!("star-tx-{}", tx.id))
                    .w_full()
                    .h(54.0)
                    .px(12.0)
                    .gap(10.0)
                    .center_y()
                    .justify_between()
                    .child(
                        el().size(32.0, 32.0)
                            .radius(16.0)
                            .fill(badge_bg)
                            .center()
                            .child(
                                text(if positive { "↓" } else { "↑" })
                                    .font(TextStyle::new(14.0, 700.0))
                                    .color(amt_color),
                            ),
                    )
                    .child(
                        col()
                            .grow(1.0)
                            .shrink()
                            .min_w(0.0)
                            .gap(2.0)
                            .child(
                                text(tx.label.clone())
                                    .font(TextStyle::new(12.5, 500.0))
                                    .color(t.text)
                                    .truncate(),
                            )
                            .child(
                                text(crate::format::format_chat_time(tx.date))
                                    .font(TextStyle::new(11.0, 400.0))
                                    .color(t.text_secondary),
                            ),
                    )
                    .child(
                        row()
                            .gap(4.0)
                            .center_y()
                            .child(
                                text(amt)
                                    .font(TextStyle::new(12.5, 700.0))
                                    .color(amt_color),
                            )
                            .child(star_icon(12.0, gold)),
                    ),
            );
        }
    }

    let mut out = col()
        .w_full()
        .gap(12.0)
        .child(hero)
        .child(balance_card);

    if !s.settings.star_subs.is_empty() {
        let mut sub_rows = Vec::new();
        for sub in &s.settings.star_subs {
            let status = if sub.is_canceled { "отменена" } else { "активна" };
            sub_rows.push(
                row()
                    .key(format!("star-sub-{}", sub.id))
                    .w_full()
                    .h(48.0)
                    .px(12.0)
                    .gap(8.0)
                    .justify_between()
                    .center_y()
                    .child(
                        col()
                            .grow(1.0)
                            .shrink()
                            .min_w(0.0)
                            .gap(2.0)
                            .child(
                                row()
                                    .gap(4.0)
                                    .center_y()
                                    .child(
                                        text(format!("Подписка · {}", sub.star_count))
                                            .font(TextStyle::new(12.5, 500.0))
                                            .color(t.text),
                                    )
                                    .child(star_icon(11.0, gold)),
                            )
                            .child(
                                text(crate::format::format_chat_time(sub.expiration_date))
                                    .font(TextStyle::new(11.0, 400.0))
                                    .color(t.text_secondary),
                            ),
                    )
                    .child(
                        text(status)
                            .font(TextStyle::new(11.5, 600.0))
                            .color(if sub.is_canceled {
                                Color::srgb_u8(0xFF, 0x69, 0x61)
                            } else {
                                Color::srgb_u8(0x34, 0xC7, 0x59)
                            }),
                    ),
            );
        }
        out = out
            .child(section_label("Мои подписки", t))
            .child(list_card(sub_rows));
    }

    out.child(section_label("История операций", t))
        .child(filters)
        .child(list_card(tx_rows))
        .child(status_line(s, t))
}
