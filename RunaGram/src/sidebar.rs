use crate::bubble::tg_checkmarks;
use crate::format;
use crate::state::{ChatFilter, SettingsTab, State, tg_blue};
use crate::tdlib::ConnectionStatus;
use rune::tok::{self, Theme, motion, radius, type_};
use rune::{
    Color, El, GrowthSpec, LineCap, ScrollSpec, Shape, SurfaceFit, TextStyle, Transition, col, el,
    row, text, text_input,
};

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
            .gap(2.0)
            .px(8.0)
            .pb(8.0)
            .growth(GrowthSpec::default())
            .virtual_rows(
                s.sidebar.chat_order.len(),
                60.0,
                |s: &State, i| format!("chat-{}", s.sidebar.chat_order[i]).into(),
                |s: &State, i| chat_row_view(s, s.sidebar.chat_order[i]),
            )
    };

    let mut scroll_body = col().w_full().child(chat_list);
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
        .w(300.0)
        .h_full()
        .min_h(0.0)
        .fill(Color::srgb_u8(0x14, 0x15, 0x19))
        .child(
            row()
                .w_full()
                .h(54.0)
                .px(14.0)
                .center_y()
                .justify_between()
                .child(account_header_btn(s, t))
                .child(
                    el().key("sidebar-menu-btn")
                        .role("button")
                        .label("Меню")
                        .size(34.0, 34.0)
                        .radius(17.0)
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
        )
        .child(
            el().w_full().px(10.0).pb(8.0).child(
                text_input(&s.sidebar.search, type_::BODY)
                    .key("search-input")
                    .label("Поиск чатов")
                    .placeholder("Поиск чатов…", t.text_secondary)
                    .color(t.text)
                    .w_full()
                    .h(34.0)
                    .px(12.0)
                    .py(7.0)
                    .radius(17.0)
                    .fill(t.card)
                    .on_edit(|s: &mut State| &mut s.sidebar.search),
            ),
        );
    if s.prefs.show_folders && !s.sidebar.folders.is_empty() {
        let mut pills = row()
            .key("chat-filters")
            .w_full()
            .px(10.0)
            .pb(8.0)
            .gap(4.0)
            .child(folder_pill(s.sidebar.chat_filter, ChatFilter::All, "Все", t));
        for f in &s.sidebar.folders {
            pills = pills.child(folder_pill(
                s.sidebar.chat_filter,
                ChatFilter::Folder(f.id),
                &f.title,
                t,
            ));
        }
        root = root.child(pills);
    }
    root.child(
        col().w_full()
            .grow(1.0)
            .shrink()
            .min_h(0.0)
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .child(scroll_body),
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
    let Some(chat) = s.sidebar.chats.get(&id) else {
        return el().h(if s.prefs.compact_chats { 46.0 } else { 58.0 });
    };
    let selected = s.chat.selected_chat == Some(id);
    let initial = chat
        .title
        .chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string();
    let is_online = chat
        .user_id
        .and_then(|uid| s.profile.user_statuses.get(&uid))
        .is_some_and(|st| st == "онлайн" || st == "в сети")
        || s.chat.chat_actions.contains_key(&chat.id);
    let avatar_base = if let Some(path) = &chat.photo_path
        && let Some(decoded) = s.media.images.get(path, true)
    {
        let s = if s.prefs.compact_chats { 32.0 } else { 40.0 };
        el().size(s, s)
            .radius(s / 2.0)
            .clip_rounded(s / 2.0)
            .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
    } else {
        let s = if s.prefs.compact_chats { 32.0 } else { 40.0 };
        el().size(s, s)
            .radius(s / 2.0)
            .fill(if selected { tg_blue() } else { t.control_off })
            .center()
            .child(text(initial).font(type_::LABEL).color(Color::WHITE))
    };
    let av_size = if s.prefs.compact_chats { 32.0 } else { 40.0 };
    let avatar = with_online_dot(avatar_base, av_size, is_online && s.prefs.online_dot, Color::srgb_u8(0x14, 0x15, 0x19));
    let is_pinned = match s.sidebar.chat_filter {
        ChatFilter::All => chat.is_pinned,
        ChatFilter::Folder(fid) => chat
            .folder_positions
            .get(&fid)
            .is_some_and(|&(_, p)| p),
    };
    let is_muted = chat.notif.muted();
    let time_label = format::format_chat_time(chat.last_message_date);
    let time_color = if chat.unread_count > 0 && !is_muted {
        tg_blue()
    } else {
        t.text_secondary
    };
    let typing = s.chat.chat_actions.get(&chat.id).cloned();
    let mut title_inner = row().grow(1.0).shrink().min_w(0.0).center_y().gap(5.0).child(
        text(chat.title.clone())
            .font(type_::LABEL)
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
        title_row = title_row.child(text(time_label).font(type_::LABEL).color(time_color));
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
                .pixels_fit(&dec.pixels, SurfaceFit::Fit),
        );
    }
    if let Some(action) = &typing {
        let label = action.trim_end_matches(|c: char| c == '…' || c == '.');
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
    } else {
        preview_row = preview_row.child(
            el().grow(1.0).shrink().min_w(0.0).child(
                text(preview_text)
                    .font(type_::BODY)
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
                .transition(Transition::scale(0.6).combined(Transition::opacity()))
                .motion(motion::SNAPPY)
                .center()
                .child(
                    text(chat.unread_count.to_string())
                        .font(type_::LABEL)
                        .color(Color::WHITE),
                ),
        );
    }
    let meta = col()
        .grow(1.0)
        .shrink()
        .gap(2.0)
        .child(title_row)
        .child(preview_row);
    row()
        .w_full()
        .h(if s.prefs.compact_chats { 46.0 } else { 58.0 })
        .px(10.0)
        .gap(10.0)
        .center_y()
        .radius(radius::SM)
        .fill(if selected {
            tg_blue().alpha(0.22)
        } else {
            Color::TRANSPARENT
        })
        .hover(if selected {
            tg_blue().alpha(0.28)
        } else {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A)
        })
        .press_scale(0.98)
        .motion(motion::SNAPPY)
        .on_press(move |s: &mut State| s.select_chat(id))
        .child(avatar)
        .child(meta)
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
            .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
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
