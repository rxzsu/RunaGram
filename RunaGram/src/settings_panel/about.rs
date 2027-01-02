use super::*;
use crate::updater::{CURRENT_VERSION, apply_and_restart};

pub(super) fn about_detail(s: &State, t: Theme) -> El {
    let u = &s.settings.updater;

    let mut update_card = glass_card()
        .padding(14.0)
        .gap(10.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(
                    col()
                        .gap(2.0)
                        .child(
                            text("Обновления (дельта)")
                                .font(BODY_13)
                                .color(t.text),
                        )
                        .child(
                            text(if !u.status.is_empty() {
                                u.status.clone()
                            } else {
                                format!("Установлена версия v{CURRENT_VERSION}")
                            })
                            .font(SMALL_12)
                            .color(t.text_secondary),
                        ),
                )
                .child(
                    el().key("updater-check-btn")
                        .role("button")
                        .label("Проверить обновления")
                        .h(30.0)
                        .px(12.0)
                        .radius(15.0)
                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
                        .center()
                        .on_press(|s: &mut State| {
                            s.check_for_updates();
                        })
                        .child(
                            text(if u.checking {
                                "Проверка…"
                            } else {
                                "Проверить"
                            })
                            .font(TextStyle::new(11.5, 600.0))
                            .color(t.text),
                        ),
                ),
        );

    if let Some(err) = &u.error {
        update_card = update_card.child(
            text(err.clone())
                .font(SMALL_12)
                .color(Color::srgb_u8(0xF0, 0x7A, 0x7A))
                .wrap(),
        );
    }

    if let Some(ver) = &u.ready_version {
        let staged = u.staged_exe.clone();
        let setup = u.setup_installer.clone();
        update_card = update_card.child(
            el().key("updater-restart-btn")
                .role("button")
                .label("Перезапустить и применить")
                .w_full()
                .h(36.0)
                .radius(10.0)
                .fill(Color::srgb_u8(0x3B, 0xA5, 0x5D))
                .hover(Color::srgb_u8(0x46, 0xB8, 0x6B))
                .center()
                .on_press(move |s: &mut State| {
                    if let Err(e) = apply_and_restart(staged.as_deref(), setup.as_deref()) {
                        s.toast(e);
                    }
                })
                .child(
                    text(format!("Перезапустить и обновить до v{ver}"))
                        .font(TextStyle::new(13.0, 600.0))
                        .color(Color::WHITE),
                ),
        );
    } else if u.downloading {
        let frac = if u.progress_total > 0 {
            (u.progress_done as f32 / u.progress_total as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let bar_w = 340.0;
        update_card = update_card.child(
            col()
                .w_full()
                .gap(6.0)
                .child(
                    el().w(bar_w)
                        .h(6.0)
                        .radius(3.0)
                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
                        .child(
                            el().w((bar_w * frac).max(6.0))
                                .h(6.0)
                                .radius(3.0)
                                .fill(tg_blue()),
                        ),
                )
                .child(
                    text(format!(
                        "{} — {:.1}%",
                        u.status,
                        frac * 100.0
                    ))
                    .font(SMALL_12)
                    .color(t.text_secondary),
                ),
        );
    } else if let Some(plan) = &u.plan {
        let dl_mb = plan.download_bytes as f64 / (1024.0 * 1024.0);
        let full_mb = plan.full_bytes as f64 / (1024.0 * 1024.0);
        let desc = if plan.need_full_setup {
            format!(
                "Доступна v{}. Обновился TDLib — потребуется полный установщик ({full_mb:.1} МБ).",
                plan.manifest.version
            )
        } else if plan.total_chunks > 0 && plan.download_bytes < plan.full_bytes {
            format!(
                "Доступна v{}. Дельта: {dl_mb:.1} МБ вместо {full_mb:.1} МБ ({} из {} блоков изменено).",
                plan.manifest.version, plan.changed_chunks, plan.total_chunks
            )
        } else {
            format!(
                "Доступна v{}. Размер загрузки: {full_mb:.1} МБ (TDLib не перекачивается).",
                plan.manifest.version
            )
        };
        let btn_lbl = format!("Скачать и установить v{}", plan.manifest.version);
        update_card = update_card.child(
            col()
                .w_full()
                .gap(8.0)
                .child(
                    text(desc)
                        .font(SMALL_12)
                        .color(t.text)
                        .wrap(),
                )
                .child(
                    el().key("updater-install-btn")
                        .role("button")
                        .label(btn_lbl.clone())
                        .w_full()
                        .h(36.0)
                        .radius(10.0)
                        .fill(tg_blue())
                        .hover(tg_blue().alpha(0.88))
                        .center()
                        .on_press(|s: &mut State| {
                            s.start_update_download();
                        })
                        .child(
                            text(btn_lbl)
                                .font(TextStyle::new(13.0, 600.0))
                                .color(Color::WHITE),
                        ),
                ),
        );
    }

    col()
        .w_full()
        .gap(12.0)
        .child(update_card)
        .child(list_card(vec![
            info_row("Версия", &format!("v{CURRENT_VERSION}"), t),
            info_row("Интерфейс", "Rune (Rust)", t),
            info_row("Telegram API", "TDLib 1.8.73", t),
        ]))
        .child(section_label("Помощь и правовая информация", t))
        .child(list_card(vec![
            nav_row(
                "about-faq",
                "Вопросы и ответы (FAQ)",
                "telegram.org",
                |s: &mut State| {
                    s.settings.status = "https://telegram.org/faq".into();
                },
            ),
            nav_row(
                "about-privacy-policy",
                "Политика конфиденциальности",
                "telegram.org",
                |s: &mut State| {
                    s.settings.status = "https://telegram.org/privacy".into();
                },
            ),
            nav_row(
                "about-support",
                "Задать вопрос",
                "@spambot / FAQ",
                |s: &mut State| {
                    s.settings.status = "https://telegram.org/support".into();
                },
            ),
        ]))
        .child(status_line(s, t))
        .child(
            text("Нативный Telegram-клиент на Rust, Rune и TDLib.")
                .font(SMALL_12)
                .color(t.text_secondary),
        )
}

fn info_row(label: &str, value: &str, t: Theme) -> El {
    row()
        .w_full()
        .h(42.0)
        .px(14.0)
        .center_y()
        .child(text(label.to_string()).font(BODY_13).color(t.text))
        .child(el().grow(1.0))
        .child(text(value.to_string()).font(SMALL_12).color(t.text_secondary))
}
