use crate::bubble::tg_checkmarks;
use crate::format;
use crate::state::{ChatFilter, State, tg_blue};
use crate::tdlib::ConnectionStatus;
use rune::tok::{self, Theme, motion, radius, type_};
use rune::{
    Color, El, LineCap, ScrollSpec, Shape, SurfaceFit, TextEdit, TextStyle, Transition, col, el,
    row, text, text_input,
};
use rune_kit_core::{ScrollBar, ScrollBarStyle};

pub fn sidebar(s: &State, t: Theme) -> El {
    let chat_list = if s.sidebar.chat_order.is_empty() {
        col().key("chat-list-empty").w_full().center().py(24.0).child(
            text("Нет чатов в этой папке")
                .font(type_::LABEL)
                .color(t.text_secondary),
        )
    } else {
        col()
            .key("chat-list")
            .w_full()
            .gap(s.prefs.chat_row_gap())
            .px(8.0)
            .pb(8.0)
            .virtual_rows(
                s.sidebar.chat_order.len(),
                s.prefs.chat_row_height() + s.prefs.chat_row_gap(),
                |s: &State, i| format!("chat-{}", s.sidebar.chat_order[i]).into(),
                |s: &State, i| chat_row_view(s, s.sidebar.chat_order[i]),
            )
    };

    let mut scroll_body = col().w_full();
    let compact = s.prefs.sidebar_width < 130.0;
    if compact {
        let mut rail = col()
            .key("sidebar")
            .w(72.0)
            .h_full()
            .min_h(0.0)
            .fill(Color::srgb_u8(0x14, 0x15, 0x19))
            .child(
                el().w_full()
                    .h(54.0)
                    .center()
                    .child(
                        el().key("sidebar-menu-btn")
                            .role("button")
                            .label("Меню")
                            .size(38.0, 38.0)
                            .radius(19.0)
                            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                            .press_scale(0.92)
                            .motion(motion::SNAPPY)
                            .center()
                            .on_press(|s: &mut State| s.accounts_open = !s.accounts_open)
                            .child(
                                el().size(18.0, 18.0).shape(
                                    Shape::new()
                                        .stroke_svg("M3.0 5.0 L15.0 5.0", 1.7, LineCap::Round, t.text_secondary)
                                        .stroke_svg("M3.0 9.0 L15.0 9.0", 1.7, LineCap::Round, t.text_secondary)
                                        .stroke_svg("M3.0 13.0 L15.0 13.0", 1.7, LineCap::Round, t.text_secondary),
                                ),
                            ),
                    ),
            );

        let archived_count = s.sidebar.chats.values().filter(|c| c.is_archived).count();
        let mut compact_scroll = col().w_full().items_center().gap(2.0);
        if s.sidebar.show_archive || (archived_count > 0 && s.sidebar.chat_filter == ChatFilter::All) {
            let archive_icon = el().size(20.0, 20.0).shape(
                Shape::new()
                    .fill_svg("M3.0 4.5 L17.0 4.5 L17.0 7.5 L3.0 7.5 Z", Color::WHITE)
                    .fill_svg(
                        "M4.0 8.5 L16.0 8.5 L16.0 15.5 C16.0 16.05 15.55 16.5 15.0 16.5 L5.0 16.5 C4.45 16.5 4.0 16.05 4.0 15.5 Z",
                        Color::WHITE,
                    )
                    .stroke_svg("M7.8 11.3 L12.2 11.3", 1.6, LineCap::Round, tg_blue()),
            );
            compact_scroll = compact_scroll.child(
                el().key("archive-row-compact")
                    .role("button")
                    .label("Архив")
                    .w_full()
                    .h(54.0)
                    .center()
                    .on_press(|s: &mut State| s.toggle_archive_view())
                    .child(
                        el().size(44.0, 44.0)
                            .radius(22.0)
                            .fill(if s.sidebar.show_archive {
                                Color::srgb_u8(0x2F, 0x35, 0x42)
                            } else {
                                tg_blue()
                            })
                            .center()
                            .child(if s.sidebar.show_archive {
                                text("←").font(TextStyle::new(18.0, 600.0)).color(Color::WHITE)
                            } else {
                                archive_icon
                            }),
                    ),
            );
        }
        compact_scroll = compact_scroll.child(chat_list);
        rail = rail.child(
            col()
                .w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .scroll(ScrollSpec { stick_bottom: false })
                .child(compact_scroll),
        );
        return rail;
    }
    let archived_chats: Vec<&crate::tdlib::ChatSummary> = s
        .sidebar
        .chats
        .values()
        .filter(|c| c.is_archived)
        .collect();
    let archived_count = archived_chats.len();
    if s.sidebar.show_archive || (archived_count > 0 && s.sidebar.chat_filter == ChatFilter::All) {
        let mut names: Vec<&str> = archived_chats.iter().map(|c| c.title.as_str()).collect();
        names.sort_unstable();
        let preview = if s.sidebar.show_archive {
            "Нажмите, чтобы вернуться к чатам".to_string()
        } else {
            names.join(", ")
        };
        let title = if s.sidebar.show_archive {
            "← Назад к чатам"
        } else {
            "Архив"
        };
        let archive_icon = el().size(20.0, 20.0).shape(
            Shape::new()
                .fill_svg(
                    "M3.0 4.5 L17.0 4.5 L17.0 7.5 L3.0 7.5 Z",
                    Color::WHITE,
                )
                .fill_svg(
                    "M4.0 8.5 L16.0 8.5 L16.0 15.5 C16.0 16.05 15.55 16.5 15.0 16.5 L5.0 16.5 C4.45 16.5 4.0 16.05 4.0 15.5 Z",
                    Color::WHITE,
                )
                .stroke_svg(
                    "M7.8 11.3 L12.2 11.3",
                    1.6,
                    LineCap::Round,
                    tg_blue(),
                ),
        );
        scroll_body = scroll_body.child(
            row()
                .key("archive-row")
                .role("button")
                .label("Архив")
                .w_full()
                .h(58.0)
                .px(12.0)
                .gap(10.0)
                .center_y()
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                .press_scale(0.98)
                .motion(motion::SNAPPY)
                .on_press(|s: &mut State| s.toggle_archive_view())
                .child(
                    el().size(44.0, 44.0)
                        .radius(22.0)
                        .fill(if s.sidebar.show_archive {
                            Color::srgb_u8(0x2F, 0x35, 0x42)
                        } else {
                            tg_blue()
                        })
                        .center()
                        .child(if s.sidebar.show_archive {
                            text("←")
                                .font(TextStyle::new(18.0, 600.0))
                                .color(Color::WHITE)
                        } else {
                            archive_icon
                        }),
                )
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .min_w(0.0)
                        .gap(2.0)
                        .child(
                            text(title)
                                .font(TextStyle::new(13.5, 600.0))
                                .color(t.text),
                        )
                        .child(
                            row()
                                .w_full()
                                .gap(6.0)
                                .center_y()
                                .child(
                                    el().grow(1.0).shrink().min_w(0.0).child(
                                        text(preview)
                                            .font(TextStyle::new(12.0, 400.0))
                                            .color(t.text_secondary)
                                            .truncate(),
                                    ),
                                )
                                .child(if !s.sidebar.show_archive {
                                    el().px(6.0)
                                        .h(18.0)
                                        .min_w(18.0)
                                        .radius(9.0)
                                        .fill(Color::srgba_u8(0x52, 0x57, 0x62, 0xFF))
                                        .center()
                                        .child(
                                            text(archived_count.to_string())
                                                .font(TextStyle::new(10.5, 600.0))
                                                .color(Color::WHITE),
                                        )
                                } else {
                                    el().size(0.0, 0.0)
                                }),
                        ),
                ),
        );
    }
    scroll_body = scroll_body.child(chat_list);
    if !s.sidebar.public_chat_ids.is_empty() && s.sidebar.search.text.trim().chars().count() >= 3 {
        let mut pub_col = col()
            .key("public-chats")
            .w_full()
            .gap(2.0)
            .px(8.0)
            .pt(6.0)
            .pb(10.0)
            .child(
                el().px(10.0).pb(4.0).child(
                    text("Глобальный поиск")
                        .font(type_::LABEL)
                        .color(tg_blue()),
                ),
            );
        for &pid in &s.sidebar.public_chat_ids {
            if !s.sidebar.chat_order.contains(&pid) {
                pub_col = pub_col.child(chat_row_view(s, pid));
            }
        }
        scroll_body = scroll_body.child(pub_col);
    }

    let mut root = col()
        .key("sidebar")
        .w(s.prefs.sidebar_width.clamp(72.0, 540.0))
        .h_full()
        .min_h(0.0)
        .fill(Color::srgb_u8(0x14, 0x15, 0x19))
        .child(
            row()
                .w_full()
                .h(54.0)
                .px(12.0)
                .gap(6.0)
                .center_y()
                .justify_between()
                .child(
                    el().shrink()
                        .min_w(0.0)
                        .child(account_header_btn(s, t)),
                )
                .child(
                    row()
                        .gap(4.0)
                        .center_y()
                        .child(stories_compact_stack(s, t))
                        .child(
                            el().key("sidebar-contacts-btn")
                                .role("button")
                                .label("Контакты")
                                .size(32.0, 32.0)
                                .radius(16.0)
                                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                                .press_scale(0.92)
                                .motion(motion::SNAPPY)
                                .center()
                                .on_press(|s: &mut State| s.open_contacts())
                                .child(
                                    text("К")
                                        .font(TextStyle::new(12.5, 600.0))
                                        .color(t.text_secondary),
                                ),
                        )
                        .child(
                            el().key("sidebar-menu-btn")
                                .role("button")
                                .label("Меню")
                                .size(32.0, 32.0)
                                .radius(16.0)
                                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                                .press_scale(0.92)
                                .motion(motion::SNAPPY)
                                .center()
                                .on_press(|s: &mut State| s.accounts_open = !s.accounts_open)
                                .child(
                                    el().size(18.0, 18.0).shape(
                                        Shape::new()
                                            .stroke_svg("M3.0 5.0 L15.0 5.0", 1.7, LineCap::Round, t.text_secondary)
                                            .stroke_svg("M3.0 9.0 L15.0 9.0", 1.7, LineCap::Round, t.text_secondary)
                                            .stroke_svg("M3.0 13.0 L15.0 13.0", 1.7, LineCap::Round, t.text_secondary),
                                    ),
                                ),
                        ),
                ),
        )
        .child(if s.sidebar.stories_expanded {
            stories_strip(s, t)
        } else {
            el().key("stories-strip-collapsed").size(0.0, 0.0)
        })
        .child(
            el().key("sidebar-search-wrap").w_full().px(10.0).pb(8.0).child(
                text_input(&s.sidebar.search, type_::BODY)
                    .selection_style(crate::state::selection_style())
                    .key("search-input")
                    .label("Поиск чатов")
                    .placeholder(s.i18n.tr("lng_dlg_filter", "Поиск"), t.text_secondary)
                    .color(t.text)
                    .w_full()
                    .h(34.0)
                    .px(14.0)
                    .py(7.0)
                    .radius(17.0)
                    .fill(Color::srgb_u8(0x1E, 0x22, 0x2A))
                    .on_edit(|s: &mut State| &mut s.sidebar.search),
            ),
        );
    if s.prefs.show_folders && !s.sidebar.folders.is_empty() {
        let all_unread: i32 = s
            .sidebar
            .chats
            .values()
            .filter(|c| !c.is_archived && c.unread_count > 0)
            .map(|c| c.unread_count)
            .sum();
        let mut pills = row()
            .key("chat-filters")
            .w_full()
            .padding(3.0)
            .gap(2.0)
            .radius(16.0)
            .fill(Color::srgb_u8(0x1A, 0x1E, 0x25))
            .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06))
            .child(folder_tab(
                s.sidebar.chat_filter,
                ChatFilter::All,
                &s.i18n.tr("lng_filters_all", "Все чаты"),
                all_unread,
                t,
            ));
        for f in s.sidebar.folders.iter().take(2) {
            let f_unread: i32 = s
                .sidebar
                .chats
                .values()
                .filter(|c| c.folder_positions.contains_key(&f.id) && c.unread_count > 0)
                .map(|c| c.unread_count)
                .sum();
            pills = pills.child(folder_tab(
                s.sidebar.chat_filter,
                ChatFilter::Folder(f.id),
                &f.title,
                f_unread,
                t,
            ));
        }
        root = root.child(el().key("sidebar-folders-wrap").w_full().px(10.0).pb(8.0).child(pills));
    }
    let global_q = s.sidebar.search.text.trim().to_string();
    let global_msgs_section = if !global_q.is_empty() {
        let q_btn = global_q.clone();
        let mut gs = col()
            .key("global-search-msgs")
            .w_full()
            .px(10.0)
            .pt(6.0)
            .pb(10.0)
            .gap(4.0)
            .child(
                row()
                    .w_full()
                    .center_y()
                    .justify_between()
                    .px(4.0)
                    .child(
                        text("Сообщения")
                            .font(TextStyle::new(11.5, 600.0))
                            .color(tg_blue()),
                    )
                    .child(
                        el().key("global-search-trigger")
                            .role("button")
                            .label("Найти по всем чатам")
                            .px(8.0)
                            .h(22.0)
                            .radius(6.0)
                            .fill(tg_blue().alpha(0.2))
                            .center()
                            .on_press(move |s: &mut State| {
                                if let Some(td) = &s.td {
                                    td.search_messages_global(&q_btn, 25);
                                    td.search_chats_on_server(&q_btn, 10);
                                    s.toast("Поиск сообщений…".into());
                                }
                            })
                            .child(
                                text("Искать")
                                    .font(TextStyle::new(10.5, 600.0))
                                    .color(tg_blue()),
                            ),
                    ),
            );
        for (mi, gm) in s.chat.global_search_messages.iter().take(15).enumerate() {
            let cid = gm.chat_id;
            let chat_title = s
                .sidebar
                .chats
                .get(&cid)
                .map(|c| c.title.clone())
                .unwrap_or_else(|| format!("Чат {cid}"));
            let snippet = gm.text.lines().next().unwrap_or("").to_string();
            gs = gs.child(
                col()
                    .key(format!("gsm-{mi}-{}", gm.id))
                    .role("button")
                    .label(chat_title.clone())
                    .w_full()
                    .px(10.0)
                    .py(6.0)
                    .gap(1.0)
                    .radius(8.0)
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                    .on_press(move |s: &mut State| {
                        s.select_chat(cid);
                    })
                    .child(
                        text(chat_title)
                            .font(TextStyle::new(12.0, 600.0))
                            .color(t.text)
                            .truncate(),
                    )
                    .child(
                        text(snippet)
                            .font(TextStyle::new(11.5, 400.0))
                            .color(t.text_secondary)
                            .truncate(),
                    ),
            );
        }
        Some(gs)
    } else {
        None
    };
    let mut final_scroll = col().w_full().child(scroll_body);
    if let Some(gs) = global_msgs_section {
        final_scroll = final_scroll.child(gs);
    }
    root.child(
        col().key("sidebar-scroll")
            .w_full()
            .grow(1.0)
            .shrink()
            .min_h(0.0)
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            // Telegram-style thin overlay thumb: 4 pt pill revealed while the pointer is over
            // the list (rune-kit `ScrollBarStyle::native`, `RunaGram/vendor/rune/crates/rune-kit-core/src/scroll_bar/style.rs`).
            .child(final_scroll)
            // Telegram-style thin overlay thumb: 4 pt pill revealed while the pointer is over
            // the list (rune-kit `ScrollBarStyle::native`, `RunaGram/vendor/rune/crates/rune-kit-core/src/scroll_bar/style.rs`).
            // Wrap only after the child is set: `scroll_bar_styled` wraps the element, so later
            // `.child(..)` would land on the wrapper, not the scroll viewport.
            .scroll_bar_styled(
                ScrollBarStyle::native(
                    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x2E),
                    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x5C),
                )
                .inside(),
            ),
    )
}

pub fn typing_dots_el(_frame: u8, color: Color) -> El {
    use rune::{Beat, Easing, Sequence};
    const TYPING_DOT_BEATS: &[Beat] = &[
        Beat::new(0.0).opacity(0.42).scale(0.85).translate(0.0, 0.0),
        Beat::new(0.28)
            .opacity(1.0)
            .scale(1.12)
            .translate(0.0, -3.5)
            .easing(Easing::EASE_IN_OUT),
        Beat::new(0.56)
            .opacity(0.42)
            .scale(0.85)
            .translate(0.0, 0.0)
            .easing(Easing::EASE_IN_OUT),
        Beat::new(1.05)
            .opacity(0.42)
            .scale(0.85)
            .translate(0.0, 0.0)
            .easing(Easing::LINEAR),
    ];
    let mut r = row().gap(3.0).center_y().h(14.0).a11y_hidden();
    for i in 0..3_u8 {
        r = r.child(
            el().key(format!("tdot-{i}"))
                .size(4.0, 4.0)
                .radius(2.0)
                .fill(color)
                .sequence(
                    Sequence::new(TYPING_DOT_BEATS)
                        .delay(i as f64 * 0.16)
                        .repeating(),
                ),
        );
    }
    r
}

/// Telegram built-in peer accent color for fallback letter avatars.
/// Uses `accent_color_id` from TDLib (`td_api.tl: chat.accent_color_id`),
/// falling back to a deterministic hash of `chat_id` when unset or extended.
pub fn peer_avatar_color(chat_id: i64, accent_color_id: i32) -> Color {
    let idx = if (0..=6).contains(&accent_color_id) {
        accent_color_id
    } else {
        (chat_id.unsigned_abs() % 7) as i32
    };
    match idx {
        0 => Color::srgb_u8(0xE1, 0x70, 0x76), // Red
        1 => Color::srgb_u8(0xFA, 0xA7, 0x74), // Orange
        2 => Color::srgb_u8(0xA6, 0x95, 0xE7), // Violet
        3 => Color::srgb_u8(0x7B, 0xC8, 0x62), // Green
        4 => Color::srgb_u8(0x6E, 0xC9, 0xCB), // Cyan
        5 => Color::srgb_u8(0x65, 0xAA, 0xDD), // Blue
        _ => Color::srgb_u8(0xEE, 0x7A, 0xAE), // Pink
    }
}

pub fn with_online_dot(avatar: El, size: f32, online: bool, ring_color: Color) -> El {
    if !online {
        return avatar;
    }
    let dot_size = if size >= 64.0 {
        16.0
    } else if size >= 38.0 {
        12.0
    } else {
        10.0
    };
    let ring = if size >= 64.0 { 3.0 } else { 2.0 };
    let total = dot_size + ring * 2.0;
    let pos = size - total + ring * 0.5;
    el().size(size, size).child(avatar).child(
        el().absolute(pos, pos)
            .size(total, total)
            .radius(total * 0.5)
            .fill(ring_color)
            .center()
            .child(
                el().size(dot_size, dot_size)
                    .radius(dot_size * 0.5)
                    .fill(Color::srgb_u8(0x34, 0xC7, 0x59)),
            ),
    )
}

fn chat_row_view(s: &State, id: i64) -> El {
    let t = tok::theme(true);
    let row_h = s.prefs.chat_row_height();
    let av_size = s.prefs.chat_avatar_size();
    let step = row_h + s.prefs.chat_row_gap();
    let Some(chat) = s.sidebar.chats.get(&id) else {
        return el().h(row_h);
    };
    let selected = s.chat.selected_chat == Some(id);
    let drag = s.sidebar.chat_drag.as_ref().filter(|ds| ds.id == id);
    let (visual_dy, is_dragging, drag_scale) = if let Some(ds) = drag {
        let idx = s.sidebar.chat_order.iter().position(|&c| c == id).unwrap_or(ds.start_idx);
        let shift = (idx as f32 - ds.start_idx as f32) * step;
        (
            ds.dy - shift,
            ds.did_drag,
            if ds.did_drag { 1.02 } else { 1.0 },
        )
    } else {
        (0.0, false, 1.0)
    };
    let initial = chat
        .title
        .chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string();
    let is_online = chat.user_id.is_some_and(|uid| {
        let st = s.profile.user_statuses.get(&uid).map(String::as_str);
        if st == Some("бот") {
            return false;
        }
        matches!(st, Some("онлайн" | "в сети")) || s.chat.chat_actions.contains_key(&chat.id)
    });
    let avatar_base = if let Some(path) = &chat.photo_path
        && let Some(decoded) = s.media.images.get(path, true)
    {
        el().size(av_size, av_size)
            .radius(av_size / 2.0)
            .clip_rounded(av_size / 2.0)
            .pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown)
    } else {
        let av_bg = if selected {
            tg_blue()
        } else {
            peer_avatar_color(chat.id, chat.accent_color_id)
        };
        el().size(av_size, av_size)
            .radius(av_size / 2.0)
            .fill(av_bg)
            .center()
            .child(text(initial).font(TextStyle::new(16.0, 600.0)).color(Color::WHITE))
    };
    let avatar = with_online_dot(avatar_base, av_size, is_online && s.prefs.online_dot, Color::srgb_u8(0x14, 0x15, 0x19));
    let story_ring = s.sidebar.active_stories.get(&id).filter(|st| st.story_count > 0);
    let avatar = if let Some(st) = story_ring {
        el().key(format!("story-ring-{id}"))
            .role("button")
            .label("Открыть историю")
            .size(av_size + 4.0, av_size + 4.0)
            .radius((av_size + 4.0) / 2.0)
            .border(
                2.0,
                if st.has_unread {
                    tg_blue()
                } else {
                    t.text_secondary.alpha(0.45)
                },
            )
            .center()
            .on_press(move |s: &mut State| s.open_story_viewer(id))
            .child(avatar)
    } else {
        el().key(format!("chat-peek-av-{id}"))
            .role("button")
            .label("Предпросмотр чата")
            .size(av_size, av_size)
            .radius(av_size * 0.5)
            .press_scale(0.92)
            .motion(motion::SNAPPY)
            .on_press(move |s: &mut State| s.open_chat_peek(id))
            .child(avatar)
    };
    let is_pinned = match s.sidebar.chat_filter {
        ChatFilter::All => chat.is_pinned,
        ChatFilter::Folder(fid) => chat
            .folder_positions
            .get(&fid)
            .is_some_and(|&(_, p)| p),
    };
    if s.prefs.sidebar_width < 130.0 {
        let mut cell = el()
            .key(format!("chat-compact-{id}"))
            .role("button")
            .label(chat.title.clone())
            .w_full()
            .h(row_h)
            .radius(12.0)
            .fill(if selected {
                tg_blue().alpha(0.24)
            } else {
                Color::TRANSPARENT
            })
            .hover(if selected {
                tg_blue().alpha(0.30)
            } else {
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07)
            })
            .center()
            .on_press(move |s: &mut State| {
                s.select_chat(id);
            })
            .child(avatar);
        if chat.unread_count > 0 && s.prefs.show_unread_badges {
            let badge_txt = if chat.unread_count > 99 {
                "99+".into()
            } else {
                chat.unread_count.to_string()
            };
            cell = cell.child(
                el().absolute(30.0, 6.0)
                    .px(5.0)
                    .h(16.0)
                    .radius(8.0)
                    .fill(tg_blue())
                    .center()
                    .child(
                        text(badge_txt)
                            .font(TextStyle::new(9.5, 700.0))
                            .color(Color::WHITE),
                    ),
            );
        }
        return cell;
    }
    let is_muted = if chat.notif.use_default_mute_for {
        let scope_key = if chat.is_channel {
            "channels"
        } else if chat.supergroup_id.is_some() || chat.basic_group_id.is_some() {
            "groups"
        } else {
            "private"
        };
        s.settings.notifs.get(scope_key).is_some_and(|sn| sn.muted())
    } else {
        chat.notif.muted()
    };
    let time_label = format::format_chat_time(chat.last_message_date);
    let time_color = if chat.unread_count > 0 && !is_muted {
        tg_blue()
    } else {
        t.text_secondary
    };
    let typing = s.chat.chat_actions.get(&chat.id).cloned();
    let mut title_inner = row().grow(1.0).shrink().min_w(0.0).center_y().gap(5.0).child(
        text(chat.title.clone())
            .font(TextStyle::new(14.0, 600.0))
            .color(t.text)
            .truncate(),
    );
    if let Some(st_el) =
        crate::profile_panel::status_emoji_el(s, chat.user_id, chat.supergroup_id, 15.0)
    {
        title_inner = title_inner.child(st_el);
    }
    let title_inner = if is_muted {
        title_inner.child(muted_icon(t.text_secondary.alpha(0.7)))
    } else {
        title_inner
    };
    let mut title_row = row().w_full().center_y().gap(4.0).child(title_inner);
    if s.prefs.show_read_ticks && chat.last_message_outgoing && typing.is_none() {
        let read = chat.last_message_id > 0
            && chat.last_read_outbox_message_id >= chat.last_message_id;
        title_row = title_row.child(tg_checkmarks(read, tg_blue()));
    }
    if s.prefs.show_chat_time && !time_label.is_empty() {
        title_row = title_row.child(text(time_label).font(TextStyle::new(11.5, 400.0)).color(time_color));
    }
    let preview_text = typing
        .clone()
        .unwrap_or_else(|| chat.last_message.clone());
    let preview_color = if typing.is_some() {
        tg_blue()
    } else {
        t.text_secondary
    };
    let mut preview_row = row().w_full().center_y().gap(5.0);
    if typing.is_none()
        && let Some(last_m) = s.chat.messages.get(&id).and_then(|l| l.last())
        && let Some(tp) = &last_m.photo_path
        && matches!(
            last_m.media_kind.as_deref(),
            Some("photo" | "video" | "gif" | "video_note")
        )
        && let Some(dec) = s
            .media
            .images
            .get(tp, false)
            .or_else(|| s.media.images.get(tp, true))
    {
        preview_row = preview_row.child(
            el().size(16.0, 16.0)
                .radius(3.0)
                .clip_rounded(3.0)
                .pixels_fit(&dec.pixels, SurfaceFit::ScaleDown),
        );
    }
    if let Some(action) = &typing {
        let label = action.trim_end_matches(['…', '.']);
        preview_row = preview_row.child(
            row()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .gap(4.0)
                .center_y()
                .child(text(label.to_string()).font(type_::BODY).color(tg_blue()).truncate())
                .child(typing_dots_el(s.chat.typing_frame, tg_blue())),
        );
    } else if !chat.draft_text.is_empty() {
        preview_row = preview_row.child(
            row()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .gap(4.0)
                .center_y()
                .child(
                    text("Черновик:")
                        .font(type_::BODY)
                        .color(Color::srgb_u8(0xFF, 0x5E, 0x55)),
                )
                .child(
                    text(chat.draft_text.clone())
                        .font(type_::BODY)
                        .color(t.text_secondary)
                        .truncate(),
                ),
        );
    } else {
        preview_row = preview_row.child(
            el().grow(1.0).shrink().min_w(0.0).child(
                text(preview_text)
                    .font(TextStyle::new(13.0, 400.0))
                    .color(preview_color)
                    .truncate(),
            ),
        );
    }
    if is_pinned {
        preview_row = preview_row.child(pin_icon(t.text_secondary));
    }
    if s.prefs.show_unread_badges && chat.unread_mention_count > 0 {
        preview_row = preview_row.child(
            el().key(format!("mention-{id}"))
                .size(20.0, 20.0)
                .radius(10.0)
                .fill(Color::srgb_u8(0xE5, 0x4D, 0x42))
                .center()
                .child(text("@").font(type_::LABEL).color(Color::WHITE)),
        );
    }
    if s.prefs.show_unread_badges && chat.unread_count > 0 {
        preview_row = preview_row.child(
            el().key(format!("unread-{id}"))
                .px(7.0)
                .h(20.0)
                .radius(10.0)
                .fill(if is_muted {
                    Color::srgba_u8(0x52, 0x57, 0x62, 0xFF)
                } else {
                    tg_blue()
                })
                .center()
                .child(
                    text(chat.unread_count.to_string())
                        .font(type_::LABEL)
                        .color(Color::WHITE),
                ),
        );
    } else if s.prefs.show_unread_badges && chat.is_marked_as_unread {
        preview_row = preview_row.child(
            el().key(format!("unread-dot-{id}"))
                .size(10.0, 10.0)
                .radius(5.0)
                .fill(if is_muted {
                    Color::srgba_u8(0x52, 0x57, 0x62, 0xFF)
                } else {
                    tg_blue()
                }),
        );
    }
    let meta = col()
        .grow(1.0)
        .shrink()
        .gap(2.0)
        .child(title_row)
        .child(preview_row);
    let mut row_el = row()
        .w_full()
        .h(row_h)
        .px(10.0)
        .gap(10.0)
        .center_y()
        .radius(radius::SM)
        .fill(if is_dragging {
            Color::srgb_u8(0x22, 0x29, 0x36)
        } else if selected {
            tg_blue().alpha(0.22)
        } else {
            Color::TRANSPARENT
        })
        .border(
            1.0,
            if is_dragging {
                tg_blue().alpha(0.65)
            } else {
                Color::TRANSPARENT
            },
        )
        .hover(if selected {
            tg_blue().alpha(0.28)
        } else {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A)
        })
        .press_scale(0.98)
        .motion(motion::SNAPPY)
        .on_drag(move |s: &mut State, d: &mut rune::Drag, tx: &mut rune::Tx| {
            s.drag_chat(id, d, tx);
        })
        .on_secondary_press(move |s: &mut State, pt: rune::PointerPress, _tx: &mut rune::Tx| {
            s.sidebar.chat_context_menu = Some((id, pt.x, pt.y));
        })
        .child(avatar)
        .child(meta);
    if is_dragging {
        row_el = row_el
            .scale_xy(drag_scale, drag_scale)
            .transform_matrix([1.0, 0.0, 0.0, 1.0, 0.0, visual_dy])
            .shadow(8.0, 20.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x55));
    }
    row_el
}

fn account_header_btn(s: &State, t: Theme) -> El {
    let slot = s.accounts.get(s.active);
    let raw_name = slot
        .map(|a| a.meta.display_name())
        .filter(|n| n != "Аккаунт")
        .or_else(|| {
            s.settings
                .me
                .as_ref()
                .map(|m| format!("{} {}", m.first_name, m.last_name).trim().to_string())
                .filter(|n| !n.is_empty())
        })
        .unwrap_or_else(|| "RunaGram".into());
    let name = if raw_name.chars().count() > 16 {
        format!("{}…", raw_name.chars().take(15).collect::<String>())
    } else {
        raw_name
    };
    let st = s.sidebar.connection;
    let (dot, color) = match st {
        ConnectionStatus::Ready => (Color::srgb_u8(0x34, 0xC7, 0x59), t.text_secondary),
        ConnectionStatus::Updating => (tg_blue(), tg_blue()),
        ConnectionStatus::Connecting | ConnectionStatus::WaitingForNetwork => {
            (Color::srgb_u8(0xFF, 0x9F, 0x0A), Color::srgb_u8(0xFF, 0xB4, 0x40))
        }
        ConnectionStatus::ConnectingToProxy => {
            (Color::srgb_u8(0xFF, 0x45, 0x3A), Color::srgb_u8(0xFF, 0x69, 0x60))
        }
    };
    let path = slot
        .and_then(|a| a.meta.photo_path.clone())
        .or_else(|| s.settings.me.as_ref().and_then(|m| m.photo_path.clone()));
    let avatar = if let Some(p) = path
        && let Some(decoded) = s.media.images.get(&p, true)
    {
        el().size(30.0, 30.0)
            .radius(15.0)
            .clip_rounded(15.0)
            .pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown)
    } else {
        let initial = slot
            .filter(|a| {
                !(a.meta.first_name.is_empty()
                    && a.meta.username.is_empty()
                    && a.meta.phone.is_empty())
            })
            .map(|a| a.meta.initial())
            .or_else(|| {
                s.settings
                    .me
                    .as_ref()
                    .and_then(|m| m.first_name.chars().next())
                    .map(|c| c.to_uppercase().to_string())
            })
            .unwrap_or_else(|| "R".into());
        el().size(30.0, 30.0)
            .radius(15.0)
            .fill(tg_blue())
            .center()
            .child(
                text(initial)
                    .font(TextStyle::new(13.0, 600.0))
                    .color(Color::WHITE),
            )
    };
    row()
        .key("accounts-open-btn")
        .role("button")
        .label("Аккаунты")
        .h(42.0)
        .px(6.0)
        .gap(8.0)
        .radius(12.0)
        .continuous_corners()
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
        .press_scale(0.97)
        .motion(motion::SNAPPY)
        .center_y()
        .on_press(|s: &mut State| s.accounts_open = true)
        .child(avatar)
        .child(
            col()
                .gap(1.0)
                .min_w(0.0)
                .shrink()
                .child(text(name).font(TextStyle::new(13.5, 600.0)).color(t.text))
                .child(
                    row()
                        .gap(5.0)
                        .center_y()
                        .child(el().size(6.0, 6.0).radius(3.0).fill(dot))
                        .child(
                            text(st.label())
                                .font(TextStyle::new(10.5, 500.0))
                                .color(color),
                        ),
                ),
        )
        .child(chevron_down(Color::srgb_u8(0x7C, 0x86, 0x96)))
}

fn chevron_down(color: Color) -> El {
    let s = Shape::new().stroke_svg("M4.0 6.5 L8.0 10.5 L12.0 6.5", 1.6, LineCap::Round, color);
    el().size(14.0, 12.0).shape(s)
}
fn muted_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M2.5 5.8 L5.0 5.8 L8.0 3.2 L8.0 10.8 L5.0 8.2 L2.5 8.2 Z",
            1.3,
            LineCap::Round,
            color,
        )
        .stroke_svg("M10.2 5.2 L13.0 8.8", 1.3, LineCap::Round, color)
        .stroke_svg("M13.0 5.2 L10.2 8.8", 1.3, LineCap::Round, color);
    el().size(14.0, 14.0).shape(s)
}

fn pin_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M9.2 2.4 L13.6 6.8 L11.4 8.2 L9.8 11.4 L8.6 10.2 L5.8 7.4 L4.6 6.2 L7.8 4.6 Z",
            1.25,
            LineCap::Round,
            color,
        )
        .stroke_svg("M6.6 9.4 L2.6 13.4", 1.35, LineCap::Round, color);
    el().size(15.0, 15.0).center().shape(s)
}

fn sorted_story_chats(s: &State) -> Vec<(i64, bool)> {
    let mut story_chats: Vec<(i64, bool)> = s
        .sidebar
        .active_stories
        .values()
        .filter(|st| st.story_count > 0)
        .map(|st| (st.chat_id, st.has_unread))
        .collect();
    story_chats.sort_by_key(|&(cid, unread)| {
        (!unread, !s.sidebar.chats.contains_key(&cid), std::cmp::Reverse(cid))
    });
    story_chats
}

fn stories_compact_stack(s: &State, t: Theme) -> El {
    let story_chats: Vec<(i64, bool)> = sorted_story_chats(s).into_iter().take(3).collect();
    let expanded = s.sidebar.stories_expanded;
    let bg = Color::srgb_u8(0x14, 0x15, 0x19);

    let inner = if story_chats.is_empty() {
        el().size(24.0, 24.0)
            .radius(12.0)
            .border(1.5, t.text_secondary.alpha(0.5))
            .center()
            .child(
                text("+")
                    .font(TextStyle::new(13.0, 600.0))
                    .color(t.text_secondary),
            )
    } else {
        let count = story_chats.len();
        let size = 26.0_f32;
        let step = 15.0_f32;
        let total_w = size + step * (count.saturating_sub(1) as f32);
        let mut stack = el().size(total_w, size);
        // Draw back-to-front so the leftmost (newest/unread) avatar sits on top.
        for (idx, (cid, has_unread)) in story_chats.iter().enumerate().rev() {
            let x = (idx as f32) * step;
            let ring = if *has_unread {
                Color::srgb_u8(0x2E, 0xE8, 0x8A)
            } else {
                t.text_secondary.alpha(0.5)
            };
            let chat = s.sidebar.chats.get(cid);
            let av = if let Some(chat) = chat
                && let Some(p) = &chat.photo_path
                && let Some(dec) = s.media.images.get(p, true)
            {
                el().size(20.0, 20.0)
                    .radius(10.0)
                    .clip_rounded(10.0)
                    .pixels_fit(&dec.pixels, SurfaceFit::ScaleDown)
            } else {
                let ch = chat
                    .and_then(|c| c.title.chars().next())
                    .unwrap_or('•')
                    .to_uppercase()
                    .to_string();
                let av_bg = chat
                    .map(|c| peer_avatar_color(c.id, c.accent_color_id))
                    .unwrap_or_else(|| peer_avatar_color(*cid, -1));
                el().size(20.0, 20.0)
                    .radius(10.0)
                    .fill(av_bg)
                    .center()
                    .child(text(ch).font(TextStyle::new(9.5, 700.0)).color(Color::WHITE))
            };
            stack = stack.child(
                el().absolute(x, 0.0)
                    .size(size, size)
                    .radius(size / 2.0)
                    .fill(bg)
                    .border(2.0, ring)
                    .center()
                    .child(av),
            );
        }
        stack
    };

    el().key("stories-toggle-btn")
        .role("button")
        .label(if expanded { "Скрыть истории" } else { "Показать истории" })
        .h(32.0)
        .px(4.0)
        .radius(16.0)
        .fill(if expanded {
            tg_blue().alpha(0.18)
        } else {
            Color::TRANSPARENT
        })
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
        .press_scale(0.94)
        .motion(motion::SNAPPY)
        .center()
        .on_press(|s: &mut State| {
            s.sidebar.stories_expanded = !s.sidebar.stories_expanded;
        })
        .child(inner)
}

fn stories_strip(s: &State, t: Theme) -> El {
    let me_photo = s.settings.me.as_ref().and_then(|m| m.photo_path.as_ref());
    let me_initial = s
        .settings
        .me
        .as_ref()
        .and_then(|m| m.first_name.chars().next())
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "М".into());
    let me_av = if let Some(p) = me_photo
        && let Some(dec) = s.media.images.get(p, true)
    {
        el().size(48.0, 48.0)
            .radius(24.0)
            .clip_rounded(24.0)
            .pixels_fit(&dec.pixels, SurfaceFit::ScaleDown)
    } else {
        el().size(48.0, 48.0)
            .radius(24.0)
            .fill(Color::srgb_u8(0x2B, 0x31, 0x3D))
            .center()
            .child(text(me_initial).font(TextStyle::new(16.0, 600.0)).color(Color::WHITE))
    };
    let my_story = col()
        .key("my-story-btn")
        .role("button")
        .label("Моя история")
        .w(74.0)
        .gap(4.0)
        .items_center()
        .press_scale(0.95)
        .motion(motion::SNAPPY)
        .on_press(|s: &mut State, tx: &mut rune::Tx| {
            if let Some((premium_needed, msg)) = s.profile.can_post_story_err.clone() {
                s.toast(msg);
                if premium_needed {
                    s.open_premium_showcase();
                }
                return;
            }
            if let (Some(td), Some(me)) = (&s.td, &s.settings.me) {
                let is_prem = s.profile.user_is_premium.contains(&me.id);
                if !is_prem {
                    td.can_post_story(me.id);
                    s.toast(
                        "В данный момент публикация историй доступна только подписчикам Telegram Premium."
                            .into(),
                    );
                    s.open_premium_showcase();
                    return;
                }
            }
            let options = rune::FileDialogOptions {
                title: "Опубликовать историю".into(),
                ..Default::default()
            }
            .filter("Фото", &["jpg", "jpeg", "png", "webp"]);
            tx.open_file(options, |s: &mut State, result, _| match result {
                Ok(Some(path)) => {
                    if let (Some(td), Some(me)) = (&s.td, &s.settings.me) {
                        td.post_story_photo(me.id, &path.to_string_lossy(), "");
                        s.toast("Публикация истории…".into());
                    }
                }
                Ok(None) => {}
                Err(e) => s.toast(format!("Диалог недоступен: {e}")),
            });
        })
        .child(
            el().size(52.0, 52.0)
                .center()
                .child(me_av)
                .child(
                    el().absolute(32.0, 32.0)
                        .size(20.0, 20.0)
                        .radius(10.0)
                        .fill(tg_blue())
                        .border(2.0, Color::srgb_u8(0x14, 0x15, 0x19))
                        .center()
                        .child(
                            text("+")
                                .font(TextStyle::new(13.0, 700.0))
                                .color(Color::WHITE),
                        ),
                ),
        )
        .child(
            text("Моя история")
                .font(TextStyle::new(10.5, 500.0))
                .color(t.text)
                .truncate(),
        );

    let mut strip = row()
        .key("stories-strip")
        .w_full()
        .px(10.0)
        .pb(10.0)
        .gap(6.0)
        .transition(Transition::offset(0.0, -10.0).combined(Transition::opacity()))
        .motion(motion::SNAPPY)
        .child(my_story);

    for (cid, has_unread) in sorted_story_chats(s).into_iter().take(12) {
        let chat = s.sidebar.chats.get(&cid);
        let title = chat.map_or("Канал", |c| c.title.as_str());
        let av = if let Some(chat) = chat
            && let Some(p) = &chat.photo_path
            && let Some(dec) = s.media.images.get(p, true)
        {
            el().size(44.0, 44.0)
                .radius(22.0)
                .clip_rounded(22.0)
                .pixels_fit(&dec.pixels, SurfaceFit::ScaleDown)
        } else {
            let ch = title
                .chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .to_string();
            let av_bg = chat
                .map(|c| peer_avatar_color(c.id, c.accent_color_id))
                .unwrap_or_else(|| peer_avatar_color(cid, -1));
            el().size(44.0, 44.0)
                .radius(22.0)
                .fill(av_bg)
                .center()
                .child(text(ch).font(TextStyle::new(15.0, 600.0)).color(Color::WHITE))
        };
        let ring = if has_unread {
            Color::srgb_u8(0x2E, 0xE8, 0x8A)
        } else {
            t.text_secondary.alpha(0.45)
        };
        strip = strip.child(
            col()
                .key(format!("story-chip-{cid}"))
                .role("button")
                .label(format!("История {title}"))
                .w(64.0)
                .gap(4.0)
                .items_center()
                .press_scale(0.95)
                .motion(motion::SNAPPY)
                .on_press(move |s: &mut State| s.open_story_viewer(cid))
                .child(
                    el().size(52.0, 52.0)
                        .radius(26.0)
                        .border(2.0, ring)
                        .center()
                        .child(av),
                )
                .child(
                    text(title.to_string())
                        .font(TextStyle::new(10.5, 500.0))
                        .color(t.text)
                        .truncate(),
                ),
        );
    }
    strip
}

fn folder_tab(active: ChatFilter, kind: ChatFilter, label: &str, unread: i32, t: Theme) -> El {
    let selected = active == kind;
    let key = match kind {
        ChatFilter::All => "folder-all".to_string(),
        ChatFilter::Folder(id) => format!("folder-{id}"),
    };
    let mut inner = row().gap(6.0).center_y().child(
        text(label.to_string())
            .font(TextStyle::new(12.5, if selected { 600.0 } else { 500.0 }))
            .color(if selected { tg_blue() } else { t.text_secondary })
            .truncate(),
    );
    if unread > 0 {
        inner = inner.child(
            el().px(6.0)
                .h(17.0)
                .min_w(17.0)
                .radius(8.5)
                .fill(if selected {
                    tg_blue()
                } else {
                    Color::srgba_u8(0x52, 0x57, 0x62, 0xFF)
                })
                .center()
                .child(
                    text(unread.to_string())
                        .font(TextStyle::new(10.0, 700.0))
                        .color(Color::WHITE),
                ),
        );
    }
    el().key(key)
        .role("button")
        .label(label.to_string())
        .grow(1.0)
        .shrink()
        .h(30.0)
        .px(10.0)
        .radius(13.0)
        .fill(if selected {
            tg_blue().alpha(0.18)
        } else {
            Color::TRANSPARENT
        })
        .hover(if selected {
            tg_blue().alpha(0.24)
        } else {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06)
        })
        .motion(motion::INSTANT)
        .center()
        .on_press(move |s: &mut State| {
            s.sidebar.chat_filter = kind;
            if let ChatFilter::Folder(fid) = kind
                && let Some(td) = &s.td
            {
                td.load_folder_chats(fid, 40);
            }
            s.rebuild_chat_order();
            s.ensure_visible_avatars();
        })
        .child(inner)
}

#[allow(dead_code)]
fn folder_pill(active: ChatFilter, kind: ChatFilter, label: &str, t: Theme) -> El {
    let selected = active == kind;
    let key = match kind {
        ChatFilter::All => "folder-all".to_string(),
        ChatFilter::Folder(id) => format!("folder-{id}"),
    };
    el().key(key)
        .role("button")
        .label(label.to_string())
        .h(26.0)
        .px(10.0)
        .radius(13.0)
        .fill(if selected { tg_blue() } else { t.card })
        .hover(if selected { tg_blue() } else { t.control_off })
        .press_scale(0.94)
        .motion(motion::SNAPPY)
        .center()
        .child(
            text(label.to_string())
                .font(type_::LABEL)
                .color(if selected {
                    Color::WHITE
                } else {
                    t.text_secondary
                }),
        )
        .on_press(move |s: &mut State| s.set_chat_filter(kind))
}

/// Telegram uses the first emoji in a topic title as its icon when no custom emoji is set.
fn topic_fallback_emoji(name: &str) -> &'static str {
    for ch in name.chars() {
        let cp = ch as u32;
        if (0x2600..=0x27BF).contains(&cp)
            || (0x1F000..=0x1FAFF).contains(&cp)
            || (0x1F1E6..=0x1F1FF).contains(&cp)
        {
            // Static glyph table for the common leading emoji; avoids per-row String alloc.
            return match cp {
                0x1F525 => "🔥",
                0x1F4A1 => "💡",
                0x1F680 => "🚀",
                0x1F389 => "🎉",
                0x1F4CD => "📍",
                0x1F4E2 => "📢",
                0x1F4AC => "💬",
                0x1F3A8 => "🎨",
                0x1F600..=0x1F64F => "😀",
                0x2764 => "❤️",
                0x2B50 => "⭐",
                0x2705 => "✅",
                0x1F44D => "👍",
                _ => "💬",
            };
        }
    }
    "💬"
}

fn lock_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg("M4.0 7.5 L4.0 5.2 A3.0 3.0 0 0 1 10.0 5.2 L10.0 7.5", 1.25, LineCap::Round, color)
        .stroke_svg("M2.8 7.5 L11.2 7.5 L11.2 12.8 L2.8 12.8 Z", 1.25, LineCap::Round, color);
    el().size(13.0, 14.0).shape(s)
}

/// Custom emoji pixels (animated `.tgs` raster or static decoded image) for `custom_emoji_id`.
fn custom_emoji_pixels(
    s: &State,
    custom_emoji_id: i64,
) -> Option<&rune::Pixels> {
    let p = s.media.custom_emoji_paths.get(&custom_emoji_id)?;
    s.media
        .emoji_anims
        .pixels(p)
        .or_else(|| s.media.images.get(p, false).map(|d| &d.pixels))
}

/// Single-line topic preview with blue sender name and inline custom emoji images.
fn forum_topic_preview(s: &State, t: Theme, topic: &crate::tdlib::ForumTopicItem) -> El {
    let sender = if topic.last_message_outgoing {
        "Вы".to_string()
    } else {
        topic
            .last_message_sender_id
            .and_then(|uid| s.profile.user_names.get(&uid))
            .cloned()
            .unwrap_or_default()
    };
    let prefix = if sender.is_empty() {
        String::new()
    } else {
        format!("{sender}: ")
    };
    let raw = topic.last_message.as_str();
    let display = format!("{prefix}{raw}");
    let mut spans = Vec::new();
    if !prefix.is_empty() {
        spans.push(rune::Span::new(0, prefix.len()).color(tg_blue()));
    }
    let mut el = rune::rich(display.clone(), spans)
        .font(TextStyle::new(12.0, 400.0))
        .color(t.text_secondary)
        .truncate();
    for ent in &topic.last_message_entities {
        if let crate::tdlib::EntityKind::CustomEmoji(ce_id) = ent.kind
            && let Some(px) = custom_emoji_pixels(s, ce_id)
        {
            let start = prefix.len() + crate::markdown::utf16_to_utf8_offset(raw, ent.offset);
            let end = prefix.len() + crate::markdown::utf16_to_utf8_offset(raw, ent.offset + ent.length);
            if end > start && end <= display.len() {
                el = el.inline_image(
                    start..end,
                    rune::InlineImage::new(px.clone(), 15.0, 12.0, 2.5),
                );
            }
        }
    }
    el
}

fn forum_topic_row(s: &State, t: Theme, chat_id: i64, topic: &crate::tdlib::ForumTopicItem) -> El {
    let selected = s.forum.active_topic == Some(topic.id);
    let icon = if topic.icon_emoji_id != 0
        && let Some(px) = custom_emoji_pixels(s, topic.icon_emoji_id)
    {
        el().size(23.0, 23.0).pixels_fit(px, SurfaceFit::ScaleDown)
    } else {
        let emoji = if topic.is_general {
            "💬"
        } else {
            topic_fallback_emoji(&topic.name)
        };
        if emoji == "💬" {
            el().size(20.0, 20.0).shape(
                Shape::new()
                    .stroke_svg("M3.0 4.5 L18.0 4.5 L18.0 14.5 L9.5 14.5 L5.0 18.0 L5.0 14.5 L3.0 14.5 Z", 1.6, LineCap::Round, t.text_secondary)
                    .stroke_svg("M6.5 8.0 L14.5 8.0", 1.4, LineCap::Round, t.text_secondary)
                    .stroke_svg("M6.5 11.0 L12.0 11.0", 1.4, LineCap::Round, t.text_secondary),
            )
        } else {
            text(emoji)
                .font(TextStyle::new(18.0, 400.0))
                .color(t.text_secondary)
        }
    };
    let avatar = el().size(28.0, 28.0).center().child(icon);
    let time_label = format::format_chat_time(topic.last_message_date);
    let mut title_row = row().w_full().center_y().gap(4.0);
    title_row = title_row.child(
        text(topic.name.clone())
            .font(TextStyle::new(13.5, 600.0))
            .color(t.text)
            .truncate(),
    );
    if topic.is_closed {
        title_row = title_row.child(lock_icon(t.text_secondary.alpha(0.8)));
    }
    if topic.is_muted {
        title_row = title_row.child(muted_icon(t.text_secondary.alpha(0.7)));
    }
    title_row = title_row.child(el().grow(1.0));
    if s.prefs.show_chat_time && !time_label.is_empty() {
        title_row = title_row.child(
            text(time_label)
                .font(TextStyle::new(10.5, 400.0))
                .color(t.text_secondary),
        );
    }
    let mut preview_row = row().w_full().center_y().gap(5.0);
    if topic.last_message_outgoing {
        preview_row = preview_row.child(tg_checkmarks(true, tg_blue().alpha(0.85)));
    }
    preview_row = preview_row.child(
        el().grow(1.0).shrink().min_w(0.0).child(forum_topic_preview(s, t, topic)),
    );
    if topic.is_pinned {
        preview_row = preview_row.child(pin_icon(t.text_secondary.alpha(0.8)));
    }
    if topic.unread_mention_count > 0 {
        preview_row = preview_row.child(
            el().size(18.0, 18.0)
                .radius(9.0)
                .fill(Color::srgb_u8(0xE5, 0x4D, 0x42))
                .center()
                .child(text("@").font(TextStyle::new(10.0, 700.0)).color(Color::WHITE)),
        );
    }
    if topic.unread_count > 0 {
        preview_row = preview_row.child(
            el().px(6.0)
                .h(18.0)
                .radius(9.0)
                .fill(if topic.is_muted {
                    Color::srgb_u8(0x52, 0x57, 0x62)
                } else {
                    tg_blue()
                })
                .transition(Transition::scale(0.6).combined(Transition::opacity()))
                .motion(motion::SNAPPY)
                .center()
                .child(
                    text(if topic.unread_count > 999 {
                        "999+".into()
                    } else {
                        topic.unread_count.to_string()
                    })
                    .font(TextStyle::new(10.5, 600.0))
                    .color(Color::WHITE),
                ),
        );
    }
    let name = topic.name.clone();
    let topic_id = topic.id;
    row()
        .key(format!("forum-topic-{chat_id}-{topic_id}"))
        .role("button")
        .label(topic.name.clone())
        .w_full()
        .h(58.0)
        .gap(8.0)
        .px(8.0)
        .radius(12.0)
        .fill(if selected {
            tg_blue().alpha(0.22)
        } else {
            Color::TRANSPARENT
        })
        .hover(if selected {
            tg_blue().alpha(0.28)
        } else {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08)
        })
        .press_scale(0.985)
        .motion(motion::SNAPPY)
        .on_press(move |s: &mut State| s.open_forum_topic(chat_id, topic_id, &name))
        .child(avatar)
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .gap(2.0)
                .child(title_row)
                .child(preview_row),
        )
}

pub fn forum_topics_panel(s: &State, t: Theme, chat_id: i64) -> El {
    let chat = s.sidebar.chats.get(&chat_id);
    let title = chat.map(|c| c.title.clone()).unwrap_or_else(|| "Форум".into());
    let members = s
        .profile
        .group_full_profiles
        .get(&chat_id)
        .map(|g| g.member_count)
        .unwrap_or(0);
    let subtitle = if members > 0 {
        format!("{members} участников")
    } else {
        "Форум".into()
    };
    let back_btn = el()
        .key("forum-back-btn")
        .role("button")
        .label("Закрыть форум")
        .size(32.0, 32.0)
        .radius(16.0)
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
        .press_scale(0.92)
        .motion(motion::SNAPPY)
        .center()
        .child(
            el().size(14.0, 14.0).shape(
                Shape::new().stroke_svg("M10.0 3.0 L4.5 8.0 L10.0 13.0", 1.8, LineCap::Round, t.text),
            ),
        )
        .on_press(|s: &mut State| {
            s.close_forum_topic();
            s.chat.selected_chat = None;
        });
    let new_btn = el()
        .key("forum-new-topic-btn")
        .role("button")
        .label("Создать тему")
        .size(32.0, 32.0)
        .radius(16.0)
        .hover(tg_blue().alpha(0.18))
        .press_scale(0.92)
        .motion(motion::SNAPPY)
        .center()
        .child(
            el().size(15.0, 15.0).shape(
                Shape::new()
                    .stroke_svg("M7.5 2.5 L7.5 12.5", 1.8, LineCap::Round, tg_blue())
                    .stroke_svg("M2.5 7.5 L12.5 7.5", 1.8, LineCap::Round, tg_blue()),
            ),
        )
        .on_press(|s: &mut State| {
            s.forum.new_topic_open = true;
            s.forum.new_topic_name = TextEdit::new("");
            s.forum.status.clear();
        });
    let chat_avatar = if let Some(p) = chat.and_then(|c| c.photo_path.as_ref())
        && let Some(decoded) = s.media.images.get(p, true)
    {
        el().size(34.0, 34.0)
            .radius(17.0)
            .clip_rounded(17.0)
            .pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown)
    } else {
        let initial = title.chars().next().unwrap_or('Ф').to_uppercase().to_string();
        el().size(34.0, 34.0)
            .radius(17.0)
            .fill(tg_blue().alpha(0.85))
            .center()
            .child(text(initial).font(TextStyle::new(14.0, 600.0)).color(Color::WHITE))
    };
    let mut root = col()
        .key("forum-sidebar")
        .w(300.0)
        .h_full()
        .min_h(0.0)
        .fill(Color::srgb_u8(0x14, 0x15, 0x19))
        .child(
            row()
                .w_full()
                .h(60.0)
                .px(10.0)
                .gap(9.0)
                .center_y()
                .child(back_btn)
                .child(chat_avatar)
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .min_w(0.0)
                        .gap(2.0)
                        .child(text(title).font(TextStyle::new(14.0, 700.0)).color(t.text).truncate())
                        .child(
                            text(subtitle)
                                .font(TextStyle::new(11.0, 400.0))
                                .color(t.text_secondary)
                                .truncate(),
                        ),
                )
                .child(new_btn),
        )
        .child(
            el().w_full().px(10.0).pb(8.0).child(
                text_input(&s.forum.search, type_::BODY)
                    .selection_style(crate::state::selection_style())
                    .key("forum-search-input")
                    .label("Поиск по темам")
                    .placeholder("Поиск тем…", t.text_secondary)
                    .color(t.text)
                    .w_full()
                    .h(34.0)
                    .px(12.0)
                    .py(7.0)
                    .radius(17.0)
                    .fill(t.card)
                    .on_edit(|s: &mut State| &mut s.forum.search),
            ),
        );
    if s.forum.new_topic_open {
        root = root.child(
            row()
                .w_full()
                .px(10.0)
                .pb(8.0)
                .gap(6.0)
                .center_y()
                .child(
                    el().grow(1.0).shrink().min_w(0.0).child(
                        text_input(&s.forum.new_topic_name, type_::BODY)
                            .selection_style(crate::state::selection_style())
                            .key("forum-new-topic-input")
                            .label("Название темы")
                            .placeholder("Название темы…", t.text_secondary)
                            .color(t.text)
                            .w_full()
                            .h(34.0)
                            .px(12.0)
                            .py(7.0)
                            .radius(17.0)
                            .fill(t.card)
                            .on_edit(|s: &mut State| &mut s.forum.new_topic_name)
                            .on_submit(|s: &mut State, _| s.create_forum_topic_submit()),
                    ),
                )
                .child(
                    el().key("forum-new-topic-submit")
                        .role("button")
                        .label("Создать тему")
                        .h(34.0)
                        .px(12.0)
                        .radius(17.0)
                        .fill(tg_blue())
                        .center()
                        .on_press(|s: &mut State| s.create_forum_topic_submit())
                        .child(text("OK").font(TextStyle::new(12.0, 600.0)).color(Color::WHITE)),
                )
                .child(
                    el().key("forum-new-topic-cancel")
                        .role("button")
                        .label("Отмена")
                        .size(34.0, 34.0)
                        .radius(17.0)
                        .hover(t.card)
                        .center()
                        .on_press(|s: &mut State| {
                            s.forum.new_topic_open = false;
                            s.forum.new_topic_name = TextEdit::new("");
                            s.forum.status.clear();
                        })
                        .child(text("✕").font(type_::LABEL).color(t.text_secondary)),
                ),
        );
    }
    if !s.forum.status.is_empty() {
        root = root.child(
            el().w_full().px(14.0).pb(6.0).child(
                text(s.forum.status.clone())
                    .font(TextStyle::new(11.5, 500.0))
                    .color(t.text_secondary),
            ),
        );
    }
    let query = s.forum.search.text.trim().to_lowercase();
    let topics = s.forum.topics.get(&chat_id);
    let filtered: Vec<&crate::tdlib::ForumTopicItem> = topics
        .map(|list| {
            list.iter()
                .filter(|t| query.is_empty() || t.name.to_lowercase().contains(&query))
                .collect()
        })
        .unwrap_or_default();
    let body = if topics.is_none() || (topics.is_some_and(|l| l.is_empty()) && s.forum.loading.contains(&chat_id)) {
        col().w_full().center().py(24.0).child(
            text("Загрузка тем…")
                .font(type_::LABEL)
                .color(t.text_secondary),
        )
    } else if filtered.is_empty() {
        col().w_full().center().py(24.0).child(
            text(if query.is_empty() {
                "Тем пока нет"
            } else {
                "Темы не найдены"
            })
            .font(type_::LABEL)
            .color(t.text_secondary),
        )
    } else {
        let mut list = col().key("forum-topic-list").w_full().gap(1.0).px(6.0).pb(10.0);
        let mut divider_done = query.is_empty();
        for topic in filtered {
            if !divider_done && topic.unread_count > 0 {
                list = list.child(
                    el().key("forum-unread-divider")
                        .w_full()
                        .h(1.5)
                        .mx(10.0)
                        .my(5.0)
                        .fill(tg_blue().alpha(0.8)),
                );
                divider_done = true;
            }
            list = list.child(forum_topic_row(s, t, chat_id, topic));
        }
        if s.forum.next.contains_key(&chat_id) && query.is_empty() {
            list = list.child(
                el().key("forum-topics-more")
                    .role("button")
                    .label("Показать ещё темы")
                    .w_full()
                    .h(34.0)
                    .radius(10.0)
                    .hover(t.card)
                    .center()
                    .on_press(move |s: &mut State| s.load_more_forum_topics(chat_id))
                    .child(
                        text("Показать ещё")
                            .font(type_::LABEL)
                            .color(tg_blue()),
                    ),
            );
        }
        list
    };
    root.child(
        col().w_full()
            .grow(1.0)
            .shrink()
            .min_h(0.0)
            .scroll(ScrollSpec { stick_bottom: false })
            .child(body),
    )
}
