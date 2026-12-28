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
    out = out
        .child(section_label("Хранилище", t))
        .child(list_card(vec![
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
