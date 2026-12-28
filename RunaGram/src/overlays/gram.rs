use super::*;

pub fn gram_card_modal(s: &State, t: Theme) -> El {
    let chat_id = s.chat.selected_chat;
    let chat = chat_id.and_then(|cid| s.sidebar.chats.get(&cid));
    let display_name = chat
        .map(|c| c.title.clone())
        .unwrap_or_else(|| "Пользователь".into());
    let uid = chat.and_then(|c| c.user_id);
    let profile = uid.and_then(|u| s.profile.user_full_profiles.get(&u));
    let gram_amt = profile.and_then(|p| p.ton_wallet_gram_amount).unwrap_or(0);
    let address = profile
        .and_then(|p| p.ton_wallet_address.clone())
        .unwrap_or_default();
    let gram_val = gram_amt as f64 / 1_000_000_000.0;
    let gram_str = format!("{gram_val:.2}").replace('.', ",");
    let addr_short = if address.len() >= 12 {
        format!("{}…{}", &address[..6], &address[address.len() - 6..])
    } else {
        address.clone()
    };
    let addr_copy = address.clone();

    let tooltip = row()
        .h(34.0)
        .px(14.0)
        .radius(10.0)
        .fill(Color::srgb_u8(0x28, 0x2A, 0x2E))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0D))
        .center_y()
        .child(
            text(format!("У {display_name} {gram_str} GRAM в блокчейне TON."))
                .font(TextStyle::new(12.5, 500.0))
                .color(Color::WHITE),
        );

    let bank_card = el()
        .key("gram-card-surface")
        .w(360.0)
        .h(210.0)
        .radius(16.0)
        .continuous_corners()
        .clip_rounded(16.0)
        .linear_gradient(
            std::f32::consts::FRAC_PI_4 * 3.0,
            [
                (0.0, Color::srgb_u8(0x0B, 0x62, 0xF6)),
                (0.55, Color::srgb_u8(0x16, 0x82, 0xFF)),
                (1.0, Color::srgb_u8(0x36, 0xA8, 0xFF)),
            ],
        )
        .on_press(|_s: &mut State| {})
        // Subtle light highlights for glossy card feel
        .child(
            el().absolute(210.0, 90.0)
                .size(160.0, 160.0)
                .radius(80.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                .a11y_hidden(),
        )
        .child(
            el().absolute(-30.0, -30.0)
                .size(140.0, 140.0)
                .radius(70.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0B))
                .a11y_hidden(),
        )
        // Main card content
        .child(
            col()
                .w_full()
                .h_full()
                .padding(22.0)
                .justify_between()
                .child(el().size(0.0, 4.0))
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .center_y()
                        .child(
                            col()
                                .gap(6.0)
                                .child(
                                    row()
                                        .gap(7.0)
                                        .center_y()
                                        .child(
                                            text("◆")
                                                .font(TextStyle::new(22.0, 700.0))
                                                .color(Color::srgb_u8(0xD8, 0xF1, 0xFF)),
                                        )
                                        .child(
                                            text(gram_str)
                                                .font(TextStyle::new(28.0, 700.0))
                                                .color(Color::WHITE),
                                        )
                                        .child(
                                            text("GRAM")
                                                .font(TextStyle::new(22.0, 400.0))
                                                .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x80)),
                                        ),
                                )
                                .child(if !addr_short.is_empty() {
                                    text(addr_short)
                                        .font(TextStyle::new(12.0, 500.0))
                                        .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x82))
                                } else {
                                    el().size(0.0, 0.0)
                                }),
                        )
                        .child(if !address.is_empty() {
                            el().key("gram-card-copy-addr")
                                .role("button")
                                .label("Скопировать адрес TON")
                                .size(42.0, 32.0)
                                .radius(8.0)
                                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x88))
                                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xB0))
                                .press_scale(0.94)
                                .motion(motion::SNAPPY)
                                .center()
                                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                                    s.profile.chat_status = "Адрес TON скопирован".into();
                                    let _ = tx.copy(&addr_copy);
                                })
                                .child(
                                    text("⊞")
                                        .font(TextStyle::new(18.0, 600.0))
                                        .color(Color::srgb_u8(0x16, 0x2A, 0x45)),
                                )
                        } else {
                            el().size(0.0, 0.0)
                        }),
                )
                .child(
                    text(display_name.to_uppercase())
                        .font(TextStyle::new(13.0, 700.0))
                        .color(Color::WHITE)
                        .truncate(),
                ),
        );

    let actions = row()
        .w(360.0)
        .gap(10.0)
        .child(
            el().key("gram-card-send")
                .role("button")
                .label("Отправить деньги")
                .grow(1.0)
                .shrink()
                .h(40.0)
                .radius(10.0)
                .fill(Color::srgb_u8(0x69, 0xB8, 0xF5))
                .hover(Color::srgb_u8(0x7C, 0xC4, 0xF8))
                .press_scale(0.97)
                .motion(motion::SNAPPY)
                .center()
                .on_press(|s: &mut State| {
                    s.profile.gram_card_open = false;
                    s.settings.wallet_open = true;
                    s.settings.wallet_mode = 1;
                    if let Some(td) = &s.td {
                        td.load_ton_wallet_state();
                        td.get_ton_wallet_transactions(30);
                        td.get_ton_transactions(20);
                    }
                })
                .child(
                    text("Отправить деньги")
                        .font(TextStyle::new(13.5, 600.0))
                        .color(Color::WHITE),
                ),
        )
        .child(
            el().key("gram-card-close")
                .role("button")
                .label("Закрыть")
                .grow(1.0)
                .shrink()
                .h(40.0)
                .radius(10.0)
                .fill(Color::srgba_u8(0x28, 0x2C, 0x35, 0xE6))
                .hover(Color::srgba_u8(0x36, 0x3B, 0x47, 0xF0))
                .press_scale(0.97)
                .motion(motion::SNAPPY)
                .center()
                .on_press(|s: &mut State| s.profile.gram_card_open = false)
                .child(
                    text("Закрыть")
                        .font(TextStyle::new(13.5, 600.0))
                        .color(t.text),
                ),
        );

    let wrapper = col()
        .gap(12.0)
        .items_center()
        .on_press(|_s: &mut State| {})
        .child(tooltip)
        .child(bank_card)
        .child(actions);

    el().key("gram-card-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .backdrop_blur(BackdropBlur::new(22.0).saturate(1.25).brightness(0.92))
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x55))
        .center()
        .on_press(|s: &mut State| s.profile.gram_card_open = false)
        .child(wrapper)
}
