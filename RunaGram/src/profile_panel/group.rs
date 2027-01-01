use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn chat_extra_sections(
    s: &State,
    t: Theme,
    chat_id: i64,
    show_preview: bool,
    mentions: bool,
    pinned: bool,
    muted: bool,
    is_group: bool,
) -> Vec<El> {
    let mut out = Vec::new();
    let mut notif_rows = vec![
        group_switch(
            &format!("cnotif-mute-{chat_id}"),
            "Уведомления чата",
            !muted,
            move |s: &mut State| s.toggle_chat_notif_mute(chat_id),
            t,
        ),
        group_switch(
            &format!("cnotif-preview-{chat_id}"),
            "Показывать текст",
            show_preview,
            move |s: &mut State| s.toggle_chat_notif_preview(chat_id),
            t,
        ),
        group_switch(
            &format!("cnotif-mentions-{chat_id}"),
            "Упоминания",
            mentions,
            move |s: &mut State| s.toggle_chat_notif_mentions(chat_id),
            t,
        ),
    ];
    if is_group {
        notif_rows.push(group_switch(
            &format!("cnotif-pinned-{chat_id}"),
            "Уведомления о закрепах",
            pinned,
            move |s: &mut State| s.toggle_chat_notif_pinned(chat_id),
            t,
        ));
    }
    out.push(card_with_title(
        &format!("cnotif-card-{chat_id}"),
        "Уведомления этого чата",
        notif_rows,
    ));

    if is_group {
        let gm = s.profile.group_meta.get(&chat_id);
        let can_edit = gm.map(|m| m.can_change_info).unwrap_or(false)
            && !gm.map(|m| m.is_channel).unwrap_or(false);
        if can_edit {
            let title_txt = if gm.map(|m| m.is_channel).unwrap_or(false) {
                "Настройки канала"
            } else {
                "Настройки группы"
            };
            out.push(
                row()
                    .key(format!("group-edit-toggle-{chat_id}"))
                    .role("button")
                    .label(title_txt)
                    .w_full()
                    .h(44.0)
                    .px(14.0)
                    .radius(10.0)
                    .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                    .motion(motion::SNAPPY)
                    .center_y()
                    .on_press(|s: &mut State| {
                        s.profile.group_edit_open = !s.profile.group_edit_open;
                    })
                    .child(
                        text(title_txt)
                            .font(type_::LABEL)
                            .color(tg_blue()),
                    )
                    .child(el().grow(1.0))
                    .child(
                        text(if s.profile.group_edit_open {
                            "Скрыть"
                        } else {
                            "Открыть"
                        })
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                    ),
            );
            if s.profile.group_edit_open {
                let group_info = s.profile.group_full_profiles.get(&chat_id);
                let is_channel_chat = s
                    .sidebar
                    .chats
                    .get(&chat_id)
                    .is_some_and(|c| c.is_channel);
                let banned_count = group_info.map(|g| g.banned_count).unwrap_or(0);
                let admin_count = group_info.map(|g| g.admin_count).unwrap_or(0);
                let member_count = group_info.map(|g| g.member_count).unwrap_or(0);
                let can_stats = group_info.is_some_and(|g| g.can_get_statistics);
                let nav_row = |key: String, label: &'static str, right: String, danger: bool, on_press: Box<dyn Fn(&mut State)>| {
                    row()
                        .key(key)
                        .role("button")
                        .label(label)
                        .w_full()
                        .h(42.0)
                        .px(14.0)
                        .radius(10.0)
                        .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                        .press_scale(0.99)
                        .motion(motion::SNAPPY)
                        .center_y()
                        .justify_between()
                        .on_press(move |s: &mut State| on_press(s))
                        .child(text(label).font(type_::BODY).color(if danger {
                            Color::srgb_u8(0xFF, 0x62, 0x5A)
                        } else {
                            t.text
                        }))
                        .child(
                            row()
                                .gap(6.0)
                                .center_y()
                                .child(text(right).font(type_::LABEL).color(t.text_secondary))
                                .child(text("›").font(type_::BODY).color(t.text_secondary)),
                        )
                };
                let mut mgmt_rows = vec![
                    nav_row(
                        format!("ch-admins-{chat_id}"),
                        "Администраторы",
                        admin_count.to_string(),
                        false,
                        Box::new(move |s: &mut State| {
                            s.profile.group_members_open = true;
                        }),
                    ),
                    nav_row(
                        format!("ch-subs-{chat_id}"),
                        "Подписчики",
                        member_count.to_string(),
                        false,
                        Box::new(move |s: &mut State| {
                            s.profile.group_members_open = true;
                        }),
                    ),
                    nav_row(
                        format!("ch-banned-{chat_id}"),
                        "Чёрный список",
                        banned_count.to_string(),
                        false,
                        Box::new(|_s: &mut State| {}),
                    ),
                ];
                if can_stats || is_channel_chat {
                    mgmt_rows.push(nav_row(
                        format!("ch-stats-{chat_id}"),
                        "Статистика",
                        String::new(),
                        false,
                        Box::new(move |s: &mut State| s.open_channel_stats(chat_id)),
                    ));
                }
                mgmt_rows.push(nav_row(
                    format!("ch-event-log-{chat_id}"),
                    "Недавние действия",
                    String::new(),
                    false,
                    Box::new(move |s: &mut State| s.open_channel_event_log(chat_id)),
                ));
                mgmt_rows.push(nav_row(
                    format!("ch-similar-{chat_id}"),
                    "Похожие каналы",
                    s.profile
                        .similar_chats
                        .get(&chat_id)
                        .map(|v| v.len().to_string())
                        .unwrap_or_default(),
                    false,
                    Box::new(move |s: &mut State| {
                        if let Some(td) = &s.td {
                            td.get_chat_similar_chats(chat_id);
                        }
                        s.toast("Загрузка похожих каналов…".into());
                    }),
                ));
                mgmt_rows.push(nav_row(
                    format!("ch-delete-{chat_id}"),
                    "Удалить канал",
                    String::new(),
                    true,
                    Box::new(move |s: &mut State| s.delete_channel_chat(chat_id)),
                ));
                let mut mgmt_col = col().w_full().gap(6.0);
                for r in mgmt_rows {
                    mgmt_col = mgmt_col.child(r);
                }
                if let Some(sim_ids) = s.profile.similar_chats.get(&chat_id)
                    && !sim_ids.is_empty()
                {
                    let mut sim_col = col()
                        .key(format!("ch-similar-list-{chat_id}"))
                        .w_full()
                        .gap(4.0)
                        .px(12.0)
                        .py(8.0)
                        .radius(10.0)
                        .fill(Color::srgb_u8(0x1C, 0x1E, 0x24));
                    for &sid in sim_ids.iter().take(10) {
                        let title = s
                            .sidebar
                            .chats
                            .get(&sid)
                            .map(|c| c.title.clone())
                            .unwrap_or_else(|| format!("Канал {sid}"));
                        sim_col = sim_col.child(
                            el().key(format!("sim-ch-{sid}"))
                                .role("button")
                                .label(title.clone())
                                .w_full()
                                .h(32.0)
                                .px(8.0)
                                .radius(8.0)
                                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                                .center_y()
                                .on_press(move |s: &mut State, _tx: &mut rune::Tx| {
                                    s.select_chat(sid);
                                })
                                .child(
                                    text(title)
                                        .font(type_::LABEL)
                                        .color(tg_blue())
                                        .truncate(),
                                ),
                        );
                    }
                    mgmt_col = mgmt_col.child(sim_col);
                }
                out.push(mgmt_col);
                out.push(
                    col()
                        .key(format!("group-edit-fields-{chat_id}"))
                        .w_full()
                        .gap(10.0)
                        .px(16.0)
                        .py(12.0)
                        .radius(10.0)
                        .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
                        .child(
                            row()
                                .w_full()
                                .gap(8.0)
                                .child(
                                    el().key(format!("group-photo-set-{chat_id}"))
                                        .role("button")
                                        .label("Изменить фото чата")
                                        .grow(1.0)
                                        .h(34.0)
                                        .radius(9.0)
                                        .fill(tg_blue().alpha(0.24))
                                        .hover(tg_blue().alpha(0.38))
                                        .center()
                                        .on_press(move |_s: &mut State, tx: &mut rune::Tx| {
                                            let options = rune::FileDialogOptions {
                                                title: "Новое фото чата".into(),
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
                                        .child(
                                            text("Изменить фото")
                                                .font(TextStyle::new(11.5, 600.0))
                                                .color(tg_blue()),
                                        ),
                                )
                                .child(
                                    el().key(format!("group-photo-del-{chat_id}"))
                                        .role("button")
                                        .label("Удалить фото чата")
                                        .grow(1.0)
                                        .h(34.0)
                                        .radius(9.0)
                                        .fill(Color::srgba_u8(0xF0, 0x7A, 0x72, 0x1E))
                                        .hover(Color::srgba_u8(0xF0, 0x7A, 0x72, 0x33))
                                        .center()
                                        .on_press(move |s: &mut State| {
                                            s.delete_chat_photo_action(chat_id);
                                        })
                                        .child(
                                            text("Удалить фото")
                                                .font(TextStyle::new(11.5, 600.0))
                                                .color(Color::srgb_u8(0xF0, 0x7A, 0x72)),
                                        ),
                                ),
                        )
                        .child(
                            text("Публичное имя @username")
                                .font(type_::LABEL)
                                .color(t.text_secondary),
                        )
                        .child(
                            row()
                                .w_full()
                                .gap(6.0)
                                .center_y()
                                .child(
                                    el().grow(1.0).shrink().min_w(0.0).child(
                                        text_input(&s.profile.group_username_input, type_::BODY)
                                            .selection_style(crate::state::selection_style())
                                            .key(format!("group-username-{chat_id}"))
                                            .label("Публичное имя канала или группы")
                                            .placeholder(
                                                gm.and_then(|m| {
                                                    (!m.username.is_empty())
                                                        .then(|| format!("@{}", m.username))
                                                })
                                                .unwrap_or_else(|| "username".into()),
                                                t.text_secondary,
                                            )
                                            .color(t.text)
                                            .w_full()
                                            .h(38.0)
                                            .px(10.0)
                                            .radius(9.0)
                                            .fill(Color::srgb_u8(0x12, 0x14, 0x18))
                                            .on_edit(|s: &mut State| {
                                                &mut s.profile.group_username_input
                                            }),
                                    ),
                                )
                                .child(
                                    el().key(format!("group-username-save-{chat_id}"))
                                        .role("button")
                                        .label("Сохранить имя пользователя")
                                        .h(38.0)
                                        .px(14.0)
                                        .radius(9.0)
                                        .fill(tg_blue())
                                        .press_scale(0.98)
                                        .motion(motion::SNAPPY)
                                        .center()
                                        .on_press(move |s: &mut State| {
                                            s.save_group_username(chat_id)
                                        })
                                        .child(
                                            text("Сохранить")
                                                .font(type_::LABEL)
                                                .color(Color::WHITE),
                                        ),
                                ),
                        )
                        .child(if s.profile.group_username_status.is_empty() {
                            el().size(0.0, 0.0)
                        } else {
                            text(s.profile.group_username_status.clone())
                                .font(type_::LABEL)
                                .color(t.text_secondary)
                        })
                        .child(
                            text("Название")
                                .font(type_::LABEL)
                                .color(t.text_secondary),
                        )
                        .child(
                            text_input(&s.profile.group_title_input, type_::BODY)
                                .selection_style(crate::state::selection_style())
                                .key("group-title-edit")
                                .label("Название группы или канала")
                                .color(t.text)
                                .w_full()
                                .h(38.0)
                                .px(10.0)
                                .py(8.0)
                                .radius(9.0)
                                .fill(Color::srgb_u8(0x12, 0x14, 0x18))
                                .on_edit(|s: &mut State| {
                                    s.profile.group_title_dirty = true;
                                    &mut s.profile.group_title_input
                                }),
                        )
                        .child(
                            text("Описание")
                                .font(type_::LABEL)
                                .color(t.text_secondary),
                        )
                        .child(
                            text_input(&s.profile.group_desc_input, type_::BODY)
                                .selection_style(crate::state::selection_style())
                                .key("group-desc-edit")
                                .label("Описание группы или канала")
                                .color(t.text)
                                .w_full()
                                .h(44.0)
                                .px(10.0)
                                .py(8.0)
                                .radius(9.0)
                                .fill(Color::srgb_u8(0x12, 0x14, 0x18))
                                .on_edit(|s: &mut State| {
                                    s.profile.group_desc_dirty = true;
                                    &mut s.profile.group_desc_input
                                }),
                        )
                        .child(
                            row()
                                .key("group-info-save")
                                .role("button")
                                .label("Сохранить название и описание")
                                .w_full()
                                .h(38.0)
                                .radius(10.0)
                                .fill(tg_blue())
                                .press_scale(0.98)
                                .motion(motion::SNAPPY)
                                .center()
                                .on_press(move |s: &mut State| s.save_group_info(chat_id))
                                .child(
                                    text("Сохранить")
                                        .font(type_::LABEL)
                                        .color(Color::WHITE),
                                ),
                        ),
                );

                let gi_now = s.profile.group_full_profiles.get(&chat_id);
                let sgid_opt = s
                    .sidebar
                    .chats
                    .get(&chat_id)
                    .and_then(|c| c.supergroup_id);
                let is_channel_now = gm.map(|m| m.is_channel).unwrap_or(false);
                // Дополнительные настройки канала/супергруппы
                if sgid_opt.is_some() {
                    let mut rows: Vec<El> = Vec::new();
                    if is_channel_now {
                        rows.push(group_switch(
                            &format!("sgset-sign-{chat_id}"),
                            "Подпись сообщений",
                            gm.is_some_and(|m| m.sign_messages),
                            move |s: &mut State| s.toggle_group_setting(chat_id, 0),
                            t,
                        ));
                    }
                    rows.push(group_switch(
                        &format!("sgset-history-{chat_id}"),
                        "Вся история доступна новым участникам",
                        gi_now.is_some_and(|g| g.is_all_history_available),
                        move |s: &mut State| s.toggle_group_setting(chat_id, 1),
                        t,
                    ));
                    if !is_channel_now {
                        rows.push(group_switch(
                            &format!("sgset-joinreq-{chat_id}"),
                            "Вступление по заявке",
                            gm.is_some_and(|m| m.join_by_request),
                            move |s: &mut State| s.toggle_group_setting(chat_id, 2),
                            t,
                        ));
                    }
                    if !is_channel_now
                        && gi_now.is_some_and(|g| {
                            g.can_toggle_aggressive_anti_spam
                                || g.has_aggressive_anti_spam_enabled
                        })
                    {
                        rows.push(group_switch(
                            &format!("sgset-antispam-{chat_id}"),
                            "Агрессивный антиспам",
                            gi_now.is_some_and(|g| g.has_aggressive_anti_spam_enabled),
                            move |s: &mut State| s.toggle_group_setting(chat_id, 3),
                            t,
                        ));
                    }
                    if !is_channel_now {
                        rows.push(group_switch(
                            &format!("sgset-forum-{chat_id}"),
                            "Режим форума (темы)",
                            gm.is_some_and(|m| m.is_forum),
                            move |s: &mut State| s.toggle_group_setting(chat_id, 4),
                            t,
                        ));
                    }
                    if gi_now.is_some_and(|g| g.can_hide_members || g.has_hidden_members) {
                        rows.push(group_switch(
                            &format!("sgset-hidden-{chat_id}"),
                            "Скрывать список участников",
                            gi_now.is_some_and(|g| g.has_hidden_members),
                            move |s: &mut State| s.toggle_group_setting(chat_id, 5),
                            t,
                        ));
                    }
                    out.push(card_with_title(
                        &format!("sgset-card-{chat_id}"),
                        if is_channel_now {
                            "Настройки канала"
                        } else {
                            "Настройки супергруппы"
                        },
                        rows,
                    ));
                }
                // Доступные реакции в чате
                {
                    let cur = s
                        .sidebar
                        .chats
                        .get(&chat_id)
                        .map(|c| c.reactions_mode)
                        .unwrap_or(0);
                    let mut r = row().w_full().px(12.0).py(6.0).gap(6.0).center_y();
                    for (mode, lbl) in [(0u8, "Все"), (1u8, "Набор"), (2u8, "Выкл")] {
                        let active = cur == mode;
                        r = r.child(
                            el().key(format!("chat-rx-{mode}-{chat_id}"))
                                .role("button")
                                .label(format!("Реакции: {lbl}"))
                                .h(30.0)
                                .px(12.0)
                                .radius(9.0)
                                .fill(if active {
                                    tg_blue().alpha(0.28)
                                } else {
                                    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A)
                                })
                                .center()
                                .on_press(move |s: &mut State| {
                                    s.set_chat_reactions_mode(chat_id, mode)
                                })
                                .child(
                                    text(lbl)
                                        .font(TextStyle::new(11.5, 500.0))
                                        .color(if active { tg_blue() } else { t.text }),
                                ),
                        );
                    }
                    out.push(card_with_title(
                        &format!("chat-reactions-card-{chat_id}"),
                        "Реакции в чате",
                        vec![r],
                    ));
                }
                // Обсуждение канала
                if is_channel_now {
                    let linked = gi_now.and_then(|g| g.linked_chat_id);
                    let mut d_rows: Vec<El> = Vec::new();
                    if let Some(lid) = linked {
                        let lname = s
                            .sidebar
                            .chats
                            .get(&lid)
                            .map(|c| c.title.clone())
                            .unwrap_or_else(|| format!("Чат {lid}"));
                        d_rows.push(
                            row()
                                .w_full()
                                .px(12.0)
                                .py(6.0)
                                .gap(8.0)
                                .center_y()
                                .child(
                                    el().grow(1.0).shrink().min_w(0.0).child(
                                        text(format!("Обсуждение: {lname}"))
                                            .font(TextStyle::new(12.0, 500.0))
                                            .color(t.text)
                                            .truncate(),
                                    ),
                                )
                                .child(
                                    el().key(format!("disc-open-{chat_id}"))
                                        .role("button")
                                        .label("Открыть обсуждение")
                                        .px(8.0)
                                        .h(26.0)
                                        .radius(7.0)
                                        .fill(tg_blue().alpha(0.2))
                                        .center()
                                        .on_press(move |s: &mut State| s.select_chat(lid))
                                        .child(
                                            text("Открыть")
                                                .font(TextStyle::new(10.5, 600.0))
                                                .color(tg_blue()),
                                        ),
                                )
                                .child(
                                    el().key(format!("disc-unbind-{chat_id}"))
                                        .role("button")
                                        .label("Отвязать обсуждение")
                                        .px(8.0)
                                        .h(26.0)
                                        .radius(7.0)
                                        .fill(Color::srgba_u8(0xF0, 0x7A, 0x72, 0x1E))
                                        .center()
                                        .on_press(move |s: &mut State| {
                                            s.unbind_discussion_chat(chat_id)
                                        })
                                        .child(
                                            text("Отвязать")
                                                .font(TextStyle::new(10.5, 600.0))
                                                .color(Color::srgb_u8(0xF0, 0x7A, 0x72)),
                                        ),
                                ),
                        );
                    } else {
                        d_rows.push(
                            text("Группа обсуждения не привязана")
                                .font(TextStyle::new(11.5, 400.0))
                                .color(t.text_secondary)
                                .px(12.0)
                                .py(6.0),
                        );
                    }
                    d_rows.push(
                        row().w_full().px(12.0).py(4.0).child(
                            el().key(format!("disc-bind-{chat_id}"))
                                .role("button")
                                .label("Привязать группу обсуждения")
                                .w_full()
                                .h(30.0)
                                .radius(8.0)
                                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
                                .center()
                                .on_press(move |s: &mut State| s.load_discussion_candidates())
                                .child(
                                    text("Привязать группу")
                                        .font(TextStyle::new(11.5, 600.0))
                                        .color(tg_blue()),
                                ),
                        ),
                    );
                    if let Some(ids) = &s.profile.discussion_picker {
                        for gid in ids.iter().take(10) {
                            let gid_c = *gid;
                            if gid_c == chat_id {
                                continue;
                            }
                            let gname = s
                                .sidebar
                                .chats
                                .get(gid)
                                .map(|c| c.title.clone())
                                .unwrap_or_else(|| format!("Чат {gid}"));
                            d_rows.push(
                                row().w_full().px(12.0).py(4.0).child(
                                    el().key(format!("disc-pick-{gid}"))
                                        .role("button")
                                        .label(gname.clone())
                                        .w_full()
                                        .h(30.0)
                                        .px(10.0)
                                        .radius(8.0)
                                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                                        .hover(tg_blue().alpha(0.2))
                                        .center_y()
                                        .on_press(move |s: &mut State| {
                                            s.bind_discussion_chat(chat_id, gid_c)
                                        })
                                        .child(
                                            text(gname)
                                                .font(TextStyle::new(11.5, 500.0))
                                                .color(t.text)
                                                .truncate(),
                                        ),
                                ),
                            );
                        }
                    }
                    out.push(card_with_title(
                        &format!("discussion-card-{chat_id}"),
                        "Обсуждение канала",
                        d_rows,
                    ));
                }
                // Бустеры
                if sgid_opt.is_some() {
                    let mut b_rows: Vec<El> = Vec::new();
                    if let Some(items) = s.profile.chat_boosts.get(&chat_id) {
                        let total = s
                            .profile
                            .chat_boost_total
                            .get(&chat_id)
                            .copied()
                            .unwrap_or(items.len() as i32);
                        b_rows.push(
                            text(format!("Всего бустов: {total}"))
                                .font(TextStyle::new(11.5, 500.0))
                                .color(t.text_secondary)
                                .px(12.0)
                                .py(4.0),
                        );
                        if items.is_empty() {
                            b_rows.push(
                                text("Список бустеров пуст")
                                    .font(TextStyle::new(11.5, 400.0))
                                    .color(t.text_secondary)
                                    .px(12.0)
                                    .py(4.0),
                            );
                        }
                        for (bi, b) in items.iter().take(20).enumerate() {
                            let name = s
                                .profile
                                .user_names
                                .get(&b.user_id)
                                .cloned()
                                .filter(|n| !n.is_empty())
                                .unwrap_or_else(|| format!("Пользователь {}", b.user_id));
                            let src = match b.source.as_str() {
                                "gift" => "подарок",
                                "giveaway" => "розыгрыш",
                                _ => "Premium",
                            };
                            let until = if b.expiration_date > 0 {
                                format!(
                                    " · до {}",
                                    format::format_date_label(b.expiration_date)
                                )
                            } else {
                                String::new()
                            };
                            b_rows.push(
                                row()
                                    .key(format!("boost-row-{bi}"))
                                    .w_full()
                                    .px(12.0)
                                    .py(4.0)
                                    .gap(6.0)
                                    .center_y()
                                    .child(
                                        text(name)
                                            .font(TextStyle::new(12.0, 500.0))
                                            .color(t.text)
                                            .truncate()
                                            .grow(1.0),
                                    )
                                    .child(
                                        text(format!("+{} · {src}{until}", b.count))
                                            .font(TextStyle::new(10.5, 400.0))
                                            .color(t.text_secondary),
                                    ),
                            );
                        }
                    }
                    b_rows.push(
                        row().w_full().px(12.0).py(4.0).child(
                            el().key(format!("boosts-load-{chat_id}"))
                                .role("button")
                                .label("Загрузить бустеров")
                                .w_full()
                                .h(30.0)
                                .radius(8.0)
                                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
                                .center()
                                .on_press(move |s: &mut State| s.load_chat_boosts(chat_id))
                                .child(
                                    text("Загрузить бустеров")
                                        .font(TextStyle::new(11.5, 500.0))
                                        .color(t.text),
                                ),
                        ),
                    );
                    out.push(card_with_title(
                        &format!("boosts-card-{chat_id}"),
                        "Бустеры канала",
                        b_rows,
                    ));
                }

                if !gm.map(|m| m.is_channel).unwrap_or(false) {
                    let perms = s
                        .sidebar
                        .chats
                        .get(&chat_id)
                        .map(|c| c.permissions)
                        .unwrap_or_default();
                    let fields: [(&str, &str); 9] = [
                        ("can_send_basic_messages", "Писать сообщения"),
                        ("can_send_photos", "Отправлять фото"),
                        ("can_send_videos", "Отправлять видео"),
                        ("can_send_documents", "Отправлять файлы"),
                        ("can_send_voice_notes", "Отправлять голосовые"),
                        ("can_add_link_previews", "Ссылки с превью"),
                        ("can_invite_users", "Приглашать людей"),
                        ("can_pin_messages", "Закреплять сообщения"),
                        ("can_change_info", "Менять инфо группы"),
                    ];
                    let rows: Vec<El> = fields
                        .into_iter()
                        .map(|(key, label)| {
                            group_switch(
                                &format!("gperm-{key}-{chat_id}"),
                                label,
                                perms.get(key),
                                move |s: &mut State| s.toggle_chat_perm(chat_id, key),
                                t,
                            )
                        })
                        .collect();
                    out.push(card_with_title(
                        &format!("group-perms-card-{chat_id}"),
                        "Права участников",
                        rows,
                    ));
                }

                // Медленный режим (slow mode)
                let slow_pills: Vec<El> = [
                    (0, "Выкл"),
                    (10, "10с"),
                    (30, "30с"),
                    (60, "1м"),
                    (300, "5м"),
                    (900, "15м"),
                    (3600, "1ч"),
                ]
                .into_iter()
                .map(|(sec, lbl)| {
                    el().key(format!("slow-{chat_id}-{sec}"))
                        .role("button")
                        .label(format!("Медленный режим {lbl}"))
                        .px(8.0)
                        .h(26.0)
                        .radius(8.0)
                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                        .hover(tg_blue().alpha(0.28))
                        .center()
                        .on_press(move |s: &mut State| {
                            if let Some(td) = &s.td {
                                td.set_chat_slow_mode_delay(chat_id, sec);
                                s.toast(format!("Медленный режим: {lbl}"));
                            }
                        })
                        .child(text(lbl).font(TextStyle::new(11.0, 500.0)).color(t.text))
                })
                .collect();
                let mut slow_row = row().w_full().px(12.0).py(6.0).gap(5.0).wrap();
                for p in slow_pills {
                    slow_row = slow_row.child(p);
                }
                out.push(card_with_title(
                    &format!("slow-mode-card-{chat_id}"),
                    "Медленный режим",
                    vec![slow_row],
                ));

                // Пригласительные ссылки
                let my_uid = s.settings.me.as_ref().map(|m| m.id).unwrap_or(0);
                let mut inv_rows: Vec<El> = vec![row()
                    .w_full()
                    .px(12.0)
                    .py(4.0)
                    .gap(8.0)
                    .child(
                        el().key(format!("inv-load-{chat_id}"))
                            .role("button")
                            .label("Загрузить ссылки")
                            .grow(1.0)
                            .h(30.0)
                            .radius(8.0)
                            .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
                            .center()
                            .on_press(move |s: &mut State| {
                                if let Some(td) = &s.td {
                                    td.get_chat_invite_links(chat_id, my_uid, 30);
                                }
                            })
                            .child(text("Обновить").font(TextStyle::new(11.5, 500.0)).color(t.text)),
                    )
                    .child(
                        el().key(format!("inv-new-{chat_id}"))
                            .role("button")
                            .label("Создать ссылку")
                            .grow(1.0)
                            .h(30.0)
                            .radius(8.0)
                            .fill(tg_blue().alpha(0.24))
                            .hover(tg_blue().alpha(0.38))
                            .center()
                            .on_press(move |s: &mut State| {
                                if let Some(td) = &s.td {
                                    td.create_chat_invite_link(chat_id, "RunaGram", 0, 0, false);
                                    td.get_chat_invite_links(chat_id, my_uid, 30);
                                    s.toast("Ссылка создана".into());
                                }
                            })
                            .child(text("+ Создать").font(TextStyle::new(11.5, 600.0)).color(tg_blue())),
                    )];
                if let Some(links) = s.chat.invite_links.get(&chat_id) {
                    for (li, lnk) in links.iter().take(6).enumerate() {
                        let copy_url = lnk.invite_link.clone();
                        let rev_url = lnk.invite_link.clone();
                        let edit_url = lnk.invite_link.clone();
                        let edit_name = lnk.name.clone();
                        let edit_join_req = lnk.creates_join_request;
                        let label = if lnk.name.is_empty() {
                            lnk.invite_link.clone()
                        } else {
                            lnk.name.clone()
                        };
                        inv_rows.push(
                            row()
                                .key(format!("inv-row-{chat_id}-{li}"))
                                .w_full()
                                .px(12.0)
                                .py(6.0)
                                .gap(6.0)
                                .center_y()
                                .child(
                                    col()
                                        .grow(1.0)
                                        .shrink()
                                        .min_w(0.0)
                                        .child(
                                            text(label)
                                                .font(TextStyle::new(12.0, 500.0))
                                                .color(t.text)
                                                .truncate(),
                                        )
                                        .child(
                                            text(format!("{} чел.", lnk.member_count))
                                                .font(TextStyle::new(10.5, 400.0))
                                                .color(t.text_secondary),
                                        ),
                                )
                                .child(
                                    el().key(format!("inv-copy-{li}"))
                                        .role("button")
                                        .label("Копировать")
                                        .px(7.0)
                                        .h(24.0)
                                        .radius(6.0)
                                        .fill(tg_blue().alpha(0.2))
                                        .center()
                                        .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                                            tx.copy(&copy_url);
                                            s.toast("Ссылка скопирована".into());
                                        })
                                        .child(text("Копия").font(TextStyle::new(10.5, 600.0)).color(tg_blue())),
                                )
                                .child(
                                    el().key(format!("inv-edit-{li}"))
                                        .role("button")
                                        .label("Изменить ссылку")
                                        .px(7.0)
                                        .h(24.0)
                                        .radius(6.0)
                                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
                                        .center()
                                        .on_press(move |s: &mut State| {
                                            s.chat.invite_edit = Some(crate::state::InviteEditDraft {
                                                chat_id,
                                                link: edit_url.clone(),
                                                name: rune::TextEdit::new(&edit_name),
                                                limit: rune::TextEdit::new(""),
                                                creates_join_request: edit_join_req,
                                            });
                                        })
                                        .child(
                                            text("✎")
                                                .font(TextStyle::new(11.5, 600.0))
                                                .color(t.text_secondary),
                                        ),
                                )
                                .child(
                                    el().key(format!("inv-rev-{li}"))
                                        .role("button")
                                        .label("Отозвать")
                                        .px(7.0)
                                        .h(24.0)
                                        .radius(6.0)
                                        .fill(Color::srgba_u8(0xF0, 0x7A, 0x72, 0x1E))
                                        .center()
                                        .on_press(move |s: &mut State| {
                                            if let Some(td) = &s.td {
                                                td.revoke_chat_invite_link(chat_id, &rev_url);
                                                s.toast("Ссылка отозвана".into());
                                            }
                                        })
                                        .child(text("✕").font(TextStyle::new(10.5, 600.0)).color(Color::srgb_u8(0xF0, 0x7A, 0x72))),
                                ),
                        );
                    }
                }
                out.push(card_with_title(
                    &format!("invite-links-card-{chat_id}"),
                    "Пригласительные ссылки",
                    inv_rows,
                ));

                // Заявки на вступление
                let mut jr_rows: Vec<El> = vec![row().w_full().px(12.0).py(4.0).child(
                    el().key(format!("jreq-load-{chat_id}"))
                        .role("button")
                        .label("Проверить заявки")
                        .w_full()
                        .h(30.0)
                        .radius(8.0)
                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
                        .center()
                        .on_press(move |s: &mut State| {
                            if let Some(td) = &s.td {
                                td.get_chat_join_requests(chat_id, 30);
                            }
                        })
                        .child(text("Загрузить заявки").font(TextStyle::new(11.5, 500.0)).color(t.text)),
                )];
                if let Some(reqs) = s.chat.join_requests.get(&chat_id) {
                    for (ri, req) in reqs.iter().take(10).enumerate() {
                        let uid = req.user_id;
                        let uname = s
                            .profile
                            .user_names
                            .get(&uid)
                            .cloned()
                            .unwrap_or_else(|| format!("ID {uid}"));
                        jr_rows.push(
                            row()
                                .key(format!("jreq-row-{chat_id}-{ri}"))
                                .w_full()
                                .px(12.0)
                                .py(6.0)
                                .gap(6.0)
                                .center_y()
                                .child(
                                    text(uname)
                                        .font(TextStyle::new(12.0, 500.0))
                                        .color(t.text)
                                        .truncate()
                                        .grow(1.0)
                                        .shrink()
                                        .min_w(0.0),
                                )
                                .child(
                                    el().key(format!("jreq-ok-{uid}"))
                                        .role("button")
                                        .label("Принять")
                                        .px(7.0)
                                        .h(24.0)
                                        .radius(6.0)
                                        .fill(tg_blue().alpha(0.24))
                                        .center()
                                        .on_press(move |s: &mut State| {
                                            if let Some(td) = &s.td {
                                                td.process_chat_join_request(chat_id, uid, true);
                                                td.get_chat_join_requests(chat_id, 30);
                                            }
                                        })
                                        .child(text("✓").font(TextStyle::new(11.0, 700.0)).color(tg_blue())),
                                )
                                .child(
                                    el().key(format!("jreq-no-{uid}"))
                                        .role("button")
                                        .label("Отклонить")
                                        .px(7.0)
                                        .h(24.0)
                                        .radius(6.0)
                                        .fill(Color::srgba_u8(0xF0, 0x7A, 0x72, 0x1E))
                                        .center()
                                        .on_press(move |s: &mut State| {
                                            if let Some(td) = &s.td {
                                                td.process_chat_join_request(chat_id, uid, false);
                                                td.get_chat_join_requests(chat_id, 30);
                                            }
                                        })
                                        .child(text("✕").font(TextStyle::new(11.0, 700.0)).color(Color::srgb_u8(0xF0, 0x7A, 0x72))),
                                ),
                        );
                    }
                }
                out.push(card_with_title(
                    &format!("join-requests-card-{chat_id}"),
                    "Заявки на вступление",
                    jr_rows,
                ));
            }
        }

        if !s.profile.chat_status.is_empty() {
            let is_err = s.profile.chat_status.starts_with("Ошибка");
            out.push(
                text(s.profile.chat_status.clone())
                    .key("profile-chat-status")
                    .font(type_::LABEL)
                    .color(if is_err {
                        Color::srgb_u8(0xF0, 0x7A, 0x72)
                    } else {
                        tg_blue()
                    })
                    .px(8.0),
            );
        }

        let gi = s.profile.group_full_profiles.get(&chat_id);
        let count = gi.map(|g| g.member_count).unwrap_or(0);
        let is_channel = gm.map(|m| m.is_channel).unwrap_or(false);
        let can_get_members = gi.map(|g| g.can_get_members).unwrap_or(false);
        let has_cached_members = s
            .profile
            .group_members
            .get(&chat_id)
            .is_some_and(|m| !m.is_empty());
        let open = s.profile.group_members_open;
        if !is_channel || can_get_members || has_cached_members {
            out.push(
            row()
                .key(format!("members-toggle-{chat_id}"))
                .role("button")
                .label("Участники")
                .w_full()
                .h(44.0)
                .px(14.0)
                .radius(10.0)
                .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                .motion(motion::SNAPPY)
                .center_y()
                .on_press(|s: &mut State| s.toggle_group_members_section())
                .child(
                    text(if count > 0 {
                        format!("Участники · {count}")
                    } else {
                        "Участники".into()
                    })
                    .font(type_::LABEL)
                    .color(t.text),
                )
                .child(el().grow(1.0))
                .child(
                    text(if open { "Скрыть" } else { "Показать" })
                        .font(type_::LABEL)
                        .color(tg_blue()),
                ),
        );
        if open {
            let members = s
                .profile
                .group_members
                .get(&chat_id)
                .cloned()
                .unwrap_or_default();
            let rows: Vec<El> = if members.is_empty() {
                let hidden = s
                    .profile
                    .group_full_profiles
                    .get(&chat_id)
                    .is_some_and(|g| g.has_hidden_members);
                vec![text(if hidden {
                    "Список участников скрыт администраторами"
                } else {
                    "Загрузка участников…"
                })
                    .key("members-loading")
                    .font(type_::LABEL)
                    .color(t.text_secondary)
                    .px(14.0)
                    .py(10.0)]
            } else {
                members
                    .iter()
                    .take(50)
                    .map(|m| member_row(s, t, m.user_id, &m.role))
                    .collect()
            };
            out.push(
                col()
                    .key(format!("members-card-{chat_id}"))
                    .w_full()
                    .gap(2.0)
                    .radius(10.0)
                    .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
                    .children(rows),
            );
        }
        }
    } else if !s.profile.chat_status.is_empty() {
        let is_err = s.profile.chat_status.starts_with("Ошибка");
        out.push(
            text(s.profile.chat_status.clone())
                .key("profile-chat-status-private")
                .font(type_::LABEL)
                .color(if is_err {
                    Color::srgb_u8(0xF0, 0x7A, 0x72)
                } else {
                    tg_blue()
                })
                .px(8.0),
        );
    }
    out
}

fn card_with_title(key: &str, title: &str, rows: Vec<El>) -> El {
    let mut c = col()
        .key(key.to_string())
        .w_full()
        .gap(2.0)
        .radius(10.0)
        .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x05))
        .child(
            text(title.to_string())
                .font(TextStyle::new(12.0, 600.0))
                .color(tg_blue())
                .px(14.0)
                .pt(10.0)
                .pb(4.0),
        );
    for r in rows {
        c = c.child(r);
    }
    c.pb(6.0)
}

fn group_switch<F: Fn(&mut State) + 'static>(
    key: &str,
    label: &str,
    on: bool,
    flip: F,
    t: Theme,
) -> El {
    let (w, h, k) = (34.0, 20.0, 16.0);
    row()
        .key(key.to_string())
        .role("switch")
        .label(label.to_string())
        .checked(on)
        .w_full()
        .h(42.0)
        .px(14.0)
        .center_y()
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06))
        .motion(motion::SNAPPY)
        .on_press(flip)
        .child(text(label.to_string()).font(type_::LABEL).color(t.text))
        .child(el().grow(1.0))
        .child(
            el().size(w, h)
                .radius(h / 2.0)
                .fill(if on {
                    tg_blue()
                } else {
                    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1C)
                })
                .child(
                    el().size(k, k)
                        .radius(k / 2.0)
                        .absolute(if on { w - k - 2.0 } else { 2.0 }, 2.0)
                        .fill(Color::WHITE),
                ),
        )
}

fn member_row(s: &State, t: Theme, user_id: i64, role: &str) -> El {
    let name = s
        .profile
        .user_names
        .get(&user_id)
        .filter(|n| !n.is_empty())
        .cloned()
        .or_else(|| {
            s.profile
                .user_identities
                .get(&user_id)
                .map(|i| format!("{} {}", i.0, "").trim().to_string())
                .filter(|n| !n.is_empty())
        })
        .unwrap_or_else(|| format!("ID {user_id}"));
    let initial = name.chars().next().unwrap_or('?').to_uppercase().to_string();
    let (role_lbl, role_col) = match role {
        "creator" => ("Владелец".to_string(), tg_blue()),
        "admin" => ("Админ".to_string(), tg_blue()),
        "restricted" => ("Ограничен".to_string(), t.text_secondary),
        "banned" => ("Забанен".to_string(), Color::srgb_u8(0xF0, 0x7A, 0x72)),
        _ => (String::new(), t.text_secondary),
    };
    let mut r = row()
        .key(format!("gm-{user_id}"))
        .w_full()
        .h(46.0)
        .px(12.0)
        .gap(10.0)
        .center_y()
        .child(
            el().size(30.0, 30.0)
                .radius(15.0)
                .fill(tg_blue().alpha(0.7))
                .center()
                .child(text(initial).font(type_::LABEL).color(Color::WHITE)),
        )
        .child(text(name).font(type_::LABEL).color(t.text).truncate())
        .child(el().grow(1.0));
    if !role_lbl.is_empty() {
        r = r.child(text(role_lbl).font(type_::LABEL).color(role_col));
    }
    if role != "creator"
        && let Some(cid) = s.chat.selected_chat
    {
        let is_banned = role == "banned";
        r = r.child(
            el().key(format!("gm-mod-{user_id}"))
                .role("button")
                .label(if is_banned { "Разбанить" } else { "Забанить" })
                .h(24.0)
                .px(8.0)
                .radius(6.0)
                .fill(if is_banned {
                    tg_blue().alpha(0.2)
                } else {
                    Color::srgba_u8(0xF0, 0x7A, 0x72, 0x1E)
                })
                .hover(if is_banned {
                    tg_blue().alpha(0.35)
                } else {
                    Color::srgba_u8(0xF0, 0x7A, 0x72, 0x35)
                })
                .center()
                .on_press(move |s: &mut State| {
                    if let Some(td) = &s.td {
                        if is_banned {
                            td.unban_chat_member(cid, user_id);
                            s.toast("Пользователь разбанен".into());
                        } else {
                            td.ban_chat_member(cid, user_id);
                            s.toast("Пользователь забанен".into());
                        }
                    }
                })
                .child(
                    text(if is_banned { "Разбан" } else { "Бан" })
                        .font(rune::TextStyle::new(10.5, 600.0))
                        .color(if is_banned {
                            tg_blue()
                        } else {
                            Color::srgb_u8(0xF0, 0x7A, 0x72)
                        }),
                ),
        );
    }
    r
}
