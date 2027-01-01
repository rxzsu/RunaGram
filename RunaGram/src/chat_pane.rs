use crate::bubble::message_bubble_block;
use crate::format;
use crate::sidebar::with_online_dot;
use crate::state::{State, tg_blue};
use rune::tok::{Theme, motion, type_};
use rune::{
    BackdropBlur, Color, El, GrowthSpec, LineCap, ScrollPos, ScrollSpec, Shape,
    SurfaceFit, TextEdit, Transition, Tx, auto_grow, col, el, row, text, text_input,
};

pub fn chat_pane(s: &State, t: Theme, chat_id: i64) -> El {
    let chat_title = s
        .sidebar
        .chats
        .get(&chat_id)
        .map(|c| c.title.clone())
        .unwrap_or_else(|| "Чат".into());
    let forum_topic = s.active_topic_for(chat_id);
    let is_saved_chat = s.is_saved_chat(chat_id);
    let title: String = if is_saved_chat && forum_topic.is_none() {
        "Избранное".into()
    } else if forum_topic.is_some() {
        let n = s.forum.active_topic_name.clone();
        if n.is_empty() { "Тема".into() } else { n }
    } else {
        chat_title.clone()
    };
    let header_online = !is_saved_chat
        && s
        .sidebar
        .chats
        .get(&chat_id)
        .and_then(|c| c.user_id)
        .is_some_and(|uid| {
            let st = s.profile.user_statuses.get(&uid).map(String::as_str);
            if st == Some("бот") {
                return false;
            }
            matches!(st, Some("онлайн" | "в сети")) || s.chat.chat_actions.contains_key(&chat_id)
        });
    let header_avatar = if is_saved_chat {
        el().size(34.0, 34.0)
            .radius(17.0)
            .fill(tg_blue().alpha(0.26))
            .center()
            .child(
                el().size(18.0, 18.0).shape(
                    Shape::new().stroke_svg(
                        "M6.0 3.5 L12.0 3.5 L12.0 14.5 L9.0 12.2 L6.0 14.5 Z",
                        1.5,
                        LineCap::Round,
                        tg_blue(),
                    ),
                ),
            )
    } else if let Some(chat) = s.sidebar.chats.get(&chat_id) {
        let base = if let Some(path) = &chat.photo_path
            && let Some(decoded) = s.media.images.get(path, true)
        {
            el().size(34.0, 34.0)
                .radius(17.0)
                .clip_rounded(17.0)
                .pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown)
        } else {
            let initial = chat
                .title
                .chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .to_string();
            el().size(34.0, 34.0)
                .radius(17.0)
                .fill(crate::sidebar::peer_avatar_color(chat.id, chat.accent_color_id))
                .center()
                .child(text(initial).font(type_::LABEL).color(Color::WHITE))
        };
        with_online_dot(base, 34.0, header_online, Color::srgb_u8(0x18, 0x19, 0x1E))
    } else {
        el().size(0.0, 0.0)
    };
    let is_channel = s.sidebar.chats.get(&chat_id).is_some_and(|c| c.is_channel);
    let status_info = if is_saved_chat {
        let n = s.chat.messages.get(&chat_id).map_or(0, Vec::len);
        Some((
            if n > 0 {
                format!("{} сообщений", n)
            } else {
                "Сохранённые сообщения".into()
            },
            false,
        ))
    } else if forum_topic.is_some() {
        Some((chat_title.clone(), false))
    } else {
        s.chat
        .chat_actions
        .get(&chat_id)
        .map(|a| (a.clone(), true))
        .or_else(|| {
            if is_channel {
                let count = s
                    .profile
                    .group_full_profiles
                    .get(&chat_id)
                    .map(|g| g.member_count)
                    .unwrap_or(0);
                if count > 0 {
                    Some((format!("{count} подписчиков"), false))
                } else {
                    Some(("Канал".into(), false))
                }
            } else {
                s.sidebar.chats
                    .get(&chat_id)
                    .and_then(|c| c.user_id)
                    .and_then(|uid| s.profile.user_statuses.get(&uid))
                    .map(|st| (st.clone(), st == "онлайн" || st == "в сети"))
            }
        })
    };
    let is_typing_header = !is_saved_chat && s.chat.chat_actions.contains_key(&chat_id);
    let header_title_row = row().gap(6.0).center_y().child(
        text(title.clone()).font(type_::LABEL).color(t.text).truncate(),
    );
    let channel_username = s
        .profile
        .group_meta
        .get(&chat_id)
        .filter(|m| m.is_channel && !m.username.is_empty())
        .map(|m| m.username.clone());
    let mut header_meta_col = col().gap(1.0).child(header_title_row);
    if let Some((sub, accent)) = status_info {
        let sub_el = if is_typing_header {
            let clean = sub.trim_end_matches(['…', '.']).to_string();
            row()
                .gap(4.0)
                .center_y()
                .child(text(clean).font(type_::LABEL).color(tg_blue()).truncate())
                .child(crate::sidebar::typing_dots_el(s.chat.typing_frame, tg_blue()))
        } else {
            text(sub)
                .font(type_::LABEL)
                .color(if accent { tg_blue() } else { t.text_secondary })
                .truncate()
        };
        header_meta_col = header_meta_col.child(sub_el);
    }
    if let Some(un) = channel_username {
        let url = format!("https://t.me/{un}");
        header_meta_col = header_meta_col.child(
            el().key("header-channel-username")
                .role("button")
                .label(format!("Открыть @{un}"))
                .on_press(move |_s: &mut State, tx: &mut Tx| {
                    let _ = tx.open_url(&url);
                })
                .child(
                    text(format!("@{un}"))
                        .font(type_::LABEL)
                        .color(tg_blue())
                        .truncate(),
                ),
        );
    }
    let header_meta = header_meta_col;

    let glass_bar = BackdropBlur::new(22.0)
        .saturate(1.75)
        .contrast(1.10)
        .brightness(1.02);
    let glass_fill = Color::srgba_u8(0x14, 0x16, 0x1D, 0xB4);
    let glass_border = Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1E);

    let back_btn = el()
        .key("header-back-btn")
        .role("button")
        .label("Назад к чатам")
        .size(32.0, 32.0)
        .radius(16.0)
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
        .press_scale(0.92)
        .motion(motion::SNAPPY)
        .center()
        .child(text("‹").font(type_::TITLE).color(t.text))
        .on_press(|s: &mut State| {
            if s.active_topic_for(s.chat.selected_chat.unwrap_or(0)).is_some() {
                s.close_forum_topic();
            } else {
                s.chat.selected_chat = None;
            }
            s.profile.open = false;
        });

    let search_btn = el()
        .key("header-search-btn")
        .role("button")
        .label("Поиск по чату")
        .size(34.0, 34.0)
        .radius(17.0)
        .fill(if s.chat.chat_search_open {
            tg_blue().alpha(0.28)
        } else {
            Color::TRANSPARENT
        })
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
        .press_scale(0.92)
        .motion(motion::SNAPPY)
        .center()
        .child(search_icon(if s.chat.chat_search_open {
            tg_blue()
        } else {
            t.text_secondary
        }))
        .on_press(|s: &mut State| {
            s.chat.chat_search_open = !s.chat.chat_search_open;
            if !s.chat.chat_search_open {
                s.chat.chat_search_matches.clear();
                s.chat.chat_search_index = 0;
                s.chat.chat_search_input = TextEdit::new("");
            }
        });

    let more_btn = el()
        .key("header-more-btn")
        .role("button")
        .label("Открыть профиль")
        .size(34.0, 34.0)
        .radius(17.0)
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
        .press_scale(0.92)
        .motion(motion::SNAPPY)
        .center()
        .child(text("⋯").font(type_::TITLE).color(t.text_secondary))
        .on_press(|s: &mut State| s.profile.open = !s.profile.open);

    let active_chat = s.sidebar.chats.get(&chat_id);
    let webapp_btn = active_chat
        .and_then(|c| c.user_id)
        .and_then(|uid| {
            s.profile
                .user_full_profiles
                .get(&uid)
                .and_then(|u| u.bot_menu_button.as_ref().map(|(l, url)| (uid, l.clone(), url.clone())))
        })
        .map(|(bot_uid, label, url)| {
            let short = if label.chars().count() > 14 {
                format!("{}…", label.chars().take(12).collect::<String>())
            } else {
                label.clone()
            };
            el().key("header-webapp-btn")
                .role("button")
                .label(format!("Открыть мини-приложение {label}"))
                .h(30.0)
                .px(12.0)
                .radius(15.0)
                .fill(tg_blue())
                .hover(tg_blue().alpha(0.88))
                .press_scale(0.95)
                .motion(motion::SNAPPY)
                .center()
                .on_press(move |s: &mut State| {
                    if let Some(td) = &s.td {
                        td.open_web_app(chat_id, bot_uid, &url);
                    }
                })
                .child(
                    text(short)
                        .font(rune::TextStyle::new(12.0, 600.0))
                        .color(Color::WHITE),
                )
        });

    let mut header_pill = row()
        .key("chat-header")
        .w_full()
        .h(52.0)
        .pl(10.0)
        .pr(10.0)
        .gap(8.0)
        .center_y()
        .radius(26.0)
        .continuous_corners()
        .backdrop_blur(glass_bar)
        .fill(glass_fill)
        .border(1.0, glass_border)
        .shadow(10.0, 26.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x4E))
        .child(back_btn)
        .child(
            row()
                .grow(1.0)
                .shrink()
                .gap(10.0)
                .center_y()
                .on_press(|s: &mut State| s.profile.open = !s.profile.open)
                .child(header_avatar)
                .child(header_meta)
                .child(
                    crate::profile_panel::status_emoji_el(
                        s,
                        active_chat.and_then(|c| c.user_id),
                        active_chat.and_then(|c| c.supergroup_id),
                        18.0,
                    )
                    .unwrap_or_else(|| el().size(0.0, 0.0)),
                ),
        );
    if let Some(wb) = webapp_btn {
        header_pill = header_pill.child(wb);
    }
    let header_pill = header_pill.child(search_btn).child(more_btn);

    let mut top_overlay = col()
        .key("top-glass-overlay")
        .pin(Some(12.0), Some(10.0), Some(12.0), None)
        .gap(8.0)
        .child(header_pill);
    if is_saved_chat && forum_topic.is_none() {
        let tabs: [(&str, u8); 7] = [
            ("Чаты", 0),
            ("Медиа", 1),
            ("Файлы", 2),
            ("Ссылки", 3),
            ("Музыка", 4),
            ("Голосовые", 5),
            ("GIF", 6),
        ];
        let mut tabs_row = row()
            .key("saved-tabs")
            .w_full()
            .gap(2.0)
            .padding(4.0)
            .radius(18.0)
            .continuous_corners()
            .backdrop_blur(glass_bar)
            .fill(glass_fill)
            .border(1.0, glass_border)
            .center_y();
        for (lbl, idx) in tabs {
            let active = s.chat.saved_tab == idx;
            tabs_row = tabs_row.child(
                el().key(format!("saved-tab-{idx}"))
                    .role("button")
                    .label(lbl)
                    .grow(1.0)
                    .shrink()
                    .h(30.0)
                    .radius(13.0)
                    .fill(if active {
                        tg_blue().alpha(0.30)
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover(if active {
                        tg_blue().alpha(0.36)
                    } else {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08)
                    })
                    .press_scale(0.97)
                    .motion(motion::SNAPPY)
                    .center()
                    .on_press(move |s: &mut State| s.set_saved_tab(idx))
                    .child(
                        text(lbl)
                            .font(rune::TextStyle::new(12.0, if active { 600.0 } else { 500.0 }))
                            .color(if active {
                                Color::srgb_u8(0xD8, 0xEE, 0xFF)
                            } else {
                                t.text_secondary
                            }),
                    ),
            );
        }
        top_overlay = top_overlay.child(tabs_row);
    }

    let has_search = s.chat.chat_search_open;
    if has_search {
        let counter = if s.chat.chat_search_matches.is_empty() {
            if s.chat.chat_search_input.text.trim().is_empty() {
                String::new()
            } else {
                "0 / 0".to_string()
            }
        } else {
            format!("{} / {}", s.chat.chat_search_index + 1, s.chat.chat_search_matches.len())
        };
        let mut sbar = row()
            .key("chat-search-pill")
            .w_full()
            .h(42.0)
            .pl(14.0)
            .pr(8.0)
            .gap(6.0)
            .center_y()
            .radius(21.0)
            .backdrop_blur(glass_bar)
            .fill(glass_fill)
            .border(1.0, glass_border)
            .shadow(6.0, 18.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x3D))
            .transition(Transition::offset(0.0, -8.0).combined(Transition::opacity()))
            .motion(motion::SNAPPY)
            .child(search_icon(t.text_secondary))
            .child(
                text_input(&s.chat.chat_search_input, type_::BODY)
                    .selection_style(crate::state::selection_style())
                    .key("chat-search-input")
                    .label("Поиск сообщений в чате")
                    .placeholder("Поиск в чате…", t.text_secondary)
                    .color(t.text)
                    .grow(1.0)
                    .shrink()
                    .on_edit(|s: &mut State| &mut s.chat.chat_search_input)
                    .on_submit(|s: &mut State, tx: &mut Tx| {
                        s.run_chat_search();
                        s.step_chat_search(0, tx);
                    }),
            );
        if !counter.is_empty() {
            sbar = sbar.child(text(counter).font(type_::LABEL).color(t.text_secondary));
        }
        sbar = sbar
            .child(
                el().key("chat-search-prev")
                    .role("button")
                    .label("Предыдущее совпадение")
                    .size(28.0, 28.0)
                    .radius(14.0)
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
                    .center()
                    .child(text("↑").font(type_::LABEL).color(t.text_secondary))
                    .on_press(|s: &mut State, tx: &mut Tx| s.step_chat_search(1, tx)),
            )
            .child(
                el().key("chat-search-next")
                    .role("button")
                    .label("Следующее совпадение")
                    .size(28.0, 28.0)
                    .radius(14.0)
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
                    .center()
                    .child(text("↓").font(type_::LABEL).color(t.text_secondary))
                    .on_press(|s: &mut State, tx: &mut Tx| s.step_chat_search(-1, tx)),
            )
            .child(
                el().key("chat-search-close")
                    .role("button")
                    .label("Закрыть поиск")
                    .size(28.0, 28.0)
                    .radius(14.0)
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
                    .center()
                    .child(text("✕").font(type_::LABEL).color(t.text_secondary))
                    .on_press(|s: &mut State| {
                        s.chat.chat_search_open = false;
                        s.chat.chat_search_matches.clear();
                        s.chat.chat_search_index = 0;
                        s.chat.chat_search_input = TextEdit::new("");
                    }),
            );
        top_overlay = top_overlay.child(sbar);
        let filters: [(&str, &str); 5] = [
            ("Фото", "searchMessagesFilterPhoto"),
            ("Видео", "searchMessagesFilterVideo"),
            ("Файлы", "searchMessagesFilterDocument"),
            ("Ссылки", "searchMessagesFilterUrl"),
            ("ГС", "searchMessagesFilterVoiceNote"),
        ];
        let mut frow = row().gap(5.0).px(4.0).flex_wrap();
        for (lbl, td_filter) in filters {
            frow = frow.child(
                el().key(format!("search-filter-{td_filter}"))
                    .role("button")
                    .label(format!("Фильтр: {lbl}"))
                    .h(24.0)
                    .px(10.0)
                    .radius(12.0)
                    .fill(Color::srgba_u8(0x1E, 0x22, 0x2C, 0xE6))
                    .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
                    .hover(tg_blue().alpha(0.28))
                    .press_scale(0.95)
                    .motion(motion::SNAPPY)
                    .center()
                    .on_press(move |s: &mut State| {
                        let q = s.chat.chat_search_input.text.trim().to_string();
                        if let Some(td) = &s.td {
                            td.search_chat_messages_filtered(chat_id, &q, td_filter, 50);
                        }
                        s.toast(format!("Поиск: {lbl}"));
                    })
                    .child(
                        text(lbl)
                            .font(rune::TextStyle::new(11.0, 500.0))
                            .color(t.text_secondary),
                    ),
            );
        }
        top_overlay = top_overlay.child(frow);
    }

    let has_pin = s.chat.pinned_messages.contains_key(&chat_id);
    if let Some(pin) = s.chat.pinned_messages.get(&chat_id) {
        let pin_id = pin.id;
        let preview = if pin.text.is_empty() {
            pin.media_kind
                .clone()
                .unwrap_or_else(|| "Сообщение".into())
        } else {
            pin.text.clone()
        };
        let mut pin_row = row()
            .key("pinned-banner")
            .role("button")
            .label("Перейти к закреплённому сообщению")
            .w_full()
            .h(46.0)
            .pl(12.0)
            .pr(10.0)
            .gap(10.0)
            .center_y()
            .radius(23.0)
            .backdrop_blur(glass_bar)
            .fill(glass_fill)
            .hover(Color::srgba_u8(0x28, 0x2C, 0x38, 0xDC))
            .border(1.0, glass_border)
            .shadow(6.0, 18.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x3D))
            .transition(Transition::offset(0.0, -10.0).combined(Transition::opacity()))
            .motion(motion::SNAPPY)
            .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                s.jump_to_message(pin_id, tx);
            })
            .child(el().w(3.0).h(24.0).radius(2.0).fill(tg_blue()));
        if let Some(ppath) = &pin.photo_path
            && let Some(decoded) = s.media.images.get(ppath, false)
        {
            pin_row = pin_row.child(
                el().size(30.0, 30.0)
                    .radius(6.0)
                    .clip_rounded(6.0)
                    .pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown),
            );
        }
        pin_row = pin_row.child(
            col()
                .grow(1.0)
                .shrink()
                .gap(1.0)
                .child(
                    text("Закреплённое сообщение")
                        .font(type_::LABEL)
                        .color(tg_blue()),
                )
                .child(
                    text(preview)
                        .font(type_::LABEL)
                        .color(t.text_secondary)
                        .truncate(),
                ),
        );
        if let Some(btn) = pin.reply_markup.first().and_then(|r| r.first()) {
            let label = btn.text.clone();
            let action = btn.action.clone();
            pin_row = pin_row.child(
                el().key(format!("pinned-cta-{pin_id}"))
                    .role("button")
                    .label(label.clone())
                    .px(12.0)
                    .h(26.0)
                    .radius(13.0)
                    .fill(tg_blue())
                    .hover(tg_blue().alpha(0.88))
                    .press_scale(0.95)
                    .motion(motion::SNAPPY)
                    .center()
                    .on_press(move |s: &mut State, tx: &mut rune::Tx| match &action {
                        crate::tdlib::InlineButtonAction::Url(u) => {
                            if crate::state::is_message_link(u) {
                                s.open_message_link(u);
                            } else {
                                let _ = tx.open_url(u);
                            }
                        }
                        crate::tdlib::InlineButtonAction::WebApp(u) => {
                            crate::miniapp::open(u);
                        }
                        crate::tdlib::InlineButtonAction::Callback(data) => {
                            if let Some(td) = &s.td {
                                td.get_callback_query_answer(chat_id, pin_id, data);
                            }
                        }
                        crate::tdlib::InlineButtonAction::CopyText(txt) => {
                            tx.copy(txt);
                            s.toast("Скопировано".into());
                        }
                        crate::tdlib::InlineButtonAction::None => {}
                    })
                    .child(
                        text(label)
                            .font(rune::TextStyle::new(11.5, 600.0))
                            .color(Color::WHITE),
                    ),
            );
        }
        pin_row = pin_row
            .child(
                el().key("unpin-all-btn")
                    .role("button")
                    .label("Открепить все сообщения")
                    .px(7.0)
                    .h(22.0)
                    .radius(11.0)
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
                    .center()
                    .child(
                        text("Все")
                            .font(rune::TextStyle::new(10.5, 500.0))
                            .color(t.text_secondary),
                    )
                    .on_press(move |s: &mut State| {
                        if let Some(td) = &s.td {
                            td.unpin_all_chat_messages(chat_id);
                        }
                        s.chat.pinned_messages.remove(&chat_id);
                        s.toast("Все закреплённые сняты".into());
                    }),
            )
            .child(
                el().key("unpin-btn")
                    .role("button")
                    .label("Открепить сообщение")
                    .size(28.0, 28.0)
                    .radius(14.0)
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
                    .press_scale(0.92)
                    .motion(motion::SNAPPY)
                    .center()
                    .child(text("✕").font(type_::LABEL).color(t.text_secondary))
                    .on_press(move |s: &mut State| {
                        if let Some(td) = &s.td {
                            td.unpin_chat_message(chat_id, pin_id);
                        }
                        s.chat.pinned_messages.remove(&chat_id);
                    }),
            );
        top_overlay = top_overlay.child(pin_row);
    }

    if let Some(ad) = s.chat.sponsored_messages.get(&chat_id) {
        let ad_id = ad.message_id;
        let ad_url = ad.url.clone();
        let label = if ad.is_recommended {
            "Рекомендация"
        } else {
            "Реклама"
        };
        let thumb = if let Some(p) = &ad.photo_path
            && let Some(dec) = s
                .media
                .images
                .get(p, true)
                .or_else(|| s.media.images.get(p, false))
        {
            Some(
                el().size(36.0, 36.0)
                    .radius(8.0)
                    .clip_rounded(8.0)
                    .pixels_fit(&dec.pixels, SurfaceFit::ScaleDown),
            )
        } else {
            None
        };
        let mut ad_row = row()
            .key(format!("sponsored-banner-{chat_id}"))
            .role("button")
            .label(format!("{label} {}", ad.title))
            .w_full()
            .px(12.0)
            .py(7.0)
            .gap(10.0)
            .radius(14.0)
            .fill(Color::srgba_u8(0x18, 0x1B, 0x22, 0xEB))
            .hover(Color::srgba_u8(0x22, 0x26, 0x30, 0xF0))
            .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
            .center_y()
            .on_press(move |s: &mut State| {
                if let Some(td) = &s.td {
                    td.click_chat_sponsored_message(chat_id, ad_id);
                }
                if !ad_url.is_empty() {
                    let _ = rune::open_path(&ad_url);
                }
            })
            .child(
                col()
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0)
                    .gap(2.0)
                    .child(
                        row()
                            .gap(6.0)
                            .center_y()
                            .child(
                                text(label)
                                    .font(rune::TextStyle::new(12.0, 600.0))
                                    .color(tg_blue()),
                            )
                            .child(
                                text(ad.title.clone())
                                    .font(rune::TextStyle::new(12.0, 700.0))
                                    .color(t.text)
                                    .truncate(),
                            )
                            .child(
                                el().key(format!("sponsored-about-{chat_id}"))
                                    .role("button")
                                    .label("Что это за реклама")
                                    .px(6.0)
                                    .h(16.0)
                                    .radius(8.0)
                                    .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1C))
                                    .center()
                                    .on_press(|s: &mut State| {
                                        s.open_premium_showcase();
                                    })
                                    .child(
                                        text("что это?")
                                            .font(rune::TextStyle::new(9.5, 500.0))
                                            .color(t.text_secondary),
                                    ),
                            ),
                    )
                    .child(
                        text(ad.text.clone())
                            .font(rune::TextStyle::new(11.5, 400.0))
                            .color(t.text_secondary)
                            .truncate(),
                    ),
            );
        if let Some(th) = thumb {
            ad_row = ad_row.child(th);
        }
        top_overlay = top_overlay.child(ad_row);
    }

    let last_read_outbox = s
        .sidebar
        .chats
        .get(&chat_id)
        .map(|c| c.last_read_outbox_message_id)
        .unwrap_or(0);

    let has_action_bar = s.chat.action_bars.contains_key(&chat_id);
    if let Some(ab) = s.chat.action_bars.get(&chat_id) {
        let can_block = ab.can_block;
        let can_add = ab.can_add_contact;
        let target_uid = s
            .sidebar
            .chats
            .get(&chat_id)
            .and_then(|c| c.user_id)
            .unwrap_or(chat_id);
        let mut ab_row = row()
            .key("chat-action-bar")
            .w_full()
            .h(38.0)
            .px(10.0)
            .gap(8.0)
            .radius(19.0)
            .continuous_corners()
            .backdrop_blur(glass_bar)
            .fill(Color::srgba_u8(0x16, 0x18, 0x1F, 0x8A))
            .border(1.0, glass_border)
            .center_y();
        if can_block {
            ab_row = ab_row.child(
                el().key("ab-block-btn")
                    .role("button")
                    .label("Заблокировать")
                    .grow(1.0)
                    .h(28.0)
                    .radius(14.0)
                    .hover(Color::srgba_u8(0xF0, 0x7A, 0x72, 0x1E))
                    .center()
                    .on_press(move |s: &mut State| {
                        if let Some(td) = &s.td {
                            td.block_user(target_uid);
                        }
                        s.chat.action_bars.remove(&chat_id);
                        s.toast("Пользователь заблокирован".into());
                    })
                    .child(
                        text("ЗАБЛОКИРОВАТЬ")
                            .font(rune::TextStyle::new(11.5, 600.0))
                            .color(Color::srgb_u8(0xF0, 0x7A, 0x72)),
                    ),
            );
        }
        if can_add {
            ab_row = ab_row.child(
                el().key("ab-add-contact-btn")
                    .role("button")
                    .label("Добавить в контакты")
                    .grow(1.0)
                    .h(28.0)
                    .radius(14.0)
                    .hover(tg_blue().alpha(0.2))
                    .center()
                    .on_press(move |s: &mut State| {
                        let name = s
                            .sidebar
                            .chats
                            .get(&chat_id)
                            .map(|c| c.title.clone())
                            .unwrap_or_default();
                        if let Some(td) = &s.td {
                            td.add_contact(target_uid, "", &name, "");
                        }
                        s.chat.action_bars.remove(&chat_id);
                        s.toast("Добавлен в контакты".into());
                    })
                    .child(
                        text("В КОНТАКТЫ")
                            .font(rune::TextStyle::new(11.5, 600.0))
                            .color(tg_blue()),
                    ),
            );
        }
        ab_row = ab_row.child(
            el().key("ab-dismiss-btn")
                .role("button")
                .label("Скрыть панель")
                .size(26.0, 26.0)
                .radius(13.0)
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
                .center()
                .on_press(move |s: &mut State| {
                    s.chat.action_bars.remove(&chat_id);
                })
                .child(text("✕").font(type_::LABEL).color(t.text_secondary)),
        );
        top_overlay = top_overlay.child(ab_row);
    }

    let mut top_pad = 76.0;
    if has_pin {
        top_pad += 50.0;
    }
    if has_search {
        top_pad += 50.0;
    }
    if has_action_bar {
        top_pad += 44.0;
    }
    let mut msg_col = col()
        .key("messages-stack")
        .w_full()
        .min_h_frac(1.0)
        .justify_end()
        .gap(6.0)
        .pt(top_pad)
        .pb(76.0)
        .px(16.0)
        .growth(GrowthSpec::default());

    // Saved Messages: tag filter chips above the message list.
    if is_saved_chat && !s.chat.saved_tags.is_empty() {
        let current = s.chat.saved_tag_filter.clone().unwrap_or_default();
        let mut chips = row().key("saved-tags-bar").w_full().gap(6.0).py(4.0);
        let all_active = current.is_empty();
        chips = chips.child(
            el().key("saved-tag-all")
                .role("button")
                .label("Все сообщения")
                .h(28.0)
                .px(10.0)
                .radius(9.0)
                .fill(if all_active {
                    tg_blue().alpha(0.28)
                } else {
                    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A)
                })
                .center()
                .on_press(|s: &mut State| s.set_saved_tag_filter(None))
                .child(
                    text("Все")
                        .font(rune::TextStyle::new(11.5, 500.0))
                        .color(if all_active { tg_blue() } else { t.text }),
                ),
        );
        for (ti, tag) in s.chat.saved_tags.iter().enumerate() {
            let emoji = tag.emoji.clone();
            let active = !current.is_empty() && current == tag.emoji;
            let lbl = if tag.label.is_empty() {
                format!("{} {}", tag.emoji, tag.count)
            } else {
                format!("{} {} · {}", tag.emoji, tag.label, tag.count)
            };
            chips = chips.child(
                el().key(format!("saved-tag-{ti}"))
                    .role("button")
                    .label(lbl.clone())
                    .h(28.0)
                    .px(10.0)
                    .radius(9.0)
                    .fill(if active {
                        tg_blue().alpha(0.28)
                    } else {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A)
                    })
                    .center()
                    .on_press(move |s: &mut State| s.set_saved_tag_filter(Some(emoji.clone())))
                    .child(
                        text(lbl)
                            .font(rune::TextStyle::new(11.5, 500.0))
                            .color(if active { tg_blue() } else { t.text }),
                    ),
            );
        }
        msg_col = msg_col.child(chips);
    }

    if let Some(ab) = s.chat.action_bars.get(&chat_id)
        && (ab.registration_year > 0 || !ab.country_code.is_empty())
    {
        let peer_name = s
            .sidebar
            .chats
            .get(&chat_id)
            .map(|c| c.title.clone())
            .unwrap_or_default();
        let months = [
            "", "Январь", "Февраль", "Март", "Апрель", "Май", "Июнь",
            "Июль", "Август", "Сентябрь", "Октябрь", "Ноябрь", "Декабрь",
        ];
        let reg_str = if ab.registration_year > 0 {
            let m = months
                .get(ab.registration_month as usize)
                .copied()
                .unwrap_or("");
            if m.is_empty() {
                format!("{}", ab.registration_year)
            } else {
                format!("{m} {}", ab.registration_year)
            }
        } else {
            String::new()
        };
        let mut info_card = col()
            .key("account-info-card")
            .max_w(280.0)
            .px(16.0)
            .py(12.0)
            .gap(4.0)
            .radius(14.0)
            .fill(Color::srgba_u8(0x18, 0x1A, 0x22, 0xDC))
            .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
            .items_center()
            .child(
                text(peer_name)
                    .font(rune::TextStyle::new(14.0, 600.0))
                    .color(Color::WHITE),
            )
            .child(
                text("Не в контактах")
                    .font(rune::TextStyle::new(11.5, 400.0))
                    .color(t.text_secondary),
            );
        if !ab.country_code.is_empty() {
            info_card = info_card.child(
                row()
                    .gap(6.0)
                    .center_y()
                    .child(
                        text("Страна телефона")
                            .font(rune::TextStyle::new(11.5, 400.0))
                            .color(t.text_secondary),
                    )
                    .child(
                        text(ab.country_code.clone())
                            .font(rune::TextStyle::new(11.5, 600.0))
                            .color(Color::WHITE),
                    ),
            );
        }
        if !reg_str.is_empty() {
            info_card = info_card.child(
                row()
                    .gap(6.0)
                    .center_y()
                    .child(
                        text("Регистрация")
                            .font(rune::TextStyle::new(11.5, 400.0))
                            .color(t.text_secondary),
                    )
                    .child(
                        text(reg_str)
                            .font(rune::TextStyle::new(11.5, 600.0))
                            .color(Color::WHITE),
                    ),
            );
        }
        info_card = info_card.child(
            text("Не официальный аккаунт")
                .font(rune::TextStyle::new(11.0, 400.0))
                .color(t.text_secondary.alpha(0.75)),
        );
        msg_col = msg_col.child(
            row()
                .key("account-info-wrap")
                .w_full()
                .py(8.0)
                .center()
                .child(info_card),
        );
    }

    let active_match_id = s.chat.chat_search_matches.get(s.chat.chat_search_index).copied();
    if let Some(list) = s.chat.messages.get(&chat_id) {
        let mut last_day: Option<i64> = None;
        // Keep the rendered tree bounded on very long chats for smooth 60 fps scrolling,
        // but always include the active search match or jump target (e.g. pinned message).
        let jump_target_id = s
            .chat
            .reply_highlight_msg
            .filter(|(_, ts)| ts.elapsed() < std::time::Duration::from_secs(10))
            .map(|(id, _)| id);
        let mut i = if active_match_id.is_some() {
            0usize
        } else {
            let base = list.len().saturating_sub(120);
            if let Some(tid) = jump_target_id
                && let Some(pos) = list.iter().position(|m| m.id == tid)
                && pos < base
            {
                pos.saturating_sub(20)
            } else {
                base
            }
        };
        let unread_divider_idx: Option<usize> = s
            .chat
            .unread_divider
            .filter(|&(cid, n)| cid == chat_id && n > 0)
            .and_then(|(_, n)| {
                let mut seen = 0usize;
                let mut found = None;
                for (idx, m) in list.iter().enumerate().rev() {
                    if !m.is_outgoing {
                        seen += 1;
                        if seen == n {
                            found = Some(idx);
                            break;
                        }
                    }
                }
                found
            });
        while i < list.len() {
            let msg = &list[i];
            if unread_divider_idx == Some(i) {
                msg_col = msg_col.child(
                    row()
                        .key(format!("unread-sep-{chat_id}"))
                        .w_full()
                        .h(26.0)
                        .px(14.0)
                        .my(6.0)
                        .fill(Color::srgba_u8(0x28, 0x22, 0x2A, 0xDC))
                        .border_sides(
                            [1.0, 0.0, 1.0, 0.0],
                            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A),
                        )
                        .center_y()
                        .child(el().grow(1.0))
                        .child(
                            text("Непрочитанные сообщения")
                                .font(rune::TextStyle::new(11.5, 600.0))
                                .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xEC)),
                        )
                        .child(
                            el().grow(1.0).child(
                                row().w_full().justify_end().child(
                                    text("▾")
                                        .font(rune::TextStyle::new(11.5, 600.0))
                                        .color(t.text_secondary),
                                ),
                            ),
                        ),
                );
            }
            let dkey = format::day_key(msg.date);
            if msg.date > 0 && last_day != Some(dkey) {
                last_day = Some(dkey);
                let dlabel = format::format_date_label(msg.date);
                msg_col = msg_col.child(
                    row()
                        .key(format!("date-sep-{dkey}"))
                        .w_full()
                        .center()
                        .py(4.0)
                        .child(
                            el().px(12.0)
                                .h(24.0)
                                .radius(12.0)
                                .fill(Color::srgba_u8(0x18, 0x1A, 0x20, 0xD8))
                                .center()
                                .child(
                                    text(dlabel)
                                        .font(type_::LABEL)
                                        .color(t.text_secondary),
                                ),
                        ),
                );
            }
            if msg.media_album_id != 0
                && (msg.photo_file_id.is_some() || msg.photo_path.is_some())
            {
                let album_id = msg.media_album_id;
                let mut group = vec![msg];
                let mut j = i + 1;
                while j < list.len()
                    && list[j].media_album_id == album_id
                    && (list[j].photo_file_id.is_some() || list[j].photo_path.is_some())
                {
                    group.push(&list[j]);
                    j += 1;
                }
                if group.len() >= 2 {
                    msg_col = msg_col.child(crate::bubble::album_bubble_block(
                        s,
                        t,
                        chat_id,
                        &group,
                        last_read_outbox,
                    ));
                    i = j;
                    continue;
                }
            }
            let is_match = active_match_id == Some(msg.id);
            msg_col = msg_col.child(message_bubble_block(
                s,
                t,
                chat_id,
                list,
                msg,
                last_read_outbox,
                is_match,
            ));
            i += 1;
        }
    }

    let compose_banner = if let Some((_, preview)) = &s.chat.editing {
        compose_mode_banner("Редактирование", preview, t, |s: &mut State| {
            s.chat.editing = None;
            s.chat.composer = TextEdit::new("");
        })
    } else if let Some((_, preview)) = &s.chat.reply_to {
        compose_mode_banner("Ответ", preview, t, |s: &mut State| {
            s.chat.reply_to = None;
        })
    } else {
        el().size(0.0, 0.0)
    };

    let composer_field = text_input(&s.chat.composer, type_::BODY)
        .selection_style(crate::state::selection_style())
        .key("composer-input")
        .label(if is_channel { "Публикация" } else { "Сообщение" })
        .placeholder(
            if is_channel {
                "Публикация"
            } else {
                "Написать сообщение…"
            },
            t.text_secondary,
        )
        .color(t.text)
        .w_full()
        .on_edit(|s: &mut State| {
            s.maybe_send_typing();
            s.maybe_query_inline_bot();
            &mut s.chat.composer
        })
        .on_submit(|s: &mut State, tx: &mut Tx| s.send_current_message(tx))
        .motion(motion::SNAPPY);
    let composer_box = el()
        .key("composer-box")
        .grow(1.0)
        .shrink()
        .px(16.0)
        .py(11.0)
        .radius(21.0)
        .continuous_corners()
        .backdrop_blur(glass_bar)
        .fill(glass_fill)
        .border(1.0, glass_border)
        .shadow(10.0, 24.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x4E))
        .motion(motion::SNAPPY)
        .child(auto_grow(composer_field, 1, 6));
    let send_btn = el()
        .key("send-btn")
        .role("button")
        .label("Отправить сообщение")
        .px(18.0)
        .h(42.0)
        .radius(21.0)
        .fill(tg_blue())
        .press_scale(0.93)
        .motion(motion::SNAPPY)
        .center()
        .child(text("Отправить").font(type_::LABEL).color(Color::WHITE))
        .on_press(|s: &mut State, tx: &mut Tx| s.send_current_message(tx));
    let attach_btn = el()
        .key("attach-btn")
        .role("button")
        .label("Прикрепить файл")
        .size(42.0, 42.0)
        .radius(21.0)
        .continuous_corners()
        .backdrop_blur(glass_bar)
        .fill(glass_fill)
        .border(1.0, glass_border)
        .shadow(10.0, 24.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x4E))
        .hover(Color::srgba_u8(0x1F, 0x22, 0x2D, 0x8C))
        .press_scale(0.92)
        .motion(motion::SNAPPY)
        .center()
        .child(text("+").font(type_::TITLE).color(t.text_secondary))
        .on_press(|s: &mut State| {
            s.chat.attach_menu_open = !s.chat.attach_menu_open;
        });
    let emoji_btn = el()
        .key("emoji-btn")
        .role("button")
        .label("Эмодзи")
        .size(42.0, 42.0)
        .radius(21.0)
        .continuous_corners()
        .backdrop_blur(glass_bar)
        .fill(if s.chat.emoji_picker_open {
            tg_blue().alpha(0.32)
        } else {
            glass_fill
        })
        .border(1.0, glass_border)
        .shadow(10.0, 24.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x4E))
        .hover(Color::srgba_u8(0x1F, 0x22, 0x2D, 0x8C))
        .press_scale(0.92)
        .motion(motion::SNAPPY)
        .center()
        .child(text("☺").font(rune::TextStyle::new(19.0, 500.0)).color(t.text_secondary))
        .on_press(|s: &mut State| {
            s.chat.emoji_picker_open = !s.chat.emoji_picker_open;
            if s.chat.emoji_picker_open
                && let Some(td) = &s.td
            {
                if s.chat.emoji_categories.is_empty() {
                    td.get_emoji_categories();
                }
                if s.chat.custom_emoji_packs.is_empty() {
                    td.get_installed_custom_emoji_sets();
                }
                if s.chat.saved_gifs.is_empty() {
                    td.get_saved_animations();
                }
                if s.chat.sticker_packs.is_empty() {
                    td.get_installed_sticker_sets();
                }
            }
        });
    let mic_btn = el()
        .key("mic-btn")
        .role("button")
        .label("Записать голосовое сообщение")
        .size(42.0, 42.0)
        .radius(21.0)
        .continuous_corners()
        .backdrop_blur(glass_bar)
        .fill(glass_fill)
        .border(1.0, glass_border)
        .shadow(10.0, 24.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x4E))
        .hover(Color::srgba_u8(0x1F, 0x22, 0x2D, 0x8C))
        .press_scale(0.92)
        .motion(motion::SNAPPY)
        .center()
        .child(
            el().size(18.0, 18.0).shape(
                Shape::new()
                    .stroke_svg(
                        "M9.0 2.0 A2.8 2.8 0 0 1 11.8 4.8 V9.2 A2.8 2.8 0 0 1 6.2 9.2 V4.8 A2.8 2.8 0 0 1 9.0 2.0 Z",
                        1.5,
                        LineCap::Round,
                        t.text_secondary,
                    )
                    .stroke_svg(
                        "M4.0 8.8 A5.0 5.0 0 0 0 14.0 8.8",
                        1.5,
                        LineCap::Round,
                        t.text_secondary,
                    )
                    .stroke_svg("M9.0 13.8 V16.2", 1.5, LineCap::Round, t.text_secondary),
            ),
        )
        .on_press(|s: &mut State| s.start_voice_recording());
    let sched_btn = el()
        .key("schedule-btn")
        .role("button")
        .label("Отложенные сообщения")
        .size(42.0, 42.0)
        .radius(21.0)
        .continuous_corners()
        .backdrop_blur(glass_bar)
        .fill(glass_fill)
        .border(1.0, glass_border)
        .shadow(10.0, 24.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x4E))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
        .press_scale(0.92)
        .motion(motion::SNAPPY)
        .center()
        .child(
            el().size(18.0, 18.0).shape(
                Shape::new()
                    .stroke_svg(
                        "M9.0 2.0 A7.0 7.0 0 1 1 8.99 2.0 Z",
                        1.5,
                        LineCap::Round,
                        t.text_secondary,
                    )
                    .stroke_svg("M9.0 5.0 V9.0 L11.8 10.6", 1.5, LineCap::Round, t.text_secondary),
            ),
        )
        .on_press(move |s: &mut State| s.open_scheduled_messages(chat_id));
    let bot_menu_btn = s
        .profile
        .user_full_profiles
        .get(&chat_id)
        .and_then(|p| p.bot_menu_button.as_ref())
        .map(|(lbl, url)| {
            let lbl_text = if lbl.is_empty() { "Меню".to_string() } else { lbl.clone() };
            let url_c = url.clone();
            el().key("composer-bot-menu-btn")
                .role("button")
                .label(lbl_text.clone())
                .h(42.0)
                .px(14.0)
                .radius(21.0)
                .continuous_corners()
                .fill(tg_blue())
                .hover(tg_blue().alpha(0.9))
                .press_scale(0.95)
                .motion(motion::SNAPPY)
                .center()
                .on_press(move |s: &mut State| {
                    if let Some(td) = &s.td {
                        td.open_web_app(chat_id, chat_id, &url_c);
                    } else {
                        crate::miniapp::open(&url_c);
                    }
                })
                .child(
                    text(lbl_text)
                        .font(rune::TextStyle::new(13.0, 600.0))
                        .color(Color::WHITE),
                )
        });

    let mut composer = row()
        .key("composer-row")
        .w_full()
        .gap(8.0)
        .items_end();
    if let Some(bm) = bot_menu_btn {
        composer = composer.child(bm);
    }
    composer = composer
        .child(attach_btn)
        .child(emoji_btn)
        .child(composer_box)
        .child(sched_btn)
        .child(mic_btn);
    if is_channel {
        let silent = s.chat.silent_send;
        composer = composer.child(
            el().key("channel-silent-btn")
                .role("button")
                .label(if silent {
                    "Отправка без звука"
                } else {
                    "Отправка со звуком"
                })
                .size(42.0, 42.0)
                .radius(21.0)
                .continuous_corners()
                .backdrop_blur(glass_bar)
                .fill(if silent {
                    tg_blue().alpha(0.26)
                } else {
                    glass_fill
                })
                .border(1.0, glass_border)
                .shadow(10.0, 24.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x4E))
                .hover(Color::srgba_u8(0x1F, 0x22, 0x2D, 0x8C))
                .press_scale(0.92)
                .motion(motion::SNAPPY)
                .center()
                .on_press(|s: &mut State| s.chat.silent_send = !s.chat.silent_send)
                .child(
                    text(if silent { "🔕" } else { "🔔" })
                        .font(rune::TextStyle::new(16.0, 400.0))
                        .color(if silent { tg_blue() } else { t.text_secondary }),
                ),
        );
    }
    let can_post_channel = !is_channel
        || s.profile
            .group_meta
            .get(&chat_id)
            .is_some_and(|m| m.status == "creator" || m.status == "admin");
    let composer = if s.chat.voice_rec.is_some() {
        recording_composer(s, t, glass_bar, glass_fill, glass_border)
    } else if !can_post_channel {
        let muted = s.sidebar.chats.get(&chat_id).is_some_and(|c| c.notif.muted());
        el().key("channel-mute-bar")
            .role("button")
            .label(if muted { "Включить звук" } else { "Выключить звук" })
            .w_full()
            .h(44.0)
            .radius(22.0)
            .continuous_corners()
            .backdrop_blur(glass_bar)
            .fill(glass_fill)
            .border(1.0, glass_border)
            .shadow(10.0, 24.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x4E))
            .hover(Color::srgba_u8(0x22, 0x26, 0x32, 0xCC))
            .press_scale(0.99)
            .motion(motion::SNAPPY)
            .center()
            .on_press(move |s: &mut State| s.toggle_chat_notif_mute(chat_id))
            .child(
                text(if muted { "ВКЛ. ЗВУК" } else { "ВЫКЛ. ЗВУК" })
                    .font(rune::TextStyle::new(13.0, 600.0))
                    .color(t.text),
            )
    } else {
        composer.child(send_btn)
    };

    let mut bottom_overlay = col()
        .key("bottom-glass-overlay")
        .pin(Some(14.0), None, Some(14.0), Some(12.0))
        .gap(8.0);
    if s.chat.emoji_picker_open {
        let active_tab = s.chat.emoji_picker_tab;
        let query = s.chat.emoji_search.text.trim().to_lowercase();

        let mut pack_bar = row()
            .key("emoji-pack-bar")
            .w_full()
            .h(32.0)
            .px(4.0)
            .gap(4.0)
            .center_y()
            .child(
                el().key("emoji-pack-home")
                    .role("button")
                    .label("Стандартные эмодзи")
                    .size(28.0, 28.0)
                    .radius(8.0)
                    .fill(if active_tab == 0 && query.is_empty() {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12)
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                    .press_scale(0.9)
                    .motion(motion::SNAPPY)
                    .center()
                    .on_press(|s: &mut State| {
                        s.chat.emoji_picker_tab = 0;
                        s.chat.emoji_search = TextEdit::new("");
                    })
                    .child(
                        el().size(18.0, 18.0).shape(
                            Shape::new()
                                .stroke_svg(
                                    "M9 17 A8 8 0 1 1 9 1 A8 8 0 1 1 9 17",
                                    1.4,
                                    LineCap::Round,
                                    t.text_secondary,
                                )
                                .stroke_svg(
                                    "M6 10.5 Q9 13.5 12 10.5",
                                    1.4,
                                    LineCap::Round,
                                    t.text_secondary,
                                )
                                .fill_svg("M6.2 7.2 m-1 0 a1 1 0 1 0 2 0 a1 1 0 1 0 -2 0", t.text_secondary)
                                .fill_svg("M11.8 7.2 m-1 0 a1 1 0 1 0 2 0 a1 1 0 1 0 -2 0", t.text_secondary),
                        ),
                    ),
            );
        for pack in s.chat.custom_emoji_packs.iter().take(8) {
            let ptitle = pack.title.clone();
            let icon = pack.stickers.first().and_then(|st| {
                st.thumb_path
                    .as_ref()
                    .and_then(|p| s.media.images.get(p, false))
                    .or_else(|| st.path.as_ref().and_then(|p| s.media.images.get(p, false)))
            });
            let icon_el = if let Some(dec) = icon {
                el().size(24.0, 24.0)
                    .radius(6.0)
                    .clip_rounded(6.0)
                    .pixels_fit(&dec.pixels, SurfaceFit::ScaleDown)
            } else if let Some(first_em) = pack.stickers.first().map(|st| st.emoji.as_str())
                && let Some(px) = s.media.emoji_atlas.get(first_em)
            {
                el().size(22.0, 22.0).pixels_fit(&px, SurfaceFit::ScaleDown)
            } else {
                let ch = pack.title.chars().next().unwrap_or('★').to_string();
                text(ch)
                    .font(rune::TextStyle::new(13.0, 600.0))
                    .color(t.text_secondary)
            };
            pack_bar = pack_bar.child(
                el().key(format!("emoji-pack-icon-{}", pack.id))
                    .role("button")
                    .label(pack.title.clone())
                    .size(28.0, 28.0)
                    .radius(8.0)
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                    .press_scale(0.9)
                    .motion(motion::SNAPPY)
                    .center()
                    .on_press(move |s: &mut State| {
                        s.chat.emoji_picker_tab = 0;
                        s.chat.emoji_search = TextEdit::new(&ptitle);
                    })
                    .child(icon_el),
            );
        }

        let search_bar = row()
            .w_full()
            .h(34.0)
            .px(12.0)
            .gap(6.0)
            .radius(17.0)
            .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
            .center_y()
            .child(search_icon(t.text_secondary))
            .child(
                text_input(&s.chat.emoji_search, type_::LABEL)
                    .selection_style(crate::state::selection_style())
                    .key("emoji-search-input")
                    .label("Поиск эмодзи и стикеров")
                    .placeholder("Поиск", t.text_secondary)
                    .color(t.text)
                    .grow(1.0)
                    .shrink()
                    .on_edit(|s: &mut State| &mut s.chat.emoji_search),
            );

        let body_el = match active_tab {
            1 => {
                // GIFs tab (from TDLib getSavedAnimations)
                if s.chat.saved_gifs.is_empty() {
                    el().w_full().py(60.0).center().child(
                        text("Нет сохранённых GIF")
                            .font(type_::LABEL)
                            .color(t.text_secondary),
                    )
                } else {
                    let mut grid = row().w_full().gap(4.0).flex_wrap();
                    for (idx, g) in s.chat.saved_gifs.iter().enumerate() {
                        let remote_id = g.remote_id.clone();
                        let thumb = g
                            .thumb_path
                            .as_ref()
                            .and_then(|p| s.media.images.get(p, false))
                            .or_else(|| g.path.as_ref().and_then(|p| s.media.images.get(p, false)));
                        let tile = if let Some(dec) = thumb {
                            el().size(98.0, 74.0)
                                .radius(8.0)
                                .clip_rounded(8.0)
                                .pixels_fit(&dec.pixels, SurfaceFit::Fill)
                        } else {
                            el().size(98.0, 74.0)
                                .radius(8.0)
                                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                                .center()
                                .child(
                                    text("GIF")
                                        .font(type_::LABEL)
                                        .color(t.text_secondary),
                                )
                        };
                        grid = grid.child(
                            tile.key(format!("gif-pick-{idx}"))
                                .role("button")
                                .label("Отправить GIF")
                                .press_scale(0.95)
                                .motion(motion::SNAPPY)
                                .on_press(move |s: &mut State| {
                                    if let Some(cid) = s.chat.selected_chat
                                        && let Some(td) = &s.td
                                    {
                                        td.send_animation_remote(cid, &remote_id);
                                        s.chat.emoji_picker_open = false;
                                    }
                                }),
                        );
                    }
                    grid
                }
            }
            2 => {
                // Stickers tab (from TDLib getInstalledStickerSets + getStickerSet)
                if s.chat.sticker_packs.is_empty() {
                    el().w_full().py(60.0).center().child(
                        text("Загрузка стикерпаков…")
                            .font(type_::LABEL)
                            .color(t.text_secondary),
                    )
                } else {
                    let mut packs_col = col().w_full().gap(10.0);
                    for pack in &s.chat.sticker_packs {
                        if !query.is_empty() && !pack.title.to_lowercase().contains(&query) {
                            continue;
                        }
                        let mut grid = row().w_full().gap(4.0).flex_wrap();
                        for (si, st) in pack.stickers.iter().enumerate() {
                            let remote_id = st.remote_id.clone();
                            let emoji_val = st.emoji.clone();
                            let thumb = st
                                .thumb_path
                                .as_ref()
                                .and_then(|p| s.media.images.get(p, false))
                                .or_else(|| st.path.as_ref().and_then(|p| s.media.images.get(p, false)));
                            let tile = if let Some(dec) = thumb {
                                el().size(56.0, 56.0)
                                    .radius(8.0)
                                    .clip_rounded(8.0)
                                    .pixels_fit(&dec.pixels, SurfaceFit::ScaleDown)
                            } else {
                                el().size(56.0, 56.0)
                                    .radius(8.0)
                                    .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06))
                                    .center()
                                    .child(
                                        text(st.emoji.clone())
                                            .font(rune::TextStyle::new(22.0, 400.0))
                                            .color(Color::WHITE),
                                    )
                            };
                            grid = grid.child(
                                tile.key(format!("stk-{}-{si}", pack.id))
                                    .role("button")
                                    .label(format!("Отправить стикер {}", st.emoji))
                                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                                    .press_scale(0.92)
                                    .motion(motion::SNAPPY)
                                    .on_press(move |s: &mut State| {
                                        if let Some(cid) = s.chat.selected_chat
                                            && let Some(td) = &s.td
                                        {
                                            td.send_sticker_remote(cid, &remote_id, &emoji_val);
                                            s.chat.emoji_picker_open = false;
                                        }
                                    }),
                            );
                        }
                        packs_col = packs_col.child(
                            col()
                                .w_full()
                                .gap(4.0)
                                .child(
                                    text(pack.title.clone())
                                        .font(rune::TextStyle::new(11.5, 600.0))
                                        .color(t.text_secondary)
                                        .px(4.0),
                                )
                                .child(grid),
                        );
                    }
                    packs_col
                }
            }
            _ => {
                // Emoji tab: standard Telegram emojis first, then custom/premium packs.
                let me_is_premium = s
                    .settings
                    .me
                    .as_ref()
                    .is_some_and(|m| s.profile.user_is_premium.contains(&m.id));
                let mut em_col = col().w_full().gap(10.0);
                let atlas_cats = s.media.emoji_atlas.categories();
                if !atlas_cats.is_empty() {
                    for (cat_name, emojis) in atlas_cats {
                        if !query.is_empty() && !cat_name.to_lowercase().contains(&query) {
                            continue;
                        }
                        let mut grid = row().w_full().gap(2.0).flex_wrap();
                        for (ei, em) in emojis.iter().enumerate() {
                            let em_ins = crate::emoji_atlas::normalize_vs16(em);
                            let em_glyph = if let Some(px) = s.media.emoji_atlas.get(em) {
                                el().size(24.0, 24.0).pixels_fit(&px, SurfaceFit::ScaleDown)
                            } else {
                                text(em_ins.clone())
                                    .font(rune::TextStyle::new(19.0, 400.0))
                                    .color(Color::WHITE)
                            };
                            grid = grid.child(
                                el().key(format!("acat-{cat_name}-{ei}"))
                                    .role("button")
                                    .label(em.clone())
                                    .size(34.0, 34.0)
                                    .radius(7.0)
                                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
                                    .press_scale(0.88)
                                    .motion(motion::SNAPPY)
                                    .center()
                                    .on_press(move |s: &mut State| {
                                        s.insert_emoji_in_composer(&em_ins);
                                    })
                                    .child(em_glyph),
                            );
                        }
                        em_col = em_col.child(
                            col()
                                .w_full()
                                .gap(4.0)
                                .child(
                                    text(*cat_name)
                                        .font(rune::TextStyle::new(11.5, 600.0))
                                        .color(t.text_secondary)
                                        .px(4.0),
                                )
                                .child(grid),
                        );
                    }
                } else if !s.chat.emoji_categories.is_empty() {
                    for cat in &s.chat.emoji_categories {
                        if !query.is_empty() && !cat.name.to_lowercase().contains(&query) {
                            continue;
                        }
                        let mut grid = row().w_full().gap(2.0).flex_wrap();
                        for (ei, em) in cat.emojis.iter().take(120).enumerate() {
                            let em_ins = crate::emoji_atlas::normalize_vs16(em);
                            let em_glyph = if let Some(px) = s.media.emoji_atlas.get(em) {
                                el().size(24.0, 24.0).pixels_fit(&px, SurfaceFit::ScaleDown)
                            } else {
                                text(em_ins.clone())
                                    .font(rune::TextStyle::new(19.0, 400.0))
                                    .color(Color::WHITE)
                            };
                            grid = grid.child(
                                el().key(format!("ecat-{}-{ei}", cat.name))
                                    .role("button")
                                    .label(em.clone())
                                    .size(34.0, 34.0)
                                    .radius(7.0)
                                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
                                    .press_scale(0.88)
                                    .motion(motion::SNAPPY)
                                    .center()
                                    .on_press(move |s: &mut State| {
                                        s.insert_emoji_in_composer(&em_ins);
                                    })
                                    .child(em_glyph),
                            );
                        }
                        em_col = em_col.child(
                            col()
                                .w_full()
                                .gap(4.0)
                                .child(
                                    text(cat.name.clone())
                                        .font(rune::TextStyle::new(11.5, 600.0))
                                        .color(t.text_secondary)
                                        .px(4.0),
                                )
                                .child(grid),
                        );
                    }
                }
                if !s.chat.custom_emoji_packs.is_empty() {
                    if !me_is_premium {
                        let full = "Для отправки премиум-эмодзи нужно оформить Telegram Premium.";
                        let link_text = "оформить Telegram Premium";
                        let start = full.find(link_text).unwrap_or(0);
                        let end = start + link_text.len();
                        let link_color = Color::srgb_u8(0xB6, 0x8C, 0xFF);
                        let prem_rich = text(full)
                            .font(rune::TextStyle::new(11.5, 500.0))
                            .color(t.text_secondary)
                            .wrap()
                            .spans(&[rune::Span {
                                start: start as u32,
                                end: end as u32,
                                color: Some(link_color),
                                underline: Some(link_color),
                                ..Default::default()
                            }])
                            .link(
                                rune::Link::new(start..end, "premium")
                                    .href("https://t.me/premium"),
                            )
                            .on_link(|_s: &mut State, _id: &str, tx: &mut rune::Tx| {
                                let _ = tx.open_url("https://t.me/premium");
                            });
                        em_col = em_col.child(
                            row()
                                .key("premium-emoji-banner")
                                .w_full()
                                .px(10.0)
                                .py(8.0)
                                .gap(8.0)
                                .radius(10.0)
                                .fill(Color::srgba_u8(0x7E, 0x57, 0xC2, 0x1F))
                                .border(1.0, Color::srgba_u8(0xB6, 0x8C, 0xFF, 0x45))
                                .center_y()
                                .child(
                                    text("★")
                                        .font(rune::TextStyle::new(15.0, 700.0))
                                        .color(Color::srgb_u8(0xC7, 0xA4, 0xFF)),
                                )
                                .child(
                                    el().grow(1.0)
                                        .shrink()
                                        .min_w(0.0)
                                        .child(prem_rich),
                                ),
                        );
                    }
                    for pack in &s.chat.custom_emoji_packs {
                        if !query.is_empty() && !pack.title.to_lowercase().contains(&query) {
                            continue;
                        }
                        let mut grid = row().w_full().gap(3.0).flex_wrap();
                        for (ei, st) in pack.stickers.iter().enumerate() {
                            let em = st.emoji.clone();
                            let thumb = st
                                .thumb_path
                                .as_ref()
                                .and_then(|p| s.media.images.get(p, false))
                                .or_else(|| st.path.as_ref().and_then(|p| s.media.images.get(p, false)));
                            let tile = if let Some(dec) = thumb {
                                el().size(34.0, 34.0)
                                    .radius(7.0)
                                    .clip_rounded(7.0)
                                    .pixels_fit(&dec.pixels, SurfaceFit::ScaleDown)
                            } else if let Some(px) = s.media.emoji_atlas.get(&st.emoji) {
                                el().size(34.0, 34.0)
                                    .radius(7.0)
                                    .center()
                                    .child(el().size(24.0, 24.0).pixels_fit(&px, SurfaceFit::ScaleDown))
                            } else {
                                el().size(34.0, 34.0)
                                    .radius(7.0)
                                    .center()
                                    .child(
                                        text(crate::emoji_atlas::normalize_vs16(&st.emoji))
                                            .font(rune::TextStyle::new(19.0, 400.0))
                                            .color(Color::WHITE),
                                    )
                            };
                            grid = grid.child(
                                tile.key(format!("cep-{}-{ei}", pack.id))
                                    .role("button")
                                    .label(format!("Вставить {}", st.emoji))
                                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
                                    .press_scale(0.88)
                                    .motion(motion::SNAPPY)
                                    .on_press(move |s: &mut State| {
                                        if me_is_premium {
                                            s.insert_emoji_in_composer(&em);
                                        } else {
                                            s.toast("Нужна подписка Telegram Premium: t.me/premium".into());
                                        }
                                    }),
                            );
                        }
                        em_col = em_col.child(
                            col()
                                .w_full()
                                .gap(4.0)
                                .child(
                                    row()
                                        .w_full()
                                        .px(4.0)
                                        .gap(4.0)
                                        .center_y()
                                        .child(
                                            text(pack.title.clone())
                                                .font(rune::TextStyle::new(11.5, 600.0))
                                                .color(t.text_secondary),
                                        )
                                        .child(if !me_is_premium {
                                            text("★")
                                                .font(rune::TextStyle::new(11.0, 700.0))
                                                .color(Color::srgb_u8(0xB6, 0x8C, 0xFF))
                                        } else {
                                            el().size(0.0, 0.0)
                                        }),
                                )
                                .child(grid),
                        );
                    }
                }
                if s.chat.custom_emoji_packs.is_empty() && s.chat.emoji_categories.is_empty() {
                    em_col = em_col.child(
                        el().w_full().py(60.0).center().child(
                            text("Загрузка эмодзи из Telegram…")
                                .font(type_::LABEL)
                                .color(t.text_secondary),
                        ),
                    );
                }
                em_col
            }
        };

        // Floating bottom segmented pill bar: Эмодзи | GIF | Стикеры
        let seg_tabs: [(u8, &str); 3] = [(0, "Эмодзи"), (1, "GIF"), (2, "Стикеры")];
        let mut seg_row = row()
            .gap(2.0)
            .padding(3.0)
            .radius(16.0)
            .fill(Color::srgb_u8(0x23, 0x26, 0x30))
            .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C));
        for (idx, lbl) in seg_tabs {
            let active = active_tab == idx;
            seg_row = seg_row.child(
                el().key(format!("epick-tab-{idx}"))
                    .role("button")
                    .label(lbl)
                    .h(26.0)
                    .px(12.0)
                    .radius(13.0)
                    .fill(if active {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16)
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                    .center()
                    .on_press(move |s: &mut State| {
                        s.chat.emoji_picker_tab = idx;
                        if let Some(td) = &s.td {
                            if idx == 1 && s.chat.saved_gifs.is_empty() {
                                td.get_saved_animations();
                            } else if idx == 2 && s.chat.sticker_packs.is_empty() {
                                td.get_installed_sticker_sets();
                            }
                        }
                    })
                    .child(
                        text(lbl)
                            .font(rune::TextStyle::new(12.0, if active { 600.0 } else { 500.0 }))
                            .color(if active {
                                Color::WHITE
                            } else {
                                t.text_secondary
                            }),
                    ),
            );
        }

        let gear_btn = el()
            .key("emoji-picker-settings-btn")
            .role("button")
            .label("Настройки эмодзи")
            .size(32.0, 32.0)
            .radius(16.0)
            .fill(Color::srgb_u8(0x23, 0x26, 0x30))
            .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
            .press_scale(0.92)
            .motion(motion::SNAPPY)
            .center()
            .on_press(|s: &mut State| {
                s.chat.emoji_picker_open = false;
                s.open_settings(crate::state::SettingsTab::Appearance);
            })
            .child(
                text("⚙")
                    .font(rune::TextStyle::new(14.0, 500.0))
                    .color(t.text_secondary),
            );

        let picker_card = col()
            .key("emoji-picker-panel")
            .w(332.0)
            .h(480.0)
            .clip_rounded(18.0)
            .radius(18.0)
            .continuous_corners()
            .padding(10.0)
            .gap(8.0)
            .backdrop_blur(glass_bar)
            .fill(Color::srgba_u8(0x18, 0x1B, 0x22, 0xEE))
            .border(1.0, glass_border)
            .shadow(14.0, 32.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x5C))
            .child(pack_bar)
            .child(search_bar)
            .child(
                col()
                    .w_full()
                    .grow(1.0)
                    .shrink()
                    .min_h(0.0)
                    .scroll(ScrollSpec { stick_bottom: false })
                    .child(body_el),
            )
            .child(
                row()
                    .w_full()
                    .center_y()
                    .justify_between()
                    .child(el().size(32.0, 32.0))
                    .child(seg_row)
                    .child(gear_btn),
            );
        bottom_overlay = bottom_overlay.child(picker_card);
    }
    if !s.chat.pending_attachments.is_empty() {
        let mut att_row = row()
            .key("pending-attachments-row")
            .gap(6.0)
            .flex_wrap()
            .center_y();
        for (idx, p) in s.chat.pending_attachments.iter().enumerate() {
            let lower = p.to_string_lossy().to_lowercase();
            let is_image = lower.ends_with(".png")
                || lower.ends_with(".jpg")
                || lower.ends_with(".jpeg")
                || lower.ends_with(".webp")
                || lower.ends_with(".bmp");
            let is_video = lower.ends_with(".mp4")
                || lower.ends_with(".mov")
                || lower.ends_with(".mkv")
                || lower.ends_with(".webm");
            let remove_btn = |top_right: bool| {
                let mut b = el()
                    .key(format!("pending-att-rm-{idx}"))
                    .role("button")
                    .label("Убрать вложение")
                    .size(18.0, 18.0)
                    .radius(9.0)
                    .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0xA8))
                    .hover(Color::srgba_u8(0x00, 0x00, 0x00, 0xD8))
                    .center()
                    .child(
                        text("✕")
                            .font(rune::TextStyle::new(10.0, 600.0))
                            .color(Color::WHITE),
                    )
                    .on_press(move |s: &mut State| s.remove_pending_attachment(idx));
                if top_right {
                    b = b.absolute(30.0, 2.0);
                }
                b
            };
            let pill = if is_image || is_video {
                let preview = if is_image
                    && let Some(d) = s.media.images.get(p, false)
                {
                    el().size(50.0, 50.0)
                        .radius(10.0)
                        .clip_rounded(10.0)
                        .pixels_fit(&d.pixels, SurfaceFit::Fill)
                } else {
                    el().size(50.0, 50.0)
                        .radius(10.0)
                        .fill(Color::srgba_u8(0x16, 0x18, 0x20, 0xCC))
                        .border(1.0, glass_border)
                        .center()
                        .child(
                            el().size(14.0, 14.0).shape(Shape::new().stroke_svg(
                                "M3.0 1.5 L11.5 7.0 L3.0 12.5 Z",
                                1.5,
                                LineCap::Round,
                                Color::WHITE,
                            )),
                        )
                };
                el().key(format!("pending-att-{idx}"))
                    .size(50.0, 50.0)
                    .radius(10.0)
                    .child(preview)
                    .child(remove_btn(true))
            } else {
                let raw_name = p
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "Файл".into());
                let short_name = if raw_name.chars().count() > 6 {
                    format!("{}...", raw_name.chars().take(6).collect::<String>())
                } else {
                    raw_name
                };
                row()
                    .key(format!("pending-att-{idx}"))
                    .h(34.0)
                    .pl(10.0)
                    .pr(6.0)
                    .gap(6.0)
                    .radius(11.0)
                    .continuous_corners()
                    .backdrop_blur(glass_bar)
                    .fill(glass_fill)
                    .border(1.0, glass_border)
                    .center_y()
                    .child(text(short_name).font(type_::LABEL).color(t.text))
                    .child(remove_btn(false))
            };
            att_row = att_row.child(pill);
        }
        bottom_overlay = bottom_overlay.child(att_row);
    }
    let voice_err_banner = if s.chat.voice_error.is_empty() {
        el().size(0.0, 0.0)
    } else {
        row()
            .key("voice-error-banner")
            .self_start()
            .max_w(520.0)
            .h(38.0)
            .pl(12.0)
            .pr(8.0)
            .gap(8.0)
            .center_y()
            .radius(19.0)
            .continuous_corners()
            .backdrop_blur(BackdropBlur::new(20.0).saturate(1.75).contrast(1.10).brightness(1.06))
            .fill(Color::srgba_u8(0x16, 0x18, 0x1F, 0x70))
            .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1E))
            .shadow(8.0, 20.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x45))
            .child(
                text(s.chat.voice_error.clone())
                    .font(type_::LABEL)
                    .color(Color::srgb_u8(0xFF, 0x7E, 0x75))
                    .truncate(),
            )
            .child(
                el().role("button")
                    .label("Закрыть уведомление")
                    .size(26.0, 26.0)
                    .radius(13.0)
                    .hover(t.card)
                    .center()
                    .child(text("✕").font(type_::LABEL).color(t.text_secondary))
                    .on_press(|s: &mut State| s.chat.voice_error.clear()),
            )
    };
    // Inline bot `@` autocomplete popup (when typing `@`, `@p`, `@pic`, etc. before space)
    let raw_comp = s.chat.composer.text.as_str();
    if let Some(after_at) = raw_comp.strip_prefix('@')
        && !after_at.contains(' ')
        && s.chat.inline_results.is_none()
    {
        let q_low = after_at.to_ascii_lowercase();
        let mut bots: Vec<(String, String)> = vec![
            ("pic".into(), "Yandex Image Search".into()),
            ("gif".into(), "Tenor GIF Search".into()),
            ("vid".into(), "YouTube Video Search".into()),
        ];
        for uname in s.chat.inline_bot_cache.keys() {
            if !bots.iter().any(|(u, _)| u == uname) {
                bots.push((uname.clone(), uname.clone()));
            }
        }
        let filtered: Vec<(String, String)> = bots
            .into_iter()
            .filter(|(u, title)| {
                q_low.is_empty()
                    || u.to_ascii_lowercase().contains(&q_low)
                    || title.to_ascii_lowercase().contains(&q_low)
            })
            .take(6)
            .collect();
        if !filtered.is_empty() {
            let mut ac = col()
                .key("inline-bot-autocomplete")
                .w_full()
                .padding(6.0)
                .gap(2.0)
                .radius(14.0)
                .continuous_corners()
                .fill(Color::srgba_u8(0x18, 0x1B, 0x22, 0xF0))
                .backdrop_blur(glass_bar)
                .border(1.0, glass_border);
            for (bi, (uname, title)) in filtered.into_iter().enumerate() {
                let fill_cmd = format!("@{uname} ");
                let initial = uname.chars().next().unwrap_or('B').to_ascii_uppercase().to_string();
                ac = ac.child(
                    row()
                        .key(format!("ibot-ac-{bi}-{uname}"))
                        .role("button")
                        .label(format!("@{uname}"))
                        .w_full()
                        .px(10.0)
                        .py(7.0)
                        .gap(10.0)
                        .radius(9.0)
                        .center_y()
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
                        .on_press(move |s: &mut State| {
                            s.chat.composer = TextEdit::new(&fill_cmd);
                            s.maybe_query_inline_bot();
                        })
                        .child(
                            el().size(28.0, 28.0)
                                .radius(14.0)
                                .fill(tg_blue().alpha(0.28))
                                .center()
                                .child(
                                    text(initial)
                                        .font(rune::TextStyle::new(12.0, 700.0))
                                        .color(tg_blue()),
                                ),
                        )
                        .child(
                            row()
                                .gap(6.0)
                                .center_y()
                                .child(
                                    text(title)
                                        .font(rune::TextStyle::new(13.0, 500.0))
                                        .color(t.text),
                                )
                                .child(
                                    text(format!("@{uname}"))
                                        .font(rune::TextStyle::new(12.5, 400.0))
                                        .color(t.text_secondary),
                                ),
                        ),
                );
            }
            bottom_overlay = bottom_overlay.child(ac);
        }
    }

    if let Some((iq_chat, qid, items)) = &s.chat.inline_results
        && *iq_chat == chat_id
        && !items.is_empty()
    {
        let query_id = *qid;
        let is_media_grid = items.iter().any(|it| {
            matches!(
                it.kind.as_str(),
                "inlineQueryResultPhoto" | "inlineQueryResultAnimation"
            ) || it.thumb_file_id.is_some()
                || it.thumb_path.is_some()
        });
        let mut iq_list = col()
            .key("inline-query-popup")
            .w_full()
            .max_h(260.0)
            .padding(6.0)
            .gap(4.0)
            .radius(14.0)
            .continuous_corners()
            .fill(Color::srgba_u8(0x18, 0x1B, 0x22, 0xF0))
            .backdrop_blur(glass_bar)
            .border(1.0, glass_border)
            .scroll(ScrollSpec::default());
        if is_media_grid {
            let mut grid = row().w_full().gap(4.0).wrap();
            for (ii, item) in items.iter().take(24).enumerate() {
                let rid = item.id.clone();
                let resolved_path = item
                    .thumb_path
                    .as_ref()
                    .or_else(|| {
                        item.thumb_file_id
                            .and_then(|fid| s.media.file_paths.get(&fid))
                    });
                let tile_body = if let Some(p) = resolved_path
                    && let Some(decoded) = s.media.images.get(p, false)
                {
                    el().size(96.0, 96.0)
                        .radius(8.0)
                        .clip_rounded(8.0)
                        .pixels_fit(&decoded.pixels, SurfaceFit::Fill)
                } else {
                    el().size(96.0, 96.0)
                        .radius(8.0)
                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                        .center()
                        .child(
                            text(if item.title.is_empty() {
                                "…"
                            } else {
                                item.title.as_str()
                            })
                            .font(rune::TextStyle::new(10.5, 500.0))
                            .color(t.text_secondary)
                            .truncate(),
                        )
                };
                grid = grid.child(
                    el().key(format!("iq-grid-{ii}"))
                        .role("button")
                        .label(if item.title.is_empty() {
                            "Отправить картинку".into()
                        } else {
                            item.title.clone()
                        })
                        .size(96.0, 96.0)
                        .radius(8.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
                        .press_scale(0.95)
                        .motion(motion::SNAPPY)
                        .on_press(move |s: &mut State| {
                            if let Some(td) = &s.td {
                                td.send_inline_query_result_message(chat_id, query_id, &rid);
                            }
                            s.chat.inline_results = None;
                            s.chat.inline_pending = None;
                            s.chat.inline_last_sent.clear();
                            s.chat.composer = TextEdit::new("");
                        })
                        .child(tile_body),
                );
            }
            iq_list = iq_list.child(grid);
        } else {
            for (ii, item) in items.iter().take(12).enumerate() {
                let rid = item.id.clone();
                let title = if item.title.is_empty() {
                    item.kind.clone()
                } else {
                    item.title.clone()
                };
                let desc = item.description.clone();
                iq_list = iq_list.child(
                    col()
                        .key(format!("iq-item-{ii}"))
                        .role("button")
                        .label(title.clone())
                        .w_full()
                        .px(10.0)
                        .py(6.0)
                        .gap(2.0)
                        .radius(8.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .on_press(move |s: &mut State| {
                            if let Some(td) = &s.td {
                                td.send_inline_query_result_message(chat_id, query_id, &rid);
                            }
                            s.chat.inline_results = None;
                            s.chat.inline_pending = None;
                            s.chat.inline_last_sent.clear();
                            s.chat.composer = TextEdit::new("");
                        })
                        .child(
                            text(title)
                                .font(rune::TextStyle::new(12.5, 600.0))
                                .color(t.text)
                                .truncate(),
                        )
                        .child(if !desc.is_empty() {
                            text(desc)
                                .font(rune::TextStyle::new(11.0, 400.0))
                                .color(t.text_secondary)
                                .truncate()
                        } else {
                            el().size(0.0, 0.0)
                        }),
                );
            }
        }
        bottom_overlay = bottom_overlay.child(iq_list);
    }

    let bot_kb_opt = s
        .chat
        .messages
        .get(&chat_id)
        .and_then(|list| {
            list.iter()
                .rev()
                .find(|m| !m.is_outgoing && !m.reply_keyboard.is_empty())
                .map(|m| m.reply_keyboard.clone())
        });
    let kb_hidden = s.chat.hidden_bot_keyboards.contains(&chat_id);

    let mut bottom_overlay = bottom_overlay
        .child(compose_banner)
        .child(voice_err_banner);
    if s.chat.attach_menu_open {
        bottom_overlay = bottom_overlay.child(crate::overlays::attach_menu(s, t));
    }
    let mut bottom_overlay = bottom_overlay.child(composer);

    if let Some(last_kb) = bot_kb_opt {
        if kb_hidden {
            bottom_overlay = bottom_overlay.child(
                row().w_full().justify_end().pr(4.0).child(
                    el().key(format!("bot-kb-show-{chat_id}"))
                        .role("button")
                        .label("Показать клавиатуру бота")
                        .h(26.0)
                        .px(10.0)
                        .radius(13.0)
                        .fill(Color::srgba_u8(0x18, 0x1B, 0x22, 0xE6))
                        .hover(Color::srgba_u8(0x25, 0x2A, 0x36, 0xEB))
                        .border(1.0, glass_border)
                        .center()
                        .on_press(move |s: &mut State| {
                            s.chat.hidden_bot_keyboards.remove(&chat_id);
                        })
                        .child(
                            text("⌨ Клавиатура ▴")
                                .font(rune::TextStyle::new(11.0, 600.0))
                                .color(t.text_secondary),
                        ),
                ),
            );
        } else {
            let mut kb_col = col()
                .key("bot-reply-keyboard")
                .w_full()
                .padding(6.0)
                .gap(4.0)
                .radius(14.0)
                .continuous_corners()
                .fill(Color::srgba_u8(0x18, 0x1B, 0x22, 0xEE))
                .border(1.0, glass_border)
                .child(
                    row().w_full().justify_end().px(2.0).child(
                        el().key(format!("bot-kb-hide-{chat_id}"))
                            .role("button")
                            .label("Скрыть клавиатуру бота")
                            .h(20.0)
                            .px(8.0)
                            .radius(10.0)
                            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
                            .center()
                            .on_press(move |s: &mut State| {
                                s.chat.hidden_bot_keyboards.insert(chat_id);
                            })
                            .child(
                                text("Скрыть ▾")
                                    .font(rune::TextStyle::new(10.5, 500.0))
                                    .color(t.text_secondary),
                            ),
                    ),
                );
            for (ri, rbtns) in last_kb.iter().enumerate() {
                let mut kb_row = row().w_full().gap(4.0);
                for (bi, lbl) in rbtns.iter().enumerate() {
                    let send_txt = lbl.clone();
                    kb_row = kb_row.child(
                        el().key(format!("rkb-{ri}-{bi}"))
                            .role("button")
                            .label(lbl.clone())
                            .grow(1.0)
                            .shrink()
                            .min_w(0.0)
                            .h(34.0)
                            .px(8.0)
                            .radius(9.0)
                            .fill(Color::srgba_u8(0x25, 0x2A, 0x36, 0xEB))
                            .hover(tg_blue().alpha(0.28))
                            .press_scale(0.97)
                            .motion(motion::SNAPPY)
                            .center()
                            .on_press(move |s: &mut State, tx: &mut Tx| {
                                s.chat.composer = TextEdit::new(&send_txt);
                                s.send_current_message(tx);
                            })
                            .child(
                                text(lbl.clone())
                                    .font(rune::TextStyle::new(12.5, 500.0))
                                    .color(t.text)
                                    .truncate(),
                            ),
                    );
                }
                kb_col = kb_col.child(kb_row);
            }
            bottom_overlay = bottom_overlay.child(kb_col);
        }
    }

    let scroll_btn_opacity_live = s.chat.scroll_btn_opacity.clone();
    let scroll_btn_scale_live = s.chat.scroll_btn_scale.clone();
    let scroll_bottom_btn = el()
        .key("scroll-bottom-btn")
        .role("button")
        .label("К последнему сообщению")
        .pin(None, None, Some(16.0), Some(66.0))
        .size(38.0, 38.0)
        .radius(19.0)
        .backdrop_blur(glass_bar)
        .fill(glass_fill)
        .border(1.0, glass_border)
        .shadow(6.0, 16.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x45))
        .hover(Color::srgba_u8(0x22, 0x25, 0x30, 0xC8))
        .press_scale(0.9)
        .motion(motion::SNAPPY)
        .live_opacity(&s.chat.scroll_btn_opacity)
        .live_scale(&s.chat.scroll_btn_scale)
        .center()
        .child(chevron_down_icon(t.text_secondary))
        .on_press(|_s: &mut State, tx: &mut Tx| {
            tx.scroll_to_bottom("messages");
        });

    let wallpaper_layer = s
        .media
        .chat_wallpaper_paths
        .get(&chat_id)
        .or(s.media.default_wallpaper_path.as_ref())
        .and_then(|p| s.media.images.get(p, false))
        .map(|decoded| {
            el().key("chat-wallpaper")
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .pixels_fit(&decoded.pixels, SurfaceFit::Fill)
        });

    let base_bg = s
        .media
        .default_wallpaper_rgb
        .map(|rgb| {
            Color::srgb_u8(
                ((rgb >> 16) & 0xFF) as u8,
                ((rgb >> 8) & 0xFF) as u8,
                (rgb & 0xFF) as u8,
            )
        })
        .unwrap_or_else(|| Color::srgb_u8(0x0D, 0x0D, 0x11));

    let mut pane_el = el()
        .key(format!("pane-{chat_id}"))
        .grow(1.0)
        .h_full()
        .min_h(0.0)
        .fill(base_bg)
        .transition(Transition::opacity())
        .motion(motion::INSTANT);
    if let Some(wp) = wallpaper_layer {
        pane_el = pane_el.child(wp).child(
            el().absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .fill(Color::srgba_u8(0x09, 0x0A, 0x0F, 0x48)),
        );
    }
    let list_len = s.chat.messages.get(&chat_id).map_or(0, Vec::len);
    let can_load_older = (active_match_id.is_some() || list_len < 120)
        && !s.chat.loading_more.contains(&chat_id)
        && !s.chat.history_exhausted.contains(&chat_id);
    let pending_load_older = s.chat.pending_load_older.clone();
    pane_el
        .child(
            col()
                .key("messages")
                .scroll(ScrollSpec::stick_bottom())
                .on_scroll_offset(move |pos: ScrollPos| {
                    let dist = (pos.max[1] - pos.offset[1]).max(0.0);
                    let t = ((dist - 40.0) / 110.0).clamp(0.0, 1.0);
                    scroll_btn_opacity_live.set(t);
                    scroll_btn_scale_live.set(0.75 + 0.25 * t);
                    if can_load_older && pos.max[1] > 120.0 && pos.offset[1] < 48.0 {
                        pending_load_older.store(chat_id, std::sync::atomic::Ordering::Relaxed);
                    }
                })
                .w_full()
                .h_full()
                .min_h(0.0)
                .child(msg_col),
        )
        .child(top_overlay)
        .child(scroll_bottom_btn)
        .child(bottom_overlay)
}

fn chevron_down_icon(color: Color) -> El {
    let s = Shape::new().stroke_svg("M4.5 6.8 L9.0 11.3 L13.5 6.8", 1.7, LineCap::Round, color);
    el().size(18.0, 18.0).shape(s)
}

fn search_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M8.0 2.5 A5.5 5.5 0 1 0 8.0 13.5 A5.5 5.5 0 1 0 8.0 2.5",
            1.5,
            LineCap::Round,
            color,
        )
        .stroke_svg("M12.2 12.2 L15.5 15.5", 1.5, LineCap::Round, color);
    el().size(17.0, 17.0).shape(s)
}

fn compose_mode_banner(
    title: &'static str,
    preview: &str,
    t: Theme,
    on_cancel: fn(&mut State),
) -> El {
    row()
        .key("compose-mode-banner")
        .self_start()
        .max_w(460.0)
        .h(38.0)
        .pl(12.0)
        .pr(8.0)
        .gap(8.0)
        .center_y()
        .radius(19.0)
        .continuous_corners()
        .backdrop_blur(BackdropBlur::new(20.0).saturate(1.75).contrast(1.10).brightness(1.06))
        .fill(Color::srgba_u8(0x16, 0x18, 0x1F, 0x70))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1E))
        .shadow(8.0, 20.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x45))
        .transition(Transition::offset(0.0, 8.0).combined(Transition::opacity()))
        .motion(motion::SNAPPY)
        .child(el().w(3.0).h(24.0).radius(2.0).fill(tg_blue()))
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(1.0)
                .child(text(title).font(type_::LABEL).color(tg_blue()))
                .child(
                    text(preview.to_string())
                        .font(type_::LABEL)
                        .color(t.text_secondary)
                        .truncate(),
                ),
        )
        .child(
            el().role("button")
                .label("Отмена")
                .size(26.0, 26.0)
                .radius(13.0)
                .hover(t.card)
                .center()
                .child(text("✕").font(type_::LABEL).color(t.text_secondary))
                .on_press(on_cancel),
        )
}

fn recording_composer(
    s: &State,
    t: Theme,
    glass_bar: BackdropBlur,
    glass_fill: Color,
    glass_border: Color,
) -> El {
    let Some(rec) = s.chat.voice_rec.as_ref() else {
        return el().size(0.0, 0.0);
    };
    let secs = rec.last_secs;
    let timer = format!("{:02}:{:02}", secs / 60, secs % 60);
    let level = rec.level.clone();
    let rec_box = row()
        .key("voice-rec-box")
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h(42.0)
        .px(14.0)
        .gap(10.0)
        .center_y()
        .radius(21.0)
        .continuous_corners()
        .backdrop_blur(glass_bar)
        .fill(glass_fill)
        .border(1.0, glass_border)
        .shadow(10.0, 24.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x4E))
        .child(el().size(9.0, 9.0).radius(4.5).fill(Color::srgb_u8(0xFF, 0x45, 0x3A)))
        .child(text("Запись").font(type_::LABEL).color(t.text))
        .child(
            text(timer)
                .font(rune::TextStyle::new(13.0, 600.0))
                .color(Color::WHITE),
        )
        .child(
            el().w(4.0)
                .h(20.0)
                .radius(2.0)
                .fill(Color::srgb_u8(0xFF, 0x45, 0x3A))
                .live_scale(&level),
        )
        .child(el().grow(1.0))
        .child(
            text("Нажмите ✓, чтобы отправить")
                .font(rune::TextStyle::new(11.0, 500.0))
                .color(t.text_secondary)
                .truncate(),
        );
    let cancel_btn = el()
        .key("voice-rec-cancel")
        .role("button")
        .label("Отменить запись")
        .size(42.0, 42.0)
        .radius(21.0)
        .continuous_corners()
        .backdrop_blur(glass_bar)
        .fill(glass_fill)
        .border(1.0, glass_border)
        .shadow(10.0, 24.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x4E))
        .hover(Color::srgba_u8(0x1F, 0x22, 0x2D, 0x8C))
        .press_scale(0.92)
        .motion(motion::SNAPPY)
        .center()
        .child(text("✕").font(type_::LABEL).color(t.text_secondary))
        .on_press(|s: &mut State| s.cancel_voice_recording());
    let stop_btn = el()
        .key("voice-rec-send")
        .role("button")
        .label("Отправить голосовое")
        .size(42.0, 42.0)
        .radius(21.0)
        .fill(tg_blue())
        .press_scale(0.92)
        .motion(motion::SNAPPY)
        .center()
        .on_press(|s: &mut State, _tx: &mut Tx| s.stop_voice_recording())
        .child(
            el().size(18.0, 18.0).shape(Shape::new().stroke_svg(
                "M3.5 9.5 L7.5 13.5 L14.5 5.0",
                2.0,
                LineCap::Round,
                Color::WHITE,
            )),
        );
    row()
        .key("composer-row-voice")
        .w_full()
        .gap(8.0)
        .items_end()
        .child(cancel_btn)
        .child(rec_box)
        .child(stop_btn)
}

/// Placeholder for a forum chat until a topic is chosen.
pub fn forum_empty_pane(s: &State, t: Theme, chat_id: i64) -> El {
    let title = s
        .sidebar
        .chats
        .get(&chat_id)
        .map(|c| c.title.clone())
        .unwrap_or_else(|| "Форум".into());
    col()
        .key(format!("forum-empty-{chat_id}"))
        .grow(1.0)
        .h_full()
        .fill(Color::srgb_u8(0x0D, 0x0D, 0x11))
        .center()
        .gap(8.0)
        .child(text(title).font(type_::TITLE).color(t.text))
        .child(
            text("Выберите тему в списке слева")
                .font(type_::BODY)
                .color(t.text_secondary),
        )
}
