use super::*;

pub(super) fn tab_icon(tab: SettingsTab, color: Color) -> El {
    match tab {
        SettingsTab::Root => info_icon(color),
        SettingsTab::Account => person_icon(color),
        SettingsTab::Privacy => lock_icon(color),
        SettingsTab::Devices => devices_icon(color),
        SettingsTab::Appearance => sliders_icon(color),
        SettingsTab::Chats => chat_icon(color),
        SettingsTab::Notifications => bell_icon(color),
        SettingsTab::Data => data_icon(color),
        SettingsTab::Stars => star_icon(18.0, Color::srgb_u8(0xFF, 0xC8, 0x3D)),
        SettingsTab::Proxy => globe_icon(color),
        SettingsTab::About => info_icon(color),
    }
}

pub(super) fn star_icon(size: f32, color: Color) -> El {
    // 5-pointed star in a 20×20 coordinate box, scaled cleanly to `size`.
    let k = size / 20.0;
    let pts = [
        (10.0, 1.5),
        (12.6, 6.9),
        (18.5, 7.7),
        (14.2, 11.9),
        (15.2, 17.8),
        (10.0, 15.0),
        (4.8, 17.8),
        (5.8, 11.9),
        (1.5, 7.7),
        (7.4, 6.9),
    ];
    let mut d = format!("M{:.2} {:.2}", pts[0].0 * k, pts[0].1 * k);
    for &(x, y) in &pts[1..] {
        d.push_str(&format!(" L{:.2} {:.2}", x * k, y * k));
    }
    d.push_str(" Z");
    el().size(size, size).shape(Shape::new().fill_svg(&d, color))
}

pub(super) fn lock_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M6.0 9.0 L14.0 9.0 C14.6 9.0 15.0 9.4 15.0 10.0 L15.0 15.5 C15.0 16.1 14.6 16.5 14.0 16.5 L6.0 16.5 C5.4 16.5 5.0 16.1 5.0 15.5 L5.0 10.0 C5.0 9.4 5.4 9.0 6.0 9.0 Z",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg(
            "M7.2 9.0 L7.2 6.8 C7.2 5.2 8.4 4.0 10.0 4.0 C11.6 4.0 12.8 5.2 12.8 6.8 L12.8 9.0",
            1.4,
            LineCap::Round,
            color,
        );
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn devices_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M3.5 4.5 L13.0 4.5 C13.5 4.5 13.8 4.8 13.8 5.3 L13.8 12.5 C13.8 13.0 13.5 13.3 13.0 13.3 L3.5 13.3 C3.0 13.3 2.7 13.0 2.7 12.5 L2.7 5.3 C2.7 4.8 3.0 4.5 3.5 4.5 Z",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M6.2 16.2 L10.3 16.2", 1.4, LineCap::Round, color)
        .stroke_svg(
            "M11.8 7.0 L16.0 7.0 C16.4 7.0 16.7 7.3 16.7 7.7 L16.7 14.3 C16.7 14.7 16.4 15.0 16.0 15.0 L11.8 15.0 C11.4 15.0 11.1 14.7 11.1 14.3 L11.1 7.7 C11.1 7.3 11.4 7.0 11.8 7.0 Z",
            1.4,
            LineCap::Round,
            color,
        );
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn data_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M4.5 5.5 C4.5 4.4 7.0 3.5 10.0 3.5 C13.0 3.5 15.5 4.4 15.5 5.5 C15.5 6.6 13.0 7.5 10.0 7.5 C7.0 7.5 4.5 6.6 4.5 5.5 Z",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg(
            "M4.5 5.5 L4.5 14.5 C4.5 15.6 7.0 16.5 10.0 16.5 C13.0 16.5 15.5 15.6 15.5 14.5 L15.5 5.5",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg(
            "M4.5 10.0 C4.5 11.1 7.0 12.0 10.0 12.0 C13.0 12.0 15.5 11.1 15.5 10.0",
            1.4,
            LineCap::Round,
            color,
        );
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn chat_icon(color: Color) -> El {
    let s = Shape::new().stroke_svg(
        "M3.5 4.5 L16.5 4.5 C17.1 4.5 17.5 4.9 17.5 5.5 L17.5 13.0 C17.5 13.6 17.1 14.0 16.5 14.0 L8.5 14.0 L4.5 16.8 L4.5 14.0 L3.5 14.0 C2.9 14.0 2.5 13.6 2.5 13.0 L2.5 5.5 C2.5 4.9 2.9 4.5 3.5 4.5 Z",
        1.4,
        LineCap::Round,
        color,
    );
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn close_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg("M5.0 5.0 L15.0 15.0", 1.7, LineCap::Round, color)
        .stroke_svg("M15.0 5.0 L5.0 15.0", 1.7, LineCap::Round, color);
    el().size(14.0, 14.0).shape(s)
}

pub(super) fn chevron_left(color: Color) -> El {
    let s = Shape::new().stroke_svg("M12.0 4.0 L6.0 10.0 L12.0 16.0", 1.8, LineCap::Round, color);
    el().size(14.0, 16.0).shape(s)
}

pub(super) fn chevron_right(color: Color) -> El {
    let s = Shape::new().stroke_svg("M8.0 4.0 L14.0 10.0 L8.0 16.0", 1.6, LineCap::Round, color);
    el().size(12.0, 14.0).shape(s)
}

pub(super) fn sliders_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg("M4.0 6.0 L16.0 6.0", 1.5, LineCap::Round, color)
        .stroke_svg("M4.0 14.0 L16.0 14.0", 1.5, LineCap::Round, color)
        .stroke_svg("M8.0 3.8 L8.0 8.2", 2.2, LineCap::Round, color)
        .stroke_svg("M12.5 11.8 L12.5 16.2", 2.2, LineCap::Round, color);
    el().size(15.0, 15.0).shape(s)
}

pub(super) fn person_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M10.0 3.8 A2.9 2.9 0 1 0 10.0 9.6 A2.9 2.9 0 1 0 10.0 3.8",
            1.5,
            LineCap::Round,
            color,
        )
        .stroke_svg(
            "M4.4 16.2 C4.4 12.8 6.9 11.0 10.0 11.0 C13.1 11.0 15.6 12.8 15.6 16.2",
            1.5,
            LineCap::Round,
            color,
        );
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn bell_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M10.0 3.2 C7.2 3.2 5.4 5.2 5.4 8.0 L5.4 11.4 L4.2 13.8 L15.8 13.8 L14.6 11.4 L14.6 8.0 C14.6 5.2 12.8 3.2 10.0 3.2 Z",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg(
            "M8.4 16.2 C8.8 17.0 9.4 17.4 10.0 17.4 C10.6 17.4 11.2 17.0 11.6 16.2",
            1.4,
            LineCap::Round,
            color,
        );
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn globe_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M10.0 2.8 A7.2 7.2 0 1 0 10.0 17.2 A7.2 7.2 0 1 0 10.0 2.8",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M2.8 10.0 L17.2 10.0", 1.4, LineCap::Round, color)
        .stroke_svg(
            "M10.0 2.8 C6.8 6.0 6.8 14.0 10.0 17.2 C13.2 14.0 13.2 6.0 10.0 2.8",
            1.4,
            LineCap::Round,
            color,
        );
    el().size(20.0, 20.0).shape(s)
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
