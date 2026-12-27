use crate::format;
use crate::sidebar::with_online_dot;
use crate::state::{State, tg_blue};
use crate::tdlib::{ChatMessage, GiftItem, GroupMeta, ProfileTab};
use rune::tok::{Theme, motion, type_};
use rune::{
    Color, El, GrowthSpec, LineCap, ScrollSpec, Shape, SurfaceFit, TextStyle, Transition, col, el,
    open_path, row, text, text_input,
};

pub fn profile_panel(s: &State, t: Theme, chat_id: i64) -> Option<El> {
    let chat = s.sidebar.chats.get(&chat_id)?;
    let avatar_size = 112.0;
    let avatar_el = if let Some(path) = &chat.photo_path
        && let Some(decoded) = s.media.images.get(path, true)
    {
        el().size(avatar_size, avatar_size)
            .radius(avatar_size * 0.5)
            .clip_rounded(avatar_size * 0.5)
            .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
    } else {
        let initial = chat
            .title
            .chars()
            .next()
            .unwrap_or('?')
            .to_uppercase()
            .to_string();
        el().size(avatar_size, avatar_size)
            .radius(avatar_size * 0.5)
            .fill(tg_blue())
            .center()
            .child(text(initial).font(type_::TITLE).color(Color::WHITE))
    };

    let group_info = s.profile.group_full_profiles.get(&chat_id);
    let user_full = chat
        .user_id
        .and_then(|uid| s.profile.user_full_profiles.get(&uid));
    let identity = chat
        .user_id
        .and_then(|uid| s.profile.user_identities.get(&uid));

    let status_text = if let Some(uid) = chat.user_id {
        s.profile.user_statuses
            .get(&uid)
            .cloned()
            .unwrap_or_else(|| "был(а) недавно".into())
    } else {
        let gm = s.profile.group_meta.get(&chat_id);
        let is_channel = chat.is_channel || gm.is_some_and(|m| m.is_channel);
        let is_forum = chat.is_forum || gm.is_some_and(|m| m.is_forum);
        let count = group_info.map(|g| g.member_count).unwrap_or(0);
        if is_channel {
            if count > 0 {
                format!("Канал · {count} подписчиков")
            } else {
                "Канал".into()
            }
        } else if is_forum {
            if count > 0 {
                format!("Форум · {count} участников")
            } else {
                "Форум".into()
            }
        } else if count > 0 {
            format!("Группа · {count} участников")
        } else {
            "Группа".into()
        }
    };
    let is_online = status_text == "в сети";
    let avatar_el = with_online_dot(
        avatar_el,
        avatar_size,
        is_online,
        Color::srgb_u8(0x1C, 0x1E, 0x24),
    );

    let bio = user_full
        .map(|u| u.bio.as_str())
        .filter(|b| !b.is_empty())
        .or_else(|| {
            chat.user_id
                .and_then(|uid| s.profile.user_bios.get(&uid).map(String::as_str))
                .filter(|b| !b.is_empty())
        })
        .or_else(|| group_info.map(|g| g.description.as_str()).filter(|b| !b.is_empty()))
        .unwrap_or("");
    let group_meta = s.profile.group_meta.get(&chat_id);
    let username = if chat.user_id.is_some() {
        identity.map(|i| i.0.as_str()).unwrap_or("")
    } else {
        group_meta.map(|m| m.username.as_str()).unwrap_or("")
    };
    let phone = identity.map(|i| i.1.as_str()).unwrap_or("");
    let birthdate = user_full.map(|u| u.birthdate.as_str()).unwrap_or("");

    let muted = chat.notif.muted();
    let is_group = chat.user_id.is_none();
    let mut header_actions = row()
        .w_full()
        .max_w(780.0)
        .gap(8.0)
        .child(action_btn(
            "profile-act-chat",
            "Открыть чат",
            chat_icon(t.text),
            t,
            true,
            |s: &mut State| s.profile.open = false,
        ))
        .child(action_btn(
            "profile-act-mute",
            if muted { "Без звука" } else { "Звук вкл" },
            bell_icon(if !muted { t.text } else { t.text_secondary }),
            t,
            !muted,
            move |s: &mut State| s.toggle_chat_notif_mute(chat_id),
        ));
    if is_group {
        let is_member = group_meta.map(GroupMeta::is_member).unwrap_or(true);
        header_actions = header_actions.child(action_btn(
            "profile-act-member",
            if is_member { "Покинуть" } else { "Вступить" },
            info_icon(if !is_member { t.text } else { t.text_secondary }),
            t,
            !is_member,
            move |s: &mut State| s.toggle_chat_membership(chat_id),
        ));
        if let Some(linked) = group_info.and_then(|g| g.linked_chat_id) {
            header_actions = header_actions.child(action_btn(
                "profile-act-discussion",
                "Обсуждение",
                chat_icon(t.text),
                t,
                false,
                move |s: &mut State| s.open_discussion_chat(linked),
            ));
        }
        if let Some(link) = group_info
            .map(|g| g.invite_link.clone())
            .filter(|l| !l.is_empty())
        {
            header_actions = header_actions.child(action_btn_tx(
                "profile-act-invite",
                "Ссылка",
                at_icon(t.text),
                t,
                false,
                move |s: &mut State, tx: &mut rune::Tx| {
                    s.profile.chat_status = "Ссылка скопирована".into();
                    tx.copy(link.clone());
                },
            ));
        }
    } else if !username.is_empty() {
        let uname_copy = username.to_string();
        header_actions = header_actions.child(action_btn_tx(
            "profile-act-copy-uname",
            "@username",
            at_icon(t.text),
            t,
            false,
            move |s: &mut State, tx: &mut rune::Tx| {
                s.profile.chat_status = "Имя пользователя скопировано".into();
                tx.copy(format!("@{uname_copy}"));
            },
        ));
    }

    let hero = col()
        .w_full()
        .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
        .pt(12.0)
        .pb(20.0)
        .px(24.0)
        .gap(14.0)
        .items_center()
        .child(
            row()
                .w_full()
                .max_w(780.0)
                .justify_start()
                .child(
                    el().key("profile-close")
                        .role("button")
                        .label("Назад к чату")
                        .size(34.0, 34.0)
                        .radius(17.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .press_scale(0.92)
                        .motion(motion::SNAPPY)
                        .center()
                        .child(back_icon(t.text))
                        .on_press(|s: &mut State| s.profile.open = false),
                ),
        )
        .child(avatar_el)
        .child(
            col()
                .w_full()
                .gap(4.0)
                .center()
                .child(
                    text(chat.title.clone())
                        .font(type_::TITLE)
                        .color(t.text)
                        .truncate(),
                )
                .child(text(status_text).font(type_::LABEL).color(if is_online {
                    tg_blue()
                } else {
                    t.text_secondary
                })),
        )
        .child(header_actions);

    let mut content = col()
        .w_full()
        .max_w(780.0)
        .gap(8.0)
        .px(24.0)
        .pt(16.0)
        .pb(28.0);

    if !bio.is_empty() {
        content = content.child(info_card(
            "profile-info-bio",
            if is_group { "Описание" } else { "О себе" },
            bio,
            info_icon(t.text_secondary),
            t,
            false,
        ));
    }
    if !phone.is_empty() {
        let formatted = format_phone(phone);
        content = content.child(info_card(
            "profile-info-phone",
            "Телефон",
            &formatted,
            phone_icon(t.text_secondary),
            t,
            false,
        ));
    }
    if !username.is_empty() {
        content = content.child(info_card(
            "profile-info-username",
            "Имя пользователя",
            &format!("@{username}"),
            at_icon(t.text_secondary),
            t,
            true,
        ));
    }
    let collectibles: Option<&Vec<String>> = if let Some(uid) = chat.user_id {
        s.profile.user_collectibles.get(&uid)
    } else if let Some(sgid) = chat.supergroup_id {
        s.profile.group_collectibles.get(&sgid)
    } else {
        None
    };
    if let Some(names) = collectibles
        && !names.is_empty()
    {
        let mut pills = row().w_full().gap(6.0).wrap();
        for n in names {
            let copy_u = format!("@{n}");
            pills = pills.child(
                row()
                    .key(format!("nft-uname-{n}"))
                    .role("button")
                    .label(format!("NFT юзернейм @{n}"))
                    .px(10.0)
                    .h(26.0)
                    .gap(5.0)
                    .radius(13.0)
                    .fill(tg_blue().alpha(0.16))
                    .border(1.0, tg_blue().alpha(0.4))
                    .hover(tg_blue().alpha(0.26))
                    .center_y()
                    .on_press(move |_s: &mut State, tx: &mut rune::Tx| {
                        let _ = tx.copy(&copy_u);
                    })
                    .child(
                        text(format!("@{n}"))
                            .font(TextStyle::new(12.0, 600.0))
                            .color(tg_blue()),
                    )
                    .child(
                        el().px(4.0)
                            .h(14.0)
                            .radius(4.0)
                            .fill(tg_blue().alpha(0.32))
                            .center()
                            .child(
                                text("NFT")
                                    .font(TextStyle::new(9.0, 700.0))
                                    .color(Color::WHITE),
                            ),
                    ),
            );
        }
        content = content.child(
            col()
                .w_full()
                .max_w(780.0)
                .px(14.0)
                .py(10.0)
                .gap(6.0)
                .radius(10.0)
                .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
                .child(
                    text("Коллекционные юзернеймы (NFT)")
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                )
                .child(pills),
        );
    }
    if !birthdate.is_empty() {
        content = content.child(info_card(
            "profile-info-birthdate",
            "День рождения",
            birthdate,
            cake_icon(t.text_secondary),
            t,
            false,
        ));
    }

    for el_sec in chat_extra_sections(s, t, chat_id, chat.notif.show_preview, !chat.notif.disable_mention_notifications, !chat.notif.disable_pinned_message_notifications, chat.notif.muted(), is_group) {
        content = content.child(el_sec);
    }

    if is_group
        && let Some(gi) = group_info
    {
        if gi.slow_mode_delay > 0 {
            content = content.child(info_card(
                "profile-info-slowmode",
                "Медленный режим",
                &format!("Не чаще чем раз в {} сек", gi.slow_mode_delay),
                info_icon(t.text_secondary),
                t,
                false,
            ));
        }
        if gi.admin_count > 0 {
            content = content.child(info_card(
                "profile-info-admins",
                "Администраторы",
                &gi.admin_count.to_string(),
                info_icon(t.text_secondary),
                t,
                false,
            ));
        }
    }

    let tabs = [
        ProfileTab::Gifts,
        ProfileTab::Media,
        ProfileTab::Files,
        ProfileTab::Voice,
        ProfileTab::Links,
    ];
    let mut tab_bar = row().key("profile-tabs").gap(6.0).pt(8.0).pb(6.0).center();
    for tab in tabs {
        let active = s.profile.profile_tab == tab;
        tab_bar = tab_bar.child(
            el().key(format!("ptab-{}", tab.key()))
                .role("button")
                .label(tab.label())
                .h(30.0)
                .px(14.0)
                .radius(15.0)
                .fill(if active {
                    tg_blue().alpha(0.22)
                } else {
                    Color::TRANSPARENT
                })
                .hover(if active {
                    tg_blue().alpha(0.28)
                } else {
                    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A)
                })
                .press_scale(0.95)
                .motion(motion::SNAPPY)
                .center()
                .child(text(tab.label()).font(type_::LABEL).color(if active {
                    tg_blue()
                } else {
                    t.text_secondary
                }))
                .on_press(move |s: &mut State| s.set_profile_tab(tab)),
        );
    }
    content = content.child(row().key("profile-tabs-row").w_full().center().child(tab_bar));

    let tab_content = match s.profile.profile_tab {
        ProfileTab::Gifts => gifts_grid(s, t, chat_id),
        ProfileTab::Media => media_grid(s, t, chat_id),
        ProfileTab::Files => files_list(s, t, chat_id),
        ProfileTab::Voice => voice_list(s, t, chat_id),
        ProfileTab::Links => links_list(s, t, chat_id),
    };
    content = content.child(
        col()
            .key(format!("profile-tab-content-{}", s.profile.profile_tab.key()))
            .w_full()
            .min_w(0.0)
            .child(tab_content),
    );

    Some(
        col()
            .key(format!("profile-panel-{chat_id}"))
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .h_full()
            .min_h(0.0)
            .fill(Color::srgb_u8(0x13, 0x15, 0x1B))
            .transition(Transition::opacity())
            .motion(motion::SNAPPY)
            .child(
                col()
                    .key("profile-scroll")
                    .w_full()
                    .grow(1.0)
                    .shrink()
                    .min_h(0.0)
                    .scroll(ScrollSpec {
                        stick_bottom: false,
                    })
                    .child(
                        col()
                            .w_full()
                            .items_center()
                            .child(hero)
                            .child(content),
                    ),
            ),
    )
}

fn action_btn<F: Fn(&mut State) + 'static>(
    key: &'static str,
    label: &'static str,
    icon: El,
    t: Theme,
    primary: bool,
    on_press: F,
) -> El {
    col()
        .key(key)
        .role("button")
        .label(label)
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h(58.0)
        .gap(5.0)
        .radius(10.0)
        .continuous_corners()
        .fill(if primary {
            tg_blue().alpha(0.18)
        } else {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06)
        })
        .border(
            1.0,
            if primary {
                tg_blue().alpha(0.35)
            } else {
                Color::TRANSPARENT
            },
        )
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
        .press_scale(0.96)
        .motion(motion::SNAPPY)
        .center()
        .on_press(on_press)
        .child(icon)
        .child(
            text(label.to_string())
                .font(type_::LABEL)
                .color(if primary { t.text } else { t.text_secondary })
                .truncate(),
        )
}

fn action_btn_tx<F: Fn(&mut State, &mut rune::Tx) + 'static>(
    key: &'static str,
    label: &'static str,
    icon: El,
    t: Theme,
    primary: bool,
    on_press: F,
) -> El {
    action_btn_el_base(key, label, t, primary)
        .on_press(on_press)
        .child(icon)
        .child(
            text(label.to_string())
                .font(type_::LABEL)
                .color(if primary { t.text } else { t.text_secondary })
                .truncate(),
        )
}

fn action_btn_el_base(key: &'static str, label: &str, _t: Theme, primary: bool) -> El {
    col()
        .key(key)
        .role("button")
        .label(label.to_string())
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h(58.0)
        .gap(5.0)
        .radius(10.0)
        .continuous_corners()
        .fill(if primary {
            tg_blue().alpha(0.18)
        } else {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06)
        })
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
        .press_scale(0.96)
        .motion(motion::SNAPPY)
        .center()
}

fn chat_extra_sections(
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
        let can_edit = gm.map(|m| m.can_change_info).unwrap_or(false);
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
                            text("Название")
                                .font(type_::LABEL)
                                .color(t.text_secondary),
                        )
                        .child(
                            text_input(&s.profile.group_title_input, type_::BODY)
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
                vec![text("Загрузка участников…")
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
    r
}

fn info_card(key: &'static str, label: &str, value: &str, icon: El, t: Theme, accent: bool) -> El {
    row()
        .key(key)
        .w_full()
        .min_w(0.0)
        .px(16.0)
        .py(12.0)
        .gap(16.0)
        .radius(10.0)
        .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
        .center_y()
        .child(icon)
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .gap(2.0)
                .child(
                    text(value.to_string())
                        .font(type_::BODY)
                        .color(if accent { tg_blue() } else { t.text }),
                )
                .child(
                    text(label.to_string())
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                ),
        )
}

fn format_phone(raw: &str) -> String {
    let digits: String = raw.chars().filter(char::is_ascii_digit).collect();
    if digits.len() == 11 && (digits.starts_with('7') || digits.starts_with('8')) {
        format!(
            "+7 {} {} {} {}",
            &digits[1..4],
            &digits[4..7],
            &digits[7..9],
            &digits[9..11]
        )
    } else if raw.starts_with('+') {
        raw.to_string()
    } else {
        format!("+{raw}")
    }
}

fn gifts_grid(s: &State, t: Theme, chat_id: i64) -> El {
    let Some((_, list)) = s.profile.gifts.get(&chat_id) else {
        return empty_state("Подарков пока нет", t);
    };
    if list.is_empty() {
        return empty_state("Подарков пока нет", t);
    }
    s.media.lottie.begin_visible_frame();
    let row_count = list.len().div_ceil(5);
    col()
        .key(format!("gifts-vgrid-{chat_id}"))
        .w_full()
        .min_w(0.0)
        .gap(8.0)
        .growth(GrowthSpec::default())
        .virtual_rows(
            row_count,
            120.0,
            move |_s: &State, row_idx| format!("gift-row-{chat_id}-{row_idx}").into(),
            move |s: &State, row_idx| {
                let Some((_, list)) = s.profile.gifts.get(&chat_id) else {
                    return el().h(112.0);
                };
                let start = row_idx * 5;
                let end = (start + 5).min(list.len());
                let t = rune::tok::theme(true);
                let mut r = row().w_full().min_w(0.0).gap(8.0);
                for (offset, g) in list[start..end].iter().enumerate() {
                    let idx = start + offset;
                    r = r.child(gift_card(s, t, g, idx));
                }
                for _ in (end - start)..5 {
                    r = r.child(el().grow(1.0).shrink().min_w(0.0));
                }
                r
            },
        )
}

fn gift_card(s: &State, t: Theme, g: &GiftItem, idx: usize) -> El {
    if let Some(p) = &g.sticker_path {
        s.media.lottie.note_visible(p);
    }
    let visual = if let Some(p) = &g.sticker_path
        && let Some(pix) = s.media.lottie.pixels(p)
    {
        el().size(64.0, 64.0).pixels_fit(pix, SurfaceFit::Fit)
    } else if let Some(p) = &g.thumb_path
        && let Some(decoded) = s.media.images.get(p, true).or_else(|| s.media.images.get(p, false))
    {
        el().size(64.0, 64.0)
            .radius(10.0)
            .clip_rounded(10.0)
            .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
    } else {
        el().size(64.0, 64.0)
            .center()
            .child(text(g.emoji.clone()).font(type_::TITLE).color(t.text))
    };
    let live = g
        .sticker_path
        .as_ref()
        .is_some_and(|p| s.media.lottie.pixels(p).is_some());
    let visual = visual.key(if live {
        "gift-visual-live"
    } else {
        "gift-visual-static"
    });

    let badge = if g.is_upgraded && g.number > 0 {
        format!("#{}", g.number)
    } else if g.star_count > 0 {
        format!("★ {}", g.star_count)
    } else {
        g.title.clone()
    };

    let mut card = col()
        .key(format!("gift-{idx}"))
        .role("button")
        .label(g.title.clone())
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h(112.0)
        .padding(8.0)
        .gap(6.0)
        .radius(10.0)
        .press_scale(0.96)
        .motion(motion::SNAPPY)
        .center()
        .on_press(move |s: &mut State| {
            s.profile.selected_gift = Some(idx);
        });
    if let (Some(c1), Some(c2)) = (g.backdrop_center_rgb, g.backdrop_edge_rgb) {
        let to_c = |rgb: u32| {
            Color::srgb_u8(
                ((rgb >> 16) & 0xFF) as u8,
                ((rgb >> 8) & 0xFF) as u8,
                (rgb & 0xFF) as u8,
            )
        };
        card = card.linear_gradient(std::f32::consts::PI, [(0.0, to_c(c1)), (1.0, to_c(c2))]);
    } else {
        card = card
            .fill(if g.is_upgraded {
                tg_blue().alpha(0.14)
            } else {
                Color::srgb_u8(0x1C, 0x1E, 0x24)
            })
            .hover(if g.is_upgraded {
                tg_blue().alpha(0.22)
            } else {
                Color::srgb_u8(0x23, 0x26, 0x2E)
            });
    }
    card.child(visual).child(
        text(badge)
            .font(type_::LABEL)
            .color(if g.is_upgraded {
                    tg_blue()
                } else {
                    t.text_secondary
                })
                .truncate(),
        )
}

fn tab_messages<'a>(s: &'a State, chat_id: i64, tab: ProfileTab) -> Vec<&'a ChatMessage> {
    if let Some(items) = s.profile.profile_tab_items.get(&(chat_id, tab))
        && !items.is_empty()
    {
        return items.iter().collect();
    }
    let Some(msgs) = s.chat.messages.get(&chat_id) else {
        return Vec::new();
    };
    msgs.iter()
        .rev()
        .filter(|m| match tab {
            ProfileTab::Media => {
                matches!(m.media_kind.as_deref(), Some("photo" | "video" | "gif"))
            }
            ProfileTab::Files => {
                m.media_kind.as_deref() == Some("document") || m.file_name.is_some()
            }
            ProfileTab::Voice => m.media_kind.as_deref() == Some("voice"),
            ProfileTab::Links => extract_urls(&m.text).into_iter().next().is_some(),
            ProfileTab::Gifts => false,
        })
        .collect()
}

fn media_grid(s: &State, t: Theme, chat_id: i64) -> El {
    let items = tab_messages(s, chat_id, ProfileTab::Media);
    if items.is_empty() {
        return empty_state("Нет медиафайлов", t);
    }
    let mut grid = col().w_full().min_w(0.0).gap(6.0);
    for chunk in items.chunks(5) {
        let mut r = row().w_full().min_w(0.0).gap(6.0);
        for m in chunk {
            let path = m.photo_path.clone();
            let mut tile = el()
                .key(format!("pmedia-{}", m.id))
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .h(112.0)
                .radius(8.0)
                .clip_rounded(8.0)
                .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
                .center();
            if let Some(p) = &path
                && let Some(decoded) = s.media.images.get(p, false)
            {
                tile = tile.pixels_fit(&decoded.pixels, SurfaceFit::Fit);
            } else {
                let lbl = match m.media_kind.as_deref() {
                    Some("video") => "Видео",
                    Some("gif") => "GIF",
                    _ => "Фото",
                };
                tile = tile.child(text(lbl).font(type_::LABEL).color(t.text_secondary));
            }
            if let Some(p) = path {
                tile = tile.on_press(move |s: &mut State| {
                    s.media.lightbox_path = Some(p.clone());
                });
            }
            r = r.child(tile);
        }
        for _ in chunk.len()..5 {
            r = r.child(el().grow(1.0).shrink().min_w(0.0));
        }
        grid = grid.child(r);
    }
    grid
}

fn files_list(s: &State, t: Theme, chat_id: i64) -> El {
    let items = tab_messages(s, chat_id, ProfileTab::Files);
    if items.is_empty() {
        return empty_state("Нет файлов", t);
    }
    let mut list = col().w_full().gap(6.0);
    for m in items {
        let name = m.file_name.clone().unwrap_or_else(|| "Документ".into());
        let ext = name
            .rsplit('.')
            .next()
            .filter(|e| e.len() <= 4 && !e.is_empty())
            .unwrap_or("FILE")
            .to_uppercase();
        let meta = m
            .file_size
            .map(format::format_size)
            .unwrap_or_else(|| format::format_time(m.date));
        let fid = m.photo_file_id;
        let path = m.photo_path.clone();
        list = list.child(
            row()
                .key(format!("pfile-{}", m.id))
                .role("button")
                .label(name.clone())
                .w_full()
                .padding(10.0)
                .gap(12.0)
                .radius(10.0)
                .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
                .hover(Color::srgb_u8(0x23, 0x26, 0x2E))
                .press_scale(0.99)
                .motion(motion::SNAPPY)
                .center_y()
                .on_press(move |s: &mut State| {
                    s.open_document(fid, path.clone());
                })
                .child(
                    el().size(40.0, 40.0)
                        .radius(20.0)
                        .fill(tg_blue())
                        .center()
                        .child(text(ext).font(type_::LABEL).color(Color::WHITE)),
                )
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(2.0)
                        .child(text(name).font(type_::BODY).color(t.text).truncate())
                        .child(
                            text(meta)
                                .font(type_::LABEL)
                                .color(t.text_secondary)
                                .truncate(),
                        ),
                ),
        );
    }
    list
}

fn voice_list(s: &State, t: Theme, chat_id: i64) -> El {
    let items = tab_messages(s, chat_id, ProfileTab::Voice);
    if items.is_empty() {
        return empty_state("Нет голосовых сообщений", t);
    }
    let mut list = col().w_full().gap(6.0);
    for m in items {
        let secs = m.duration.unwrap_or(0);
        let dur = format!("{}:{:02}", secs / 60, secs % 60);
        let meta = format!("{} · {}", dur, format::format_time(m.date));
        let fid = m.photo_file_id;
        let path = m.photo_path.clone();
        list = list.child(
            row()
                .key(format!("pvoice-{}", m.id))
                .role("button")
                .label(format!("Голосовое сообщение {dur}"))
                .w_full()
                .padding(10.0)
                .gap(12.0)
                .radius(10.0)
                .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
                .hover(Color::srgb_u8(0x23, 0x26, 0x2E))
                .press_scale(0.99)
                .motion(motion::SNAPPY)
                .center_y()
                .on_press(move |s: &mut State| {
                    s.open_document(fid, path.clone());
                })
                .child(
                    el().size(40.0, 40.0)
                        .radius(20.0)
                        .fill(tg_blue())
                        .center()
                        .child(text("▶").font(type_::LABEL).color(Color::WHITE)),
                )
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(2.0)
                        .child(
                            text("Голосовое сообщение")
                                .font(type_::BODY)
                                .color(t.text),
                        )
                        .child(text(meta).font(type_::LABEL).color(t.text_secondary)),
                ),
        );
    }
    list
}

fn links_list(s: &State, t: Theme, chat_id: i64) -> El {
    let items = tab_messages(s, chat_id, ProfileTab::Links);
    let mut urls = Vec::new();
    for m in items {
        for u in extract_urls(&m.text) {
            urls.push((m.id, u, format::format_time(m.date)));
        }
    }
    if urls.is_empty() {
        return empty_state("Нет ссылок", t);
    }
    let mut list = col().w_full().gap(6.0);
    for (i, (mid, url, time)) in urls.into_iter().enumerate() {
        let url_open = url.clone();
        list = list.child(
            col()
                .key(format!("plink-{mid}-{i}"))
                .role("button")
                .label(url.clone())
                .w_full()
                .padding(12.0)
                .gap(2.0)
                .radius(10.0)
                .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
                .hover(Color::srgb_u8(0x23, 0x26, 0x2E))
                .press_scale(0.99)
                .motion(motion::SNAPPY)
                .on_press(move |_s: &mut State| {
                    let _ = open_path(&url_open);
                })
                .child(text(url).font(type_::BODY).color(tg_blue()).truncate())
                .child(text(time).font(type_::LABEL).color(t.text_secondary)),
        );
    }
    list
}

fn empty_state(label: &str, t: Theme) -> El {
    el().w_full().py(28.0).center().child(
        text(label.to_string())
            .font(type_::LABEL)
            .color(t.text_secondary),
    )
}

fn extract_urls(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for word in text.split_whitespace() {
        let clean = word.trim_matches(|c: char| {
            matches!(c, ',' | '.' | ')' | '(' | ']' | '[' | '"' | '\'')
        });
        if clean.starts_with("https://") || clean.starts_with("http://") {
            out.push(clean.to_string());
        }
    }
    out
}

fn back_icon(color: Color) -> El {
    let s = Shape::new().stroke_svg("M12 4 L6 10 L12 16", 1.8, LineCap::Round, color);
    el().size(20.0, 20.0).shape(s)
}

fn chat_icon(color: Color) -> El {
    let s = Shape::new().stroke_svg(
        "M3.5 5.0 C3.5 4.2 4.2 3.5 5.0 3.5 L15.0 3.5 C15.8 3.5 16.5 4.2 16.5 5.0 L16.5 12.0 C16.5 12.8 15.8 13.5 15.0 13.5 L8.0 13.5 L4.5 16.5 L4.5 13.5 L5.0 13.5 C4.2 13.5 3.5 12.8 3.5 12.0 Z",
        1.4,
        LineCap::Round,
        color,
    );
    el().size(18.0, 18.0).shape(s)
}

fn phone_icon(color: Color) -> El {
    let s = Shape::new().stroke_svg(
        "M5.5 3.5 L8.0 3.5 L9.2 6.8 L7.3 8.0 C8.2 10.0 10.0 11.8 12.0 12.7 L13.2 10.8 L16.5 12.0 L16.5 14.5 C16.5 15.6 15.6 16.5 14.5 16.5 C8.5 16.2 3.8 11.5 3.5 5.5 C3.5 4.4 4.4 3.5 5.5 3.5 Z",
        1.4,
        LineCap::Round,
        color,
    );
    el().size(18.0, 18.0).shape(s)
}

fn bell_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M10.0 3.0 C7.5 3.0 5.5 5.0 5.5 7.5 L5.5 11.5 L4.0 13.5 L16.0 13.5 L14.5 11.5 L14.5 7.5 C14.5 5.0 12.5 3.0 10.0 3.0 Z",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M8.2 15.8 C8.7 16.5 9.3 16.8 10.0 16.8 C10.7 16.8 11.3 16.5 11.8 15.8", 1.4, LineCap::Round, color);
    el().size(18.0, 18.0).shape(s)
}

fn info_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M10.0 2.8 A7.2 7.2 0 1 0 10.0 17.2 A7.2 7.2 0 1 0 10.0 2.8",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M10.0 9.0 L10.0 13.8", 1.5, LineCap::Round, color)
        .stroke_svg("M10.0 6.2 L10.0 6.4", 1.8, LineCap::Round, color);
    el().size(20.0, 20.0).shape(s)
}

fn at_icon(color: Color) -> El {
    let s = Shape::new().stroke_svg(
        "M13.2 10.0 A3.2 3.2 0 1 0 10.0 13.2 C11.8 13.2 13.2 11.8 13.2 10.0 L13.2 11.8 C13.2 12.8 14.0 13.5 15.0 13.5 C16.4 13.5 17.2 12.0 17.2 10.0 A7.2 7.2 0 1 0 13.8 16.1",
        1.4,
        LineCap::Round,
        color,
    );
    el().size(20.0, 20.0).shape(s)
}

fn cake_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M4.0 10.5 L16.0 10.5 L16.0 16.2 L4.0 16.2 Z",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M10.0 5.5 L10.0 10.5", 1.4, LineCap::Round, color)
        .stroke_svg("M6.5 7.2 L6.5 10.5", 1.4, LineCap::Round, color)
        .stroke_svg("M13.5 7.2 L13.5 10.5", 1.4, LineCap::Round, color);
    el().size(20.0, 20.0).shape(s)
}
