use super::*;
use rune::{ScrollSpec, text_input};

pub fn gift_shop_modal(s: &State, t: Theme) -> El {
    let Some(user_id) = s.profile.gift_shop_user else {
        return el().size(0.0, 0.0);
    };
    let mut grid = col().w_full().gap(6.0);
    if s.profile.available_gifts.is_empty() {
        grid = grid.child(
            el().py(20.0).center().child(
                text("Загрузка каталога подарков…")
                    .font(type_::LABEL)
                    .color(t.text_secondary),
            ),
        );
    } else {
        for g in s.profile.available_gifts.iter().take(40) {
            let gid = g.id;
            let badge = if g.resale_count > 0 {
                format!("★ {} · перепродажа {}", g.star_count, g.resale_count)
            } else {
                format!("★ {}", g.star_count)
            };
            grid = grid.child(
                row()
                    .key(format!("shop-gift-{gid}"))
                    .w_full()
                    .h(48.0)
                    .px(12.0)
                    .radius(10.0)
                    .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06))
                    .justify_between()
                    .center_y()
                    .child(
                        col()
                            .gap(2.0)
                            .child(
                                text(g.title.clone())
                                    .font(TextStyle::new(13.0, 600.0))
                                    .color(t.text),
                            )
                            .child(
                                text(badge)
                                    .font(TextStyle::new(11.0, 500.0))
                                    .color(Color::srgb_u8(0xFF, 0xC8, 0x3D)),
                            ),
                    )
                    .child(
                        el().key(format!("shop-send-{gid}"))
                            .role("button")
                            .label(format!("Отправить подарок {}", g.title))
                            .px(12.0)
                            .h(30.0)
                            .radius(15.0)
                            .fill(tg_blue())
                            .press_scale(0.95)
                            .motion(motion::SNAPPY)
                            .center()
                            .on_press(move |s: &mut State| {
                                let note = s.profile.gift_shop_note.text.clone();
                                if let Some(td) = &s.td {
                                    td.send_gift(gid, user_id, &note, s.profile.gift_shop_anon);
                                }
                                s.profile.gift_shop_user = None;
                                s.profile.gift_shop_note = rune::TextEdit::new("");
                                s.toast("Подарок отправлен!".into());
                            })
                            .child(
                                text("Отправить")
                                    .font(TextStyle::new(11.5, 600.0))
                                    .color(Color::WHITE),
                            ),
                    ),
            );
        }
    }

    let card = col()
        .key("gift-shop-modal")
        .w(420.0)
        .max_h(560.0)
        .padding(16.0)
        .gap(10.0)
        .radius(18.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0x16, 0x18, 0x20, 0xEB))
        .backdrop_blur(BackdropBlur::new(24.0).saturate(1.4).brightness(1.02))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x18))
        .shadow(16.0, 42.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x66))
        .on_press(|_: &mut State| {})
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(
                    text("Отправить подарок")
                        .font(TextStyle::new(15.5, 700.0))
                        .color(t.text),
                )
                .child(
                    el().key("gift-shop-close")
                        .role("button")
                        .label("Закрыть магазин подарков")
                        .size(28.0, 28.0)
                        .radius(14.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| s.profile.gift_shop_user = None)
                        .child(text("✕").font(type_::LABEL).color(t.text_secondary)),
                ),
        )
        .child(
            text_input(&s.profile.gift_shop_note, type_::BODY)
                .key("gift-shop-note")
                .label("Подпись к подарку")
                .placeholder("Сообщение к подарку (необязательно)…", t.text_secondary)
                .color(t.text)
                .w_full()
                .h(34.0)
                .px(10.0)
                .radius(9.0)
                .fill(t.card)
                .on_edit(|s: &mut State| &mut s.profile.gift_shop_note),
        )
        .child(
            row()
                .role("button")
                .label("Отправить анонимно")
                .gap(8.0)
                .center_y()
                .on_press(|s: &mut State| s.profile.gift_shop_anon = !s.profile.gift_shop_anon)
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
                )
                .child(
                    text("Отправить анонимно")
                        .font(TextStyle::new(12.5, 500.0))
                        .color(t.text_secondary),
                ),
        )
        .child(
            col().w_full()
                .grow(1.0)
                .shrink()
                .min_h(160.0)
                .max_h(340.0)
                .scroll(ScrollSpec { stick_bottom: false })
                .child(grid),
        );

    el().key("gift-shop-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x5A))
        .center()
        .on_press(|s: &mut State| s.profile.gift_shop_user = None)
        .child(card)
}
