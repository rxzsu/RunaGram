use rune::tok::{self, motion, type_};
use rune::{Color, El, ImageLimits, Pixels, SurfaceFit, Tx, col, el, raster_rgba_cover, row, text};
use std::sync::OnceLock;

pub const TITLEBAR_HEIGHT: f32 = 36.0;

static LOGO_BYTES: &[u8] = include_bytes!("../logo.png");

fn logo_pixels() -> Option<&'static Pixels> {
    static LOGO: OnceLock<Option<Pixels>> = OnceLock::new();
    LOGO.get_or_init(|| {
        let rgba = raster_rgba_cover(LOGO_BYTES, 48, ImageLimits::default()).ok()?;
        Some(Pixels::from_rgba(48, 48, rgba))
    })
    .as_ref()
}

pub fn auth_logo_pixels() -> Option<&'static Pixels> {
    static AUTH_LOGO: OnceLock<Option<Pixels>> = OnceLock::new();
    AUTH_LOGO
        .get_or_init(|| {
            let rgba = raster_rgba_cover(LOGO_BYTES, 144, ImageLimits::default()).ok()?;
            Some(Pixels::from_rgba(144, 144, rgba))
        })
        .as_ref()
}

pub fn title_bar<S: 'static>(maximized: bool, active_title: Option<&str>) -> El {
    let t = tok::theme(true);
    let bg = Color::srgb_u8(0x10, 0x11, 0x15);
    let border = Color::srgb_u8(0x1E, 0x20, 0x28);

    let logo_badge = if let Some(px) = logo_pixels() {
        el().size(20.0, 20.0)
            .radius(10.0)
            .clip_rounded(10.0)
            .pixels_fit(px, SurfaceFit::ScaleDown)
    } else {
        el().size(20.0, 20.0)
            .radius(10.0)
            .fill(Color::srgb_u8(0x2A, 0xAB, 0xEE))
            .center()
            .child(text("R").font(type_::LABEL).color(Color::WHITE))
    };

    let brand = row()
        .h_full()
        .px(12.0)
        .gap(8.0)
        .center_y()
        .child(logo_badge)
        .child(text("RunaGram").font(type_::LABEL).color(t.text));

    let drag_spacer = el().key("titlebar-drag").grow(1.0).h_full().window_drag();

    let min_btn = caption_button::<S>(
        "win-min",
        "Свернуть",
        "—",
        t.text_secondary,
        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14),
        |tx: &mut Tx| tx.minimize(),
    );

    let max_glyph = if maximized { "❐" } else { "□" };
    let max_label = if maximized {
        "Восстановить"
    } else {
        "Развернуть"
    };
    let max_btn = caption_button::<S>(
        "win-max",
        max_label,
        max_glyph,
        t.text_secondary,
        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14),
        |tx: &mut Tx| tx.toggle_maximized(),
    );

    let close_btn = caption_button::<S>(
        "win-close",
        "Закрыть",
        "✕",
        t.text_secondary,
        Color::srgb_u8(0xE8, 0x11, 0x23),
        |tx: &mut Tx| tx.close_window(),
    );

    let center_title = if let Some(chat_name) = active_title {
        el().key("titlebar-center")
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .center()
            .child(
                text(chat_name.to_string())
                    .font(type_::LABEL)
                    .color(t.text)
                    .truncate(),
            )
    } else {
        el().size(0.0, 0.0)
    };

    let bar = row()
        .key("titlebar")
        .w_full()
        .h(TITLEBAR_HEIGHT)
        .fill(bg)
        .center_y()
        .window_drag()
        .child(brand)
        .child(drag_spacer)
        .child(row().h_full().child(min_btn).child(max_btn).child(close_btn));

    let bar = el()
        .w_full()
        .h(TITLEBAR_HEIGHT)
        .child(bar)
        .child(center_title);

    col()
        .w_full()
        .child(bar)
        .child(el().w_full().h(1.0).fill(border))
}

fn caption_button<S: 'static>(
    key: &'static str,
    label: &'static str,
    glyph: &'static str,
    fg: Color,
    hover_fill: Color,
    action: fn(&mut Tx),
) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .w(44.0)
        .h_full()
        .center()
        .hover(hover_fill)
        .press(hover_fill.alpha(0.8))
        .motion(motion::SNAPPY)
        .on_press(move |_s: &mut S, tx: &mut Tx| action(tx))
        .child(text(glyph).font(type_::LABEL).color(fg).a11y_hidden())
}
