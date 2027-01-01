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

pub(super) fn search_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M9.0 3.5 A5.5 5.5 0 1 0 9.0 14.5 A5.5 5.5 0 1 0 9.0 3.5",
            1.5,
            LineCap::Round,
            color,
        )
        .stroke_svg("M13.2 13.2 L17.0 17.0", 1.5, LineCap::Round, color);
    el().size(16.0, 16.0).shape(s)
}

pub(super) fn clock_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M10.0 2.8 A7.2 7.2 0 1 0 10.0 17.2 A7.2 7.2 0 1 0 10.0 2.8",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M10.0 6.2 L10.0 10.0 L12.8 11.8", 1.4, LineCap::Round, color);
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn folder_icon(color: Color) -> El {
    let s = Shape::new().stroke_svg(
        "M2.8 5.6 C2.8 5.0 3.2 4.6 3.8 4.6 L7.6 4.6 L9.2 6.4 L16.2 6.4 C16.8 6.4 17.2 6.8 17.2 7.4 L17.2 14.2 C17.2 14.8 16.8 15.2 16.2 15.2 L3.8 15.2 C3.2 15.2 2.8 14.8 2.8 14.2 Z",
        1.4,
        LineCap::Round,
        color,
    );
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn eye_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M2.6 10.0 C4.6 6.2 7.0 4.8 10.0 4.8 C13.0 4.8 15.4 6.2 17.4 10.0 C15.4 13.8 13.0 15.2 10.0 15.2 C7.0 15.2 4.6 13.8 2.6 10.0 Z",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg(
            "M10.0 7.8 A2.2 2.2 0 1 0 10.0 12.2 A2.2 2.2 0 1 0 10.0 7.8",
            1.4,
            LineCap::Round,
            color,
        );
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn check_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg("M4.0 10.6 L8.4 15.0 L16.0 5.8", 1.8, LineCap::Round, color);
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn image_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M3.2 4.8 L16.8 4.8 C17.2 4.8 17.6 5.2 17.6 5.6 L17.6 14.4 C17.6 14.8 17.2 15.2 16.8 15.2 L3.2 15.2 C2.8 15.2 2.4 14.8 2.4 14.4 L2.4 5.6 C2.4 5.2 2.8 4.8 3.2 4.8 Z",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M2.8 13.4 L7.6 9.2 L11.2 12.2 L13.6 10.2 L17.4 13.4", 1.4, LineCap::Round, color)
        .stroke_svg("M13.0 7.4 L13.0 7.6", 1.8, LineCap::Round, color);
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn speaker_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M3.4 7.6 L6.4 7.6 L10.4 4.4 L10.4 15.6 L6.4 12.4 L3.4 12.4 Z",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M13.2 7.4 C14.4 8.6 14.4 11.4 13.2 12.6", 1.4, LineCap::Round, color)
        .stroke_svg("M15.4 5.2 C17.6 7.6 17.6 12.4 15.4 14.8", 1.4, LineCap::Round, color);
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn shield_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M10.0 2.8 L16.4 5.2 L16.4 9.6 C16.4 13.2 13.8 15.8 10.0 17.2 C6.2 15.8 3.6 13.2 3.6 9.6 L3.6 5.2 Z",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M7.2 9.8 L9.4 12.0 L13.0 7.8", 1.4, LineCap::Round, color);
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn palette_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M10.0 2.8 C5.4 2.8 2.6 6.0 2.6 9.8 C2.6 13.8 5.6 17.0 9.6 17.0 L11.4 17.0 C12.4 17.0 12.8 16.2 12.4 15.4 C12.0 14.6 12.6 13.6 13.6 13.6 L15.4 13.6 C16.4 13.6 17.4 12.8 17.4 11.4 C17.4 6.8 14.2 2.8 10.0 2.8 Z",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M6.6 8.2 L6.6 8.4", 2.2, LineCap::Round, color)
        .stroke_svg("M10.0 5.8 L10.0 6.0", 2.2, LineCap::Round, color)
        .stroke_svg("M13.4 8.2 L13.4 8.4", 2.2, LineCap::Round, color)
        .stroke_svg("M5.8 11.6 L5.8 11.8", 2.2, LineCap::Round, color);
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn gift_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg("M3.6 8.4 L16.4 8.4 L16.4 10.6 L3.6 10.6 Z", 1.4, LineCap::Round, color)
        .stroke_svg("M4.6 10.6 L4.6 16.0 C4.6 16.4 4.9 16.7 5.3 16.7 L14.7 16.7 C15.1 16.7 15.4 16.4 15.4 16.0 L15.4 10.6", 1.4, LineCap::Round, color)
        .stroke_svg("M10.0 8.4 L10.0 16.7", 1.4, LineCap::Round, color)
        .stroke_svg("M10.0 8.4 C8.6 5.4 6.8 4.6 5.8 5.6 C4.8 6.6 6.4 8.2 10.0 8.4 Z", 1.4, LineCap::Round, color)
        .stroke_svg("M10.0 8.4 C11.4 5.4 13.2 4.6 14.2 5.6 C15.2 6.6 13.6 8.2 10.0 8.4 Z", 1.4, LineCap::Round, color);
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn smile_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M10.0 2.8 A7.2 7.2 0 1 0 10.0 17.2 A7.2 7.2 0 1 0 10.0 2.8",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M7.0 7.8 L7.0 8.0", 2.0, LineCap::Round, color)
        .stroke_svg("M13.0 7.8 L13.0 8.0", 2.0, LineCap::Round, color)
        .stroke_svg("M6.8 11.6 C7.6 13.2 9.0 14.2 10.0 14.2 C11.0 14.2 12.4 13.2 13.2 11.6", 1.4, LineCap::Round, color);
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn mic_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M10.0 3.2 C8.6 3.2 7.6 4.2 7.6 5.6 L7.6 10.0 C7.6 11.4 8.6 12.4 10.0 12.4 C11.4 12.4 12.4 11.4 12.4 10.0 L12.4 5.6 C12.4 4.2 11.4 3.2 10.0 3.2 Z",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M4.8 9.8 C4.8 12.8 7.0 15.0 10.0 15.0 C13.0 15.0 15.2 12.8 15.2 9.8", 1.4, LineCap::Round, color)
        .stroke_svg("M10.0 15.0 L10.0 17.2", 1.4, LineCap::Round, color);
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn phone_icon(color: Color) -> El {
    let s = Shape::new().stroke_svg(
        "M5.2 3.4 L7.8 3.4 L9.0 7.2 L7.0 8.6 C7.8 10.8 9.2 12.2 11.4 13.0 L12.8 11.0 L16.6 12.2 L16.6 14.8 C16.6 15.6 16.0 16.4 15.0 16.4 C8.6 16.0 4.0 11.4 3.6 5.0 C3.6 4.0 4.4 3.4 5.2 3.4 Z",
        1.4,
        LineCap::Round,
        color,
    );
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn key_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M7.4 8.4 A3.6 3.6 0 1 0 7.4 15.6 A3.6 3.6 0 1 0 7.4 8.4",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M10.0 12.0 L16.8 5.2", 1.4, LineCap::Round, color)
        .stroke_svg("M14.2 7.8 L16.2 9.8", 1.4, LineCap::Round, color)
        .stroke_svg("M12.2 9.8 L14.0 11.6", 1.4, LineCap::Round, color);
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn link_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M8.4 11.6 L11.6 8.4",
            1.5,
            LineCap::Round,
            color,
        )
        .stroke_svg(
            "M7.0 9.0 L5.4 10.6 C4.2 11.8 4.2 13.8 5.4 15.0 C6.6 16.2 8.6 16.2 9.8 15.0 L11.4 13.4",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg(
            "M13.0 11.0 L14.6 9.4 C15.8 8.2 15.8 6.2 14.6 5.0 C13.4 3.8 11.4 3.8 10.2 5.0 L8.6 6.6",
            1.4,
            LineCap::Round,
            color,
        );
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn trash_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg("M4.2 6.0 L15.8 6.0", 1.4, LineCap::Round, color)
        .stroke_svg("M7.6 6.0 L7.6 4.2 L12.4 4.2 L12.4 6.0", 1.4, LineCap::Round, color)
        .stroke_svg("M5.4 6.0 L6.2 15.6 C6.3 16.2 6.7 16.6 7.3 16.6 L12.7 16.6 C13.3 16.6 13.7 16.2 13.8 15.6 L14.6 6.0", 1.4, LineCap::Round, color)
        .stroke_svg("M8.4 9.0 L8.4 13.6", 1.4, LineCap::Round, color)
        .stroke_svg("M11.6 9.0 L11.6 13.6", 1.4, LineCap::Round, color);
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn list_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg("M4.0 5.6 L16.0 5.6", 1.5, LineCap::Round, color)
        .stroke_svg("M4.0 10.0 L16.0 10.0", 1.5, LineCap::Round, color)
        .stroke_svg("M4.0 14.4 L11.0 14.4", 1.5, LineCap::Round, color);
    el().size(20.0, 20.0).shape(s)
}

pub(super) fn pin_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M10.0 3.2 L10.0 9.4",
            1.5,
            LineCap::Round,
            color,
        )
        .stroke_svg("M10.0 3.2 C7.4 3.2 5.6 5.0 5.6 7.6 C5.6 10.2 8.0 11.4 10.0 11.4 C12.0 11.4 14.4 10.2 14.4 7.6 C14.4 5.0 12.6 3.2 10.0 3.2 Z", 1.4, LineCap::Round, color)
        .stroke_svg("M10.0 11.4 L10.0 16.8", 1.5, LineCap::Round, color);
    el().size(20.0, 20.0).shape(s)
}

/// Leading glyph for a settings row, picked from its key: the reference rows all
/// carry a plain white-ish icon on the left of the card.
pub(super) fn row_icon(key: &str) -> El {
    let c = Color::srgb_u8(0xE8, 0xEC, 0xF3);
    let k = key;
    if k.contains("sound") || k.contains("notif") {
        if k.contains("sound") || k.contains("preview") || k.contains("rx-msg") || k.contains("rx-story") || k.contains("rx-poll") {
            bell_icon(c)
        } else {
            speaker_icon(c)
        }
    } else if k.contains("time") || k.contains("ttl") || k.contains("auto-delete") || k.contains("scheduled") || k.contains("read-date") || k.contains("date") {
        clock_icon(c)
    } else if k.contains("density") {
        chat_icon(c)
    } else if k.contains("folder") || k.contains("archive") {
        folder_icon(c)
    } else if k.contains("tick") || k.contains("ack") {
        check_icon(c)
    } else if k.contains("unread") || k.contains("badge") || k.contains("dot") || k.contains("online") {
        eye_icon(c)
    } else if k.contains("chat") || k.contains("reaction") {
        chat_icon(c)
    } else if k.contains("gift") {
        gift_icon(c)
    } else if k.contains("emoji") || k.contains("sticker") {
        smile_icon(c)
    } else if k.contains("voice") || k.contains("audio") || k.contains("mic") {
        mic_icon(c)
    } else if k.contains("call") || k.contains("phone") {
        phone_icon(c)
    } else if k.contains("wallpaper") || k.contains("image") || k.contains("media") || k.contains("photo") || k.contains("video") || k.contains("story") {
        image_icon(c)
    } else if k.contains("pfs") || k.contains("password") || k.contains("lock") || k.contains("key") {
        key_icon(c)
    } else if k.contains("privacy") || k.contains("security") || k.contains("new-chats") || k.contains("account") || k.contains("contact") || k.contains("registered") {
        shield_icon(c)
    } else if k.contains("link") {
        link_icon(c)
    } else if k.contains("proxy") || k.contains("ipv6") || k.contains("network") {
        globe_icon(c)
    } else if k.contains("stats") || k.contains("storage") || k.contains("data") || k.contains("cache") || k.contains("optimizer") {
        data_icon(c)
    } else if k.contains("anim") || k.contains("theme") || k.contains("appearance") || k.contains("color") {
        palette_icon(c)
    } else if k.contains("devices") || k.contains("session") || k.contains("ttl") {
        devices_icon(c)
    } else if k.contains("pin") {
        pin_icon(c)
    } else if k.contains("sort") || k.contains("list") {
        list_icon(c)
    } else if k.contains("clear") || k.contains("remove") {
        trash_icon(c)
    } else {
        sliders_icon(c)
    }
}
