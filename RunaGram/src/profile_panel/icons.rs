use super::*;

/// Faceted TON/GRAM gem icon matching Telegram's native gift marketplace diamond.
pub fn gram_gem_icon(size: f32, color: Color) -> El {
    let s = Shape::new()
        .view_box(24.0, 24.0)
        .fill_svg(
            "M6.5 3.5 L17.5 3.5 L22.0 9.0 L12.0 21.0 L2.0 9.0 Z",
            color,
        )
        .fill_svg(
            "M7.4 4.8 L16.6 4.8 L19.8 8.8 L12.0 18.4 L4.2 8.8 Z",
            Color::srgba_u8(0x00, 0x00, 0x00, 0x08),
        )
        .stroke_svg(
            "M2.6 9.0 L21.4 9.0 M8.5 9.0 L12.0 20.2 L15.5 9.0 M8.5 9.0 L10.2 3.8 M15.5 9.0 L13.8 3.8",
            1.1,
            LineCap::Round,
            Color::srgba_u8(0x00, 0x00, 0x00, 0x22),
        );
    el().size(size, size).shape(s).a11y_hidden()
}

pub(super) fn back_icon(color: Color) -> El {
    let s = Shape::new().stroke_svg("M12 4 L6 10 L12 16", 1.8, LineCap::Round, color);
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn chat_icon(color: Color) -> El {
    let s = Shape::new().stroke_svg(
        "M3.5 5.0 C3.5 4.2 4.2 3.5 5.0 3.5 L15.0 3.5 C15.8 3.5 16.5 4.2 16.5 5.0 L16.5 12.0 C16.5 12.8 15.8 13.5 15.0 13.5 L8.0 13.5 L4.5 16.5 L4.5 13.5 L5.0 13.5 C4.2 13.5 3.5 12.8 3.5 12.0 Z",
        1.4,
        LineCap::Round,
        color,
    );
    el().size(18.0, 18.0).shape(s)
}

pub(super) fn phone_icon(color: Color) -> El {
    let s = Shape::new().stroke_svg(
        "M5.5 3.5 L8.0 3.5 L9.2 6.8 L7.3 8.0 C8.2 10.0 10.0 11.8 12.0 12.7 L13.2 10.8 L16.5 12.0 L16.5 14.5 C16.5 15.6 15.6 16.5 14.5 16.5 C8.5 16.2 3.8 11.5 3.5 5.5 C3.5 4.4 4.4 3.5 5.5 3.5 Z",
        1.4,
        LineCap::Round,
        color,
    );
    el().size(18.0, 18.0).shape(s)
}

pub(super) fn bell_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M10.0 3.0 C7.5 3.0 5.5 5.0 5.5 7.5 L5.5 11.5 L4.0 13.5 L16.0 13.5 L14.5 11.5 L14.5 7.5 C14.5 5.0 12.5 3.0 10.0 3.0 Z",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M8.2 15.8 C8.7 16.5 9.3 16.8 10.0 16.8 C10.7 16.8 11.3 16.5 11.8 15.8", 1.4, LineCap::Round, color);
    el().size(18.0, 18.0).shape(s)
}

pub(super) fn info_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M10.0 2.8 A7.2 7.2 0 1 0 10.0 17.2 A7.2 7.2 0 1 0 10.0 2.8",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M10.0 9.0 L10.0 13.8", 1.5, LineCap::Round, color)
        .stroke_svg("M10.0 6.2 L10.0 6.4", 1.8, LineCap::Round, color);
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn at_icon(color: Color) -> El {
    let s = Shape::new().stroke_svg(
        "M13.2 10.0 A3.2 3.2 0 1 0 10.0 13.2 C11.8 13.2 13.2 11.8 13.2 10.0 L13.2 11.8 C13.2 12.8 14.0 13.5 15.0 13.5 C16.4 13.5 17.2 12.0 17.2 10.0 A7.2 7.2 0 1 0 13.8 16.1",
        1.4,
        LineCap::Round,
        color,
    );
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn cake_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M4.0 10.5 L16.0 10.5 L16.0 16.2 L4.0 16.2 Z",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M10.0 5.5 L10.0 10.5", 1.4, LineCap::Round, color)
        .stroke_svg("M6.5 7.2 L6.5 10.5", 1.4, LineCap::Round, color)
        .stroke_svg("M13.5 7.2 L13.5 10.5", 1.4, LineCap::Round, color);
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn search_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M8.8 3.6 A5.2 5.2 0 1 0 8.8 14.0 A5.2 5.2 0 1 0 8.8 3.6",
            1.5,
            LineCap::Round,
            color,
        )
        .stroke_svg("M12.6 12.6 L16.5 16.5", 1.6, LineCap::Round, color);
    el().size(18.0, 18.0).shape(s)
}

pub(super) fn gift_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg("M3.5 8.0 L16.5 8.0 L16.5 11.0 L3.5 11.0 Z", 1.3, LineCap::Round, color)
        .stroke_svg("M4.8 11.0 L15.2 11.0 L15.2 16.5 L4.8 16.5 Z", 1.3, LineCap::Round, color)
        .stroke_svg("M10.0 8.0 L10.0 16.5", 1.3, LineCap::Round, color)
        .stroke_svg("M10.0 8.0 C8.4 4.2 5.4 5.2 6.8 8.0", 1.3, LineCap::Round, color)
        .stroke_svg("M10.0 8.0 C11.6 4.2 14.6 5.2 13.2 8.0", 1.3, LineCap::Round, color);
    el().size(18.0, 18.0).shape(s)
}
