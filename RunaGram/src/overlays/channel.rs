use super::*;

pub fn event_log_modal(s: &State, t: Theme) -> El {
    let chat_id = s.chat.selected_chat.unwrap_or(0);
    let events = s.profile.event_log.get(&chat_id);
    let mut list = col().w_full().gap(6.0);
    match events {
        None => {
            list = list.child(
                el().w_full().py(32.0).center().child(
                    text("Загрузка недавних действий…")
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                ),
            );
        }
        Some(arr) if arr.is_empty() => {
            list = list.child(
                el().w_full().py(32.0).center().child(
                    text("За последние 48 часов событий нет")
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                ),
            );
        }
        Some(arr) => {
            for ev in arr {
                let actor = ev
                    .actor_user_id
                    .and_then(|uid| s.profile.user_names.get(&uid).cloned())
                    .or_else(|| {
                        ev.actor_chat_id
                            .and_then(|cid| s.sidebar.chats.get(&cid).map(|c| c.title.clone()))
                    })
                    .unwrap_or_else(|| "Участник".into());
                let ts = format::format_time(ev.date);
                if ev.is_system {
                    list = list.child(
                        row().w_full().center().child(
                            el().px(12.0)
                                .py(4.0)
                                .radius(12.0)
                                .fill(Color::srgba_u8(0x1C, 0x1F, 0x28, 0xE6))
                                .child(
                                    text(format!("{actor} {} {ts}", ev.summary))
                                        .font(TextStyle::new(11.5, 500.0))
                                        .color(t.text_secondary),
                                ),
                        ),
                    );
                } else {
                    let mut card = col()
                        .max_w(480.0)
                        .px(12.0)
                        .py(8.0)
                        .gap(3.0)
                        .radius(12.0)
                        .fill(Color::srgba_u8(0x1E, 0x22, 0x2C, 0xEC))
                        .child(
                            row()
                                .gap(6.0)
                                .center_y()
                                .child(
                                    text(format!("{actor} {}", ev.summary))
                                        .font(TextStyle::new(12.5, 500.0))
                                        .color(tg_blue()),
                                )
                                .child(
                                    text(ts)
                                        .font(TextStyle::new(10.5, 400.0))
                                        .color(t.text_secondary),
                                ),
                        );
                    if !ev.detail.is_empty() {
                        card = card.child(
                            text(ev.detail.clone())
                                .font(TextStyle::new(12.5, 400.0))
                                .color(t.text)
                                .wrap(),
                        );
                    }
                    list = list.child(row().w_full().child(card));
                }
            }
        }
    }

    let card = col()
        .key("event-log-card")
        .w(680.0)
        .max_h(600.0)
        .padding(18.0)
        .gap(12.0)
        .radius(18.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0x12, 0x14, 0x1A, 0xF2))
        .backdrop_blur(BackdropBlur::new(22.0).saturate(1.2))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
        .shadow(18.0, 44.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x6E))
        .on_press(|_: &mut State| {})
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(
                    col()
                        .gap(1.0)
                        .child(
                            text("Недавние действия")
                                .font(TextStyle::new(16.0, 600.0))
                                .color(t.text),
                        )
                        .child(
                            text("Все действия за последние 48 ч")
                                .font(TextStyle::new(11.5, 400.0))
                                .color(t.text_secondary),
                        ),
                )
                .child(
                    el().key("event-log-close")
                        .role("button")
                        .label("Закрыть недавние действия")
                        .size(28.0, 28.0)
                        .radius(14.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
                        .center()
                        .child(text("✕").font(type_::LABEL).color(t.text_secondary))
                        .on_press(|s: &mut State| s.profile.event_log_open = false),
                ),
        )
        .child(
            col()
                .w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .scroll(rune::ScrollSpec::default())
                .child(list),
        );

    el().key("event-log-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x86))
        .center()
        .on_press(|s: &mut State| s.profile.event_log_open = false)
        .child(card)
}

pub fn channel_stats_modal(s: &State, t: Theme) -> El {
    let chat_id = s.chat.selected_chat.unwrap_or(0);
    let stats = s.profile.channel_stats.get(&chat_id);
    let active_tab = s.profile.stats_tab;

    let mut content = col().w_full().gap(14.0);
    if active_tab == 0 {
        match stats {
            None => {
                content = content.child(
                    el().w_full().py(40.0).center().child(
                        text("Загрузка статистики канала…")
                            .font(type_::BODY)
                            .color(t.text_secondary),
                    ),
                );
            }
            Some(st) => {
                let metric_cell = |title: &'static str, m: &crate::tdlib::StatMetric, is_int: bool| {
                    let val_s = if is_int {
                        format!("{:.0}", m.value)
                    } else {
                        format!("{:.1}", m.value)
                    };
                    let delta = m.value - m.prev;
                    let delta_s = if delta >= 0.0 {
                        format!("+{:.0} ({:.1}%)", delta, m.growth_pct)
                    } else {
                        format!("{:.0} ({:.1}%)", delta, m.growth_pct)
                    };
                    let delta_c = if delta >= 0.0 {
                        Color::srgb_u8(0x4C, 0xD9, 0x64)
                    } else {
                        Color::srgb_u8(0xFF, 0x62, 0x5A)
                    };
                    col()
                        .gap(2.0)
                        .grow(1.0)
                        .child(
                            row()
                                .gap(6.0)
                                .center_y()
                                .child(
                                    text(val_s)
                                        .font(TextStyle::new(15.0, 700.0))
                                        .color(t.text),
                                )
                                .child(
                                    text(delta_s)
                                        .font(TextStyle::new(11.5, 500.0))
                                        .color(delta_c),
                                ),
                        )
                        .child(
                            text(title)
                                .font(TextStyle::new(11.5, 400.0))
                                .color(t.text_secondary),
                        )
                };
                let summary_card = col()
                    .w_full()
                    .padding(14.0)
                    .gap(12.0)
                    .radius(14.0)
                    .fill(Color::srgb_u8(0x1C, 0x1E, 0x26))
                    .child(
                        row()
                            .w_full()
                            .gap(16.0)
                            .child(metric_cell("Подписчики", &st.member_count, true))
                            .child(
                                col()
                                    .gap(2.0)
                                    .grow(1.0)
                                    .child(
                                        text(format!("{:.1}%", st.enabled_notifications_pct))
                                            .font(TextStyle::new(15.0, 700.0))
                                            .color(t.text),
                                    )
                                    .child(
                                        text("Уведомления включены")
                                            .font(TextStyle::new(11.5, 400.0))
                                            .color(t.text_secondary),
                                    ),
                            ),
                    )
                    .child(
                        row()
                            .w_full()
                            .gap(16.0)
                            .child(metric_cell("Просмотры постов", &st.mean_view_count, true))
                            .child(metric_cell("Пересылка постов", &st.mean_share_count, true)),
                    )
                    .child(metric_cell("Реакции на посты", &st.mean_reaction_count, false));
                content = content
                    .child(
                        text("Общая")
                            .font(TextStyle::new(13.0, 600.0))
                            .color(t.text_secondary),
                    )
                    .child(summary_card);

                if let Some(g) = &st.member_graph {
                    content = content.child(stat_graph_card("Рост", g, t));
                }
                if let Some(g) = &st.join_graph {
                    content = content.child(stat_graph_card("Подписчики", g, t));
                }
                if let Some(g) = &st.view_by_hour_graph {
                    content = content.child(stat_graph_card("Просмотры по часам (UTC)", g, t));
                }
                if let Some(g) = &st.view_by_source_graph {
                    content = content.child(stat_graph_card("Источники просмотров", g, t));
                }
            }
        }
    } else if active_tab == 1 {
        // "Голоса" (boosts) tab.
        let total = s
            .profile
            .chat_boost_total
            .get(&chat_id)
            .copied()
            .unwrap_or(0);
        let boosts = s.profile.chat_boosts.get(&chat_id);
        let mut b = col().w_full().gap(8.0);
        match boosts {
            None => {
                b = b.child(
                    el().w_full().py(32.0).center().child(
                        text("Загрузка голосов…")
                            .font(type_::LABEL)
                            .color(t.text_secondary),
                    ),
                );
            }
            Some(items) => {
                b = b.child(
                    row()
                        .w_full()
                        .px(14.0)
                        .py(10.0)
                        .radius(12.0)
                        .fill(Color::srgb_u8(0x1C, 0x1F, 0x26))
                        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                        .center_y()
                        .gap(8.0)
                        .child(
                            text("Голоса за канал")
                                .font(TextStyle::new(13.0, 600.0))
                                .color(t.text)
                                .grow(1.0),
                        )
                        .child(
                            text(format!("{}", total.max(items.len() as i32)))
                                .font(TextStyle::new(14.0, 700.0))
                                .color(tg_blue()),
                        ),
                );
                if items.is_empty() {
                    b = b.child(
                        el().w_full().py(28.0).center().child(
                            text("Пока нет голосов за канал")
                                .font(type_::LABEL)
                                .color(t.text_secondary),
                        ),
                    );
                } else {
                    let mut list = col().w_full().gap(6.0);
                    for (bi, boost) in items.iter().take(60).enumerate() {
                        let name = s
                            .profile
                            .user_names
                            .get(&boost.user_id)
                            .cloned()
                            .filter(|n| !n.is_empty())
                            .unwrap_or_else(|| format!("Пользователь {}", boost.user_id));
                        let initial = name
                            .chars()
                            .next()
                            .unwrap_or('?')
                            .to_uppercase()
                            .to_string();
                        let src = match boost.source.as_str() {
                            "gift" => "подарок",
                            "giveaway" => "розыгрыш",
                            _ => "Telegram Premium",
                        };
                        let until = if boost.expiration_date > 0 {
                            format!(" · до {}", format::format_date_label(boost.expiration_date))
                        } else {
                            String::new()
                        };
                        list = list.child(
                            row()
                                .key(format!("boost-tab-row-{bi}"))
                                .w_full()
                                .px(12.0)
                                .py(9.0)
                                .gap(12.0)
                                .radius(10.0)
                                .fill(Color::srgb_u8(0x1C, 0x1F, 0x26))
                                .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                                .center_y()
                                .child(
                                    el().size(36.0, 36.0)
                                        .radius(18.0)
                                        .fill(crate::sidebar::peer_avatar_color(boost.user_id, 0))
                                        .center()
                                        .child(
                                            text(initial)
                                                .font(TextStyle::new(14.0, 700.0))
                                                .color(Color::WHITE),
                                        ),
                                )
                                .child(
                                    col()
                                        .grow(1.0)
                                        .shrink()
                                        .min_w(0.0)
                                        .gap(2.0)
                                        .child(
                                            text(name)
                                                .font(TextStyle::new(13.0, 600.0))
                                                .color(t.text)
                                                .truncate(),
                                        )
                                        .child(
                                            text(format!("{src}{until}"))
                                                .font(TextStyle::new(11.0, 400.0))
                                                .color(t.text_secondary)
                                                .truncate(),
                                        ),
                                )
                                .child(
                                    text(format!("+{} ★", boost.count))
                                        .font(TextStyle::new(13.0, 700.0))
                                        .color(Color::srgb_u8(0xFF, 0xC8, 0x3D)),
                                ),
                        );
                    }
                    b = b.child(list);
                }
            }
        }
        content = content.child(b);
    } else {
        content = content.child(super::channel_manage::monetization_content(s, t, chat_id));
    }

    let tabs = row()
        .gap(4.0)
        .padding(4.0)
        .radius(18.0)
        .fill(Color::srgba_u8(0x1E, 0x20, 0x28, 0xF2))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12));
    let mut tabs = tabs;
    for (idx, lbl) in [(0u8, "Статистика"), (1u8, "Голоса"), (2u8, "Монетизация")] {
        let sel = active_tab == idx;
        tabs = tabs.child(
            el().key(format!("stats-tab-{idx}"))
                .role("button")
                .label(lbl)
                .px(14.0)
                .h(28.0)
                .radius(14.0)
                .fill(if sel { tg_blue().alpha(0.28) } else { Color::TRANSPARENT })
                .center()
                .on_press(move |s: &mut State| s.set_stats_tab(idx))
                .child(
                    text(lbl)
                        .font(TextStyle::new(12.0, 500.0))
                        .color(if sel { tg_blue() } else { t.text_secondary }),
                ),
        );
    }

    let card = col()
        .key("channel-stats-card")
        .w(880.0)
        .h(660.0)
        .padding(18.0)
        .gap(12.0)
        .radius(18.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0x12, 0x14, 0x1A, 0xF6))
        .backdrop_blur(BackdropBlur::new(22.0).saturate(1.2))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
        .shadow(18.0, 44.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x70))
        .on_press(|_: &mut State| {})
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(
                    text(match active_tab {
                        1 => "Голоса",
                        2 => "Монетизация",
                        _ => "Статистика",
                    })
                        .font(TextStyle::new(17.0, 700.0))
                        .color(t.text),
                )
                .child(
                    el().key("stats-close")
                        .role("button")
                        .label("Закрыть статистику")
                        .size(28.0, 28.0)
                        .radius(14.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
                        .center()
                        .child(text("✕").font(type_::LABEL).color(t.text_secondary))
                        .on_press(|s: &mut State| s.profile.stats_open = false),
                ),
        )
        .child(
            col()
                .w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .scroll(rune::ScrollSpec::default())
                .child(content),
        )
        .child(row().w_full().center().pt(4.0).child(tabs));

    el().key("stats-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x86))
        .center()
        .on_press(|s: &mut State| s.profile.stats_open = false)
        .child(card)
}

fn stat_graph_card(title: &str, g: &crate::tdlib::StatGraph, t: Theme) -> El {
    let w = 700.0f32;
    let h = 150.0f32;
    let mut shape = Shape::new();
    // Subtle horizontal gridlines
    for i in 0..=4 {
        let y = 10.0 + (h - 20.0) * (i as f32 / 4.0);
        shape = shape.stroke_svg(
            &format!("M0 {y:.1} L{w:.1} {y:.1}"),
            1.0,
            LineCap::Round,
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10),
        );
    }

    let n = g.series.iter().map(|s| s.values.len()).max().unwrap_or(0);
    if n >= 2 {
        let max_val = if g.is_stacked_bar {
            (0..n)
                .map(|i| {
                    g.series
                        .iter()
                        .map(|s| s.values.get(i).copied().unwrap_or(0.0).max(0.0))
                        .sum::<f64>()
                })
                .fold(1.0f64, f64::max)
        } else {
            g.series
                .iter()
                .flat_map(|s| s.values.iter().copied())
                .fold(1.0f64, f64::max)
        };
        let min_val = if g.is_stacked_bar {
            0.0
        } else {
            g.series
                .iter()
                .flat_map(|s| s.values.iter().copied())
                .fold(f64::MAX, f64::min)
                .min(0.0)
        };
        let span = (max_val - min_val).max(1.0);

        if g.is_stacked_bar {
            let bw = (w / n as f32).max(2.0);
            for i in 0..n {
                let x = i as f32 * bw + bw * 0.5;
                let mut acc = 0.0f64;
                for sr in &g.series {
                    let v = sr.values.get(i).copied().unwrap_or(0.0).max(0.0);
                    if v <= 0.0 {
                        continue;
                    }
                    let y0 = (h - 10.0) - ((acc - min_val) / span) as f32 * (h - 20.0);
                    acc += v;
                    let y1 = (h - 10.0) - ((acc - min_val) / span) as f32 * (h - 20.0);
                    let col_c = parse_hex_color(&sr.color_hex);
                    shape = shape.stroke_svg(
                        &format!("M{x:.1} {y0:.1} L{x:.1} {y1:.1}"),
                        (bw - 1.5).max(1.5),
                        LineCap::Butt,
                        col_c,
                    );
                }
            }
        } else {
            for sr in &g.series {
                let mut d = String::new();
                for (i, v) in sr.values.iter().enumerate() {
                    let x = (i as f32 / (n - 1) as f32) * w;
                    let y = (h - 10.0) - ((*v - min_val) / span) as f32 * (h - 20.0);
                    if i == 0 {
                        d.push_str(&format!("M{x:.1} {y:.1}"));
                    } else if g.is_step {
                        let prev_y = (h - 10.0)
                            - ((sr.values[i - 1] - min_val) / span) as f32 * (h - 20.0);
                        d.push_str(&format!(" L{x:.1} {prev_y:.1} L{x:.1} {y:.1}"));
                    } else {
                        d.push_str(&format!(" L{x:.1} {y:.1}"));
                    }
                }
                shape = shape.stroke_svg(&d, 2.0, LineCap::Round, parse_hex_color(&sr.color_hex));
            }
        }
    }

    let mut legend = row().gap(12.0).wrap().center_y();
    for sr in &g.series {
        legend = legend.child(
            row()
                .gap(5.0)
                .center_y()
                .child(el().size(9.0, 9.0).radius(3.0).fill(parse_hex_color(&sr.color_hex)))
                .child(
                    text(sr.label.clone())
                        .font(TextStyle::new(11.0, 400.0))
                        .color(t.text_secondary),
                ),
        );
    }

    let first_lbl = g.labels.first().cloned().unwrap_or_default();
    let mid_lbl = g.labels.get(g.labels.len() / 2).cloned().unwrap_or_default();
    let last_lbl = g.labels.last().cloned().unwrap_or_default();

    col()
        .w_full()
        .padding(14.0)
        .gap(8.0)
        .radius(14.0)
        .fill(Color::srgb_u8(0x1C, 0x1E, 0x26))
        .child(
            text(title.to_string())
                .font(TextStyle::new(13.0, 600.0))
                .color(t.text),
        )
        .child(el().w(w).h(h).shape(shape))
        .child(
            row()
                .w(w)
                .justify_between()
                .child(text(first_lbl).font(TextStyle::new(10.0, 400.0)).color(t.text_secondary))
                .child(text(mid_lbl).font(TextStyle::new(10.0, 400.0)).color(t.text_secondary))
                .child(text(last_lbl).font(TextStyle::new(10.0, 400.0)).color(t.text_secondary)),
        )
        .child(legend)
}

fn parse_hex_color(hex: &str) -> Color {
    let h = hex.trim_start_matches('#');
    if h.len() >= 6
        && let Ok(v) = u32::from_str_radix(&h[..6], 16)
    {
        return Color::srgb_u8(
            ((v >> 16) & 0xFF) as u8,
            ((v >> 8) & 0xFF) as u8,
            (v & 0xFF) as u8,
        );
    }
    tg_blue()
}
