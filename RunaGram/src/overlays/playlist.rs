use super::*;

pub fn profile_playlist_modal(s: &State, t: Theme) -> El {
    let chat_id = s.chat.selected_chat;
    let chat = chat_id.and_then(|cid| s.sidebar.chats.get(&cid));
    let owner_name = chat
        .map(|c| c.title.clone())
        .unwrap_or_else(|| "профиля".into());
    let uid = chat.and_then(|c| c.user_id);
    let mut tracks: Vec<crate::tdlib::ProfileAudioItem> = uid
        .and_then(|u| s.profile.profile_audios.get(&u))
        .cloned()
        .unwrap_or_default();
    if tracks.is_empty()
        && let Some(u) = uid
        && let Some(first) = s
            .profile
            .user_full_profiles
            .get(&u)
            .and_then(|p| p.first_audio.clone())
    {
        tracks.push(first);
    }

    let (active_uid, active_idx, active_playing, cur_secs, dur_secs) =
        if let Some((auid, aidx, p)) = &s.media.active_audio {
            (
                Some(*auid),
                Some(*aidx),
                p.is_playing(),
                p.frame_position() as f64 / p.sample_rate().max(1) as f64,
                p.duration().as_secs_f64(),
            )
        } else {
            (None, None, false, 0.0, 0.0)
        };

    let fmt_mmss = |secs: f64| {
        let total = secs.max(0.0) as i32;
        format!("{:02}:{:02}", total / 60, total % 60)
    };
    let track_title = |tr: &crate::tdlib::ProfileAudioItem| {
        if !tr.title.is_empty() {
            tr.title.clone()
        } else if !tr.file_name.is_empty() {
            tr.file_name.clone()
        } else {
            "Аудио".into()
        }
    };
    let track_perf = |tr: &crate::tdlib::ProfileAudioItem| {
        if !tr.performer.is_empty() {
            tr.performer.clone()
        } else {
            "Неизвестный исполнитель".into()
        }
    };

    let header_track = active_idx
        .filter(|_| active_uid == uid)
        .and_then(|i| tracks.get(i))
        .or_else(|| tracks.first());
    let h_title = header_track
        .map(track_title)
        .unwrap_or_else(|| "Плейлист профиля".into());
    let h_perf = header_track
        .map(track_perf)
        .unwrap_or_else(|| owner_name.clone());
    let h_dur = if active_uid == uid && dur_secs > 0.1 {
        dur_secs
    } else {
        header_track.map(|tr| tr.duration as f64).unwrap_or(0.0)
    };
    let h_cur = if active_uid == uid { cur_secs } else { 0.0 };
    let progress = if h_dur > 0.1 {
        (h_cur / h_dur).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    let bar_w = 348.0;
    let fill_w = (bar_w * progress).max(0.0);
    let accent = Color::srgb_u8(0x69, 0xB8, 0xF5);
    let uid_for_play = uid;

    let player_header = col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .items_start()
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .min_w(0.0)
                        .gap(2.0)
                        .child(
                            text(h_title)
                                .font(TextStyle::new(18.0, 700.0))
                                .color(t.text)
                                .truncate(),
                        )
                        .child(
                            text(h_perf)
                                .font(TextStyle::new(13.0, 400.0))
                                .color(t.text_secondary)
                                .truncate(),
                        ),
                )
                .child(
                    el().key("playlist-close")
                        .role("button")
                        .label("Закрыть плейлист")
                        .size(28.0, 28.0)
                        .radius(14.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| s.profile.playlist_open = false)
                        .child(text("✕").font(type_::LABEL).color(t.text_secondary)),
                ),
        )
        // Progress / seek bar
        .child(
            col()
                .w_full()
                .gap(5.0)
                .child(
                    el().key("playlist-seekbar")
                        .role("slider")
                        .label("Перемотать трек")
                        .w(bar_w)
                        .h(14.0)
                        .center_y()
                        .on_drag(move |s: &mut State, d: &mut Drag, _tx| {
                            let frac = (d.x / bar_w).clamp(0.0, 1.0) as f64;
                            s.audio_seek_frac(frac);
                        })
                        .child(
                            el().w(bar_w)
                                .h(3.0)
                                .radius(1.5)
                                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x20))
                                .child(
                                    el().absolute(0.0, 0.0)
                                        .w(fill_w)
                                        .h(3.0)
                                        .radius(1.5)
                                        .fill(accent),
                                )
                                .child(
                                    el().absolute((fill_w - 5.0).max(0.0), -3.5)
                                        .size(10.0, 10.0)
                                        .radius(5.0)
                                        .fill(accent),
                                ),
                        ),
                )
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .child(
                            text(fmt_mmss(h_cur))
                                .font(TextStyle::new(11.0, 400.0))
                                .color(t.text_secondary),
                        )
                        .child(
                            text(fmt_mmss(h_dur))
                                .font(TextStyle::new(11.0, 400.0))
                                .color(t.text_secondary),
                        ),
                ),
        )
        // Transport controls
        .child(
            row()
                .w_full()
                .justify_center()
                .gap(18.0)
                .center_y()
                .child(
                    el().key("paudio-repeat")
                        .role("button")
                        .label("Повтор")
                        .size(32.0, 32.0)
                        .radius(16.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| {
                            s.media.audio_repeat = !s.media.audio_repeat;
                        })
                        .child(
                            text("↻")
                                .font(TextStyle::new(17.0, 600.0))
                                .color(if s.media.audio_repeat {
                                    accent
                                } else {
                                    t.text_secondary
                                }),
                        ),
                )
                .child(
                    el().key("paudio-prev")
                        .role("button")
                        .label("Предыдущий трек")
                        .size(34.0, 34.0)
                        .radius(17.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| s.audio_step(-1))
                        .child(
                            text("⏮")
                                .font(TextStyle::new(16.0, 600.0))
                                .color(t.text),
                        ),
                )
                .child(
                    el().key("paudio-playpause")
                        .role("button")
                        .label(if active_playing { "Пауза" } else { "Воспроизвести" })
                        .size(44.0, 44.0)
                        .radius(22.0)
                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1A))
                        .press_scale(0.94)
                        .motion(motion::SNAPPY)
                        .center()
                        .on_press(move |s: &mut State| {
                            if active_uid == uid_for_play && active_idx.is_some() {
                                s.toggle_audio_play_pause();
                            } else if let Some(u) = uid_for_play {
                                s.play_profile_audio(u, 0);
                            }
                        })
                        .child(
                            text(if active_uid == uid && active_playing {
                                "⏸"
                            } else {
                                "▶"
                            })
                            .font(TextStyle::new(18.0, 700.0))
                            .color(t.text),
                        ),
                )
                .child(
                    el().key("paudio-next")
                        .role("button")
                        .label("Следующий трек")
                        .size(34.0, 34.0)
                        .radius(17.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| s.audio_step(1))
                        .child(
                            text("⏭")
                                .font(TextStyle::new(16.0, 600.0))
                                .color(t.text),
                        ),
                )
                .child(
                    el().key("paudio-shuffle")
                        .role("button")
                        .label("Перемешать")
                        .size(32.0, 32.0)
                        .radius(16.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| {
                            s.media.audio_shuffle = !s.media.audio_shuffle;
                        })
                        .child(
                            text("⇄")
                                .font(TextStyle::new(16.0, 600.0))
                                .color(if s.media.audio_shuffle {
                                    accent
                                } else {
                                    t.text_secondary
                                }),
                        ),
                ),
        );

    let mut list_col = col().w_full().gap(4.0);
    if tracks.is_empty() {
        list_col = list_col.child(
            el().w_full().py(28.0).center().child(
                text("В плейлисте пока нет треков")
                    .font(type_::LABEL)
                    .color(t.text_secondary),
            ),
        );
    } else {
        for (idx, tr) in tracks.iter().enumerate() {
            let title = track_title(tr);
            let performer = track_perf(tr);
            let is_cur = active_uid == uid && active_idx == Some(idx);
            let is_pending = s
                .media
                .pending_audio_play
                .is_some_and(|(puid, pidx, _)| Some(puid) == uid && pidx == idx);
            let dur = format!("{:02}:{:02}", tr.duration / 60, tr.duration % 60);
            let meta = if let Some(sz) = tr.file_size {
                format!("{dur} · {:.1} MB", sz as f64 / (1024.0 * 1024.0))
            } else {
                dur
            };
            let cover_el = if let Some(cp) = &tr.cover_path
                && let Some(dec) = s.media.images.get(cp, true).or_else(|| s.media.images.get(cp, false))
            {
                el().size(44.0, 44.0)
                    .radius(22.0)
                    .clip_rounded(22.0)
                    .pixels_fit(&dec.pixels, SurfaceFit::Fit)
                    .child(
                        el().absolute(0.0, 0.0)
                            .size(44.0, 44.0)
                            .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x38))
                            .center()
                            .child(
                                text(if is_cur && active_playing {
                                    "⏸"
                                } else if is_pending {
                                    "…"
                                } else {
                                    "▶"
                                })
                                .font(TextStyle::new(14.0, 700.0))
                                .color(Color::WHITE),
                            ),
                    )
            } else {
                el().size(44.0, 44.0)
                    .radius(22.0)
                    .fill(if is_cur {
                        accent.alpha(0.32)
                    } else {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10)
                    })
                    .center()
                    .child(
                        text(if is_cur && active_playing {
                            "⏸"
                        } else if is_pending {
                            "…"
                        } else {
                            "▶"
                        })
                        .font(TextStyle::new(14.0, 700.0))
                        .color(Color::WHITE),
                    )
            };
            let uid_click = uid;
            list_col = list_col.child(
                row()
                    .key(format!("paudio-row-{idx}"))
                    .role("button")
                    .label(format!("{title} - {performer}"))
                    .w_full()
                    .px(8.0)
                    .py(7.0)
                    .gap(12.0)
                    .radius(10.0)
                    .fill(if is_cur {
                        accent.alpha(0.14)
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                    .press_scale(0.99)
                    .motion(motion::SNAPPY)
                    .center_y()
                    .on_press(move |s: &mut State| {
                        if let Some(u) = uid_click {
                            s.play_profile_audio(u, idx);
                        }
                    })
                    .child(cover_el)
                    .child(
                        col()
                            .grow(1.0)
                            .shrink()
                            .min_w(0.0)
                            .gap(2.0)
                            .child(
                                text(format!("{title} - {performer}"))
                                    .font(TextStyle::new(13.0, 600.0))
                                    .color(if is_cur { accent } else { t.text })
                                    .truncate(),
                            )
                            .child(
                                text(meta)
                                    .font(type_::LABEL)
                                    .color(t.text_secondary)
                                    .truncate(),
                            ),
                    ),
            );
        }
    }

    let card = col()
        .key("playlist-modal")
        .w(388.0)
        .h(540.0)
        .clip_rounded(16.0)
        .radius(16.0)
        .continuous_corners()
        .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
        .padding(18.0)
        .gap(14.0)
        .on_press(|_s: &mut State| {})
        .child(player_header)
        .child(
            text(format!("Плейлист {owner_name}"))
                .font(TextStyle::new(13.5, 700.0))
                .color(t.text),
        )
        .child(
            col()
                .w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .scroll(rune::ScrollSpec { stick_bottom: false })
                .child(list_col),
        );

    el().key("playlist-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .backdrop_blur(BackdropBlur::new(22.0).saturate(1.25).brightness(0.92))
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x55))
        .center()
        .on_press(|s: &mut State| s.profile.playlist_open = false)
        .child(card)
}

pub fn audio_mini_player(s: &State, t: Theme) -> Option<El> {
    let (uid, idx, p) = s.media.active_audio.as_ref()?;
    let tr = s
        .profile
        .profile_audios
        .get(uid)
        .and_then(|l| l.get(*idx))?;
    let title = if !tr.title.is_empty() {
        tr.title.as_str()
    } else {
        tr.file_name.as_str()
    };
    let label = if !tr.performer.is_empty() {
        format!("{title} - {}", tr.performer)
    } else {
        title.to_string()
    };
    let playing = p.is_playing();
    let dur = p.duration().as_secs_f64();
    let cur = p.frame_position() as f64 / p.sample_rate().max(1) as f64;
    let frac = if dur > 0.1 {
        (cur / dur).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    let accent = Color::srgb_u8(0x69, 0xB8, 0xF5);
    let bar = el()
        .key("audio-mini-player")
        .w_full()
        .h(38.0)
        .fill(Color::srgb_u8(0x1E, 0x21, 0x28))
        .child(
            row()
                .w_full()
                .h_full()
                .px(12.0)
                .gap(8.0)
                .center_y()
                .child(
                    el().key("mini-prev")
                        .role("button")
                        .label("Предыдущий трек")
                        .size(26.0, 26.0)
                        .radius(13.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| s.audio_step(-1))
                        .child(text("⏮").font(TextStyle::new(12.0, 600.0)).color(accent)),
                )
                .child(
                    el().key("mini-playpause")
                        .role("button")
                        .label(if playing { "Пауза" } else { "Воспроизвести" })
                        .size(26.0, 26.0)
                        .radius(13.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| s.toggle_audio_play_pause())
                        .child(
                            text(if playing { "⏸" } else { "▶" })
                                .font(TextStyle::new(12.5, 700.0))
                                .color(accent),
                        ),
                )
                .child(
                    el().key("mini-next")
                        .role("button")
                        .label("Следующий трек")
                        .size(26.0, 26.0)
                        .radius(13.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| s.audio_step(1))
                        .child(text("⏭").font(TextStyle::new(12.0, 600.0)).color(accent)),
                )
                .child(
                    el().key("mini-open-playlist")
                        .role("button")
                        .label("Открыть плейлист")
                        .grow(1.0)
                        .shrink()
                        .min_w(0.0)
                        .h_full()
                        .center_y()
                        .on_press(|s: &mut State| s.profile.playlist_open = true)
                        .child(
                            text(label)
                                .font(TextStyle::new(12.5, 600.0))
                                .color(t.text)
                                .truncate(),
                        ),
                )
                .child(
                    el().key("mini-repeat")
                        .role("button")
                        .label("Повтор")
                        .size(26.0, 26.0)
                        .radius(13.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| {
                            s.media.audio_repeat = !s.media.audio_repeat;
                        })
                        .child(
                            text("↻")
                                .font(TextStyle::new(14.0, 600.0))
                                .color(if s.media.audio_repeat {
                                    accent
                                } else {
                                    t.text_secondary
                                }),
                        ),
                )
                .child(
                    el().key("mini-shuffle")
                        .role("button")
                        .label("Перемешать")
                        .size(26.0, 26.0)
                        .radius(13.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| {
                            s.media.audio_shuffle = !s.media.audio_shuffle;
                        })
                        .child(
                            text("⇄")
                                .font(TextStyle::new(13.0, 600.0))
                                .color(if s.media.audio_shuffle {
                                    accent
                                } else {
                                    t.text_secondary
                                }),
                        ),
                )
                .child(
                    el().key("mini-close")
                        .role("button")
                        .label("Закрыть плеер")
                        .size(26.0, 26.0)
                        .radius(13.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| s.stop_audio())
                        .child(text("✕").font(type_::LABEL).color(t.text_secondary)),
                ),
        )
        .child(
            el().absolute(0.0, 36.0)
                .w_full()
                .h(2.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                .child(
                    el().absolute(0.0, 0.0)
                        .w(1280.0 * frac)
                        .h(2.0)
                        .fill(accent),
                ),
        );
    Some(bar)
}

fn mini_icon_btn(
    key: &'static str,
    label: &'static str,
    color: Color,
    child: El,
) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .size(26.0, 26.0)
        .radius(13.0)
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
        .center()
        .child(child.color(color))
}

fn speaker_icon(muted: bool, color: Color) -> El {
    let mut shape = Shape::new()
        .stroke_svg("M2.0 6.2 L4.8 6.2 L8.0 3.4 L8.0 12.6 L4.8 9.8 L2.0 9.8 Z", 1.3, LineCap::Round, color);
    if muted {
        shape = shape.stroke_svg("M10.0 5.6 L13.4 9.0", 1.3, LineCap::Round, color)
            .stroke_svg("M13.4 5.6 L10.0 9.0", 1.3, LineCap::Round, color);
    } else {
        shape = shape
            .stroke_svg("M10.2 5.4 A2.4 2.4 0 0 1 10.2 10.6", 1.3, LineCap::Round, color)
            .stroke_svg("M11.8 3.9 A4.4 4.4 0 0 1 11.8 12.1", 1.3, LineCap::Round, color);
    }
    el().size(16.0, 16.0).shape(shape)
}

/// Top mini player for voice notes, matching the music player bar.
pub fn voice_mini_player(s: &State, t: Theme) -> Option<El> {
    let (chat_id, msg_id, p) = s.media.active_voice.as_ref()?;
    let (chat_id, msg_id) = (*chat_id, *msg_id);
    let msg = s
        .chat
        .messages
        .get(&chat_id)
        .and_then(|l| l.iter().find(|m| m.id == msg_id));
    let sender = msg
        .map(|m| s.sender_display_name(m))
        .unwrap_or_else(|| "Голосовое сообщение".into());
    let date = msg.map(|m| format::format_date_time(m.date)).unwrap_or_default();
    let label = if date.is_empty() {
        sender
    } else {
        format!("{sender} · {date}")
    };
    let playing = p.is_playing();
    let muted = p.muted();
    let dur = p.duration().as_secs_f64();
    let cur = p.frame_position() as f64 / p.sample_rate().max(1) as f64;
    let frac = if dur > 0.1 {
        (cur / dur).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    let rate = s.media.voice_rates.get(&msg_id).copied().unwrap_or(1.0);
    let rate_lbl = if (rate - 1.5).abs() < 0.05 {
        "1.5x"
    } else if (rate - 2.0).abs() < 0.05 {
        "2.0x"
    } else {
        "1.0x"
    };
    let accent = Color::srgb_u8(0x69, 0xB8, 0xF5);
    let bar = el()
        .key("voice-mini-player")
        .w_full()
        .h(38.0)
        .fill(Color::srgb_u8(0x1E, 0x21, 0x28))
        .child(
            row()
                .w_full()
                .h_full()
                .px(12.0)
                .gap(8.0)
                .center_y()
                .child(
                    el().key("voice-mini-prev")
                        .role("button")
                        .label("Предыдущее голосовое")
                        .size(26.0, 26.0)
                        .radius(13.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| s.voice_step(-1))
                        .child(text("⏮").font(TextStyle::new(12.0, 600.0)).color(accent)),
                )
                .child(
                    el().key("voice-mini-playpause")
                        .role("button")
                        .label(if playing { "Пауза" } else { "Воспроизвести" })
                        .size(26.0, 26.0)
                        .radius(13.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(move |s: &mut State| s.toggle_voice_note(chat_id, msg_id))
                        .child(
                            text(if playing { "⏸" } else { "▶" })
                                .font(TextStyle::new(12.5, 700.0))
                                .color(accent),
                        ),
                )
                .child(
                    el().key("voice-mini-next")
                        .role("button")
                        .label("Следующее голосовое")
                        .size(26.0, 26.0)
                        .radius(13.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| s.voice_step(1))
                        .child(text("⏭").font(TextStyle::new(12.0, 600.0)).color(accent)),
                )
                .child(
                    row()
                        .grow(1.0)
                        .shrink()
                        .min_w(0.0)
                        .h_full()
                        .gap(6.0)
                        .center_y()
                        .child(
                            text(label)
                                .font(TextStyle::new(12.5, 600.0))
                                .color(t.text)
                                .truncate(),
                        ),
                )
                .child(
                    mini_icon_btn(
                        "voice-mini-mute",
                        if muted { "Включить звук" } else { "Выключить звук" },
                        if muted { t.text_secondary } else { accent },
                        speaker_icon(muted, if muted { t.text_secondary } else { accent }),
                    )
                    .on_press(|s: &mut State| s.toggle_voice_mute()),
                )
                .child(
                    el().key("voice-mini-speed")
                        .role("button")
                        .label("Скорость воспроизведения")
                        .h(24.0)
                        .px(7.0)
                        .radius(8.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(move |s: &mut State| s.cycle_voice_speed(msg_id))
                        .child(
                            text(rate_lbl)
                                .font(TextStyle::new(11.0, 600.0))
                                .color(t.text_secondary),
                        ),
                )
                .child(
                    el().key("voice-mini-close")
                        .role("button")
                        .label("Закрыть плеер")
                        .size(26.0, 26.0)
                        .radius(13.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| s.stop_voice())
                        .child(text("✕").font(type_::LABEL).color(t.text_secondary)),
                ),
        )
        .child(
            el().absolute(0.0, 36.0)
                .w_full()
                .h(2.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                .child(
                    el().absolute(0.0, 0.0)
                        .w(1280.0 * frac)
                        .h(2.0)
                        .fill(accent),
                ),
        );
    Some(bar)
}
