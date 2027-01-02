use super::*;

pub(super) fn chats_detail(s: &State, t: Theme) -> El {
    col()
        .w_full()
        .gap(12.0)
        .child(section_label("Список чатов", t))
        .child(list_card(vec![
            cycle_row(
                "pref-chat-density",
                "Расстояние между чатами",
                s.prefs.chat_density_label(),
                |s: &mut State| s.cycle_chat_density(),
                t,
            ),
            row()
                .key("pref-trackpad-scroll")
                .role("button")
                .label(format!(
                    "Скорость прокрутки тачпада: {:.2}×",
                    s.prefs.trackpad_scroll_multiplier
                ))
                .w_full()
                .h(46.0)
                .px(16.0)
                .gap(10.0)
                .center_y()
                .hover(hover_bg())
                .press(press_bg())
                .motion(motion::SNAPPY)
                .on_press(|s: &mut State, tx: &mut Tx| {
                    const P: [f32; 5] = [0.75, 1.0, 1.25, 1.5, 2.0];
                    let idx = P
                        .iter()
                        .position(|&x| (x - s.prefs.trackpad_scroll_multiplier).abs() < 0.05)
                        .unwrap_or(1);
                    let next = P[(idx + 1) % P.len()];
                    s.prefs.trackpad_scroll_multiplier = next;
                    s.persist_prefs();
                    tx.set_trackpad_scroll_multiplier(next);
                })
                .child(icons::row_icon("pref-trackpad-scroll"))
                .child(
                    text("Скорость прокрутки тачпада")
                        .font(TextStyle::new(15.0, 400.0))
                        .color(t.text),
                )
                .child(el().grow(1.0))
                .child(
                    text(format!("{:.2}×", s.prefs.trackpad_scroll_multiplier))
                        .font(TextStyle::new(14.0, 400.0))
                        .color(secondary_label()),
                )
                .child(icons::chevron_icon(Color::srgb_u8(0x48, 0x48, 0x4A))),
            switch_row(
                "pref-show-folders",
                "Папки чатов",
                s.prefs.show_folders,
                |s: &mut State| s.toggle_show_folders(),
                t,
            ),
            switch_row(
                "chats-folder-tags",
                "Теги папок (Premium)",
                s.settings.folder_tags_enabled,
                |s: &mut State| s.toggle_folder_tags(),
                t,
            ),
            switch_row(
                "opt-top-chats",
                "Часто используемые чаты",
                !option_on(s, "disable_top_chats"),
                |s: &mut State| s.toggle_option("disable_top_chats"),
                t,
            ),
            switch_row(
                "pref-unread-badges",
                "Счётчик непрочитанных",
                s.prefs.show_unread_badges,
                |s: &mut State| s.toggle_show_unread_badges(),
                t,
            ),
            switch_row(
                "pref-chat-time",
                "Время последнего сообщения",
                s.prefs.show_chat_time,
                |s: &mut State| s.toggle_show_chat_time(),
                t,
            ),
            switch_row(
                "pref-read-ticks",
                "Галочки прочтения",
                s.prefs.show_read_ticks,
                |s: &mut State| s.toggle_show_read_ticks(),
                t,
            ),
        ]))
        .child(section_label("Архив", t))
        .child(list_card(vec![
            switch_row(
                "archive-unknown",
                "Архивировать неизвестных",
                s.settings.archive.archive_and_mute_new_chats_from_unknown_users,
                |s: &mut State| s.toggle_archive_unknown(),
                t,
            ),
            switch_row(
                "archive-unmuted",
                "Не возвращать из архива",
                s.settings.archive.keep_unmuted_chats_archived,
                |s: &mut State| s.toggle_archive_unmuted(),
                t,
            ),
            switch_row(
                "archive-folders",
                "Чаты из папок в архиве",
                s.settings.archive.keep_chats_from_folders_archived,
                |s: &mut State| s.toggle_archive_folders(),
                t,
            ),
        ]))
        .child(section_label("Новые чаты", t))
        .child(list_card(vec![
            cycle_row(
                "chats-auto-delete",
                "Автоудаление сообщений",
                &auto_delete_label(s.settings.default_auto_delete),
                |s: &mut State| s.cycle_default_auto_delete(),
                t,
            ),
            cycle_row(
                "chats-default-reaction",
                "Реакция по умолчанию",
                &s.settings.default_reaction,
                |s: &mut State| s.cycle_default_reaction(),
                t,
            ),
        ]))
        .child(section_label("Управление папками", t))
        .child(folders_manager_card(s, t))
        .child(status_line(s, t))
}

fn folders_manager_card(s: &State, t: Theme) -> El {
    let total = s.sidebar.folders.len();
    let mut rows = col().w_full().gap(4.0);
    for (idx, f) in s.sidebar.folders.iter().enumerate() {
        let fid = f.id;
        let fname = f.title.clone();
        rows = rows.child(
            row()
                .key(format!("folder-manage-{fid}"))
                .w_full()
                .h(36.0)
                .px(8.0)
                .gap(4.0)
                .radius(8.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x05))
                .center_y()
                .child(
                    text(f.title.clone())
                        .font(BODY_13)
                        .color(t.text)
                        .truncate()
                        .grow(1.0),
                )
                .child(
                    el().key(format!("folder-up-{fid}"))
                        .role("button")
                        .label("Вверх")
                        .size(24.0, 24.0)
                        .radius(8.0)
                        .hover(hover_bg())
                        .center()
                        .on_press(move |s: &mut State| {
                            if idx > 0 {
                                s.move_folder(fid, -1);
                            }
                        })
                        .child(
                            text("↑")
                                .font(SMALL_12)
                                .color(if idx > 0 { t.text } else { Color::srgb_u8(0x48, 0x48, 0x4A) }),
                        ),
                )
                .child(
                    el().key(format!("folder-down-{fid}"))
                        .role("button")
                        .label("Вниз")
                        .size(24.0, 24.0)
                        .radius(8.0)
                        .hover(hover_bg())
                        .center()
                        .on_press(move |s: &mut State| {
                            if idx + 1 < total {
                                s.move_folder(fid, 1);
                            }
                        })
                        .child(
                            text("↓")
                                .font(SMALL_12)
                                .color(if idx + 1 < total {
                                    t.text
                                } else {
                                    Color::srgb_u8(0x48, 0x48, 0x4A)
                                }),
                        ),
                )
                .child(
                    el().key(format!("folder-edit-{fid}"))
                        .role("button")
                        .label(format!("Изменить папку {fname}"))
                        .h(24.0)
                        .px(8.0)
                        .radius(8.0)
                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
                        .center()
                        .on_press(move |s: &mut State| s.open_folder_editor(fid))
                        .child(text("Изм.").font(TextStyle::new(11.0, 600.0)).color(t.text)),
                )
                .child(
                    el().key(format!("folder-del-{fid}"))
                        .role("button")
                        .label(format!("Удалить папку {}", f.title))
                        .size(24.0, 24.0)
                        .radius(12.0)
                        .hover(Color::srgba_u8(0xFF, 0x5E, 0x55, 0x22))
                        .center()
                        .on_press(move |s: &mut State| {
                            if let Some(td) = &s.td {
                                td.delete_chat_folder(fid);
                            }
                            s.sidebar.folders.retain(|x| x.id != fid);
                            if s.sidebar.chat_filter == crate::state::ChatFilter::Folder(fid) {
                                s.sidebar.chat_filter = crate::state::ChatFilter::All;
                            }
                            s.rebuild_chat_order();
                        })
                        .child(
                            text("×")
                                .font(TextStyle::new(14.0, 600.0))
                                .color(Color::srgb_u8(0xFF, 0x69, 0x61)),
                        ),
                ),
        );
    }

    let mut card = glass_card().padding(14.0).gap(10.0).child(rows);

    if let Some(edit) = &s.settings.folder_edit {
        let fid = edit.id;
        let links = s.settings.folder_links.get(&fid);
        let mut editor = col()
            .w_full()
            .gap(8.0)
            .pt(6.0)
            .border_sides([1.0, 0.0, 0.0, 0.0], hairline())
            .child(
                text(format!("Редактирование: {}", edit.title))
                    .font(TextStyle::new(13.0, 600.0))
                    .color(t.text),
            )
            .child(
                text_input(&s.settings.folder_edit_name, BODY_13)
                    .selection_style(crate::state::selection_style())
                    .key("folder-edit-name")
                    .label("Название папки")
                    .placeholder("Название папки", t.text_secondary)
                    .color(t.text)
                    .w_full()
                    .h(36.0)
                    .px(10.0)
                    .radius(9.0)
                    .fill(input_bg())
                    .border(0.5, hairline())
                    .on_edit(|s: &mut State| &mut s.settings.folder_edit_name),
            )
            .child(
                row()
                    .w_full()
                    .gap(6.0)
                    .flex_wrap()
                    .child(chip_toggle("fe-contacts", "Контакты", edit.include_contacts, |s: &mut State| {
                        if let Some(e) = s.settings.folder_edit.as_mut() { e.include_contacts ^= true; }
                    }))
                    .child(chip_toggle("fe-noncontacts", "Не контакты", edit.include_non_contacts, |s: &mut State| {
                        if let Some(e) = s.settings.folder_edit.as_mut() { e.include_non_contacts ^= true; }
                    }))
                    .child(chip_toggle("fe-groups", "Группы", edit.include_groups, |s: &mut State| {
                        if let Some(e) = s.settings.folder_edit.as_mut() { e.include_groups ^= true; }
                    }))
                    .child(chip_toggle("fe-channels", "Каналы", edit.include_channels, |s: &mut State| {
                        if let Some(e) = s.settings.folder_edit.as_mut() { e.include_channels ^= true; }
                    }))
                    .child(chip_toggle("fe-bots", "Боты", edit.include_bots, |s: &mut State| {
                        if let Some(e) = s.settings.folder_edit.as_mut() { e.include_bots ^= true; }
                    }))
                    .child(chip_toggle("fe-exmuted", "Без беззвуч.", edit.exclude_muted, |s: &mut State| {
                        if let Some(e) = s.settings.folder_edit.as_mut() { e.exclude_muted ^= true; }
                    }))
                    .child(chip_toggle("fe-exread", "Без прочит.", edit.exclude_read, |s: &mut State| {
                        if let Some(e) = s.settings.folder_edit.as_mut() { e.exclude_read ^= true; }
                    }))
                    .child(chip_toggle("fe-exarch", "Без архива", edit.exclude_archived, |s: &mut State| {
                        if let Some(e) = s.settings.folder_edit.as_mut() { e.exclude_archived ^= true; }
                    })),
            );
        if let Some(list) = links
            && !list.is_empty()
        {
            let mut lcol = col().w_full().gap(4.0);
            for l in list.iter().take(4) {
                let url = l.invite_link.clone();
                lcol = lcol.child(
                    row()
                        .w_full()
                        .gap(6.0)
                        .center_y()
                        .child(text(url.clone()).font(SMALL_12).color(tg_blue()).truncate().grow(1.0)),
                );
            }
            editor = editor.child(lcol);
        }
        let link_name = edit.title.clone();
        editor = editor.child(
            row()
                .w_full()
                .gap(6.0)
                .child(secondary_btn("folder-invite-create", "Ссылка-приглашение", move |s: &mut State| {
                    s.create_folder_invite_link(fid, link_name.clone());
                }))
                .child(secondary_btn("folder-edit-cancel", "Отмена", |s: &mut State| {
                    s.settings.folder_edit = None;
                }))
                .child(primary_btn("folder-edit-save", "Сохранить", |s: &mut State| {
                    s.save_folder_edit();
                })),
        );
        card = card.child(editor);
    }

    card.child(
        row()
            .w_full()
            .gap(6.0)
            .child(
                text_input(&s.settings.new_folder_name, BODY_13)
                    .selection_style(crate::state::selection_style())
                    .key("folder-new-input")
                    .label("Название новой папки")
                    .placeholder("Новая папка…", t.text_secondary)
                    .color(t.text)
                    .grow(1.0)
                    .h(36.0)
                    .px(10.0)
                    .radius(9.0)
                    .fill(input_bg())
                    .border(0.5, hairline())
                    .on_edit(|s: &mut State| &mut s.settings.new_folder_name),
            )
            .child(
                el().key("folder-new-btn")
                    .role("button")
                    .label("Создать папку")
                    .px(12.0)
                    .h(36.0)
                    .radius(9.0)
                    .fill(tg_blue())
                    .press_scale(0.95)
                    .motion(motion::SNAPPY)
                    .center()
                    .on_press(|s: &mut State| {
                        let name = s.settings.new_folder_name.text.trim().to_string();
                        if name.is_empty() {
                            s.settings.status = "Введите название папки".into();
                            return;
                        }
                        if let Some(td) = &s.td {
                            td.create_chat_folder(&name, true, true);
                        }
                        s.settings.new_folder_name = TextEdit::new("");
                        s.settings.status = format!("Папка «{name}» создана");
                    })
                    .child(text("Создать").font(SMALL_12).color(Color::WHITE)),
            ),
    )
}

fn auto_delete_label(secs: i64) -> String {
    match secs {
        0 => "Выкл".into(),
        86_400 => "1 день".into(),
        604_800 => "7 дней".into(),
        2_592_000 => "30 дней".into(),
        7_776_000 => "90 дней".into(),
        31_536_000 => "365 дней".into(),
        s => format!("{} дн.", s / 86_400),
    }
}
