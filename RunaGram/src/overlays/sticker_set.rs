use super::*;
use crate::tdlib::StickerItem;
use rune::ScrollSpec;

fn sticker_cell_visual(s: &State, st: &StickerItem, size: f32, t: Theme) -> El {
    let p = st.path.as_ref().or(st.thumb_path.as_ref());
    if let Some(path) = p {
        let is_tgs = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("tgs"));
        if is_tgs && let Some(px) = s.media.emoji_anims.pixels(path) {
            return el().size(size, size).pixels_fit(px, SurfaceFit::ScaleDown);
        }
        if let Some(dec) = s
            .media
            .images
            .get(path, false)
            .or_else(|| s.media.images.get(path, true))
        {
            return el()
                .size(size, size)
                .pixels_fit(&dec.pixels, SurfaceFit::ScaleDown);
        }
    }
    el().size(size, size).center().child(
        text(if st.emoji.is_empty() {
            "🙂".into()
        } else {
            st.emoji.clone()
        })
        .font(TextStyle::new(size * 0.5, 400.0))
        .color(t.text),
    )
}

pub fn sticker_set_modal(s: &State, t: Theme) -> El {
    let Some(set_id) = s.chat.sticker_set_modal_id else {
        return el().size(0.0, 0.0);
    };
    let pack = s
        .chat
        .sticker_set_modal_pack
        .as_ref()
        .filter(|p| p.id == set_id)
        .or_else(|| s.chat.sticker_packs.iter().find(|p| p.id == set_id));

    let installed = s.chat.sticker_packs.iter().any(|p| p.id == set_id);

    let title = pack
        .map(|p| p.title.clone())
        .unwrap_or_else(|| "Набор стикеров".into());
    let count = pack.map(|p| p.stickers.len()).unwrap_or(0);

    let header = row()
        .w_full()
        .justify_between()
        .center_y()
        .child(
            col()
                .gap(2.0)
                .child(
                    text(title)
                        .font(TextStyle::new(16.0, 700.0))
                        .color(t.text)
                        .truncate(),
                )
                .child(
                    text(if count > 0 {
                        format!("{count} стикеров")
                    } else {
                        "Загрузка набора…".into()
                    })
                    .font(TextStyle::new(11.5, 400.0))
                    .color(t.text_secondary),
                ),
        )
        .child(
            el().key("sticker-set-close")
                .role("button")
                .label("Закрыть набор стикеров")
                .size(28.0, 28.0)
                .radius(14.0)
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                .center()
                .on_press(|s: &mut State| {
                    s.chat.sticker_set_modal_id = None;
                    s.chat.sticker_set_modal_pack = None;
                    s.chat.sticker_preview = None;
                })
                .child(text("✕").font(type_::LABEL).color(t.text_secondary)),
        );

    let grid_body = if let Some(p) = pack {
        let mut grid = col().w_full().gap(8.0);
        for chunk in p.stickers.chunks(4) {
            let mut r = row().w_full().gap(8.0);
            for st in chunk {
                let p_clone = st.path.clone().or_else(|| st.thumb_path.clone());
                let emoji_clone = st.emoji.clone();
                let remote_clone = st.remote_id.clone();
                r = r.child(
                    el().key(format!("st-pack-{}", st.file_id))
                        .role("button")
                        .label(format!("Просмотреть стикер {}", st.emoji))
                        .w(88.0)
                        .h(88.0)
                        .radius(12.0)
                        .fill(Color::srgb_u8(0x1E, 0x22, 0x2A))
                        .hover(Color::srgb_u8(0x28, 0x2E, 0x39))
                        .press_scale(0.94)
                        .motion(motion::SNAPPY)
                        .center()
                        .on_press(move |s: &mut State| {
                            if let Some(path) = &p_clone {
                                s.media.emoji_anims.replay(path);
                            }
                            s.chat.sticker_preview =
                                Some((p_clone.clone(), emoji_clone.clone(), remote_clone.clone()));
                        })
                        .child(sticker_cell_visual(s, st, 72.0, t)),
                );
            }
            for _ in chunk.len()..4 {
                r = r.child(el().w(88.0).h(88.0));
            }
            grid = grid.child(r);
        }
        col()
            .w_full()
            .h(380.0)
            .min_h(0.0)
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .child(grid)
    } else {
        el().w_full().h(200.0).center().child(
            text("Загрузка стикеров…")
                .font(type_::LABEL)
                .color(t.text_secondary),
        )
    };

    let preview_overlay = s
        .chat
        .sticker_preview
        .clone()
        .map(|(prev_path, prev_emoji, prev_remote)| {
            let big = if let Some(path) = &prev_path {
                let is_tgs = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("tgs"));
                if is_tgs && let Some(px) = s.media.emoji_anims.pixels(path) {
                    el().size(260.0, 260.0).pixels_fit(px, SurfaceFit::ScaleDown)
                } else if let Some(dec) = s
                    .media
                    .images
                    .get(path, false)
                    .or_else(|| s.media.images.get(path, true))
                {
                    el().size(260.0, 260.0)
                        .pixels_fit(&dec.pixels, SurfaceFit::ScaleDown)
                } else {
                    el().size(260.0, 260.0).center().child(
                        text(prev_emoji.clone())
                            .font(TextStyle::new(112.0, 400.0))
                            .color(t.text),
                    )
                }
            } else {
                el().size(260.0, 260.0).center().child(
                    text(prev_emoji.clone())
                        .font(TextStyle::new(112.0, 400.0))
                        .color(t.text),
                )
            };

            el().key("sticker-preview-blur")
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .radius(18.0)
                .fill(Color::srgba_u8(0x0B, 0x0D, 0x12, 0x7A))
                .backdrop_blur(BackdropBlur::new(18.0).saturate(1.2))
                .center()
                .on_press(|s: &mut State| {
                    s.chat.sticker_preview = None;
                })
                .child(
                    col()
                        .gap(16.0)
                        .items_center()
                        .child(
                            text(prev_emoji.clone())
                                .font(TextStyle::new(28.0, 400.0))
                                .color(Color::WHITE),
                        )
                        .child(big)
                        .child(
                            el().key("sticker-preview-send")
                                .role("button")
                                .label("Отправить стикер")
                                .h(34.0)
                                .px(20.0)
                                .radius(17.0)
                                .fill(tg_blue())
                                .hover(tg_blue().alpha(0.88))
                                .press_scale(0.95)
                                .motion(motion::SNAPPY)
                                .center()
                                .on_press(move |s: &mut State| {
                                    if let (Some(td), Some(cid)) = (&s.td, s.chat.selected_chat)
                                        && !prev_remote.is_empty()
                                    {
                                        td.send_sticker_remote(cid, &prev_remote, &prev_emoji);
                                    }
                                    s.chat.sticker_preview = None;
                                    s.chat.sticker_set_modal_id = None;
                                    s.chat.sticker_set_modal_pack = None;
                                })
                                .child(
                                    text("Отправить")
                                        .font(TextStyle::new(13.0, 600.0))
                                        .color(Color::WHITE),
                                ),
                        ),
                )
        });

    let footer_btn = el()
        .key("sticker-set-toggle")
        .role("button")
        .label(if installed {
            "Удалить набор"
        } else {
            "Добавить набор"
        })
        .w_full()
        .h(40.0)
        .radius(12.0)
        .fill(if installed {
            Color::srgba_u8(0xE5, 0x53, 0x53, 0x1E)
        } else {
            tg_blue()
        })
        .hover(if installed {
            Color::srgba_u8(0xE5, 0x53, 0x53, 0x30)
        } else {
            tg_blue().alpha(0.88)
        })
        .press_scale(0.97)
        .motion(motion::SNAPPY)
        .center()
        .on_press(move |s: &mut State| {
            if let Some(td) = &s.td {
                td.change_sticker_set(set_id, !installed, false);
            }
            if installed {
                s.chat.sticker_packs.retain(|p| p.id != set_id);
                s.toast("Набор стикеров удалён".into());
            } else if let Some(p) = s.chat.sticker_set_modal_pack.clone() {
                s.chat.sticker_packs.push(p);
                s.toast("Набор стикеров добавлен".into());
            } else {
                s.toast("Набор стикеров добавлен".into());
            }
        })
        .child(
            text(if installed {
                "Удалить набор".to_string()
            } else {
                format!("Добавить набор ({count})")
            })
            .font(TextStyle::new(13.5, 700.0))
            .color(if installed {
                Color::srgb_u8(0xF0, 0x7A, 0x7A)
            } else {
                Color::WHITE
            }),
        );

    let mut card = col()
        .key("sticker-set-card")
        .w(412.0)
        .padding(16.0)
        .gap(12.0)
        .radius(18.0)
        .continuous_corners()
        .fill(Color::srgb_u8(0x15, 0x18, 0x1F))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
        .shadow(16.0, 44.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x72))
        .on_press(|_: &mut State| {})
        .child(header)
        .child(grid_body)
        .child(footer_btn);
    if let Some(ov) = preview_overlay {
        card = card.child(ov);
    }

    el().key("sticker-set-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x6E))
        .center()
        .on_press(|s: &mut State| {
            s.chat.sticker_set_modal_id = None;
            s.chat.sticker_set_modal_pack = None;
            s.chat.sticker_preview = None;
        })
        .child(card)
}
