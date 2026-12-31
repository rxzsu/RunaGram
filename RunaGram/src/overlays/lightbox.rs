use super::*;

pub fn photo_lightbox(s: &State, path: &std::path::Path) -> El {
    let t = tok::theme(true);
    let image_el = if let Some(decoded) = s.media.images.get(path, false) {
        let (pw, ph) = s.media.images.fit_size(path, 960.0, 620.0);
        el().key("lightbox-img")
            .size(pw, ph)
            .radius(12.0)
            .clip_rounded(12.0)
            .transition(Transition::scale(0.92).combined(Transition::opacity()))
            .motion(motion::SNAPPY)
            .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
    } else {
        el().size(320.0, 200.0)
            .radius(12.0)
            .fill(t.card)
            .center()
            .child(
                text("Загрузка изображения…")
                    .font(type_::BODY)
                    .color(t.text_secondary),
            )
    };

    let close_btn = el()
        .key("lightbox-close")
        .role("button")
        .label("Закрыть просмотр фото")
        .px(14.0)
        .h(34.0)
        .radius(17.0)
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1A))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x28))
        .press_scale(0.94)
        .motion(motion::SNAPPY)
        .center()
        .child(text("Esc  ·  Закрыть").font(type_::LABEL).color(Color::WHITE))
        .on_press(|s: &mut State| s.media.lightbox_path = None);

    let edit_path = path.to_path_buf();
    let edit_btn = el()
        .key("lightbox-edit")
        .role("button")
        .label("Редактировать фото")
        .h(34.0)
        .px(14.0)
        .radius(17.0)
        .fill(Color::srgba_u8(0x16, 0x18, 0x20, 0xD8))
        .hover(Color::srgba_u8(0x28, 0x2C, 0x38, 0xEB))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x18))
        .center()
        .on_press(move |s: &mut State| {
            s.media.photo_editor = Some(super::PhotoEditorState::new(edit_path.clone()));
            s.media.lightbox_path = None;
        })
        .child(
            text("✎ Изменить")
                .font(TextStyle::new(12.5, 600.0))
                .color(Color::WHITE),
        );

    col()
        .key("lightbox-overlay")
        .focusable(true)
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x0A, 0x0C, 0x12, 0x58))
        .backdrop_blur(BackdropBlur::new(26.0).saturate(1.2))
        .transition(Transition::opacity())
        .motion(motion::SNAPPY)
        .on_press(|s: &mut State| s.media.lightbox_path = None)
        .on_key(|s: &mut State, ev: &rune::KeyEvent, _tx: &mut rune::Tx| {
            if ev.key == rune::Key::Escape {
                s.media.lightbox_path = None;
                return true;
            }
            false
        })
        .child(
            row()
                .w_full()
                .h(56.0)
                .px(20.0)
                .gap(10.0)
                .center_y()
                .justify_end()
                .child(edit_btn)
                .child(close_btn),
        )
        .child(
            el().w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .center()
                .child(image_el),
        )
}
