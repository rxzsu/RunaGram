use super::*;

pub(super) fn data_detail(s: &State, t: Theme) -> El {
    let mut out = col().w_full().gap(12.0);
    for preset in NetPreset::ALL {
        let dl = s.settings.auto_download.get(preset);
        let k = preset.key();
        out = out.child(section_label(
            &format!("Автозагрузка — {}", preset.label()),
            t,
        ));
        out = out.child(list_card(vec![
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
        ]));
    }
    let cache_summary = match s.settings.storage_stats {
        Some((bytes, count)) => format!(
            "{} · {} файлов",
            crate::format::format_size(bytes),
            count
        ),
        None => "Нажмите «Посчитать»".into(),
    };
    out = out
        .child(section_label("Кэш и хранилище", t))
        .child(list_card(vec![
            row()
                .w_full()
                .h(46.0)
                .px(14.0)
                .center_y()
                .justify_between()
                .child(
                    col()
                        .gap(1.0)
                        .child(text("Кэш TDLib").font(BODY_13).color(t.text))
                        .child(text(cache_summary).font(SMALL_12).color(t.text_secondary)),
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
        .child(status_line(s, t));
    out
}

fn mb_label(bytes: i64) -> String {
    let mb = bytes / (1024 * 1024);
    if mb <= 0 {
        "Без лимита".into()
    } else {
        format!("{mb} МБ")
    }
}
