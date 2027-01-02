#![allow(dead_code)] // glyph library: icons are picked by tab or row key

use super::*;
use rune::StrokeStyle;

/// Consistent 20×20 monochrome outline glyphs (round caps and joins, 1.5pt).
fn outline(d: &str, color: Color) -> Shape {
    Shape::new().stroke_svg_styled(d, 1.5, &StrokeStyle::default(), color)
}

fn glyph(shape: Shape) -> El {
    el().size(20.0, 20.0).shape(shape)
}

pub(super) fn icon_color() -> Color {
    Color::srgb_u8(0xA9, 0xB1, 0xBE)
}

pub(super) fn tab_icon(tab: SettingsTab, color: Color) -> El {
    match tab {
        SettingsTab::Root | SettingsTab::About => info_icon(color),
        SettingsTab::Account => person_icon(color),
        SettingsTab::Privacy => lock_icon(color),
        SettingsTab::Devices => devices_icon(color),
        SettingsTab::Appearance => sliders_icon(color),
        SettingsTab::Chats => chat_icon(color),
        SettingsTab::Notifications => bell_icon(color),
        SettingsTab::Data => data_icon(color),
        SettingsTab::Stars => star_icon(19.0, color),
        SettingsTab::Proxy => globe_icon(color),
    }
}

/// Telegram-style 4-point star (filled) for Stars sections.
pub(super) fn star_icon(size: f32, color: Color) -> El {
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
    el().size(size, size)
        .shape(Shape::new().fill_svg(&d, color))
}

/// Person in a circle — account / profile.
pub(super) fn person_icon(c: Color) -> El {
    glyph(
        outline("M10.0 2.8 A7.2 7.2 0 1 0 10.0 17.2 A7.2 7.2 0 1 0 10.0 2.8", c)
            .stroke_svg_styled("M10.0 7.1 A2.2 2.2 0 1 0 10.0 11.5 A2.2 2.2 0 1 0 10.0 7.1", 1.4, &StrokeStyle::default(), c)
            .stroke_svg_styled("M5.4 15.7 C6.2 13.9 7.9 12.9 10.0 12.9 C12.1 12.9 13.8 13.9 14.6 15.7", 1.4, &StrokeStyle::default(), c),
    )
}

pub(super) fn lock_icon(c: Color) -> El {
    glyph(
        outline("M5.6 8.8 L14.4 8.8 C15.1 8.8 15.6 9.3 15.6 10.0 L15.6 16.1 C15.6 16.8 15.1 17.3 14.4 17.3 L5.6 17.3 C4.9 17.3 4.4 16.8 4.4 16.1 L4.4 10.0 C4.4 9.3 4.9 8.8 5.6 8.8 Z", c)
            .stroke_svg_styled("M7.0 8.8 L7.0 6.2 C7.0 4.4 8.3 3.0 10.0 3.0 C11.7 3.0 13.0 4.4 13.0 6.2 L13.0 8.8", 1.5, &StrokeStyle::default(), c)
            .stroke_svg_styled("M10.0 12.0 L10.0 14.2", 1.4, &StrokeStyle::default(), c),
    )
}

pub(super) fn devices_icon(c: Color) -> El {
    glyph(
        outline("M3.2 4.0 L16.8 4.0 C17.5 4.0 18.0 4.5 18.0 5.2 L18.0 13.3 C18.0 14.0 17.5 14.5 16.8 14.5 L3.2 14.5 C2.5 14.5 2.0 14.0 2.0 13.3 L2.0 5.2 C2.0 4.5 2.5 4.0 3.2 4.0 Z", c)
            .stroke_svg_styled("M1.0 17.4 L19.0 17.4", 1.5, &StrokeStyle::default(), c),
    )
}

pub(super) fn data_icon(c: Color) -> El {
    glyph(
        outline("M3.2 4.2 L16.8 4.2 C17.5 4.2 18.0 4.7 18.0 5.4 L18.0 14.6 C18.0 15.3 17.5 15.8 16.8 15.8 L3.2 15.8 C2.5 15.8 2.0 15.3 2.0 14.6 L2.0 5.4 C2.0 4.7 2.5 4.2 3.2 4.2 Z", c)
            .stroke_svg_styled("M6.0 12.4 L6.0 13.6 M10.0 12.4 L10.0 13.6", 1.5, &StrokeStyle::default(), c)
            .stroke_svg_styled("M13.8 12.8 L15.2 12.8", 1.6, &StrokeStyle::default(), c),
    )
}

pub(super) fn chat_icon(c: Color) -> El {
    glyph(outline("M10.0 3.0 C5.6 3.0 2.4 5.9 2.4 9.5 C2.4 11.3 3.3 12.9 4.8 14.1 L4.2 17.2 L7.4 15.7 C8.2 15.9 9.1 16.0 10.0 16.0 C14.4 16.0 17.6 13.1 17.6 9.5 C17.6 5.9 14.4 3.0 10.0 3.0 Z", c))
}

pub(super) fn close_icon(c: Color) -> El {
    glyph(outline("M5.2 5.2 L14.8 14.8 M14.8 5.2 L5.2 14.8", c))
}

pub(super) fn sliders_icon(c: Color) -> El {
    glyph(
        outline("M3.0 5.5 L17.0 5.5 M3.0 10.0 L17.0 10.0 M3.0 14.5 L17.0 14.5", c)
            .stroke_svg_styled("M7.5 3.7 L7.5 7.3 M12.8 8.2 L12.8 11.8 M6.8 12.7 L6.8 16.3", 1.9, &StrokeStyle::default(), c),
    )
}

pub(super) fn bell_icon(c: Color) -> El {
    glyph(
        outline("M14.8 13.4 L5.2 13.4 C6.1 11.9 6.3 10.4 6.3 8.5 C6.3 6.0 7.9 4.0 10.0 4.0 C12.1 4.0 13.7 6.0 13.7 8.5 C13.7 10.4 13.9 11.9 14.8 13.4 Z", c)
            .stroke_svg_styled("M8.4 15.8 C8.8 16.6 9.4 17.0 10.0 17.0 C10.6 17.0 11.2 16.6 11.6 15.8", 1.4, &StrokeStyle::default(), c),
    )
}

pub(super) fn globe_icon(c: Color) -> El {
    glyph(
        outline("M10.0 2.8 A7.2 7.2 0 1 0 10.0 17.2 A7.2 7.2 0 1 0 10.0 2.8", c)
            .stroke_svg_styled("M2.9 10.0 L17.1 10.0", 1.3, &StrokeStyle::default(), c)
            .stroke_svg_styled("M10.0 2.8 C11.9 5.0 12.9 7.4 12.9 10.0 C12.9 12.6 11.9 15.0 10.0 17.2 C8.1 15.0 7.1 12.6 7.1 10.0 C7.1 7.4 8.1 5.0 10.0 2.8 Z", 1.3, &StrokeStyle::default(), c),
    )
}

pub(super) fn info_icon(c: Color) -> El {
    glyph(
        outline("M10.0 2.8 A7.2 7.2 0 1 0 10.0 17.2 A7.2 7.2 0 1 0 10.0 2.8", c)
            .stroke_svg_styled("M10.0 9.1 L10.0 14.0", 1.5, &StrokeStyle::default(), c)
            .stroke_svg_styled("M10.0 6.2 L10.0 6.4", 1.9, &StrokeStyle::default(), c),
    )
}

pub(super) fn chevron_icon(c: Color) -> El {
    glyph(outline("M7.6 4.8 L12.8 10.0 L7.6 15.2", c))
}

pub(super) fn search_icon(c: Color) -> El {
    glyph(
        outline("M8.8 3.2 A5.6 5.6 0 1 0 8.8 14.4 A5.6 5.6 0 1 0 8.8 3.2", c)
            .stroke_svg_styled("M13.1 13.1 L17.2 17.2", 1.5, &StrokeStyle::default(), c),
    )
}

pub(super) fn clock_icon(c: Color) -> El {
    glyph(
        outline("M10.0 2.8 A7.2 7.2 0 1 0 10.0 17.2 A7.2 7.2 0 1 0 10.0 2.8", c)
            .stroke_svg_styled("M10.0 6.0 L10.0 10.2 L13.0 11.8", 1.5, &StrokeStyle::default(), c),
    )
}

pub(super) fn folder_icon(c: Color) -> El {
    glyph(outline("M2.4 5.4 C2.4 4.7 3.0 4.2 3.7 4.2 L7.7 4.2 L9.3 6.2 L16.3 6.2 C17.0 6.2 17.6 6.8 17.6 7.5 L17.6 15.0 C17.6 15.7 17.0 16.3 16.3 16.3 L3.7 16.3 C3.0 16.3 2.4 15.7 2.4 15.0 Z", c))
}

pub(super) fn eye_icon(c: Color) -> El {
    glyph(
        outline("M2.0 10.0 C4.0 6.7 6.8 5.2 10.0 5.2 C13.2 5.2 16.0 6.7 18.0 10.0 C16.0 13.3 13.2 14.8 10.0 14.8 C6.8 14.8 4.0 13.3 2.0 10.0 Z", c)
            .stroke_svg_styled("M10.0 8.1 A1.9 1.9 0 1 0 10.0 11.9 A1.9 1.9 0 1 0 10.0 8.1", 1.4, &StrokeStyle::default(), c),
    )
}

pub(super) fn check_icon(c: Color) -> El {
    glyph(outline("M3.4 10.4 L8.0 15.0 L16.8 5.4", c))
}

pub(super) fn image_icon(c: Color) -> El {
    glyph(
        outline("M3.0 4.2 L17.0 4.2 C17.6 4.2 18.0 4.6 18.0 5.2 L18.0 14.8 C18.0 15.4 17.6 15.8 17.0 15.8 L3.0 15.8 C2.4 15.8 2.0 15.4 2.0 14.8 L2.0 5.2 C2.0 4.6 2.4 4.2 3.0 4.2 Z", c)
            .stroke_svg_styled("M6.9 8.2 A1.2 1.2 0 1 0 6.9 10.6 A1.2 1.2 0 1 0 6.9 8.2", 1.3, &StrokeStyle::default(), c)
            .stroke_svg_styled("M3.4 14.4 L7.6 10.6 L10.6 13.2 L13.6 10.4 L16.8 13.8", 1.4, &StrokeStyle::default(), c),
    )
}

pub(super) fn speaker_icon(c: Color) -> El {
    glyph(
        outline("M3.2 8.0 L6.4 8.0 L10.6 4.6 L10.6 15.4 L6.4 12.0 L3.2 12.0 C2.6 12.0 2.2 11.6 2.2 11.0 L2.2 9.0 C2.2 8.4 2.6 8.0 3.2 8.0 Z", c)
            .stroke_svg_styled("M13.4 7.4 C14.5 8.2 15.1 9.0 15.1 10.0 C15.1 11.0 14.5 11.8 13.4 12.6", 1.4, &StrokeStyle::default(), c)
            .stroke_svg_styled("M15.8 5.2 C17.7 6.5 18.6 8.1 18.6 10.0 C18.6 11.9 17.7 13.5 15.8 14.8", 1.3, &StrokeStyle::default(), c),
    )
}

pub(super) fn shield_icon(c: Color) -> El {
    glyph(outline("M10.0 2.4 L16.6 5.0 L16.6 9.9 C16.6 13.6 13.8 16.5 10.0 17.8 C6.2 16.5 3.4 13.6 3.4 9.9 L3.4 5.0 Z", c))
}

pub(super) fn palette_icon(c: Color) -> El {
    glyph(
        outline("M10.0 2.8 A7.2 7.2 0 1 0 10.0 17.2 C11.1 17.2 11.6 16.6 11.6 15.9 C11.6 15.3 11.2 14.9 11.2 14.4 C11.2 13.7 11.8 13.2 12.5 13.2 L14.0 13.2 C15.9 13.2 17.2 11.8 17.2 10.0 C17.2 6.0 14.0 2.8 10.0 2.8 Z", c)
            .stroke_svg_styled("M6.2 9.4 L6.2 9.6 M8.4 6.4 L8.4 6.6 M12.6 6.4 L12.6 6.6 M15.0 9.4 L15.0 9.6", 1.9, &StrokeStyle::default(), c),
    )
}

pub(super) fn gift_icon(c: Color) -> El {
    glyph(
        outline("M3.2 8.6 L16.8 8.6 L16.8 11.4 L3.2 11.4 Z", c)
            .stroke_svg_styled("M4.4 11.4 L4.4 16.4 C4.4 17.0 4.9 17.5 5.5 17.5 L14.5 17.5 C15.1 17.5 15.6 17.0 15.6 16.4 L15.6 11.4", 1.5, &StrokeStyle::default(), c)
            .stroke_svg_styled("M10.0 8.6 L10.0 17.5", 1.4, &StrokeStyle::default(), c)
            .stroke_svg_styled("M10.0 8.6 C8.0 8.6 6.2 7.7 6.2 6.1 C6.2 5.0 7.1 4.2 8.1 4.2 C9.4 4.2 10.0 6.2 10.0 8.6 Z M10.0 8.6 C12.0 8.6 13.8 7.7 13.8 6.1 C13.8 5.0 12.9 4.2 11.9 4.2 C10.6 4.2 10.0 6.2 10.0 8.6 Z", 1.4, &StrokeStyle::default(), c),
    )
}

pub(super) fn smile_icon(c: Color) -> El {
    glyph(
        outline("M10.0 2.8 A7.2 7.2 0 1 0 10.0 17.2 A7.2 7.2 0 1 0 10.0 2.8", c)
            .stroke_svg_styled("M6.9 8.2 L6.9 8.4 M13.1 8.2 L13.1 8.4", 1.9, &StrokeStyle::default(), c)
            .stroke_svg_styled("M6.6 11.4 C7.4 13.2 8.6 14.0 10.0 14.0 C11.4 14.0 12.6 13.2 13.4 11.4", 1.4, &StrokeStyle::default(), c),
    )
}

pub(super) fn mic_icon(c: Color) -> El {
    glyph(
        outline("M10.0 2.8 C8.6 2.8 7.5 3.9 7.5 5.3 L7.5 9.9 C7.5 11.3 8.6 12.4 10.0 12.4 C11.4 12.4 12.5 11.3 12.5 9.9 L12.5 5.3 C12.5 3.9 11.4 2.8 10.0 2.8 Z", c)
            .stroke_svg_styled("M5.0 9.4 C5.0 12.4 7.2 14.7 10.0 14.7 C12.8 14.7 15.0 12.4 15.0 9.4", 1.4, &StrokeStyle::default(), c)
            .stroke_svg_styled("M10.0 14.7 L10.0 17.4 M7.4 17.4 L12.6 17.4", 1.4, &StrokeStyle::default(), c),
    )
}

pub(super) fn phone_icon(c: Color) -> El {
    glyph(outline("M6.2 2.8 L8.6 2.8 L9.6 6.3 L7.8 7.7 C8.6 9.6 10.4 11.4 12.3 12.2 L13.7 10.4 L17.2 11.4 L17.2 13.8 C17.2 15.1 16.2 16.2 14.9 16.2 C8.9 16.0 4.0 11.1 3.8 5.1 C3.8 3.8 4.9 2.8 6.2 2.8 Z", c))
}

pub(super) fn key_icon(c: Color) -> El {
    glyph(
        outline("M13.0 3.6 A4.0 4.0 0 1 0 13.0 11.6 A4.0 4.0 0 1 0 13.0 3.6", c)
            .stroke_svg_styled("M10.2 10.4 L3.2 17.4 M6.0 14.6 L7.6 16.2 M4.4 16.2 L5.8 17.6", 1.4, &StrokeStyle::default(), c),
    )
}

pub(super) fn link_icon(c: Color) -> El {
    glyph(
        outline("M8.4 11.6 C9.6 13.0 11.2 13.7 12.6 13.7 C14.6 13.7 16.2 12.1 16.2 10.1 C16.2 8.1 14.6 6.5 12.6 6.5 L11.0 6.5", c)
            .stroke_svg_styled("M11.6 8.4 C10.4 7.0 8.8 6.3 7.4 6.3 C5.4 6.3 3.8 7.9 3.8 9.9 C3.8 11.9 5.4 13.5 7.4 13.5 L9.0 13.5", 1.5, &StrokeStyle::default(), c),
    )
}

pub(super) fn trash_icon(c: Color) -> El {
    glyph(
        outline("M3.8 5.6 L16.2 5.6 M7.8 5.6 L7.8 3.8 C7.8 3.3 8.2 3.0 8.7 3.0 L11.3 3.0 C11.8 3.0 12.2 3.3 12.2 3.8 L12.2 5.6", c)
            .stroke_svg_styled("M5.2 5.6 L5.9 16.5 C6.0 17.1 6.4 17.5 7.0 17.5 L13.0 17.5 C13.6 17.5 14.0 17.1 14.1 16.5 L14.8 5.6", 1.4, &StrokeStyle::default(), c)
            .stroke_svg_styled("M8.6 8.6 L8.6 14.6 M11.4 8.6 L11.4 14.6", 1.3, &StrokeStyle::default(), c),
    )
}

pub(super) fn list_icon(c: Color) -> El {
    glyph(
        outline("M7.2 5.4 L17.2 5.4 M7.2 10.0 L17.2 10.0 M7.2 14.6 L17.2 14.6", c)
            .stroke_svg_styled("M3.4 5.4 L3.4 5.6 M3.4 10.0 L3.4 10.2 M3.4 14.6 L3.4 14.8", 2.0, &StrokeStyle::default(), c),
    )
}

pub(super) fn pin_icon(c: Color) -> El {
    glyph(outline("M12.6 2.8 L17.2 7.4 L14.4 8.4 L12.8 11.6 L9.4 9.0 L5.0 13.4 L3.4 16.6 L6.6 15.0 L11.0 10.6 L8.4 7.2 L11.6 5.6 Z", c))
}

pub(super) fn archive_icon(c: Color) -> El {
    glyph(
        outline("M2.6 4.0 L17.4 4.0 C17.9 4.0 18.2 4.4 18.2 4.9 L18.2 7.2 L1.8 7.2 L1.8 4.9 C1.8 4.4 2.1 4.0 2.6 4.0 Z", c)
            .stroke_svg_styled("M3.2 7.2 L3.2 16.3 C3.2 16.9 3.7 17.4 4.3 17.4 L15.7 17.4 C16.3 17.4 16.8 16.9 16.8 16.3 L16.8 7.2", 1.4, &StrokeStyle::default(), c)
            .stroke_svg_styled("M8.0 10.8 L12.0 10.8", 1.5, &StrokeStyle::default(), c),
    )
}

pub(super) fn timer_icon(c: Color) -> El {
    glyph(
        outline("M10.0 3.8 A6.8 6.8 0 1 0 10.0 17.4 A6.8 6.8 0 1 0 10.0 3.8", c)
            .stroke_svg_styled("M10.0 7.0 L10.0 10.6 L12.6 11.8 M8.0 2.4 L12.0 2.4", 1.4, &StrokeStyle::default(), c),
    )
}

pub(super) fn chart_icon(c: Color) -> El {
    glyph(
        outline("M3.0 16.8 L17.0 16.8", c)
            .stroke_svg_styled("M5.2 13.8 L5.2 9.6 M9.2 13.8 L9.2 5.4 M13.2 13.8 L13.2 7.6 M17.0 13.8 L17.0 11.0", 1.9, &StrokeStyle::default(), c),
    )
}

pub(super) fn download_icon(c: Color) -> El {
    glyph(
        outline("M10.0 3.0 L10.0 12.4 M6.4 9.0 L10.0 12.6 L13.6 9.0", c)
            .stroke_svg_styled("M3.2 14.6 L3.2 16.0 C3.2 16.7 3.7 17.2 4.4 17.2 L15.6 17.2 C16.3 17.2 16.8 16.7 16.8 16.0 L16.8 14.6", 1.4, &StrokeStyle::default(), c),
    )
}

pub(super) fn video_icon(c: Color) -> El {
    glyph(
        outline("M2.6 5.6 L13.4 5.6 C14.1 5.6 14.6 6.1 14.6 6.8 L14.6 13.2 C14.6 13.9 14.1 14.4 13.4 14.4 L2.6 14.4 C1.9 14.4 1.4 13.9 1.4 13.2 L1.4 6.8 C1.4 6.1 1.9 5.6 2.6 5.6 Z", c)
            .stroke_svg_styled("M14.6 8.6 L18.2 6.4 L18.2 13.6 L14.6 11.4", 1.4, &StrokeStyle::default(), c),
    )
}

pub(super) fn music_icon(c: Color) -> El {
    glyph(
        outline("M8.0 14.6 L8.0 4.8 L16.4 3.2 L16.4 12.8", c)
            .stroke_svg_styled("M8.0 14.8 A2.0 1.6 0 1 0 8.0 11.6 A2.0 1.6 0 1 0 8.0 14.8 Z M16.4 13.0 A2.0 1.6 0 1 0 16.4 9.8 A2.0 1.6 0 1 0 16.4 13.0 Z", 1.4, &StrokeStyle::default(), c),
    )
}

pub(super) fn bolt_icon(c: Color) -> El {
    glyph(outline("M11.4 2.4 L4.8 11.0 L9.6 11.0 L8.6 17.6 L15.2 9.0 L10.4 9.0 Z", c))
}

pub(super) fn user_plus_icon(c: Color) -> El {
    glyph(
        outline("M8.4 9.6 A3.1 3.1 0 1 0 8.4 3.4 A3.1 3.1 0 1 0 8.4 9.6", c)
            .stroke_svg_styled("M2.6 16.8 C3.2 14.4 5.5 12.8 8.4 12.8 C10.0 12.8 11.4 13.2 12.5 14.0 M15.2 11.4 L15.2 17.2 M12.4 14.3 L18.0 14.3", 1.4, &StrokeStyle::default(), c),
    )
}

pub(super) fn send_icon(c: Color) -> El {
    glyph(
        outline("M17.4 2.8 L2.8 8.6 L8.6 10.8 L10.8 16.6 Z", c)
            .stroke_svg_styled("M8.6 10.8 L17.4 2.8", 1.3, &StrokeStyle::default(), c),
    )
}

pub(super) fn calendar_icon(c: Color) -> El {
    glyph(
        outline("M3.2 5.0 L16.8 5.0 C17.5 5.0 18.0 5.5 18.0 6.2 L18.0 16.8 C18.0 17.5 17.5 18.0 16.8 18.0 L3.2 18.0 C2.5 18.0 2.0 17.5 2.0 16.8 L2.0 6.2 C2.0 5.5 2.5 5.0 3.2 5.0 Z", c)
            .stroke_svg_styled("M6.4 2.8 L6.4 6.2 M13.6 2.8 L13.6 6.2 M2.4 8.8 L17.6 8.8", 1.4, &StrokeStyle::default(), c),
    )
}

pub(super) fn file_icon(c: Color) -> El {
    glyph(
        outline("M5.2 2.6 L12.2 2.6 L15.6 6.0 L15.6 17.4 L5.2 17.4 Z", c)
            .stroke_svg_styled("M12.2 2.6 L12.2 6.0 L15.6 6.0 M7.6 9.6 L13.2 9.6 M7.6 12.6 L13.2 12.6", 1.3, &StrokeStyle::default(), c),
    )
}

pub(super) fn users_icon(c: Color) -> El {
    glyph(
        outline("M7.4 9.4 A3.0 3.0 0 1 0 7.4 3.4 A3.0 3.0 0 1 0 7.4 9.4", c)
            .stroke_svg_styled("M2.0 16.8 C2.4 14.4 4.6 12.8 7.4 12.8 C9.4 12.8 11.1 13.6 12.0 14.8", 1.4, &StrokeStyle::default(), c)
            .stroke_svg_styled("M13.4 4.0 C15.1 4.2 16.4 5.6 16.4 7.4 C16.4 8.8 15.6 10.0 14.4 10.6 M14.6 13.2 C16.4 13.6 17.6 14.8 18.0 16.6", 1.3, &StrokeStyle::default(), c),
    )
}

pub(super) fn heart_icon(c: Color) -> El {
    glyph(outline("M10.0 16.8 C5.8 14.0 2.8 11.4 2.8 8.0 C2.8 5.6 4.6 3.9 6.8 3.9 C8.2 3.9 9.3 4.6 10.0 5.7 C10.7 4.6 11.8 3.9 13.2 3.9 C15.4 3.9 17.2 5.6 17.2 8.0 C17.2 11.4 14.2 14.0 10.0 16.8 Z", c))
}

pub(super) fn logout_icon(color: Color) -> El {
    glyph(
        outline("M7.8 3.4 L4.6 3.4 C3.9 3.4 3.4 3.9 3.4 4.6 L3.4 15.4 C3.4 16.1 3.9 16.6 4.6 16.6 L7.8 16.6", color)
            .stroke_svg_styled("M12.4 6.6 L15.8 10.0 L12.4 13.4 M15.8 10.0 L7.4 10.0", 1.5, &StrokeStyle::default(), color),
    )
}

// ── OS glyphs for active sessions ────────────────────────────────────────────

pub(super) fn os_windows(c: Color) -> El {
    glyph(
        outline("M3.0 4.8 L9.0 3.9 L9.0 9.4 L3.0 9.4 Z M10.6 3.6 L17.0 2.6 L17.0 9.4 L10.6 9.4 Z M3.0 10.6 L9.0 10.6 L9.0 16.1 L3.0 15.2 Z M10.6 10.6 L17.0 10.6 L17.0 17.4 L10.6 16.4 Z", c),
    )
}

pub(super) fn os_apple(c: Color) -> El {
    el().size(20.0, 20.0).shape(Shape::new().fill_svg(
        "M13.6 10.4 C13.6 8.6 15.0 7.6 15.1 7.6 C14.3 6.4 13.0 6.3 12.6 6.2 C11.5 6.1 10.5 6.9 10.0 6.9 C9.5 6.9 8.7 6.2 7.7 6.2 C6.4 6.2 5.2 7.0 4.6 8.3 C3.3 10.8 4.3 14.6 5.5 16.7 C6.1 17.7 6.8 18.8 7.8 18.7 C8.8 18.6 9.2 18.0 10.3 18.0 C11.4 18.0 11.7 18.7 12.8 18.7 C13.8 18.6 14.4 17.7 15.0 16.7 C15.7 15.6 16.0 14.5 16.0 14.4 C15.9 14.4 13.7 13.6 13.6 10.4 Z M12.2 4.8 C12.7 4.2 13.1 3.4 13.0 2.6 C12.2 2.7 11.3 3.2 10.8 3.9 C10.4 4.5 10.0 5.3 10.1 6.1 C11.0 6.2 11.8 5.5 12.2 4.8 Z",
        c,
    ))
}

pub(super) fn os_android(c: Color) -> El {
    glyph(
        outline("M4.6 9.2 L15.4 9.2 C15.9 9.2 16.3 9.6 16.3 10.1 L16.3 15.3 C16.3 15.8 15.9 16.2 15.4 16.2 L4.6 16.2 C4.1 16.2 3.7 15.8 3.7 15.3 L3.7 10.1 C3.7 9.6 4.1 9.2 4.6 9.2 Z", c)
            .stroke_svg_styled("M6.8 9.2 L5.6 5.8 M13.2 9.2 L14.4 5.8", 1.4, &StrokeStyle::default(), c)
            .stroke_svg_styled("M8.2 12.4 L8.2 12.6 M11.8 12.4 L11.8 12.6", 2.2, &StrokeStyle::default(), c),
    )
}

pub(super) fn os_linux(c: Color) -> El {
    glyph(
        outline("M10.0 2.4 C7.6 2.4 6.1 4.8 6.1 7.2 C6.1 9.1 6.7 10.2 6.0 11.9 C5.4 13.5 4.2 14.8 3.4 15.8 C4.8 16.2 6.2 16.2 7.2 15.8 L12.8 15.8 C13.8 16.2 15.2 16.2 16.6 15.8 C15.8 14.8 14.6 13.5 14.0 11.9 C13.3 10.2 13.9 9.1 13.9 7.2 C13.9 4.8 12.4 2.4 10.0 2.4 Z", c)
            .stroke_svg_styled("M8.4 6.4 L8.4 6.6 M11.6 6.4 L11.6 6.6", 2.0, &StrokeStyle::default(), c)
            .stroke_svg_styled("M9.1 8.2 L10.9 8.2 L10.0 9.2 Z", 1.2, &StrokeStyle::default(), c),
    )
}

/// OS glyph selected from TDLib `session.platform` / `system_version`.
pub(super) fn os_icon(platform: &str, version: &str) -> El {
    let p = format!("{platform} {version}").to_lowercase();
    let c = icon_color();
    if p.contains("windows") || p.contains("win32") || p.contains("win64") {
        os_windows(c)
    } else if p.contains("mac") || p.contains("ios") || p.contains("ipados") || p.contains("apple") {
        os_apple(c)
    } else if p.contains("android") {
        os_android(c)
    } else if p.contains("linux") || p.contains("ubuntu") || p.contains("fedora") {
        os_linux(c)
    } else {
        globe_icon(c)
    }
}

pub(super) fn cloud_icon(c: Color) -> El {
    glyph(outline("M6.0 15.6 L14.8 15.6 C16.5 15.6 17.8 14.3 17.8 12.7 C17.8 11.2 16.7 10.0 15.2 9.8 C14.8 6.8 12.2 4.6 9.1 4.6 C6.3 4.6 4.0 6.5 3.5 9.1 C2.2 9.5 1.4 10.7 1.4 12.1 C1.4 14.1 3.0 15.6 5.0 15.6 Z", c))
}

pub(super) fn mail_icon(c: Color) -> El {
    glyph(
        outline("M2.8 5.2 L17.2 5.2 C17.8 5.2 18.2 5.6 18.2 6.2 L18.2 14.2 C18.2 14.8 17.8 15.2 17.2 15.2 L2.8 15.2 C2.2 15.2 1.8 14.8 1.8 14.2 L1.8 6.2 C1.8 5.6 2.2 5.2 2.8 5.2 Z", c)
            .stroke_svg_styled("M2.4 5.8 L10.0 11.0 L17.6 5.8", 1.4, &StrokeStyle::default(), c),
    )
}

pub(super) fn ban_icon(c: Color) -> El {
    glyph(
        outline("M10.0 2.8 A7.2 7.2 0 1 0 10.0 17.2 A7.2 7.2 0 1 0 10.0 2.8", c)
            .stroke_svg_styled("M5.0 5.0 L15.0 15.0", 1.5, &StrokeStyle::default(), c),
    )
}

/// Monochrome leading glyph for a settings row, picked from its key.
pub(super) fn row_icon(key: &str) -> El {
    let c = icon_color();
    let k = key.to_lowercase();
    if k.contains("privacy-code") {
        key_icon(c)
    } else if k.contains("privacy-cloud-pw") {
        cloud_icon(c)
    } else if k.contains("privacy-recovery-email") {
        mail_icon(c)
    } else if k.contains("blacklist") {
        ban_icon(c)
    } else if k.contains("connected-sites") {
        globe_icon(c)
    } else if k.contains("show_link") {
        link_icon(c)
    } else if k.contains("mentions") || k.contains("registered") {
        user_plus_icon(c)
    } else if k.contains("pinned") {
        pin_icon(c)
    } else if k.contains("preview") {
        file_icon(c)
    } else if k.contains("sound") && !k.contains("voice") && !k.contains("show_audio") {
        speaker_icon(c)
    } else if k.contains("online") || k.contains("status") || k.contains("show_status") {
        eye_icon(c)
    } else if k.contains("gift") {
        gift_icon(c)
    } else if k.contains("emoji") || k.contains("reaction") || k.contains("smile") {
        smile_icon(c)
    } else if k.contains("density") || k.contains("list") || k.contains("sort") {
        list_icon(c)
    } else if k.contains("folder") {
        folder_icon(c)
    } else if k.contains("unread") || k.contains("badge") || k.contains("dot") {
        eye_icon(c)
    } else if k.contains("time") || k.contains("ttl") || k.contains("scheduled") || k.contains("read-date") || k.contains("inactive") {
        clock_icon(c)
    } else if k.contains("auto-delete") || k.contains("delete") || k.contains("clear") || k.contains("remove") {
        trash_icon(c)
    } else if k.contains("tick") || k.contains("ack") || k.contains("read") {
        check_icon(c)
    } else if k.contains("archive") {
        archive_icon(c)
    } else if k.contains("sound") || k.contains("audio") || k.contains("voice") || k.contains("mic") || k.contains("show_audio") {
        mic_icon(c)
    } else if k.contains("notif") || k.contains("preview") || k.contains("rx-") {
        bell_icon(c)
    } else if k.contains("call") || k.contains("p2p") || k.contains("phone") || k.contains("show_phone") || k.contains("finding_by_phone") {
        phone_icon(c)
    } else if k.contains("registered") || k.contains("invite") || k.contains("contact") || k.contains("account") || k.contains("username") || k.contains("allow_invites") {
        user_plus_icon(c)
    } else if k.contains("chat") || k.contains("message") || k.contains("new-chats") {
        chat_icon(c)
    } else if k.contains("birth") || k.contains("date") || k.contains("show_birthdate") {
        calendar_icon(c)
    } else if k.contains("bio") || k.contains("about") || k.contains("info") || k.contains("show_bio") {
        file_icon(c)
    } else if k.contains("photo") || k.contains("image") || k.contains("media") || k.contains("wallpaper") || k.contains("story") || k.contains("stories") || k.contains("show_photo") {
        image_icon(c)
    } else if k.contains("video") {
        video_icon(c)
    } else if k.contains("music") || k.contains("song") {
        music_icon(c)
    } else if k.contains("bitrate") {
        video_icon(c)
    } else if k.contains("download") || k.contains("autodl") || k.contains("autosave") {
        download_icon(c)
    } else if k.contains("storage") || k.contains("cache") || k.contains("optimizer") || k.contains("stats") || k.contains("data") || k.contains("net-stats") {
        data_icon(c)
    } else if k.contains("tags") {
        folder_icon(c)
    } else if k.contains("top-chats") {
        chat_icon(c)
    } else if k.contains("ignore-default-mute") {
        bell_icon(c)
    } else if k.contains("chart") || k.contains("persistent") {
        chart_icon(c)
    } else if k.contains("ipv6") || k.contains("network") || k.contains("proxy") || k.contains("link") || k.contains("show_link") {
        globe_icon(c)
    } else if k.contains("pfs") || k.contains("key") || k.contains("pass") || k.contains("password") {
        key_icon(c)
    } else if k.contains("quick") || k.contains("anim") || k.contains("speed") {
        bolt_icon(c)
    } else if k.contains("privacy") || k.contains("security") || k.contains("p2p") {
        shield_icon(c)
    } else if k.contains("theme") || k.contains("appearance") || k.contains("color") {
        palette_icon(c)
    } else if k.contains("device") || k.contains("session") {
        devices_icon(c)
    } else if k.contains("pin") {
        pin_icon(c)
    } else if k.contains("star") || k.contains("premium") {
        star_icon(19.0, c)
    } else if k.contains("forward") || k.contains("send") {
        send_icon(c)
    } else if k.contains("users") || k.contains("group") || k.contains("channel") {
        users_icon(c)
    } else {
        sliders_icon(c)
    }
}
