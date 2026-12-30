use super::*;

pub fn story_viewer_modal(s: &State, t: Theme) -> El {
    let Some((chat_id, idx)) = s.profile.story_viewer else {
        return el().size(0.0, 0.0);
    };
    let story_ids = s
        .sidebar
        .active_stories
        .get(&chat_id)
        .map(|st| st.story_ids.clone())
        .unwrap_or_default();
    let total = story_ids.len().max(1);
    let cur_idx = idx.min(total - 1);
    let cur_id = story_ids.get(cur_idx).copied().unwrap_or(0);
    let story = s.profile.loaded_stories.get(&(chat_id, cur_id));
    let poster_name = s
        .sidebar
        .chats
        .get(&chat_id)
        .map(|c| c.title.clone())
        .unwrap_or_else(|| "История".into());

    let mut progress_bars = row().w_full().gap(4.0);
    for i in 0..total {
        progress_bars = progress_bars.child(
            el().grow(1.0)
                .h(2.5)
                .radius(1.5)
                .fill(if i <= cur_idx {
                    Color::WHITE
                } else {
                    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x2E)
                }),
        );
    }

    let media = if let Some(st) = story {
        if let Some(p) = &st.photo_path
            && let Some(dec) = s.media.images.get(p, false)
        {
            el().w_full()
                .grow(1.0)
                .min_h(320.0)
                .radius(14.0)
                .clip_rounded(14.0)
                .pixels_fit(&dec.pixels, SurfaceFit::Fit)
        } else if st.is_video {
            let vpath = st.video_path.clone();
            el().w_full()
                .grow(1.0)
                .min_h(320.0)
                .radius(14.0)
                .fill(Color::srgb_u8(0x16, 0x1A, 0x24))
                .center()
                .child(
                    col().gap(8.0).items_center()
                        .child(
                            text(if vpath.is_some() {
                                "Видео-история готова"
                            } else {
                                "Загрузка видео…"
                            })
                            .font(type_::BODY)
                            .color(t.text_secondary),
                        )
                        .child(if let Some(vp) = vpath {
                            el().key("story-play-video-btn")
                                .role("button")
                                .label("Открыть видео-историю")
                                .px(14.0)
                                .h(32.0)
                                .radius(16.0)
                                .fill(tg_blue())
                                .center()
                                .on_press(move |_s: &mut State, tx: &mut rune::Tx| {
                                    let _ = tx.open_path(&vp);
                                })
                                .child(
                                    text("Смотреть видео")
                                        .font(TextStyle::new(12.5, 600.0))
                                        .color(Color::WHITE),
                                )
                        } else {
                            el().size(0.0, 0.0)
                        }),
                )
        } else {
            el().w_full()
                .grow(1.0)
                .min_h(320.0)
                .radius(14.0)
                .fill(Color::srgb_u8(0x16, 0x1A, 0x24))
                .center()
                .child(
                    text("Загрузка медиа…")
                        .font(type_::BODY)
                        .color(t.text_secondary),
                )
        }
    } else {
        el().w_full()
            .grow(1.0)
            .min_h(320.0)
            .radius(14.0)
            .fill(Color::srgb_u8(0x16, 0x1A, 0x24))
            .center()
            .child(
                text("Загрузка истории…")
                    .font(type_::BODY)
                    .color(t.text_secondary),
            )
    };

    let card = col()
        .key("story-viewer-card")
        .w(380.0)
        .h(620.0)
        .padding(14.0)
        .gap(10.0)
        .radius(20.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0x10, 0x12, 0x18, 0xF5))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x18))
        .shadow(16.0, 42.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x70))
        .on_press(|_: &mut State| {})
        .child(progress_bars)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(
                    col()
                        .gap(1.0)
                        .child(
                            text(poster_name)
                                .font(TextStyle::new(13.5, 600.0))
                                .color(Color::WHITE),
                        )
                        .child(
                            text(
                                story
                                    .map(|st| format::format_chat_time(st.date))
                                    .unwrap_or_default(),
                            )
                            .font(TextStyle::new(11.0, 400.0))
                            .color(t.text_secondary),
                        ),
                )
                .child(
                    el().key("story-pin-btn")
                        .role("button")
                        .label("Закрепить в профиле")
                        .size(28.0, 28.0)
                        .radius(14.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
                        .center()
                        .on_press(move |s: &mut State| {
                            if let Some(td) = &s.td
                                && cur_id != 0
                            {
                                td.toggle_story_is_posted_to_chat_page(chat_id, cur_id, true);
                                s.toast("История закреплена в профиле".into());
                            }
                        })
                        .child(text("📌").font(TextStyle::new(12.5, 400.0)).color(Color::WHITE)),
                )
                .child(
                    el().key("story-del-btn")
                        .role("button")
                        .label("Удалить историю")
                        .size(28.0, 28.0)
                        .radius(14.0)
                        .hover(Color::srgba_u8(0xF0, 0x7A, 0x72, 0x28))
                        .center()
                        .on_press(move |s: &mut State| {
                            if let Some(td) = &s.td
                                && cur_id != 0
                            {
                                td.delete_story(chat_id, cur_id);
                                s.close_story_viewer();
                                s.toast("История удалена".into());
                            }
                        })
                        .child(text("🗑").font(TextStyle::new(12.5, 400.0)).color(Color::WHITE)),
                )
                .child(
                    el().key("story-close-btn")
                        .role("button")
                        .label("Закрыть историю")
                        .size(28.0, 28.0)
                        .radius(14.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
                        .center()
                        .on_press(|s: &mut State| s.close_story_viewer())
                        .child(text("✕").font(type_::LABEL).color(Color::WHITE)),
                ),
        )
        .child(media)
        .child(if let Some(cap) = story.map(|st| st.caption.as_str()).filter(|c| !c.is_empty()) {
            text(cap.to_string())
                .font(TextStyle::new(13.0, 400.0))
                .color(Color::WHITE)
                .wrap()
        } else {
            el().size(0.0, 0.0)
        })
        .child({
            let mut rx_row = row().w_full().gap(6.0).justify_center();
            for em in ["❤️", "🔥", "👍", "😂"] {
                let px = s.media.emoji_atlas.get(em);
                rx_row = rx_row.child(
                    el().key(format!("story-rx-{em}"))
                        .role("button")
                        .label(format!("Реакция {em}"))
                        .h(30.0)
                        .px(10.0)
                        .radius(15.0)
                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x22))
                        .press_scale(0.92)
                        .motion(motion::SNAPPY)
                        .center()
                        .on_press(move |s: &mut State| {
                            if let Some(td) = &s.td
                                && cur_id != 0
                            {
                                td.set_story_reaction(chat_id, cur_id, em);
                                s.toast(format!("Реакция {em} отправлена"));
                            }
                        })
                        .child(if let Some(p) = px {
                            el().size(18.0, 18.0).pixels_fit(&p, SurfaceFit::Fit)
                        } else {
                            text(em).font(type_::LABEL).color(Color::WHITE)
                        }),
                );
            }
            rx_row
        })
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    el().key("story-prev-btn")
                        .role("button")
                        .label("Предыдущая история")
                        .grow(1.0)
                        .h(34.0)
                        .radius(10.0)
                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x18))
                        .center()
                        .on_press(move |s: &mut State| s.step_story_viewer(-1))
                        .child(text("← Назад").font(type_::LABEL).color(Color::WHITE)),
                )
                .child(
                    el().key("story-next-btn")
                        .role("button")
                        .label("Следующая история")
                        .grow(1.0)
                        .h(34.0)
                        .radius(10.0)
                        .fill(tg_blue())
                        .hover(tg_blue().alpha(0.88))
                        .center()
                        .on_press(move |s: &mut State| s.step_story_viewer(1))
                        .child(text("Далее →").font(type_::LABEL).color(Color::WHITE)),
                ),
        );

    el().key("story-viewer-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x72))
        .center()
        .on_press(|s: &mut State| s.close_story_viewer())
        .child(card)
}
