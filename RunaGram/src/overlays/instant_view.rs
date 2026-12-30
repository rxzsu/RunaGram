use super::*;
use crate::tdlib::InstantViewBlock;

pub fn instant_view_modal(s: &State, t: Theme) -> El {
    let Some(iv) = &s.chat.instant_view else {
        return el().size(0.0, 0.0);
    };
    let open_url = iv.url.clone();
    let header_title = iv
        .blocks
        .iter()
        .find_map(|b| match b {
            InstantViewBlock::Title(s) => Some(s.clone()),
            _ => None,
        })
        .unwrap_or_else(|| "Instant View".to_string());

    let mut article = col().w_full().gap(12.0).px(24.0).py(18.0);
    for (bi, block) in iv.blocks.iter().enumerate() {
        match block {
            InstantViewBlock::Title(title) => {
                article = article.child(
                    text(title.clone())
                        .font(TextStyle::new(22.0, 700.0))
                        .color(Color::WHITE)
                        .wrap(),
                );
            }
            InstantViewBlock::Subtitle(sub) => {
                article = article.child(
                    text(sub.clone())
                        .font(TextStyle::new(14.5, 500.0))
                        .color(Color::srgba_u8(0xD8, 0xDF, 0xEA, 0xE8))
                        .wrap(),
                );
            }
            InstantViewBlock::Header(hdr) => {
                article = article.child(
                    el().w_full()
                        .pt(6.0)
                        .child(
                            text(hdr.clone())
                                .font(TextStyle::new(16.5, 700.0))
                                .color(Color::WHITE)
                                .wrap(),
                        ),
                );
            }
            InstantViewBlock::AuthorDate(meta) => {
                article = article.child(
                    text(meta.clone())
                        .font(TextStyle::new(12.0, 400.0))
                        .color(t.text_secondary)
                        .wrap(),
                );
            }
            InstantViewBlock::Photo {
                path, caption, ..
            } => {
                let img = if let Some(p) = path
                    && let Some(dec) = s
                        .media
                        .images
                        .get(p, false)
                        .or_else(|| s.media.images.get(p, true))
                {
                    let lp = p.clone();
                    el().key(format!("iv-photo-{bi}"))
                        .role("button")
                        .label("Открыть фото")
                        .w_full()
                        .max_h(380.0)
                        .radius(12.0)
                        .clip_rounded(12.0)
                        .fill(Color::srgb_u8(0x0E, 0x11, 0x17))
                        .center()
                        .on_press(move |s: &mut State| {
                            s.media.lightbox_path = Some(lp.clone());
                        })
                        .child(
                            el().w_full()
                                .max_h(380.0)
                                .pixels_fit(&dec.pixels, SurfaceFit::Fit),
                        )
                } else {
                    el().key(format!("iv-photo-wait-{bi}"))
                        .w_full()
                        .h(180.0)
                        .radius(12.0)
                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x05))
                        .center()
                        .child(
                            text("Загрузка фото…")
                                .font(type_::LABEL)
                                .color(t.text_secondary),
                        )
                };
                let mut wrap = col().w_full().gap(6.0).child(img);
                if !caption.is_empty() {
                    wrap = wrap.child(
                        text(caption.clone())
                            .font(TextStyle::new(12.0, 400.0))
                            .color(t.text_secondary)
                            .wrap(),
                    );
                }
                article = article.child(wrap);
            }
            InstantViewBlock::Paragraph(p) => {
                article = article.child(
                    text(p.clone())
                        .font(TextStyle::new(13.5, 400.0))
                        .color(t.text)
                        .wrap(),
                );
            }
            InstantViewBlock::Quote(q) => {
                article = article.child(
                    row()
                        .key(format!("iv-quote-{bi}"))
                        .w_full()
                        .gap(10.0)
                        .px(12.0)
                        .py(9.0)
                        .radius(8.0)
                        .fill(Color::srgba_u8(0x2A, 0xAB, 0xEE, 0x10))
                        .child(
                            el().w(3.0)
                                .h_full()
                                .min_h(18.0)
                                .radius(1.5)
                                .fill(tg_blue()),
                        )
                        .child(
                            text(q.clone())
                                .font(TextStyle::new(13.0, 400.0))
                                .color(Color::srgba_u8(0xE8, 0xEE, 0xF5, 0xF0))
                                .wrap()
                                .grow(1.0)
                                .shrink()
                                .min_w(0.0),
                        ),
                );
            }
            InstantViewBlock::Code { text: code, language } => {
                let lang = if language.trim().is_empty() {
                    crate::markdown::detect_code_language(code)
                } else {
                    language.as_str()
                };
                let mut spans = crate::markdown::highlight_code_spans(code, lang);
                let mut base = rune::Span::new(0, code.len());
                base.mono = true;
                spans.insert(0, base);

                let mut code_card = col()
                    .key(format!("iv-code-{bi}"))
                    .w_full()
                    .radius(10.0)
                    .clip_rounded(10.0)
                    .fill(Color::srgba_u8(0x0B, 0x0E, 0x14, 0xD8))
                    .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12));
                if !lang.is_empty() && lang != "code" {
                    code_card = code_card.child(
                        row()
                            .w_full()
                            .px(12.0)
                            .py(5.0)
                            .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x05))
                            .border_sides(
                                [0.0, 0.0, 1.0, 0.0],
                                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C),
                            )
                            .child(
                                text(lang.to_ascii_uppercase())
                                    .font(TextStyle::new(10.5, 600.0))
                                    .color(t.text_secondary),
                            ),
                    );
                }
                code_card = code_card.child(
                    el().w_full()
                        .scroll_x()
                        .px(12.0)
                        .py(10.0)
                        .child(
                            rune::rich(code.clone(), spans)
                                .font(TextStyle::new(12.2, 400.0))
                                .color(Color::srgba_u8(0xE6, 0xED, 0xF5, 0xF5)),
                        ),
                );
                article = article.child(code_card);
            }
            InstantViewBlock::Table(table_rows) => {
                let mut tbl = col()
                    .key(format!("iv-tbl-{bi}"))
                    .w_full()
                    .radius(8.0)
                    .clip_rounded(8.0)
                    .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16));
                for (ri, rcells) in table_rows.iter().enumerate() {
                    let mut trow = row().w_full().fill(if ri % 2 == 0 {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07)
                    } else {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x02)
                    });
                    if ri > 0 {
                        trow = trow.border_sides(
                            [1.0, 0.0, 0.0, 0.0],
                            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E),
                        );
                    }
                    for (ci, cell) in rcells.iter().enumerate() {
                        let mut cbox = el().grow(1.0).shrink().min_w(0.0).px(9.0).py(6.0);
                        if ci > 0 {
                            cbox = cbox.border_sides(
                                [0.0, 0.0, 0.0, 1.0],
                                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E),
                            );
                        }
                        cbox = cbox.child(
                            text(cell.clone())
                                .font(TextStyle::new(12.0, if ci == 0 { 500.0 } else { 400.0 }))
                                .color(if ci == 0 { t.text_secondary } else { Color::WHITE })
                                .wrap(),
                        );
                        trow = trow.child(cbox);
                    }
                    tbl = tbl.child(trow);
                }
                article = article.child(tbl);
            }
        }
    }

    let card = col()
        .key("instant-view-card")
        .w(680.0)
        .h(720.0)
        .radius(18.0)
        .continuous_corners()
        .clip_rounded(18.0)
        .fill(Color::srgba_u8(0x13, 0x16, 0x1E, 0xD8))
        .backdrop_blur(BackdropBlur::new(26.0).saturate(1.4).brightness(1.03))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
        .shadow(16.0, 42.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x70))
        .on_press(|_: &mut State| {})
        .child(
            row()
                .w_full()
                .h(52.0)
                .px(16.0)
                .gap(10.0)
                .center_y()
                .justify_between()
                .fill(Color::srgba_u8(0x18, 0x1B, 0x24, 0xDF))
                .border_sides([0.0, 0.0, 1.0, 0.0], Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
                .child(
                    text(header_title)
                        .font(TextStyle::new(14.5, 600.0))
                        .color(Color::WHITE)
                        .truncate()
                        .grow(1.0)
                        .shrink()
                        .min_w(0.0),
                )
                .child(
                    row()
                        .gap(8.0)
                        .center_y()
                        .child(
                            el().key("iv-open-browser")
                                .role("button")
                                .label("Открыть в браузере")
                                .px(10.0)
                                .h(28.0)
                                .radius(14.0)
                                .fill(tg_blue().alpha(0.22))
                                .hover(tg_blue().alpha(0.35))
                                .center()
                                .on_press(move |_s: &mut State, tx: &mut rune::Tx| {
                                    let _ = tx.open_url(&open_url);
                                })
                                .child(
                                    text("Браузер ↗")
                                        .font(TextStyle::new(11.5, 600.0))
                                        .color(tg_blue()),
                                ),
                        )
                        .child(
                            el().key("iv-close")
                                .role("button")
                                .label("Закрыть Instant View")
                                .size(28.0, 28.0)
                                .radius(14.0)
                                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
                                .center()
                                .on_press(|s: &mut State| s.chat.instant_view = None)
                                .child(text("✕").font(type_::LABEL).color(t.text_secondary)),
                        ),
                ),
        )
        .child(
            col()
                .w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .scroll(rune::ScrollSpec::default())
                .child(article),
        );

    el().key("instant-view-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x72))
        .center()
        .on_press(|s: &mut State| s.chat.instant_view = None)
        .child(card)
}
