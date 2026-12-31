use super::*;

pub fn wallet_modal(s: &State, t: Theme) -> El {
    let ws = s.settings.wallet_state.as_ref();
    let gram_balance = ws.map(|w| w.gram_amount as f64 / 1_000_000_000.0).unwrap_or(0.0);
    let addr = ws.map(|w| w.address.as_str()).unwrap_or("");
    let short_addr = if addr.len() > 20 {
        format!("{}…{}", &addr[..10], &addr[addr.len() - 6..])
    } else if addr.is_empty() {
        "Кошелёк ещё не создан".into()
    } else {
        addr.to_string()
    };
    let copy_addr = addr.to_string();
    let copy_addr_dep = addr.to_string();
    let owner_lbl = s
        .settings
        .me
        .as_ref()
        .map(|m| m.first_name.to_uppercase())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "RUNAGRAM".into());

    let hero = col()
        .w_full()
        .px(20.0)
        .py(18.0)
        .gap(10.0)
        .radius(18.0)
        .continuous_corners()
        .linear_gradient(
            std::f32::consts::PI * 0.78,
            [
                (0.0, Color::srgb_u8(0x1E, 0x7A, 0xFF)),
                (1.0, Color::srgb_u8(0x0E, 0x45, 0xB8)),
            ],
        )
        .shadow(10.0, 26.0, Color::srgba_u8(0x14, 0x62, 0xEE, 0x35))
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(
                    row()
                        .gap(6.0)
                        .center_y()
                        .child(text("◆").font(TextStyle::new(18.0, 700.0)).color(Color::WHITE))
                        .child(
                            text(format!("{gram_balance:.2} GRAM"))
                                .font(TextStyle::new(24.0, 700.0))
                                .color(Color::WHITE),
                        ),
                )
                .child(if !addr.is_empty() {
                    el().key("wallet-copy-chip")
                        .role("button")
                        .label("Скопировать адрес кошелька")
                        .px(10.0)
                        .h(26.0)
                        .radius(13.0)
                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x22))
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x34))
                        .center()
                        .on_press(move |_s: &mut State, tx: &mut rune::Tx| {
                            tx.copy(&copy_addr);
                        })
                        .child(
                            text("Копир.")
                                .font(TextStyle::new(11.0, 600.0))
                                .color(Color::WHITE),
                        )
                } else {
                    el().size(0.0, 0.0)
                }),
        )
        .child(
            row()
                .w_full()
                .justify_between()
                .items_end()
                .pt(14.0)
                .child(
                    text(owner_lbl)
                        .font(TextStyle::new(12.0, 700.0))
                        .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xE6)),
                )
                .child(
                    row()
                        .gap(6.0)
                        .center_y()
                        .child(if let Some(w) = ws {
                            let (badge_lbl, badge_bg) = if w.is_being_created {
                                ("Создаётся…", Color::srgba_u8(0xFF, 0xC1, 0x07, 0x38))
                            } else if w.is_backup_enabled && !w.can_export_phrase {
                                ("Резерв. копия · новая сессия", Color::srgba_u8(0xFF, 0x98, 0x00, 0x38))
                            } else if w.is_backup_enabled {
                                ("Бэкап вкл.", Color::srgba_u8(0x4C, 0xD9, 0x64, 0x32))
                            } else {
                                ("Без бэкапа", Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1A))
                            };
                            el().px(7.0)
                                .h(18.0)
                                .radius(9.0)
                                .fill(badge_bg)
                                .center()
                                .child(
                                    text(badge_lbl)
                                        .font(TextStyle::new(9.5, 600.0))
                                        .color(Color::WHITE),
                                )
                        } else {
                            el().size(0.0, 0.0)
                        })
                        .child(
                            text(short_addr)
                                .font(TextStyle::new(11.0, 500.0))
                                .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xB8)),
                        ),
                ),
        );

    let mode = s.settings.wallet_mode;
    let action_btn = |key: &'static str, label: &'static str, target_mode: u8| {
        let active = mode == target_mode;
        el().key(key)
            .role("button")
            .label(label)
            .grow(1.0)
            .h(40.0)
            .radius(13.0)
            .fill(if active {
                tg_blue()
            } else {
                Color::srgba_u8(0x22, 0x28, 0x36, 0xF0)
            })
            .hover(if active {
                Color::srgb_u8(0x36, 0xAA, 0xF2)
            } else {
                Color::srgba_u8(0x2D, 0x35, 0x47, 0xF5)
            })
            .border(
                1.0,
                if active {
                    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x22)
                } else {
                    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E)
                },
            )
            .press_scale(0.97)
            .motion(motion::SNAPPY)
            .center()
            .on_press(move |s: &mut State| {
                s.settings.wallet_mode = if s.settings.wallet_mode == target_mode {
                    0
                } else {
                    target_mode
                };
                s.settings.wallet_send_status.clear();
            })
            .child(
                text(label)
                    .font(TextStyle::new(13.5, 600.0))
                    .color(if active { Color::WHITE } else { t.text }),
            )
    };
    let action_row = row()
        .w_full()
        .gap(10.0)
        .child(action_btn("wallet-btn-deposit", "↓ Пополнить", 1))
        .child(action_btn("wallet-btn-send", "↑ Отправить", 2));

    let body_el = if mode == 1 {
        col()
            .w_full()
            .padding(14.0)
            .gap(10.0)
            .radius(14.0)
            .fill(Color::srgba_u8(0x1E, 0x22, 0x2C, 0xF0))
            .child(
                text("Пополнение Gram / TON")
                    .font(TextStyle::new(14.0, 600.0))
                    .color(t.text),
            )
            .child(
                text("Переведите Gram или TON на этот адрес:")
                    .font(type_::LABEL)
                    .color(t.text_secondary),
            )
            .child(
                el().w_full()
                    .px(12.0)
                    .py(10.0)
                    .radius(10.0)
                    .fill(Color::srgb_u8(0x11, 0x14, 0x1B))
                    .child(
                        text(if addr.is_empty() {
                            "Адрес ещё не загружен…"
                        } else {
                            addr
                        })
                        .font(TextStyle::new(11.5, 500.0))
                        .color(t.text)
                        .wrap(),
                    ),
            )
            .child(
                row()
                    .w_full()
                    .gap(8.0)
                    .child(
                        el().key("wallet-dep-copy")
                            .role("button")
                            .label("Скопировать адрес для пополнения")
                            .grow(1.0)
                            .h(36.0)
                            .radius(10.0)
                            .fill(tg_blue())
                            .center()
                            .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                                tx.copy(&copy_addr_dep);
                                s.settings.wallet_send_status =
                                    "Адрес скопирован в буфер обмена".into();
                            })
                            .child(
                                text("Скопировать адрес")
                                    .font(TextStyle::new(13.0, 600.0))
                                    .color(Color::WHITE),
                            ),
                    )
                    .child(
                        el().key("wallet-dep-refresh")
                            .role("button")
                            .label("Обновить баланс и переводы")
                            .px(12.0)
                            .h(36.0)
                            .radius(10.0)
                            .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
                            .center()
                            .on_press(|s: &mut State| {
                                if let Some(td) = &s.td {
                                    td.load_ton_wallet_state();
                                    td.get_ton_wallet_transactions(30);
                                }
                                s.settings.wallet_send_status = "Обновление…".into();
                            })
                            .child(
                                text("↻")
                                    .font(TextStyle::new(14.0, 600.0))
                                    .color(t.text),
                            ),
                    ),
            )
            .child(if !s.settings.wallet_send_status.is_empty() {
                text(s.settings.wallet_send_status.clone())
                    .font(type_::LABEL)
                    .color(Color::srgb_u8(0x4C, 0xD9, 0x64))
            } else {
                el().size(0.0, 0.0)
            })
    } else if mode == 2 {
        let word_count = s
            .settings
            .wallet_seed_phrase
            .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
            .filter(|w| !w.trim().is_empty())
            .count();
        let status_is_err = s.settings.wallet_send_status.contains("должна")
            || s.settings.wallet_send_status.contains("Некоррект")
            || s.settings.wallet_send_status.contains("Неверн")
            || s.settings.wallet_send_status.contains("Сначала")
            || s.settings.wallet_send_status.contains("пуста")
            || s.settings.wallet_send_status.contains("Нет подключения")
            || s.settings.wallet_send_status.contains("слишком");
        let status_is_ok = s.settings.wallet_send_status.contains("отправлен")
            || s.settings.wallet_send_status.contains("разблокирован")
            || s.settings.wallet_send_status.contains("скопирован");

        col()
            .w_full()
            .padding(14.0)
            .gap(10.0)
            .radius(16.0)
            .fill(Color::srgba_u8(0x1B, 0x1F, 0x29, 0xF2))
            .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
            .child(
                text("Отправить Gram")
                    .font(TextStyle::new(14.0, 600.0))
                    .color(t.text),
            )
            .child(
                rune::text_input(&s.settings.wallet_send_to, TextStyle::new(12.0, 400.0))
                    .selection_style(crate::state::selection_style())
                    .key("wallet-send-to")
                    .label("Адрес или @username получателя")
                    .placeholder("Адрес получателя (UQ… / EQ…)", t.text_secondary)
                    .color(t.text)
                    .w_full()
                    .h(40.0)
                    .px(12.0)
                    .py(11.0)
                    .radius(10.0)
                    .fill(Color::srgb_u8(0x11, 0x14, 0x1B))
                    .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                    .on_edit(|s: &mut State| &mut s.settings.wallet_send_to),
            )
            .child(
                row()
                    .w_full()
                    .gap(8.0)
                    .child(
                        rune::text_input(&s.settings.wallet_send_amount, type_::BODY)
                            .selection_style(crate::state::selection_style())
                            .key("wallet-send-amount")
                            .label("Сумма GRAM")
                            .placeholder("Сумма GRAM (напр. 0.1)", t.text_secondary)
                            .color(t.text)
                            .grow(1.0)
                            .h(40.0)
                            .px(12.0)
                            .py(10.0)
                            .radius(10.0)
                            .fill(Color::srgb_u8(0x11, 0x14, 0x1B))
                            .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                            .on_edit(|s: &mut State| &mut s.settings.wallet_send_amount),
                    )
                    .child(
                        row()
                            .w(118.0)
                            .h(40.0)
                            .px(10.0)
                            .gap(6.0)
                            .radius(10.0)
                            .fill(Color::srgb_u8(0x11, 0x14, 0x1B))
                            .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                            .center_y()
                            .child(
                                text("seqno")
                                    .font(TextStyle::new(11.0, 500.0))
                                    .color(t.text_secondary),
                            )
                            .child(
                                rune::text_input(&s.settings.wallet_seqno, type_::BODY)
                                    .selection_style(crate::state::selection_style())
                                    .key("wallet-seqno-input")
                                    .label("seqno контракта WalletTg")
                                    .placeholder("0", t.text_secondary)
                                    .color(t.text)
                                    .grow(1.0)
                                    .h(28.0)
                                    .py(4.0)
                                    .on_edit(|s: &mut State| &mut s.settings.wallet_seqno),
                            ),
                    ),
            )
            .child(
                rune::text_input(&s.settings.wallet_send_comment, type_::BODY)
                    .selection_style(crate::state::selection_style())
                    .key("wallet-send-comment")
                    .label("Комментарий к переводу")
                    .placeholder("Комментарий (необязательно)", t.text_secondary)
                    .color(t.text)
                    .w_full()
                    .h(40.0)
                    .px(12.0)
                    .py(10.0)
                    .radius(10.0)
                    .fill(Color::srgb_u8(0x11, 0x14, 0x1B))
                    .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                    .on_edit(|s: &mut State| &mut s.settings.wallet_send_comment),
            )
            .child(if s.settings.wallet_seed_phrase.is_empty() {
                col()
                    .w_full()
                    .gap(6.0)
                    .child(
                        text(match ws {
                            Some(w) if w.is_backup_enabled && !w.can_export_phrase => {
                                "Бэкап включён, но экспорт ключа в этой сессии недоступен."
                            }
                            Some(w) if !w.can_export_phrase && w.can_enable_backup => {
                                "Сначала включите резервное копирование кошелька."
                            }
                            _ => "Пароль 2FA (для локальной подписи перевода):",
                        })
                        .font(TextStyle::new(11.5, 500.0))
                        .color(t.text_secondary)
                        .wrap(),
                    )
                    .child(
                        row()
                            .w_full()
                            .gap(6.0)
                            .child(
                                rune::text_input(&s.settings.wallet_password_input, type_::BODY)
                                    .selection_style(crate::state::selection_style())
                                    .key("wallet-2fa-input")
                                    .label("Облачный пароль 2FA для кошелька")
                                    .placeholder("Облачный пароль 2FA…", t.text_secondary)
                                    .color(t.text)
                                    .grow(1.0)
                                    .h(36.0)
                                    .px(10.0)
                                    .py(8.0)
                                    .radius(9.0)
                                    .fill(Color::srgb_u8(0x11, 0x14, 0x1B))
                                    .on_edit(|s: &mut State| &mut s.settings.wallet_password_input),
                            )
                            .child(
                                el().key("wallet-2fa-unlock")
                                    .role("button")
                                    .label("Разблокировать ключ кошелька")
                                    .px(12.0)
                                    .h(36.0)
                                    .radius(9.0)
                                    .fill(tg_blue().alpha(0.24))
                                    .hover(tg_blue().alpha(0.36))
                                    .center()
                                    .on_press(|s: &mut State| {
                                        let pw = s.settings.wallet_password_input.text.clone();
                                        if let Some(td) = &s.td {
                                            td.get_ton_wallet_secret_phrase(&pw);
                                            s.settings.wallet_send_status =
                                                "Запрос ключа…".into();
                                        }
                                    })
                                    .child(
                                        text("Открыть")
                                            .font(TextStyle::new(12.0, 600.0))
                                            .color(tg_blue()),
                                    ),
                            ),
                    )
            } else {
                let copy_seed = s.settings.wallet_seed_phrase.clone();
                row()
                    .w_full()
                    .px(10.0)
                    .py(7.0)
                    .radius(10.0)
                    .fill(Color::srgba_u8(0x4C, 0xD9, 0x64, 0x16))
                    .border(1.0, Color::srgba_u8(0x4C, 0xD9, 0x64, 0x30))
                    .center_y()
                    .justify_between()
                    .gap(8.0)
                    .child(
                        text(format!("✓ Ключ готов ({word_count} слов)"))
                            .font(TextStyle::new(11.5, 600.0))
                            .color(Color::srgb_u8(0x4C, 0xD9, 0x64)),
                    )
                    .child(
                        row()
                            .gap(6.0)
                            .child(
                                el().key("wallet-seed-copy")
                                    .role("button")
                                    .label("Скопировать seed-фразу")
                                    .px(9.0)
                                    .h(24.0)
                                    .radius(8.0)
                                    .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                                    .center()
                                    .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                                        tx.copy(&copy_seed);
                                        s.settings.wallet_send_status =
                                            "Seed-фраза скопирована".into();
                                    })
                                    .child(
                                        text("Копир.")
                                            .font(TextStyle::new(11.0, 600.0))
                                            .color(t.text),
                                    ),
                            )
                            .child(
                                el().key("wallet-seed-clear")
                                    .role("button")
                                    .label("Скрыть и очистить seed-фразу")
                                    .px(9.0)
                                    .h(24.0)
                                    .radius(8.0)
                                    .fill(Color::srgba_u8(0xFF, 0x5E, 0x55, 0x26))
                                    .center()
                                    .on_press(|s: &mut State| {
                                        s.settings.wallet_seed_phrase.clear();
                                        s.settings.wallet_send_status =
                                            "Ключ очищен из памяти".into();
                                    })
                                    .child(
                                        text("Скрыть")
                                            .font(TextStyle::new(11.0, 600.0))
                                            .color(Color::srgb_u8(0xFF, 0x8A, 0x82)),
                                    ),
                            ),
                    )
            })
            .child(if !s.settings.wallet_send_status.is_empty() {
                text(s.settings.wallet_send_status.clone())
                    .font(TextStyle::new(11.5, 500.0))
                    .color(if status_is_err {
                        Color::srgb_u8(0xFF, 0x7A, 0x70)
                    } else if status_is_ok {
                        Color::srgb_u8(0x4C, 0xD9, 0x64)
                    } else {
                        t.text_secondary
                    })
                    .wrap()
            } else {
                el().size(0.0, 0.0)
            })
            .child(
                el().key("wallet-send-submit")
                    .role("button")
                    .label("Подтвердить перевод Gram")
                    .w_full()
                    .h(42.0)
                    .radius(12.0)
                    .fill(tg_blue())
                    .hover(Color::srgb_u8(0x33, 0xA8, 0xEE))
                    .press_scale(0.98)
                    .motion(motion::SNAPPY)
                    .center()
                    .on_press(|s: &mut State| {
                        let to = s.settings.wallet_send_to.text.trim().to_string();
                        let amt_s = s.settings.wallet_send_amount.text.trim().to_string();
                        let comment = s.settings.wallet_send_comment.text.trim().to_string();
                        let seqno_s = s.settings.wallet_seqno.text.trim().to_string();
                        let amount = match crate::wallet_sign::parse_gram_to_nanograms(&amt_s) {
                            Ok(a) => a,
                            Err(e) => {
                                s.settings.wallet_send_status = e.into();
                                return;
                            }
                        };
                        if let Err(e) = crate::wallet_sign::validate_address(&to) {
                            s.settings.wallet_send_status = e.into();
                            return;
                        }
                        if s.settings.wallet_seed_phrase.is_empty() {
                            s.settings.wallet_send_status =
                                "Сначала разблокируйте ключ (пароль 2FA выше).".into();
                            return;
                        }
                        let seqno: u32 = match seqno_s.parse() {
                            Ok(n) => n,
                            Err(_) => {
                                s.settings.wallet_send_status =
                                    "seqno должен быть целым неотрицательным числом".into();
                                return;
                            }
                        };
                        let valid_until = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map(|d| d.as_secs() as u32 + 300)
                            .unwrap_or(0);
                        let from_addr = s
                            .settings
                            .wallet_state
                            .as_ref()
                            .map(|w| w.address.as_str())
                            .unwrap_or("");
                        let pk_b64 = s
                            .settings
                            .wallet_state
                            .as_ref()
                            .map(|w| w.public_key_b64.as_str())
                            .unwrap_or("");
                        let pk_match = crate::wallet_sign::verify_signing_key_matches_b64(
                            &s.settings.wallet_seed_phrase,
                            pk_b64,
                        );
                        crate::log::td(format!(
                            "ton wallet send: seqno={seqno} amount={amount} pubkey_match={pk_match:?}"
                        ));
                        match crate::wallet_sign::build_wallet_tg_transfer_boc(
                            &s.settings.wallet_seed_phrase,
                            from_addr,
                            &to,
                            amount,
                            &comment,
                            seqno,
                            crate::wallet_sign::WALLET_TG_MAINNET_SUBWALLET_ID,
                            valid_until,
                        ) {
                            Ok(boc_b64) => {
                                if let Some(td) = &s.td {
                                    let sending_id = (valid_until & 0x7FFF_FFFF) as i32;
                                    td.send_ton_wallet_transfer(
                                        0,
                                        &to,
                                        amount,
                                        &comment,
                                        false,
                                        sending_id,
                                        &boc_b64,
                                        "",
                                    );
                                    s.settings.wallet_send_status =
                                        "Подписанный перевод отправлен в TDLib…".into();
                                } else {
                                    s.settings.wallet_send_status =
                                        "Нет подключения к TDLib".into();
                                }
                            }
                            Err(e) => {
                                s.settings.wallet_send_status = e.into();
                            }
                        }
                    })
                    .child(
                        text("Отправить Gram")
                            .font(TextStyle::new(13.5, 600.0))
                            .color(Color::WHITE),
                    ),
            )
    } else {
        let mut tabs = row()
            .gap(4.0)
            .padding(3.0)
            .radius(16.0)
            .fill(Color::srgba_u8(0x20, 0x24, 0x2E, 0xEE));
        for (idx, lbl) in [(0u8, "Транзакции"), (1u8, "Коллекции")] {
            let sel = s.settings.wallet_tab == idx;
            tabs = tabs.child(
                el().key(format!("wallet-tab-{idx}"))
                    .role("button")
                    .label(lbl)
                    .px(14.0)
                    .h(26.0)
                    .radius(13.0)
                    .fill(if sel { tg_blue().alpha(0.28) } else { Color::TRANSPARENT })
                    .center()
                    .on_press(move |s: &mut State| s.settings.wallet_tab = idx)
                    .child(
                        text(lbl)
                            .font(TextStyle::new(12.0, 500.0))
                            .color(if sel { tg_blue() } else { t.text_secondary }),
                    ),
            );
        }
        let mut tx_list = col().w_full().gap(6.0);
        if s.settings.wallet_tab == 1 {
            if s.settings.wallet_nfts.is_empty() {
                tx_list = tx_list.child(
                    el().w_full().py(24.0).center().child(
                        text("NFT в кошельке пока не найдены")
                            .font(type_::LABEL)
                            .color(t.text_secondary),
                    ),
                );
            } else {
                for nft in &s.settings.wallet_nfts {
                    let thumb = if let Some(p) = &nft.thumb_path
                        && let Some(dec) = s.media.images.get(p, true).or_else(|| s.media.images.get(p, false))
                    {
                        el().size(40.0, 40.0)
                            .radius(10.0)
                            .clip_rounded(10.0)
                            .pixels_fit(&dec.pixels, SurfaceFit::Fill)
                    } else {
                        el().size(40.0, 40.0)
                            .radius(10.0)
                            .fill(tg_blue().alpha(0.22))
                            .center()
                            .child(text("◆").font(TextStyle::new(16.0, 600.0)).color(tg_blue()))
                    };
                    let addr_copy = nft.address.clone();
                    tx_list = tx_list.child(
                        row()
                            .w_full()
                            .px(12.0)
                            .py(8.0)
                            .gap(10.0)
                            .radius(12.0)
                            .fill(Color::srgba_u8(0x20, 0x24, 0x2E, 0xE6))
                            .hover(Color::srgba_u8(0x28, 0x2D, 0x3A, 0xF0))
                            .center_y()
                            .on_press(move |_s: &mut State, tx: &mut rune::Tx| {
                                tx.copy(&addr_copy);
                            })
                            .child(thumb)
                            .child(
                                col()
                                    .gap(2.0)
                                    .grow(1.0)
                                    .shrink()
                                    .child(
                                        text(nft.name.clone())
                                            .font(TextStyle::new(13.0, 600.0))
                                            .color(t.text)
                                            .truncate(),
                                    )
                                    .child(
                                        text(if !nft.description.is_empty() {
                                            nft.description.clone()
                                        } else {
                                            nft.address.clone()
                                        })
                                        .font(TextStyle::new(11.0, 400.0))
                                        .color(t.text_secondary)
                                        .truncate(),
                                    ),
                            ),
                    );
                }
            }
        } else if s.settings.wallet_txs.is_empty() {
            tx_list = tx_list.child(
                el().w_full().py(24.0).center().child(
                    text("Транзакций пока нет")
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                ),
            );
        } else {
            for tx in &s.settings.wallet_txs {
                let amt = tx.amount as f64 / 1_000_000_000.0;
                let is_pos = tx.amount >= 0;
                let amt_str = if tx.amount == 0 {
                    "—".into()
                } else if is_pos {
                    format!("+{amt:.2} ◆")
                } else {
                    format!("{amt:.2} ◆")
                };
                let peer_short = if tx.peer.len() > 22 {
                    format!("{}…{}", &tx.peer[..10], &tx.peer[tx.peer.len() - 6..])
                } else {
                    tx.peer.clone()
                };
                let ts = format::format_date_time(tx.date);
                tx_list = tx_list.child(
                    row()
                        .w_full()
                        .px(12.0)
                        .py(9.0)
                        .radius(12.0)
                        .fill(Color::srgba_u8(0x20, 0x24, 0x2E, 0xE6))
                        .center_y()
                        .justify_between()
                        .gap(10.0)
                        .child(
                            row()
                                .gap(10.0)
                                .center_y()
                                .grow(1.0)
                                .shrink()
                                .child(
                                    el().size(32.0, 32.0)
                                        .radius(16.0)
                                        .fill(if is_pos {
                                            Color::srgba_u8(0x4C, 0xD9, 0x64, 0x1E)
                                        } else {
                                            tg_blue().alpha(0.22)
                                        })
                                        .center()
                                        .child(
                                            text(if is_pos { "↓" } else { "↑" })
                                                .font(TextStyle::new(14.0, 700.0))
                                                .color(if is_pos {
                                                    Color::srgb_u8(0x4C, 0xD9, 0x64)
                                                } else {
                                                    tg_blue()
                                                }),
                                        ),
                                )
                                .child(
                                    col()
                                        .gap(2.0)
                                        .grow(1.0)
                                        .shrink()
                                        .child(
                                            text(if !peer_short.is_empty() {
                                                peer_short
                                            } else {
                                                tx.kind.clone()
                                            })
                                            .font(TextStyle::new(13.0, 600.0))
                                            .color(t.text)
                                            .truncate(),
                                        )
                                        .child(
                                            text(if tx.is_failed {
                                                format!("{} · Ошибка · {ts}", tx.kind)
                                            } else if tx.is_spam {
                                                format!("{} · Спам · {ts}", tx.kind)
                                            } else if !tx.comment.is_empty() {
                                                tx.comment.clone()
                                            } else if tx.fee_amount > 0 {
                                                format!(
                                                    "{} · комиссия {:.4} · {ts}",
                                                    tx.kind,
                                                    tx.fee_amount as f64 / 1_000_000_000.0
                                                )
                                            } else {
                                                format!("{} · {ts}", tx.kind)
                                            })
                                            .font(TextStyle::new(11.0, 400.0))
                                            .color(if tx.is_failed {
                                                Color::srgb_u8(0xFF, 0x7A, 0x70)
                                            } else {
                                                t.text_secondary
                                            })
                                            .truncate(),
                                        ),
                                ),
                        )
                        .child(
                            text(amt_str)
                                .font(TextStyle::new(12.5, 600.0))
                                .color(if tx.amount == 0 {
                                    t.text_secondary
                                } else if is_pos {
                                    Color::srgb_u8(0x4C, 0xD9, 0x64)
                                } else {
                                    t.text
                                }),
                        ),
                );
            }
        }
        col()
            .w_full()
            .grow(1.0)
            .shrink()
            .min_h(0.0)
            .gap(10.0)
            .child(
                row()
                    .w_full()
                    .center_y()
                    .justify_between()
                    .child(tabs)
                    .child(
                        el().key("wallet-txs-refresh")
                            .role("button")
                            .label("Обновить транзакции и баланс")
                            .size(30.0, 30.0)
                            .radius(15.0)
                            .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
                            .center()
                            .on_press(|s: &mut State| {
                                if let Some(td) = &s.td {
                                    td.load_ton_wallet_state();
                                    td.get_ton_wallet_transactions(30);
                                    td.get_ton_wallet_staking_info();
                                    td.get_ton_wallet_nfts(20);
                                }
                            })
                            .child(
                                text("↻")
                                    .font(TextStyle::new(14.0, 600.0))
                                    .color(t.text_secondary),
                            ),
                    ),
            )
            .child(
                col()
                    .w_full()
                    .grow(1.0)
                    .shrink()
                    .min_h(120.0)
                    .scroll(rune::ScrollSpec::default())
                    .child(tx_list),
            )
    };

    let card = col()
        .key("wallet-modal-card")
        .w(440.0)
        .h(620.0)
        .padding(18.0)
        .gap(12.0)
        .radius(18.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0x14, 0x16, 0x1E, 0xF5))
        .backdrop_blur(BackdropBlur::new(24.0).saturate(1.3))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
        .shadow(18.0, 44.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x6E))
        .on_press(|_: &mut State| {})
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(
                    text("Деньги")
                        .font(TextStyle::new(16.5, 700.0))
                        .color(t.text),
                )
                .child(
                    el().key("wallet-close")
                        .role("button")
                        .label("Закрыть кошелёк")
                        .size(28.0, 28.0)
                        .radius(14.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
                        .center()
                        .child(text("✕").font(type_::LABEL).color(t.text_secondary))
                        .on_press(|s: &mut State| {
                            s.settings.wallet_open = false;
                            s.settings.wallet_mode = 0;
                        }),
                ),
        )
        .child(hero)
        .child(action_row)
        .child(if mode == 0
            && let Some(st) = &s.settings.wallet_staking
            && st.annual_rate > 0.0
        {
            row()
                .w_full()
                .px(12.0)
                .py(10.0)
                .gap(10.0)
                .radius(12.0)
                .fill(Color::srgba_u8(0x1E, 0x22, 0x2C, 0xF0))
                .center_y()
                .child(
                    el().size(32.0, 32.0)
                        .radius(16.0)
                        .fill(Color::srgba_u8(0x4C, 0xD9, 0x64, 0x22))
                        .center()
                        .child(
                            text("↗")
                                .font(TextStyle::new(15.0, 700.0))
                                .color(Color::srgb_u8(0x4C, 0xD9, 0x64)),
                        ),
                )
                .child(
                    col()
                        .gap(1.0)
                        .grow(1.0)
                        .child(
                            text(format!("Доходность {:.1}% годовых", st.annual_rate))
                                .font(TextStyle::new(13.0, 600.0))
                                .color(t.text),
                        )
                        .child(
                            text(if st.staked_amount > 0 {
                                format!(
                                    "В стейкинге: {:.2} GRAM · Доход: +{:.4}",
                                    st.staked_amount as f64 / 1_000_000_000.0,
                                    st.total_profit as f64 / 1_000_000_000.0
                                )
                            } else {
                                "Вывод в любой момент".into()
                            })
                            .font(TextStyle::new(11.0, 400.0))
                            .color(t.text_secondary),
                        ),
                )
        } else {
            el().size(0.0, 0.0)
        })
        .child(body_el);

    el().key("wallet-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x70))
        .center()
        .on_press(|s: &mut State| {
            s.settings.wallet_open = false;
            s.settings.wallet_mode = 0;
        })
        .child(card)
}
