use super::*;

pub(super) fn notifications_detail(s: &State, t: Theme) -> El {
    let scope = s.settings.notif_scope;
    let scope_tabs = segmented_tabs(
        "notif-scope-tab",
        [
            (
                "Личные",
                scope == NotifScope::Private,
                Box::new(|s: &mut State| s.settings.notif_scope = NotifScope::Private),
            ),
            (
                "Группы",
                scope == NotifScope::Groups,
                Box::new(|s: &mut State| s.settings.notif_scope = NotifScope::Groups),
            ),
            (
                "Каналы",
                scope == NotifScope::Channels,
                Box::new(|s: &mut State| s.settings.notif_scope = NotifScope::Channels),
            ),
        ],
        t,
    );

    let scope_card = match s.settings.notifs.get(scope.key()) {
        Some(n) => {
            let k = scope.key();
            list_card(vec![
                switch_row(
                    &format!("notif-mute-{k}"),
                    "Уведомления",
                    !n.muted(),
                    move |s: &mut State| s.toggle_notif_mute(scope),
                    t,
                ),
                switch_row(
                    &format!("notif-preview-{k}"),
                    "Показывать текст",
                    n.show_preview,
                    move |s: &mut State| s.toggle_notif_preview(scope),
                    t,
                ),
                switch_row(
                    &format!("notif-mentions-{k}"),
                    "Упоминания",
                    !n.disable_mention_notifications,
                    move |s: &mut State| s.toggle_notif_mentions(scope),
                    t,
                ),
                switch_row(
                    &format!("notif-pinned-{k}"),
                    "Уведомления о закрепах",
                    !n.disable_pinned_message_notifications,
                    move |s: &mut State| s.toggle_notif_pinned(scope),
                    t,
                ),
                switch_row(
                    &format!("notif-stories-{k}"),
                    "Истории",
                    !n.mute_stories,
                    move |s: &mut State| s.toggle_notif_stories(scope),
                    t,
                ),
                cycle_row(
                    &format!("notif-sound-{k}"),
                    "Звук",
                    &sound_label(s, n.sound_id),
                    move |s: &mut State| s.cycle_notif_sound(scope, false),
                    t,
                ),
                cycle_row(
                    &format!("notif-story-sound-{k}"),
                    "Звук историй",
                    &sound_label(s, n.story_sound_id),
                    move |s: &mut State| s.cycle_notif_sound(scope, true),
                    t,
                ),
            ])
        }
        None => list_card(vec![row()
            .w_full()
            .h(46.0)
            .px(16.0)
            .center_y()
            .child(text("Загрузка…").font(BODY_13).color(secondary_label()))]),
    };

    col()
        .w_full()
        .gap(12.0)
        .child(section_label("Системные уведомления Windows", t))
        .child(list_card(vec![
            switch_row(
                "sys-notif-private",
                "Личные чаты (ЛС)",
                s.prefs.notify_private,
                |s: &mut State| {
                    s.prefs.notify_private = !s.prefs.notify_private;
                    let _ = crate::prefs::save_prefs(&s.prefs);
                },
                t,
            ),
            switch_row(
                "sys-notif-groups",
                "Группы",
                s.prefs.notify_groups,
                |s: &mut State| {
                    s.prefs.notify_groups = !s.prefs.notify_groups;
                    let _ = crate::prefs::save_prefs(&s.prefs);
                },
                t,
            ),
            switch_row(
                "sys-notif-channels",
                "Каналы",
                s.prefs.notify_channels,
                |s: &mut State| {
                    s.prefs.notify_channels = !s.prefs.notify_channels;
                    let _ = crate::prefs::save_prefs(&s.prefs);
                },
                t,
            ),
            switch_row(
                "sys-notif-sound",
                "Звук уведомлений",
                s.prefs.notify_sound,
                |s: &mut State| {
                    s.prefs.notify_sound = !s.prefs.notify_sound;
                    let _ = crate::prefs::save_prefs(&s.prefs);
                },
                t,
            ),
        ]))
        .child(section_label("Уведомления Telegram", t))
        .child(scope_tabs)
        .child(scope_card.key(format!("notif-card-{}", scope.key())))
        .child(section_label("Реакции и опросы", t))
        .child(list_card(vec![
            cycle_row(
                "notif-rx-msg",
                "Реакции на сообщения",
                s.settings.reaction_notif.message_reaction_source.label(),
                |s: &mut State| s.cycle_reaction_notif_msg(),
                t,
            ),
            cycle_row(
                "notif-rx-story",
                "Реакции на истории",
                s.settings.reaction_notif.story_reaction_source.label(),
                |s: &mut State| s.cycle_reaction_notif_story(),
                t,
            ),
            cycle_row(
                "notif-rx-poll",
                "Голоса в опросах",
                s.settings.reaction_notif.poll_vote_source.label(),
                |s: &mut State| s.cycle_reaction_notif_poll(),
                t,
            ),
            switch_row(
                "notif-rx-preview",
                "Показывать имя и эмодзи",
                s.settings.reaction_notif.show_preview,
                |s: &mut State| s.toggle_reaction_notif_preview(),
                t,
            ),
        ]))
        .child(section_label("Служебные", t))
        .child(list_card(vec![
            switch_row(
                "opt-contact-registered",
                "Контакт зарегистрировался",
                !option_on(s, "disable_contact_registered_notifications"),
                |s: &mut State| s.toggle_option("disable_contact_registered_notifications"),
                t,
            ),
            switch_row(
                "opt-scheduled-sent",
                "Отложенные сообщения",
                !option_on(s, "disable_sent_scheduled_message_notifications"),
                |s: &mut State| s.toggle_option("disable_sent_scheduled_message_notifications"),
                t,
            ),
            switch_row(
                "opt-ignore-default-mute",
                "Игнорировать глобальный mute",
                option_on(s, "ignore_default_disable_notification"),
                |s: &mut State| s.toggle_option("ignore_default_disable_notification"),
                t,
            ),
        ]))
        .child(soft_danger_wide(
            "notif-reset-all",
            "Сбросить все настройки уведомлений",
            |s: &mut State| s.reset_all_notifs(),
        ))
        .child(status_line(s, t))
}

fn sound_label(s: &State, id: i64) -> String {
    match id {
        -1 => "По умолчанию".into(),
        0 => "Без звука".into(),
        _ => s
            .settings
            .sounds
            .iter()
            .find(|x| x.id == id)
            .map(|x| {
                if x.title.trim().is_empty() {
                    "Свой звук".to_string()
                } else {
                    x.title.clone()
                }
            })
            .unwrap_or_else(|| "Звук".into()),
    }
}
