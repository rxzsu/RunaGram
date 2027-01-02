use super::*;
use crate::tdlib::AutosaveScope;

pub(super) fn data_detail(s: &State, t: Theme) -> El {
    let preset = s.settings.autodl_preset;
    let dl = s.settings.auto_download.get(preset);
    let k = preset.key();

    let autodl_tabs = segmented_tabs(
        "autodl-tab",
        [
            (
                "Wi-Fi",
                preset == NetPreset::Wifi,
                Box::new(|s: &mut State| s.settings.autodl_preset = NetPreset::Wifi),
            ),
            (
                "Мобильная",
                preset == NetPreset::Mobile,
                Box::new(|s: &mut State| s.settings.autodl_preset = NetPreset::Mobile),
            ),
            (
                "Роуминг",
                preset == NetPreset::Roaming,
                Box::new(|s: &mut State| s.settings.autodl_preset = NetPreset::Roaming),
            ),
        ],
        t,
    );

    let as_scope = s.settings.autosave_scope;
    let as_cur = s.settings.autosave.get(as_scope);
    let ak = as_scope.key();

    let autosave_tabs = segmented_tabs(
        "autosave-tab",
        [
            (
                "ЛС",
                as_scope == AutosaveScope::PrivateChats,
                Box::new(|s: &mut State| s.settings.autosave_scope = AutosaveScope::PrivateChats),
            ),
            (
                "Группы",
                as_scope == AutosaveScope::GroupChats,
                Box::new(|s: &mut State| s.settings.autosave_scope = AutosaveScope::GroupChats),
            ),
            (
                "Каналы",
                as_scope == AutosaveScope::ChannelChats,
                Box::new(|s: &mut State| s.settings.autosave_scope = AutosaveScope::ChannelChats),
            ),
        ],
        t,
    );

    let mut autosave_rows = vec![
        switch_row(
            &format!("autosave-photos-{ak}"),
            "Сохранять фото",
            as_cur.autosave_photos,
            move |s: &mut State| s.toggle_autosave_photos(as_scope),
            t,
        ),
        switch_row(
            &format!("autosave-videos-{ak}"),
            "Сохранять видео",
            as_cur.autosave_videos,
            move |s: &mut State| s.toggle_autosave_videos(as_scope),
            t,
        ),
        cycle_row(
            &format!("autosave-video-size-{ak}"),
            "Макс. размер видео",
            &mb_label(as_cur.max_video_file_size),
            move |s: &mut State| s.cycle_autosave_video_size(as_scope),
            t,
        ),
    ];
    if s.settings.autosave.exceptions_count > 0 {
        autosave_rows.push(nav_row(
            "autosave-clear-exceptions",
            "Очистить исключения",
            &s.settings.autosave.exceptions_count.to_string(),
            |s: &mut State| s.clear_autosave_exceptions(),
        ));
    }

    let cache_summary = match s.settings.storage_stats {
        Some((bytes, count)) => format!(
            "{} · {} файлов",
            crate::format::format_size(bytes),
            count
        ),
        None => "Нажмите «Посчитать»".into(),
    };

    let net_card = if let Some(ns) = &s.settings.network_stats {
        let since = if ns.since_date > 0 {
            format!("с {}", crate::format::format_date_time(ns.since_date))
        } else {
            "за всё время".into()
        };
        list_card(vec![
            row()
                .w_full()
                .h(46.0)
                .px(16.0)
                .center_y()
                .justify_between()
                .child(
                    col()
                        .gap(1.0)
                        .child(text("Отправлено / получено").font(BODY_13).color(t.text))
                        .child(text(since).font(SMALL_12).color(secondary_label())),
                )
                .child(
                    text(format!(
                        "↑ {} · ↓ {}",
                        crate::format::format_size(ns.sent_bytes),
                        crate::format::format_size(ns.received_bytes)
                    ))
                    .font(TextStyle::new(13.0, 600.0))
                    .color(t.text),
                ),
            row()
                .w_full()
                .h(44.0)
                .px(16.0)
                .gap(8.0)
                .center_y()
                .justify_end()
                .child(
                    el().key("net-stats-refresh")
                        .role("button")
                        .label("Обновить статистику сети")
                        .h(28.0)
                        .px(12.0)
                        .radius(14.0)
                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0D))
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
                        .center()
                        .on_press(|s: &mut State| s.refresh_network_stats())
                        .child(
                            text("Обновить")
                                .font(TextStyle::new(11.5, 600.0))
                                .color(t.text),
                        ),
                )
                .child(
                    el().key("net-stats-reset")
                        .role("button")
                        .label("Сбросить статистику сети")
                        .h(28.0)
                        .px(12.0)
                        .radius(14.0)
                        .fill(Color::srgba_u8(0xE5, 0x53, 0x53, 0x1E))
                        .hover(Color::srgba_u8(0xE5, 0x53, 0x53, 0x30))
                        .center()
                        .on_press(|s: &mut State| s.reset_network_stats())
                        .child(
                            text("Сбросить")
                                .font(TextStyle::new(11.5, 600.0))
                                .color(Color::srgb_u8(0xF0, 0x7A, 0x7A)),
                        ),
                ),
        ])
    } else {
        list_card(vec![nav_row(
            "net-stats-load",
            "Загрузить статистику сети",
            "",
            |s: &mut State| s.refresh_network_stats(),
        )])
    };

    col()
        .w_full()
        .gap(12.0)
        .child(section_label("Автозагрузка медиа", t))
        .child(autodl_tabs)
        .child(list_card(vec![
            switch_row(
                &format!("autodl-enabled-{k}"),
                "Автозагрузка медиа",
                dl.is_auto_download_enabled,
                move |s: &mut State| s.toggle_autodl(preset, AutoDlField::Enabled),
                t,
            ),
            switch_row(
                &format!("autodl-videos-{k}"),
                "Прелоад видео",
                dl.preload_large_videos,
                move |s: &mut State| s.toggle_autodl(preset, AutoDlField::PreloadVideos),
                t,
            ),
            switch_row(
                &format!("autodl-audio-{k}"),
                "Прелоад следующего аудио",
                dl.preload_next_audio,
                move |s: &mut State| s.toggle_autodl(preset, AutoDlField::PreloadAudio),
                t,
            ),
            switch_row(
                &format!("autodl-stories-{k}"),
                "Прелоад историй",
                dl.preload_stories,
                move |s: &mut State| s.toggle_autodl(preset, AutoDlField::PreloadStories),
                t,
            ),
            switch_row(
                &format!("autodl-calls-{k}"),
                "Меньше данных в звонках",
                dl.use_less_data_for_calls,
                move |s: &mut State| s.toggle_autodl(preset, AutoDlField::LessDataForCalls),
                t,
            ),
            cycle_row(
                &format!("autodl-photo-{k}"),
                "Макс. размер фото",
                &mb_label(dl.max_photo_file_size as i64),
                move |s: &mut State| s.cycle_autodl_size(preset, AutoDlSize::Photo),
                t,
            ),
            cycle_row(
                &format!("autodl-video-{k}"),
                "Макс. размер видео",
                &mb_label(dl.max_video_file_size),
                move |s: &mut State| s.cycle_autodl_size(preset, AutoDlSize::Video),
                t,
            ),
            cycle_row(
                &format!("autodl-other-{k}"),
                "Макс. размер файлов",
                &mb_label(dl.max_other_file_size),
                move |s: &mut State| s.cycle_autodl_size(preset, AutoDlSize::Other),
                t,
            ),
            cycle_row(
                &format!("autodl-bitrate-{k}"),
                "Битрейт загрузки видео",
                &bitrate_label(dl.video_upload_bitrate),
                move |s: &mut State| s.cycle_autodl_bitrate(preset),
                t,
            ),
        ]))
        .child(section_label("Автосохранение медиа", t))
        .child(autosave_tabs)
        .child(list_card(autosave_rows))
        .child(section_label("Использование сети", t))
        .child(net_card)
        .child(section_label("Кэш и хранилище", t))
        .child(list_card(vec![
            row()
                .w_full()
                .h(52.0)
                .px(16.0)
                .center_y()
                .justify_between()
                .child(
                    col()
                        .gap(1.0)
                        .child(text("Кэш TDLib").font(BODY_13).color(t.text))
                        .child(text(cache_summary).font(SMALL_12).color(secondary_label())),
                )
                .child(
                    row()
                        .gap(6.0)
                        .child(
                            el().key("storage-stats-btn")
                                .role("button")
                                .label("Посчитать кэш")
                                .h(28.0)
                                .px(10.0)
                                .radius(14.0)
                                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0D))
                                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
                                .center()
                                .on_press(|s: &mut State| {
                                    if let Some(td) = &s.td {
                                        td.get_storage_statistics(0);
                                    }
                                })
                                .child(
                                    text("Посчитать")
                                        .font(TextStyle::new(11.5, 600.0))
                                        .color(t.text),
                                ),
                        )
                        .child(
                            el().key("storage-clear-btn")
                                .role("button")
                                .label("Очистить кэш")
                                .h(28.0)
                                .px(10.0)
                                .radius(14.0)
                                .fill(Color::srgba_u8(0xE5, 0x53, 0x53, 0x1E))
                                .hover(Color::srgba_u8(0xE5, 0x53, 0x53, 0x30))
                                .center()
                                .on_press(|s: &mut State| {
                                    if let Some(td) = &s.td {
                                        td.optimize_storage();
                                        td.get_storage_statistics(0);
                                    }
                                    s.toast("Кэш TDLib очищается…".into());
                                })
                                .child(
                                    text("Очистить")
                                        .font(TextStyle::new(11.5, 600.0))
                                        .color(Color::srgb_u8(0xF0, 0x7A, 0x7A)),
                                ),
                        ),
                ),
            switch_row(
                "opt-storage-optimizer",
                "Оптимизация хранилища",
                option_on(s, "use_storage_optimizer"),
                |s: &mut State| s.toggle_option("use_storage_optimizer"),
                t,
            ),
            switch_row(
                "opt-persistent-stats",
                "Статистика сети на диске",
                !option_on(s, "disable_persistent_network_statistics"),
                |s: &mut State| s.toggle_option("disable_persistent_network_statistics"),
                t,
            ),
        ]))
        .child(status_line(s, t))
}

fn mb_label(bytes: i64) -> String {
    let mb = bytes / (1024 * 1024);
    if mb <= 0 {
        "Без лимита".into()
    } else {
        format!("{mb} МБ")
    }
}

fn bitrate_label(bps: i32) -> String {
    match bps {
        0 => "Авто".into(),
        750_000 => "750 кбит/с".into(),
        1_500_000 => "1.5 Мбит/с".into(),
        3_000_000 => "3 Мбит/с".into(),
        x => format!("{} кбит/с", x / 1000),
    }
}
