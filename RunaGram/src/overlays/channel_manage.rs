use super::*;
use rune::{ScrollSpec, TextEdit, text_input};

#[inline]
fn star_gold() -> Color {
    Color::srgb_u8(0xFF, 0xC8, 0x3D)
}

fn fmt_spaced(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

fn fmt_usd(usd: f64) -> String {
    format!("~{:.2} $", usd).replace('.', ",")
}

fn row_icon(kind: u8, color: Color) -> El {
    let path: &str = match kind {
        0 => "M9 2.5 A6.5 6.5 0 1 0 9 15.5 A6.5 6.5 0 1 0 9 2.5 M9 6 L9 9 L11.5 10.5",
        1 => "M3 4.5 L15 4.5 L15 12 L8.5 12 L5 15 L5 12 L3 12 Z",
        2 => "M9 2.8 A6.2 6.2 0 1 0 9 15.2 A6.2 6.2 0 1 0 9 2.8 M9 2.8 L9 9 L14 9",
        3 => "M4 5 L14 5 M9 5 L9 14 M6 8 L12 8",
        4 => "M3.5 5 L14.5 5 L14.5 13 L3.5 13 Z M3.5 6.5 L9 10 L14.5 6.5",
        5 => "M9 14 C9 14 14 10.2 14 6.8 A5 5 0 1 0 4 6.8 C4 10.2 9 14 9 14 Z",
        6 => "M9 3 C6.8 3 5 4.6 5 6.6 C5 8.8 7 11 9 13.5 C11 11 13 8.8 13 6.6 C13 4.6 11.2 3 9 3 Z",
        7 => "M9 3.5 A2.8 2.8 0 1 0 9 9.1 A2.8 2.8 0 1 0 9 3.5 M3.8 15.5 C4.2 12.4 6.2 10.8 9 10.8 C11.8 10.8 13.8 12.4 14.2 15.5",
        8 => "M4.5 3.5 L13.5 3.5 L13.5 14.5 L4.5 14.5 Z M7 7 L11 7 M7 10 L11 10",
        9 => "M3 14 L3 10 M7 14 L7 6 M11 14 L11 8 M15 14 L15 4",
        10 => "M3.5 4 L14.5 4 L14.5 11 L3.5 11 Z M6.5 14 L11.5 14 M9 11 L9 14",
        11 => "M3.5 6 L3.5 13 L6.5 13 L10 15.5 L10 3.5 L6.5 6 Z M12 6.5 C13.5 8 13.5 10.5 12 12",
        12 => "M9 2.5 L11.5 7 L16.5 7.7 L12.8 11.2 L13.7 16 L9 13.5 L4.3 16 L5.2 11.2 L1.5 7.7 L6.5 7 Z",
        _ => "M9 3 A6 6 0 1 0 9 15 A6 6 0 1 0 9 3",
    };
    el().size(20.0, 20.0).center().child(
        el().size(17.0, 17.0).shape(Shape::new().stroke_svg(path, 1.35, LineCap::Round, color)),
    )
}

fn edit_row(
    key: String,
    icon: u8,
    label: &'static str,
    right: String,
    right_accent: bool,
    t: Theme,
    on_press: Box<dyn Fn(&mut State)>,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(label)
        .w_full()
        .h(46.0)
        .px(16.0)
        .gap(12.0)
        .radius(10.0)
        .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
        .press_scale(0.995)
        .motion(motion::SNAPPY)
        .center_y()
        .on_press(move |s: &mut State| on_press(s))
        .child(row_icon(icon, t.text_secondary))
        .child(
            text(label)
                .font(TextStyle::new(14.0, 500.0))
                .color(t.text)
                .grow(1.0),
        )
        .child(
            text(right)
                .font(TextStyle::new(13.0, 400.0))
                .color(if right_accent { tg_blue() } else { t.text_secondary })
                .truncate(),
        )
        .child(text("›").font(TextStyle::new(17.0, 400.0)).color(t.text_secondary))
}

fn edit_input(edit: &TextEdit, key: &str, label: &str, ph: &str, t: Theme) -> El {
    text_input(edit, type_::BODY)
        .selection_style(crate::state::selection_style())
        .key(key)
        .label(label)
        .placeholder(ph, t.text_secondary)
        .color(t.text)
        .w_full()
        .h(42.0)
        .px(12.0)
        .radius(10.0)
        .fill(Color::srgb_u8(0x13, 0x15, 0x1A))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
}

/// Full-screen channel editor ("Изменить") backed by TDLib methods.
pub fn channel_edit_modal(s: &State, t: Theme) -> El {
    if !s.profile.channel_edit_open {
        return el().size(0.0, 0.0);
    }
    let Some(chat_id) = s.chat.selected_chat else {
        return el().size(0.0, 0.0);
    };
    let chat = s.sidebar.chats.get(&chat_id);
    let gm = s.profile.group_meta.get(&chat_id);
    let gi = s.profile.group_full_profiles.get(&chat_id);
    let title = chat.map(|c| c.title.clone()).unwrap_or_default();
    let username = gm.map(|m| m.username.clone()).unwrap_or_default();
    let linked = gi.and_then(|g| g.linked_chat_id);
    let member_count = gi.map(|g| g.member_count).unwrap_or(0);
    let admin_count = gi.map(|g| g.admin_count).unwrap_or(0);
    let banned_count = gi.map(|g| g.banned_count).unwrap_or(0);
    let reactions_mode = chat.map(|c| c.reactions_mode).unwrap_or(0);
    let accent_id = chat.map(|c| c.accent_color_id).unwrap_or(0);

    // Header: back + title + Done
    let header = row()
        .w_full()
        .px(24.0)
        .py(10.0)
        .gap(8.0)
        .center_y()
        .child(
            el().key("channel-edit-back")
                .role("button")
                .label("Назад")
                .size(34.0, 34.0)
                .radius(17.0)
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                .center()
                .on_press(|s: &mut State| {
                    s.profile.channel_edit_open = false;
                })
                .child(text("‹").font(TextStyle::new(24.0, 500.0)).color(t.text)),
        )
        .child(
            text("Изменить")
                .font(TextStyle::new(18.0, 700.0))
                .color(t.text)
                .grow(1.0),
        )
        .child(
            el().key("channel-edit-done")
                .role("button")
                .label("Сохранить изменения")
                .h(34.0)
                .px(18.0)
                .radius(10.0)
                .fill(tg_blue())
                .press_scale(0.97)
                .motion(motion::SNAPPY)
                .center()
                .on_press(move |s: &mut State| {
                    s.save_group_info(chat_id);
                    s.profile.channel_edit_open = false;
                })
                .child(
                    text("Готово")
                        .font(TextStyle::new(13.0, 600.0))
                        .color(Color::WHITE),
                ),
        );

    let mut body = col().w_full().max_w(760.0).gap(6.0).pb(40.0).pt(10.0);

    // Avatar + title field
    let avatar = if let Some(path) = chat.and_then(|c| c.photo_path.as_ref())
        && let Some(decoded) = s.media.images.get(path, true)
    {
        el().size(64.0, 64.0)
            .radius(32.0)
            .clip_rounded(32.0)
            .pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown)
    } else {
        let initial = title.chars().next().unwrap_or('?').to_uppercase().to_string();
        el().size(64.0, 64.0)
            .radius(32.0)
            .fill(crate::sidebar::peer_avatar_color(chat_id, accent_id))
            .center()
            .child(text(initial).font(TextStyle::new(22.0, 700.0)).color(Color::WHITE))
    };
    let top_card = col()
        .w_full()
        .padding(12.0)
        .gap(8.0)
        .radius(14.0)
        .continuous_corners()
        .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
        .child(
            row()
                .w_full()
                .gap(12.0)
                .center_y()
                .child(avatar)
                .child(
                    col().grow(1.0).shrink().min_w(0.0).child(
                        edit_input(
                            &s.profile.group_title_input,
                            "channel-edit-title",
                            "Название канала",
                            "Название",
                            t,
                        )
                        .h(46.0)
                        .on_edit(|s: &mut State| {
                            s.profile.group_title_dirty = true;
                            &mut s.profile.group_title_input
                        }),
                    ),
                ),
        )
        .child(
            row()
                .key("channel-edit-photo")
                .role("button")
                .label("Выбрать фотографию")
                .w_full()
                .h(42.0)
                .px(8.0)
                .gap(10.0)
                .radius(9.0)
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                .press_scale(0.995)
                .motion(motion::SNAPPY)
                .center_y()
                .on_press(move |_s: &mut State, tx: &mut rune::Tx| {
                    let options = rune::FileDialogOptions {
                        title: "Фото канала".into(),
                        filters: vec![(
                            "Изображения".into(),
                            vec!["png".into(), "jpg".into(), "jpeg".into(), "webp".into()],
                        )],
                        ..Default::default()
                    };
                    tx.open_files(
                        options,
                        move |s: &mut State, result, _tx: &mut rune::Tx| {
                            if let Ok(Some(paths)) = result
                                && let Some(p) = paths.first()
                            {
                                s.set_chat_photo_from_path(chat_id, p);
                            }
                        },
                    );
                })
                .child(row_icon(2, t.text_secondary))
                .child(
                    text("Выбрать фотографию")
                        .font(TextStyle::new(14.0, 500.0))
                        .color(t.text)
                        .grow(1.0),
                )
                .child(
                    text(if chat.and_then(|c| c.photo_path.as_ref()).is_some() {
                        "Заменить"
                    } else {
                        "Выбрать"
                    })
                    .font(TextStyle::new(12.5, 400.0))
                    .color(tg_blue()),
                ),
        )
        .child(
            edit_input(
                &s.profile.group_desc_input,
                "channel-edit-desc",
                "Описание канала",
                "Описание (необязательно)",
                t,
            )
            .h(44.0)
            .on_edit(|s: &mut State| {
                s.profile.group_desc_dirty = true;
                &mut s.profile.group_desc_input
            }),
        );
    body = body.child(top_card);

    // Channel type + username edit
    body = body.child(edit_row(
        format!("channel-edit-type-{chat_id}"),
        0,
        "Тип канала",
        if username.is_empty() {
            "Приватный".into()
        } else {
            "Публичный".into()
        },
        false,
        t,
        Box::new(|s: &mut State| {
            s.profile.channel_username_edit_open = !s.profile.channel_username_edit_open;
        }),
    ));
    if s.profile.channel_username_edit_open {
        let mut card = col()
            .w_full()
            .gap(8.0)
            .px(16.0)
            .py(12.0)
            .radius(10.0)
            .fill(Color::srgb_u8(0x16, 0x18, 0x1E))
            .child(
                text("Публичное имя @username (пусто — сделать канал приватным)")
                    .font(TextStyle::new(11.5, 400.0))
                    .color(t.text_secondary),
            )
            .child(
                row()
                    .w_full()
                    .gap(6.0)
                    .center_y()
                    .child(
                        el().grow(1.0).shrink().min_w(0.0).child(
                            edit_input(
                                &s.profile.group_username_input,
                                "channel-edit-username",
                                "Публичное имя канала",
                                "username",
                                t,
                            )
                            .on_edit(|s: &mut State| &mut s.profile.group_username_input),
                        ),
                    )
                    .child(
                        el().key("channel-edit-username-save")
                            .role("button")
                            .label("Сохранить имя пользователя")
                            .h(42.0)
                            .px(14.0)
                            .radius(10.0)
                            .fill(tg_blue())
                            .center()
                            .on_press(move |s: &mut State| s.save_group_username(chat_id))
                            .child(
                                text("Сохранить")
                                    .font(TextStyle::new(12.5, 600.0))
                                    .color(Color::WHITE),
                            ),
                    ),
            );
        if !s.profile.group_username_status.is_empty() {
            card = card.child(
                text(s.profile.group_username_status.clone())
                    .font(TextStyle::new(12.0, 500.0))
                    .color(t.text_secondary),
            );
        }
        body = body.child(card);
    }

    // Discussion group
    let linked_name = linked
        .and_then(|lid| s.sidebar.chats.get(&lid).map(|c| c.title.clone()))
        .unwrap_or_else(|| "Выкл.".into());
    body = body.child(edit_row(
        format!("channel-edit-discussion-{chat_id}"),
        1,
        "Обсуждение",
        linked_name,
        false,
        t,
        Box::new(|s: &mut State| {
            let open = !s.profile.channel_discussion_edit_open;
            s.profile.channel_discussion_edit_open = open;
            if open {
                s.load_discussion_candidates();
            }
        }),
    ));
    if s.profile.channel_discussion_edit_open {
        let mut card = col()
            .w_full()
            .gap(6.0)
            .px(16.0)
            .py(12.0)
            .radius(10.0)
            .fill(Color::srgb_u8(0x16, 0x18, 0x1E));
        if let Some(lid) = linked {
            card = card.child(
                row()
                    .w_full()
                    .gap(8.0)
                    .center_y()
                    .child(
                        text(format!(
                            "Текущее обсуждение: {}",
                            s.sidebar
                                .chats
                                .get(&lid)
                                .map(|c| c.title.clone())
                                .unwrap_or_else(|| format!("Чат {lid}"))
                        ))
                        .font(TextStyle::new(12.5, 500.0))
                        .color(t.text)
                        .grow(1.0),
                    )
                    .child(
                        el().key("channel-edit-disc-unbind")
                            .role("button")
                            .label("Отвязать обсуждение")
                            .h(28.0)
                            .px(10.0)
                            .radius(8.0)
                            .fill(Color::srgba_u8(0xF0, 0x7A, 0x72, 0x1E))
                            .center()
                            .on_press(move |s: &mut State| s.unbind_discussion_chat(chat_id))
                            .child(
                                text("Отвязать")
                                    .font(TextStyle::new(11.5, 600.0))
                                    .color(Color::srgb_u8(0xF0, 0x7A, 0x72)),
                            ),
                    ),
            );
        }
        match &s.profile.discussion_picker {
            None => {
                card = card.child(
                    text("Загрузка подходящих групп…")
                        .font(TextStyle::new(12.0, 400.0))
                        .color(t.text_secondary),
                );
            }
            Some(ids) if ids.is_empty() => {
                card = card.child(
                    text("Нет подходящих групп для обсуждения")
                        .font(TextStyle::new(12.0, 400.0))
                        .color(t.text_secondary),
                );
            }
            Some(ids) => {
                for &gid in ids.iter().take(12) {
                    if gid == chat_id {
                        continue;
                    }
                    let gname = s
                        .sidebar
                        .chats
                        .get(&gid)
                        .map(|c| c.title.clone())
                        .unwrap_or_else(|| format!("Чат {gid}"));
                    card = card.child(
                        row()
                            .key(format!("channel-edit-disc-pick-{gid}"))
                            .role("button")
                            .label(gname.clone())
                            .w_full()
                            .h(34.0)
                            .px(10.0)
                            .radius(8.0)
                            .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                            .hover(tg_blue().alpha(0.2))
                            .center_y()
                            .on_press(move |s: &mut State| {
                                s.bind_discussion_chat(chat_id, gid);
                                s.profile.channel_discussion_edit_open = false;
                            })
                            .child(
                                text(gname)
                                    .font(TextStyle::new(12.5, 500.0))
                                    .color(t.text)
                                    .truncate(),
                            ),
                    );
                }
            }
        }
        body = body.child(card);
    }

    // Appearance (chat accent color)
    body = body.child(edit_row(
        format!("channel-edit-appearance-{chat_id}"),
        3,
        "Оформление",
        String::new(),
        false,
        t,
        Box::new(|s: &mut State| {
            s.profile.accent_picker_open = !s.profile.accent_picker_open;
        }),
    ));
    if s.profile.accent_picker_open {
        let mut swatches = row().w_full().gap(8.0).px(16.0).py(10.0).flex_wrap();
        if s.settings.custom_accents.is_empty() {
            swatches = swatches.child(
                text("Цвета ещё не загружены")
                    .font(TextStyle::new(12.0, 400.0))
                    .color(t.text_secondary),
            );
        }
        for sw in &s.settings.custom_accents {
            let id = sw.id;
            let r = ((sw.rgb >> 16) & 0xFF) as u8;
            let g = ((sw.rgb >> 8) & 0xFF) as u8;
            let b = (sw.rgb & 0xFF) as u8;
            swatches = swatches.child(
                el().key(format!("channel-accent-{id}"))
                    .role("button")
                    .label(format!("Акцентный цвет {id}"))
                    .size(32.0, 32.0)
                    .radius(16.0)
                    .fill(Color::srgb_u8(r, g, b))
                    .border(
                        2.0,
                        if accent_id == id {
                            Color::WHITE
                        } else {
                            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x18)
                        },
                    )
                    .press_scale(0.94)
                    .motion(motion::SNAPPY)
                    .on_press(move |s: &mut State| s.set_chat_accent(chat_id, id)),
            );
        }
        body = body.child(swatches);
    }

    // Auto translation
    body = body.child(edit_row(
        format!("channel-edit-autotranslate-{chat_id}"),
        3,
        "Автоперевод сообщений",
        if gm.is_some_and(|m| m.has_automatic_translation) {
            "Вкл.".into()
        } else {
            "Выкл.".into()
        },
        gm.is_some_and(|m| m.has_automatic_translation),
        t,
        Box::new(move |s: &mut State| s.toggle_channel_auto_translation(chat_id)),
    ));

    // Direct messages to channel
    body = body.child(edit_row(
        format!("channel-edit-dm-{chat_id}"),
        4,
        "Сообщения каналу",
        if gm.is_some_and(|m| m.has_direct_messages_group) {
            "Вкл.".into()
        } else {
            "Выкл.".into()
        },
        gm.is_some_and(|m| m.has_direct_messages_group),
        t,
        Box::new(move |s: &mut State| s.toggle_channel_direct_messages(chat_id)),
    ));

    // Reactions
    body = body.child(edit_row(
        format!("channel-edit-reactions-{chat_id}"),
        5,
        "Реакции",
        match reactions_mode {
            0 => "Все".into(),
            1 => "Набор".into(),
            _ => "Выкл.".into(),
        },
        false,
        t,
        Box::new(move |s: &mut State| s.cycle_chat_reactions(chat_id)),
    ));

    // Welcome messages
    let first_welcome = s
        .profile
        .welcome_messages
        .get(&chat_id)
        .and_then(|list| list.first())
        .map(|w| {
            let clean = w.text.replace('\n', " ");
            if clean.chars().count() > 18 {
                format!("{}…", clean.chars().take(16).collect::<String>())
            } else {
                clean
            }
        })
        .unwrap_or_else(|| "Выкл.".into());
    body = body.child(edit_row(
        format!("channel-edit-welcome-{chat_id}"),
        11,
        "Приветствие",
        first_welcome,
        false,
        t,
        Box::new(move |s: &mut State| {
            if s.profile.welcome_open {
                s.profile.welcome_open = false;
            } else {
                s.load_welcome_messages(chat_id);
            }
        }),
    ));
    if s.profile.welcome_open {
        let mut card = col()
            .w_full()
            .gap(8.0)
            .px(16.0)
            .py(12.0)
            .radius(10.0)
            .fill(Color::srgb_u8(0x16, 0x18, 0x1E));
        if let Some(list) = s.profile.welcome_messages.get(&chat_id) {
            if list.is_empty() {
                card = card.child(
                    text("Приветствий пока нет")
                        .font(TextStyle::new(12.0, 400.0))
                        .color(t.text_secondary),
                );
            } else {
                for w in list.iter().take(10) {
                    card = card.child(
                        text(w.text.clone())
                            .font(TextStyle::new(12.5, 400.0))
                            .color(t.text)
                            .wrap(),
                    );
                }
            }
        } else {
            card = card.child(
                text("Загрузка приветствий…")
                    .font(TextStyle::new(12.0, 400.0))
                    .color(t.text_secondary),
            );
        }
        card = card
            .child(
                row()
                    .w_full()
                    .gap(6.0)
                    .center_y()
                    .child(
                        el().grow(1.0).shrink().min_w(0.0).child(
                            edit_input(
                                &s.profile.welcome_input,
                                "channel-welcome-input",
                                "Текст приветствия",
                                "Привет! Добро пожаловать…",
                                t,
                            )
                            .on_edit(|s: &mut State| &mut s.profile.welcome_input),
                        ),
                    )
                    .child(
                        el().key("channel-welcome-add")
                            .role("button")
                            .label("Добавить приветствие")
                            .h(42.0)
                            .px(12.0)
                            .radius(10.0)
                            .fill(tg_blue())
                            .center()
                            .on_press(move |s: &mut State| s.add_welcome_message(chat_id))
                            .child(
                                text("Добавить")
                                    .font(TextStyle::new(12.5, 600.0))
                                    .color(Color::WHITE),
                            ),
                    ),
            );
        body = body.child(card);
    }

    // Admins / Subscribers / Blacklist
    body = body.child(edit_row(
        format!("channel-edit-admins-{chat_id}"),
        7,
        "Администраторы",
        fmt_spaced(admin_count as i64),
        false,
        t,
        Box::new(move |s: &mut State| {
            s.profile.channel_edit_open = false;
            s.open_group_members_list();
        }),
    ));
    body = body.child(edit_row(
        format!("channel-edit-subs-{chat_id}"),
        7,
        "Подписчики",
        fmt_spaced(member_count as i64),
        false,
        t,
        Box::new(move |s: &mut State| {
            s.profile.channel_edit_open = false;
            s.open_group_members_list();
        }),
    ));
    body = body.child(edit_row(
        format!("channel-edit-banned-{chat_id}"),
        8,
        "Чёрный список",
        fmt_spaced(banned_count as i64),
        false,
        t,
        Box::new(move |s: &mut State| {
            if s.profile.banned_open {
                s.profile.banned_open = false;
            } else {
                s.load_banned_members(chat_id);
            }
        }),
    ));
    if s.profile.banned_open {
        let mut card = col()
            .w_full()
            .gap(4.0)
            .px(16.0)
            .py(12.0)
            .radius(10.0)
            .fill(Color::srgb_u8(0x16, 0x18, 0x1E));
        match s.profile.banned_members.get(&chat_id) {
            None => {
                card = card.child(
                    text("Загрузка чёрного списка…")
                        .font(TextStyle::new(12.0, 400.0))
                        .color(t.text_secondary),
                );
            }
            Some(list) if list.is_empty() => {
                card = card.child(
                    text("Чёрный список пуст")
                        .font(TextStyle::new(12.0, 400.0))
                        .color(t.text_secondary),
                );
            }
            Some(list) => {
                for m in list.iter().take(50) {
                    let name = s
                        .profile
                        .user_names
                        .get(&m.user_id)
                        .cloned()
                        .filter(|n| !n.is_empty())
                        .unwrap_or_else(|| format!("Пользователь {}", m.user_id));
                    card = card.child(
                        text(name)
                            .font(TextStyle::new(12.5, 500.0))
                            .color(t.text)
                            .truncate(),
                    );
                }
            }
        }
        body = body.child(card);
    }

    // Stats / recent actions / affiliate programs
    body = body.child(edit_row(
        format!("channel-edit-stats-{chat_id}"),
        9,
        "Статистика",
        String::new(),
        false,
        t,
        Box::new(move |s: &mut State| {
            s.profile.channel_edit_open = false;
            s.open_channel_stats(chat_id);
        }),
    ));
    body = body.child(edit_row(
        format!("channel-edit-log-{chat_id}"),
        0,
        "Недавние действия",
        String::new(),
        false,
        t,
        Box::new(move |s: &mut State| {
            s.profile.channel_edit_open = false;
            s.open_channel_event_log(chat_id);
        }),
    ));
    body = body.child(edit_row(
        format!("channel-edit-affiliate-{chat_id}"),
        10,
        "Партнёрские программы",
        if s.profile.affiliate_programs.is_empty() {
            String::new()
        } else {
            s.profile.affiliate_programs.len().to_string()
        },
        false,
        t,
        Box::new(move |s: &mut State| {
            if s.profile.affiliate_open {
                s.profile.affiliate_open = false;
            } else {
                s.load_affiliate_programs(chat_id);
            }
        }),
    ));
    if s.profile.affiliate_open {
        let mut card = col()
            .w_full()
            .gap(6.0)
            .px(16.0)
            .py(12.0)
            .radius(10.0)
            .fill(Color::srgb_u8(0x16, 0x18, 0x1E));
        if s.profile.affiliate_programs.is_empty() {
            card = card.child(
                text("Нет подключённых партнёрских программ")
                    .font(TextStyle::new(12.0, 400.0))
                    .color(t.text_secondary),
            );
        }
        for pr in s.profile.affiliate_programs.iter().take(20) {
            let bot_name = s
                .profile
                .user_names
                .get(&pr.bot_user_id)
                .cloned()
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| format!("Бот {}", pr.bot_user_id));
            let mut c = col().w_full().gap(2.0).child(
                row()
                    .w_full()
                    .gap(8.0)
                    .child(
                        text(bot_name)
                            .font(TextStyle::new(13.0, 600.0))
                            .color(t.text)
                            .grow(1.0),
                    )
                    .child(
                        text(format!("{}%", pr.commission_per_mille as f64 / 10.0))
                            .font(TextStyle::new(12.0, 600.0))
                            .color(tg_blue()),
                    ),
            );
            c = c.child(
                text(format!(
                    "Пользователей: {} · Доход: ★ {} · с {}",
                    fmt_spaced(pr.user_count),
                    fmt_spaced(pr.revenue_stars),
                    format::format_date_label(pr.connection_date)
                ))
                .font(TextStyle::new(11.5, 400.0))
                .color(t.text_secondary),
            );
            if !pr.url.is_empty() {
                let url = pr.url.clone();
                c = c.child(
                    el().key(format!("affil-open-{}", pr.bot_user_id))
                        .role("button")
                        .label(pr.url.clone())
                        .on_press(move |_s: &mut State, tx: &mut rune::Tx| {
                            let _ = tx.open_url(&url);
                        })
                        .child(
                            text(pr.url.clone())
                                .font(TextStyle::new(11.5, 500.0))
                                .color(tg_blue())
                                .truncate(),
                        ),
                );
            }
            card = card.child(c);
        }
        body = body.child(card);
    }

    // Extra supergroup toggles (kept accessible now that inline editor is channel-free).
    let mut extra: Vec<El> = Vec::new();
    if gm.is_some_and(|m| m.is_channel) {
        extra.push(edit_row(
            format!("channel-toggle-sign-{chat_id}"),
            11,
            "Подпись сообщений",
            if gm.is_some_and(|m| m.sign_messages) {
                "Вкл.".into()
            } else {
                "Выкл.".into()
            },
            gm.is_some_and(|m| m.sign_messages),
            t,
            Box::new(move |s: &mut State| s.toggle_group_setting(chat_id, 0)),
        ));
    }
    extra.push(edit_row(
        format!("channel-toggle-history-{chat_id}"),
        12,
        "Вся история доступна новым участникам",
        if gi.is_some_and(|g| g.is_all_history_available) {
            "Вкл.".into()
        } else {
            "Выкл.".into()
        },
        gi.is_some_and(|g| g.is_all_history_available),
        t,
        Box::new(move |s: &mut State| s.toggle_group_setting(chat_id, 1)),
    ));
    if gi.is_some_and(|g| g.can_hide_members || g.has_hidden_members) {
        extra.push(edit_row(
            format!("channel-toggle-hidden-{chat_id}"),
            7,
            "Скрывать список участников",
            if gi.is_some_and(|g| g.has_hidden_members) {
                "Вкл.".into()
            } else {
                "Выкл.".into()
            },
            gi.is_some_and(|g| g.has_hidden_members),
            t,
            Box::new(move |s: &mut State| s.toggle_group_setting(chat_id, 5)),
        ));
    }
    body = body.child(
        col()
            .w_full()
            .gap(6.0)
            .pt(12.0)
            .child(
                text("Дополнительно")
                    .font(TextStyle::new(11.5, 600.0))
                    .color(t.text_secondary)
                    .px(4.0),
            )
            .children(extra),
    );

    el().key("channel-edit-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgb_u8(0x0F, 0x10, 0x14))
        .child(
            col()
                .w_full()
                .h_full()
                .child(header)
                .child(
                    col()
                        .key("channel-edit-scroll")
                        .w_full()
                        .grow(1.0)
                        .shrink()
                        .min_h(0.0)
                        .scroll(ScrollSpec {
                            stick_bottom: false,
                        })
                        .child(
                            row()
                                .w_full()
                                .justify_center()
                                .px(24.0)
                                .child(body),
                        ),
                ),
        )
}

fn bar_chart(graph: &crate::tdlib::StatGraph, t: Theme) -> El {
    let values: Vec<f64> = graph
        .series
        .first()
        .map(|s| s.values.clone())
        .unwrap_or_default();
    if values.is_empty() {
        return el().w_full().h(80.0).center().child(
            text("Нет данных для графика")
                .font(TextStyle::new(12.0, 400.0))
                .color(t.text_secondary),
        );
    }
    let max = values
        .iter()
        .cloned()
        .fold(0.0_f64, f64::max)
        .max(f64::MIN_POSITIVE);
    let n = values.len();
    let step = (n / 28).max(1);
    let mut bars = row()
        .w_full()
        .h(120.0)
        .gap(3.0)
        .items_end()
        .px(8.0)
        .py(8.0);
    let mut idx = 0;
    while idx < n {
        let v = values[idx];
        let h = ((v / max).clamp(0.0, 1.0) * 96.0).max(2.0) as f32;
        bars = bars.child(
            el().grow(1.0)
                .shrink()
                .min_w(0.0)
                .h(h)
                .radius(3.0)
                .fill(if v > 0.0 {
                    star_gold()
                } else {
                    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10)
                }),
        );
        idx += step;
    }
    let first = graph.labels.first().cloned().unwrap_or_default();
    let last = graph.labels.last().cloned().unwrap_or_default();
    col()
        .w_full()
        .gap(4.0)
        .radius(12.0)
        .fill(Color::srgb_u8(0x16, 0x18, 0x1E))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
        .child(bars)
        .child(
            row()
                .w_full()
                .justify_between()
                .px(10.0)
                .pb(6.0)
                .child(
                    text(first)
                        .font(TextStyle::new(10.5, 400.0))
                        .color(t.text_secondary),
                )
                .child(
                    text(last)
                        .font(TextStyle::new(10.5, 400.0))
                        .color(t.text_secondary),
                ),
        )
}

fn stat_line(stars: i64, usd_rate: f64, label: &'static str, t: Theme) -> El {
    col()
        .w_full()
        .gap(2.0)
        .px(14.0)
        .py(8.0)
        .child(
            row()
                .gap(6.0)
                .center_y()
                .child(
                    text("★")
                        .font(TextStyle::new(14.0, 600.0))
                        .color(star_gold()),
                )
                .child(
                    text(fmt_spaced(stars))
                        .font(TextStyle::new(15.0, 700.0))
                        .color(t.text),
                )
                .child(
                    text(fmt_usd(stars as f64 * usd_rate))
                        .font(TextStyle::new(12.0, 400.0))
                        .color(t.text_secondary),
                ),
        )
        .child(
            text(label)
                .font(TextStyle::new(11.5, 400.0))
                .color(t.text_secondary),
        )
}

fn tx_avatar(s: &State, tx: &crate::tdlib::StarTransactionItem, name: &str) -> El {
    let size = 40.0f32;
    if tx.peer_user_id > 0 {
        let uid = tx.peer_user_id;
        if let Some(path) = s
            .profile
            .profile_photos
            .get(&uid)
            .and_then(|list| list.first())
            .and_then(|p| p.photo_path.as_ref())
            && let Some(decoded) = s.media.images.get(path, true)
        {
            return el().size(size, size)
                .radius(size * 0.5)
                .clip_rounded(size * 0.5)
                .pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown);
        }
        let initial = name.chars().next().unwrap_or('?').to_uppercase().to_string();
        return el().size(size, size)
            .radius(size * 0.5)
            .fill(crate::sidebar::peer_avatar_color(uid, 0))
            .center()
            .child(text(initial).font(TextStyle::new(15.0, 700.0)).color(Color::WHITE));
    }
    if tx.peer_chat_id != 0 {
        let cid = tx.peer_chat_id;
        if let Some(chat) = s.sidebar.chats.get(&cid) {
            if let Some(path) = &chat.photo_path
                && let Some(decoded) = s.media.images.get(path, true)
            {
                return el().size(size, size)
                    .radius(size * 0.5)
                    .clip_rounded(size * 0.5)
                    .pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown);
            }
            let initial = chat.title.chars().next().unwrap_or('?').to_uppercase().to_string();
            return el().size(size, size)
                .radius(size * 0.5)
                .fill(crate::sidebar::peer_avatar_color(cid, chat.accent_color_id))
                .center()
                .child(text(initial).font(TextStyle::new(15.0, 700.0)).color(Color::WHITE));
        }
    }
    el().size(size, size)
        .radius(size * 0.5)
        .fill(Color::srgba_u8(0xFF, 0xC8, 0x3D, 0x22))
        .center()
        .child(text("★").font(TextStyle::new(16.0, 700.0)).color(star_gold()))
}

/// Monetization content shared by the channel statistics window ("Монетизация" tab):
/// Stars revenue graph, balances, "История операций" list and ad revenue in TON.
pub(crate) fn monetization_content(s: &State, t: Theme, chat_id: i64) -> El {
    let star_info = s.profile.star_revenue.get(&chat_id);
    let ad_info = s.profile.chat_revenue.get(&chat_id);
    let gi = s.profile.group_full_profiles.get(&chat_id);
    let can_star = gi.is_some_and(|g| g.can_get_star_revenue_statistics);
    let can_ad = gi.is_some_and(|g| g.can_get_revenue_statistics);
    if star_info.is_none() && ad_info.is_none() && !can_star && !can_ad {
        return col().w_full().gap(12.0).child(
            text("Монетизация недоступна: канал не подключён к программе вознаграждений или нет прав владельца.")
                .font(TextStyle::new(12.5, 400.0))
                .color(t.text_secondary)
                .wrap()
                .py(24.0),
        );
    }

    let mut body = col().w_full().gap(12.0).child(
        text("Вы сможете получить 50% доходов Telegram от рекламы в Вашем канале в качестве вознаграждения.")
            .font(TextStyle::new(12.0, 400.0))
            .color(t.text_secondary)
            .wrap(),
    );

    match star_info {
        None => {
            body = body.child(
                text("Загрузка данных о поступлениях звёзд…")
                    .font(TextStyle::new(13.0, 400.0))
                    .color(t.text_secondary)
                    .py(24.0),
            );
        }
        Some(info) => {
            let period = info
                .graph
                .as_ref()
                .map(|g| {
                    (
                        g.labels.first().cloned().unwrap_or_default(),
                        g.labels.last().cloned().unwrap_or_default(),
                    )
                })
                .unwrap_or_default();
            body = body.child(
                row()
                    .w_full()
                    .center_y()
                    .gap(8.0)
                    .child(
                        text("Поступления звёзд")
                            .font(TextStyle::new(14.0, 700.0))
                            .color(t.text)
                            .grow(1.0),
                    )
                    .child(
                        text(format!("{} - {}", period.0, period.1))
                            .font(TextStyle::new(11.5, 400.0))
                            .color(t.text_secondary),
                    ),
            );
            if let Some(g) = &info.graph {
                body = body.child(bar_chart(g, t));
            }
            body = body.child(
                col()
                    .w_full()
                    .gap(2.0)
                    .child(
                        text("Поступления")
                            .font(TextStyle::new(13.0, 600.0))
                            .color(t.text)
                            .px(4.0)
                            .pb(2.0),
                    )
                    .child(
                        col()
                            .w_full()
                            .radius(12.0)
                            .fill(Color::srgb_u8(0x1C, 0x1F, 0x26))
                            .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                            .child(stat_line(
                                info.status.available_stars,
                                info.usd_rate,
                                "Доступно к получению",
                                t,
                            ))
                            .child(stat_line(
                                info.status.current_stars,
                                info.usd_rate,
                                "Начислено с последнего получения",
                                t,
                            ))
                            .child(stat_line(
                                info.status.total_stars,
                                info.usd_rate,
                                "Всего вознаграждений",
                                t,
                            )),
                    ),
            );
            // Stars balance card
            let bal = info.status.available_stars.max(info.status.total_stars);
            let mut bal_card = col()
                .w_full()
                .padding(16.0)
                .gap(6.0)
                .radius(14.0)
                .fill(Color::srgb_u8(0x1C, 0x1F, 0x26))
                .border(1.0, Color::srgba_u8(0xFF, 0xC8, 0x3D, 0x26))
                .items_center()
                .child(
                    text("Stars balance")
                        .font(TextStyle::new(12.0, 500.0))
                        .color(t.text_secondary),
                )
                .child(
                    row()
                        .gap(6.0)
                        .center_y()
                        .child(
                            text("★")
                                .font(TextStyle::new(26.0, 700.0))
                                .color(star_gold()),
                        )
                        .child(
                            text(fmt_spaced(bal))
                                .font(TextStyle::new(28.0, 700.0))
                                .color(t.text),
                        ),
                )
                .child(
                    text(fmt_usd(bal as f64 * info.usd_rate))
                        .font(TextStyle::new(12.5, 500.0))
                        .color(t.text_secondary),
                )
                .child(
                    text("Вывести звёзды можно через Fragment. Минимальная сумма вывода — 1000 звёзд.")
                        .font(TextStyle::new(11.0, 400.0))
                        .color(t.text_secondary)
                        .wrap(),
                );
            if info.status.withdrawal_enabled {
                bal_card = bal_card.child(
                    el().key("monetization-withdraw")
                        .role("button")
                        .label("Вывести звёзды")
                        .h(36.0)
                        .px(16.0)
                        .radius(10.0)
                        .fill(tg_blue())
                        .press_scale(0.97)
                        .motion(motion::SNAPPY)
                        .center()
                        .on_press(move |s: &mut State| s.request_star_withdrawal(chat_id))
                        .child(
                            text("Вывести звёзды")
                                .font(TextStyle::new(12.5, 600.0))
                                .color(Color::WHITE),
                        ),
                );
            }
            body = body.child(bal_card);

            // Operation history: who sent how many stars and for what.
            body = body.child(
                text("История операций")
                    .font(TextStyle::new(14.0, 700.0))
                    .color(t.text)
                    .px(2.0)
                    .pt(6.0),
            );
            match s.profile.channel_star_txs.get(&chat_id) {
                None => {
                    body = body.child(
                        text("Загрузка истории…")
                            .font(TextStyle::new(12.5, 400.0))
                            .color(t.text_secondary),
                    );
                }
                Some(items) if items.is_empty() => {
                    body = body.child(
                        text("Операций пока нет")
                            .font(TextStyle::new(12.5, 400.0))
                            .color(t.text_secondary),
                    );
                }
                Some(items) => {
                    let mut list = col().w_full().gap(6.0);
                    for tx in items.iter().take(60) {
                        let display = if tx.peer_user_id > 0 {
                            s.profile
                                .user_names
                                .get(&tx.peer_user_id)
                                .cloned()
                                .filter(|n| !n.is_empty())
                                .unwrap_or_else(|| format!("Пользователь {}", tx.peer_user_id))
                        } else if tx.peer_chat_id != 0 {
                            s.sidebar
                                .chats
                                .get(&tx.peer_chat_id)
                                .map(|c| c.title.clone())
                                .unwrap_or_else(|| format!("Чат {}", tx.peer_chat_id))
                        } else {
                            "Telegram".to_string()
                        };
                        let username = if tx.peer_user_id > 0 {
                            s.profile
                                .user_identities
                                .get(&tx.peer_user_id)
                                .map(|(u, _)| u.clone())
                                .filter(|u| !u.is_empty())
                                .unwrap_or_else(|| display.clone())
                        } else {
                            display.clone()
                        };
                        let (title, subtitle) = if tx.title_is_action {
                            (tx.label.clone(), username)
                        } else if tx.peer_user_id > 0 || tx.peer_chat_id != 0 {
                            (display.clone(), tx.label.clone())
                        } else {
                            (tx.label.clone(), "Telegram".to_string())
                        };
                        let stars = tx.star_count;
                        let amount_color = if stars >= 0 {
                            star_gold()
                        } else {
                            Color::srgb_u8(0xF0, 0x7A, 0x72)
                        };
                        list = list.child(
                            row()
                                .key(format!("mon-tx-{}", tx.id))
                                .w_full()
                                .px(12.0)
                                .py(10.0)
                                .gap(12.0)
                                .radius(10.0)
                                .fill(Color::srgb_u8(0x1C, 0x1F, 0x26))
                                .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                                .center_y()
                                .child(tx_avatar(s, tx, &display))
                                .child(
                                    col()
                                        .grow(1.0)
                                        .shrink()
                                        .min_w(0.0)
                                        .gap(2.0)
                                        .child(
                                            text(title)
                                                .font(TextStyle::new(13.5, 700.0))
                                                .color(t.text)
                                                .truncate(),
                                        )
                                        .child(
                                            text(subtitle)
                                                .font(TextStyle::new(12.0, 400.0))
                                                .color(t.text_secondary)
                                                .truncate(),
                                        )
                                        .child(
                                            text(format::format_date_time(tx.date))
                                                .font(TextStyle::new(10.5, 400.0))
                                                .color(t.text_secondary),
                                        ),
                                )
                                .child(
                                    text(format!(
                                        "{}{} ★",
                                        if stars >= 0 { "+" } else { "" },
                                        fmt_spaced(stars)
                                    ))
                                    .font(TextStyle::new(13.5, 700.0))
                                    .color(amount_color),
                                ),
                        );
                    }
                    body = body.child(list);
                }
            }
        }
    }

    // Ad revenue in TON (when the channel has ad revenue statistics).
    if let Some(info) = ad_info {
        let crypto = if info.amount.cryptocurrency.is_empty() {
            "TON".to_string()
        } else {
            info.amount.cryptocurrency.clone()
        };
        let unit = 1_000_000_000.0_f64;
        let total = info.amount.total_amount as f64 / unit;
        let available = info.amount.available_amount as f64 / unit;
        let usd = |v: f64| fmt_usd(v * info.usd_rate);
        let mut ad = col()
            .w_full()
            .gap(6.0)
            .pt(8.0)
            .child(
                text(format!("Доход от рекламы ({crypto})"))
                    .font(TextStyle::new(14.0, 700.0))
                    .color(t.text)
                    .px(2.0),
            )
            .child(
                col()
                    .w_full()
                    .radius(12.0)
                    .fill(Color::srgb_u8(0x1C, 0x1F, 0x26))
                    .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                    .child(
                        col().w_full().gap(2.0).px(14.0).py(8.0)
                            .child(
                                text(format!("{available:.4} {crypto} · {}", usd(available)))
                                    .font(TextStyle::new(15.0, 700.0))
                                    .color(t.text),
                            )
                            .child(
                                text("Доступно к выводу")
                                    .font(TextStyle::new(11.5, 400.0))
                                    .color(t.text_secondary),
                            ),
                    )
                    .child(
                        col().w_full().gap(2.0).px(14.0).py(8.0)
                            .child(
                                text(format!("{total:.4} {crypto} · {}", usd(total)))
                                    .font(TextStyle::new(15.0, 700.0))
                                    .color(t.text),
                            )
                            .child(
                                text("Всего заработано")
                                    .font(TextStyle::new(11.5, 400.0))
                                    .color(t.text_secondary),
                            ),
                    ),
            );
        if let Some(g) = &info.graph {
            ad = ad.child(bar_chart(g, t));
        }
        if let Some(txs) = s.profile.chat_revenue_txs.get(&chat_id)
            && !txs.is_empty()
        {
            let mut list = col().w_full().gap(6.0);
            for (i, tx) in txs.iter().take(30).enumerate() {
                let amt = tx.amount as f64 / unit;
                list = list.child(
                    row()
                        .key(format!("mon-ad-tx-{i}"))
                        .w_full()
                        .px(12.0)
                        .py(10.0)
                        .gap(10.0)
                        .radius(10.0)
                        .fill(Color::srgb_u8(0x1C, 0x1F, 0x26))
                        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                        .center_y()
                        .child(
                            text(tx.label.clone())
                                .font(TextStyle::new(12.5, 600.0))
                                .color(t.text)
                                .grow(1.0),
                        )
                        .child(
                            text(format!("{amt:.4} {}", tx.cryptocurrency))
                                .font(TextStyle::new(12.5, 600.0))
                                .color(if amt >= 0.0 {
                                    Color::srgb_u8(0x4C, 0xD9, 0x64)
                                } else {
                                    Color::srgb_u8(0xF0, 0x7A, 0x72)
                                }),
                        ),
                );
            }
            ad = ad.child(list);
        }
        body = body.child(ad);
    }

    body
}
