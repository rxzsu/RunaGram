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
    let mut rows = col().w_full().gap(4.0);
    for f in &s.sidebar.folders {
        let fid = f.id;
        rows = rows.child(
            row()
                .key(format!("folder-manage-{fid}"))
                .w_full()
                .h(34.0)
                .px(8.0)
                .radius(8.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x05))
                .justify_between()
                .center_y()
                .child(text(f.title.clone()).font(BODY_13).color(t.text).truncate())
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
    glass_card()
        .padding(14.0)
        .gap(8.0)
        .child(rows)
        .child(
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
                        .h(34.0)
                        .px(10.0)
                        .radius(9.0)
                        .fill(input_bg())
                        .on_edit(|s: &mut State| &mut s.settings.new_folder_name),
                )
                .child(
                    el().key("folder-new-btn")
                        .role("button")
                        .label("Создать папку")
                        .px(12.0)
                        .h(34.0)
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
