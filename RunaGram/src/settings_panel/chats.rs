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
        .child(status_line(s, t))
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
