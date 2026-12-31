use super::*;

pub fn account_switcher(s: &State, t: Theme) -> El {
    let mut list = col().w_full().gap(4.0);
    for (idx, slot) in s.accounts.iter().enumerate() {
        let active = idx == s.active;
        // Never show unauthenticated secondary slots ("Новый аккаунт / Вход не выполнен").
        if !slot.ready && !active {
            continue;
        }
        let raw_name = slot.meta.display_name();
        let name = if raw_name == "Аккаунт" {
            "Новый аккаунт".to_string()
        } else {
            raw_name
        };
        let sub = if !slot.ready {
            let screen = if active { &s.screen } else { &slot.ui.screen };
            match screen {
                crate::state::Screen::AuthCode => "Ожидание кода…".to_string(),
                crate::state::Screen::AuthPassword => "Ввод пароля 2FA…".to_string(),
                crate::state::Screen::AuthQr(_) => "Вход по QR-коду…".to_string(),
                _ => "Вход не выполнен".to_string(),
            }
        } else if !slot.meta.username.is_empty() {
            format!("@{}", slot.meta.username)
        } else if !slot.meta.phone.is_empty() {
            slot.meta.phone.clone()
        } else {
            "Аккаунт".to_string()
        };
        let avatar = if let Some(p) = &slot.meta.photo_path
            && let Some(decoded) = s.media.images.get(p, true)
        {
            el().size(42.0, 42.0)
                .radius(21.0)
                .clip_rounded(21.0)
                .pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown)
        } else {
            el().size(42.0, 42.0)
                .radius(21.0)
                .fill(if active {
                    tg_blue()
                } else {
                    Color::srgb_u8(0x2A, 0x2F, 0x3A)
                })
                .center()
                .child(
                    text(slot.meta.initial())
                        .font(TextStyle::new(16.0, 600.0))
                        .color(if active {
                            Color::WHITE
                        } else {
                            Color::srgb_u8(0xC8, 0xD0, 0xDC)
                        }),
                )
        };
        let slot_id = slot.id;
        let drag_state = s.account_drag.as_ref().filter(|d| d.id == slot_id);
        let is_dragging = drag_state.is_some_and(|d| d.did_drag);
        let (visual_dy, squash_x, stretch_y, tilt, shear) = if let Some(ds) = drag_state
            && ds.did_drag
        {
            let shift = (idx as f32 - ds.start_idx as f32) * 66.0;
            let visual_dy = ds.dy - shift;
            let v = (ds.vy / 1100.0).clamp(-1.0, 1.0);
            let stretch_y = 1.035 + v.abs() * 0.08;
            let squash_x = 1.035 - v.abs() * 0.045;
            (visual_dy, squash_x, stretch_y, v * 0.028, v * 0.022)
        } else {
            (0.0, 1.0, 1.0, 0.0, 0.0)
        };
        let mut row_el = row()
            .key(format!("account-row-{slot_id}"))
            .role("button")
            .label(format!("Переключиться на {name}"))
            .w_full()
            .h(62.0)
            .px(10.0)
            .gap(11.0)
            .radius(14.0)
            .continuous_corners()
            .fill(if is_dragging {
                Color::srgba_u8(0x22, 0x29, 0x36, 0xA8)
            } else if active {
                tg_blue().alpha(0.14)
            } else {
                Color::TRANSPARENT
            })
            .border(
                1.0,
                if is_dragging {
                    tg_blue().alpha(0.65)
                } else if active {
                    tg_blue().alpha(0.35)
                } else {
                    Color::TRANSPARENT
                },
            )
            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
            .press_scale(0.985)
            .motion(rune::Spring::bouncy(0.42, 0.28))
            .scale_xy(squash_x, stretch_y)
            .rotate(tilt)
            .skew_xy(0.0, shear)
            .transform_matrix([1.0, 0.0, 0.0, 1.0, 0.0, visual_dy])
            .center_y()
            .on_drag(move |s: &mut State, d: &mut rune::Drag, tx: &mut rune::Tx| {
                s.drag_account(slot_id, d, tx);
            })
            .child(avatar)
            .child(
                col()
                    .grow(1.0)
                    .gap(2.0)
                    .child(
                        row()
                            .gap(6.0)
                            .center_y()
                            .child(
                                text(name)
                                    .font(TextStyle::new(14.0, 600.0))
                                    .color(t.text),
                            )
                            .child(if idx == 0 && s.accounts.len() > 1 {
                                text("Главный")
                                    .font(TextStyle::new(10.0, 600.0))
                                    .color(tg_blue().alpha(0.85))
                            } else {
                                text("").font(TextStyle::new(10.0, 400.0))
                            }),
                    )
                    .child(
                        text(sub)
                            .font(TextStyle::new(12.0, 400.0))
                            .color(t.text_secondary),
                    ),
            );
        if is_dragging {
            row_el = row_el.backdrop_blur(BackdropBlur::new(18.0).saturate(1.3).brightness(1.02));
        }
        if s.accounts.len() > 1 {
            row_el = row_el.child(
                el().key(format!("account-grip-{slot_id}"))
                    .w(18.0)
                    .h(28.0)
                    .center()
                    .child(
                        text("⋮⋮")
                            .font(TextStyle::new(13.0, 600.0))
                            .color(t.text_secondary.alpha(if is_dragging { 0.9 } else { 0.45 }))
                            .a11y_hidden(),
                    ),
            );
        }
        if active {
            row_el = row_el.child(check_icon(tg_blue()));
        } else if slot.ready {
            let dot = match slot.connection {
                crate::tdlib::ConnectionStatus::Ready => Color::srgb_u8(0x34, 0xC7, 0x59),
                crate::tdlib::ConnectionStatus::Updating => tg_blue(),
                crate::tdlib::ConnectionStatus::Connecting
                | crate::tdlib::ConnectionStatus::WaitingForNetwork => {
                    Color::srgb_u8(0xFF, 0x9F, 0x0A)
                }
                crate::tdlib::ConnectionStatus::ConnectingToProxy => {
                    Color::srgb_u8(0xFF, 0x45, 0x3A)
                }
            };
            row_el = row_el.child(el().size(8.0, 8.0).radius(4.0).fill(dot));
        } else if s.accounts.len() > 1 {
            row_el = row_el.child(
                el().key(format!("account-remove-{slot_id}"))
                    .role("button")
                    .label("Удалить незавершённый аккаунт")
                    .size(24.0, 24.0)
                    .radius(12.0)
                    .hover(Color::srgba_u8(0xFF, 0x45, 0x3A, 0x28))
                    .center()
                    .on_press(move |s: &mut State| {
                        s.remove_unready_account(slot_id);
                    })
                    .child(
                        text("✕")
                            .font(TextStyle::new(11.0, 600.0))
                            .color(t.text_secondary),
                    ),
            );
        }
        list = list.child(row_el);
    }

    let add = row()
        .key("account-add")
        .role("button")
        .label("Добавить аккаунт")
        .w_full()
        .h(38.0)
        .px(12.0)
        .gap(12.0)
        .radius(10.0)
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
        .press_scale(0.985)
        .motion(motion::SNAPPY)
        .center_y()
        .on_press(|s: &mut State| {
            s.accounts_open = false;
            s.add_account();
        })
        .child(
            el().size(20.0, 20.0).center().shape(
                Shape::new()
                    .stroke_svg("M10.0 2.5 A7.5 7.5 0 1 0 10.0 17.5 A7.5 7.5 0 1 0 10.0 2.5", 1.4, LineCap::Round, t.text_secondary)
                    .stroke_svg("M10.0 6.5 L10.0 13.5", 1.5, LineCap::Round, t.text_secondary)
                    .stroke_svg("M6.5 10.0 L13.5 10.0", 1.5, LineCap::Round, t.text_secondary),
            ),
        )
        .child(
            text("Добавить аккаунт")
                .font(TextStyle::new(13.5, 500.0))
                .color(t.text),
        );

    let divider = || {
        el().w_full()
            .h(1.0)
            .my(3.0)
            .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
    };

    let nav_item = |key: &'static str, label: &'static str, right: String, icon: Shape, action: Box<dyn Fn(&mut State)>| {
        row()
            .key(key)
            .role("button")
            .label(label)
            .w_full()
            .h(38.0)
            .px(12.0)
            .gap(12.0)
            .radius(10.0)
            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
            .press_scale(0.985)
            .motion(motion::SNAPPY)
            .center_y()
            .on_press(move |s: &mut State| {
                s.accounts_open = false;
                action(s);
            })
            .child(el().size(20.0, 20.0).shape(icon))
            .child(
                text(label)
                    .font(TextStyle::new(13.5, 500.0))
                    .color(t.text)
                    .grow(1.0),
            )
            .child(
                text(right)
                    .font(TextStyle::new(11.5, 500.0))
                    .color(tg_blue()),
            )
    };

    let ic = t.text_secondary;
    let settings_icon = Shape::new()
        .stroke_svg("M10.0 6.8 A3.2 3.2 0 1 0 10.0 13.2 A3.2 3.2 0 1 0 10.0 6.8", 1.45, LineCap::Round, ic)
        .stroke_svg("M10.0 2.5 L10.0 4.6 M10.0 15.4 L10.0 17.5 M2.5 10.0 L4.6 10.0 M15.4 10.0 L17.5 10.0 M4.7 4.7 L6.2 6.2 M13.8 13.8 L15.3 15.3 M15.3 4.7 L13.8 6.2 M6.2 13.8 L4.7 15.3", 1.45, LineCap::Round, ic);
    let bookmark_icon = Shape::new().stroke_svg(
        "M5.5 3.0 L14.5 3.0 L14.5 17.2 L10.0 13.6 L5.5 17.2 Z",
        1.45,
        LineCap::Round,
        ic,
    );
    let diamond_icon = Shape::new()
        .stroke_svg("M5.5 4.0 L14.5 4.0 L17.2 8.2 L10.0 16.5 L2.8 8.2 Z", 1.45, LineCap::Round, ic)
        .stroke_svg("M2.8 8.2 L17.2 8.2", 1.25, LineCap::Round, ic);
    let group_icon = Shape::new()
        .stroke_svg("M7.5 4.2 A2.6 2.6 0 1 0 7.5 9.4 A2.6 2.6 0 1 0 7.5 4.2", 1.4, LineCap::Round, ic)
        .stroke_svg("M2.8 16.2 C2.8 13.0 5.0 11.4 7.5 11.4 C10.0 11.4 12.2 13.0 12.2 16.2", 1.4, LineCap::Round, ic)
        .stroke_svg("M13.2 5.2 A2.1 2.1 0 0 1 13.2 9.4", 1.35, LineCap::Round, ic)
        .stroke_svg("M14.0 12.0 C15.8 12.5 17.0 13.9 17.0 16.0", 1.35, LineCap::Round, ic);

    let gram_lbl = s
        .settings
        .wallet_state
        .as_ref()
        .filter(|w| w.gram_amount > 0)
        .map(|w| format!("{:.2}", w.gram_amount as f64 / 1_000_000_000.0))
        .unwrap_or_default();

    let card = col()
        .key("accounts-menu-card")
        .absolute(10.0, 48.0)
        .w(268.0)
        .padding(8.0)
        .gap(2.0)
        .radius(16.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0x16, 0x18, 0x20, 0xE6))
        .backdrop_blur(BackdropBlur::new(24.0).saturate(1.35).brightness(1.02))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
        .shadow(14.0, 38.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x62))
        .on_press(|_: &mut State| {})
        .child(list)
        .child(add)
        .child(divider())
        .child(nav_item(
            "menu-my-profile",
            "Мой профиль",
            String::new(),
            Shape::new()
                .stroke_svg(
                    "M9.0 3.0 A2.8 2.8 0 1 0 9.0 8.6 A2.8 2.8 0 1 0 9.0 3.0",
                    1.4,
                    LineCap::Round,
                    t.text_secondary,
                )
                .stroke_svg(
                    "M3.5 15.5 C3.5 12.2 6.0 10.6 9.0 10.6 C12.0 10.6 14.5 12.2 14.5 15.5",
                    1.4,
                    LineCap::Round,
                    t.text_secondary,
                ),
            Box::new(|s: &mut State| s.open_my_profile()),
        ))
        .child(nav_item(
            "menu-settings",
            "Настройки",
            String::new(),
            settings_icon,
            Box::new(|s: &mut State| s.open_settings(crate::state::SettingsTab::Root)),
        ))
        .child(nav_item(
            "menu-saved",
            "Избранное",
            String::new(),
            bookmark_icon,
            Box::new(|s: &mut State| s.open_saved_messages()),
        ))
        .child(nav_item(
            "menu-wallet",
            "Деньги",
            gram_lbl,
            diamond_icon,
            Box::new(|s: &mut State| {
                s.settings.wallet_open = true;
                if let Some(td) = &s.td {
                    td.load_ton_wallet_state();
                    td.get_ton_wallet_transactions(30);
                    td.get_ton_transactions(20);
                    td.get_ton_wallet_staking_info();
                    td.get_ton_wallet_nfts(20);
                }
            }),
        ))
        .child(divider())
        .child(nav_item(
            "menu-new-group",
            "Создать группу",
            String::new(),
            group_icon,
            Box::new(|s: &mut State| {
                if let Some(td) = &s.td {
                    td.create_new_supergroup_chat("Новая группа", false);
                }
            }),
        ));

    el().key("accounts-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x28))
        .transition(Transition::opacity())
        .motion(motion::SNAPPY)
        .on_press(|s: &mut State| s.accounts_open = false)
        .child(card)
}

fn check_icon(color: Color) -> El {
    let s = Shape::new().stroke_svg("M5.5 10.5 L8.8 13.6 L14.5 7.2", 1.9, LineCap::Round, color);
    el().size(18.0, 18.0).shape(s)
}
