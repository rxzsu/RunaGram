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
                .center_y()
                .justify_end()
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
