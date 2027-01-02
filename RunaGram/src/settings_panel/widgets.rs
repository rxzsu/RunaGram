use super::*;
use super::icons::*;

// ── iOS dark grouped-list palette ────────────────────────────────────────────
// Neutral greys only: no accent glows, no gradients, no neon. Cards are the
// standard iOS grouped-table surface (#1C1C1E) over a black background, with a
// quiet frosted blur and a hairline rim.

pub(super) fn card_bg() -> Color {
    Color::srgba_u8(0x1C, 0x1C, 0x1E, 0xE8)
}

pub(super) fn card_top_border() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C)
}

pub(super) fn card_bottom_border() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x04)
}

pub(super) fn input_bg() -> Color {
    Color::srgba_u8(0x1C, 0x1C, 0x1E, 0xF2)
}

pub(super) fn hairline() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0D)
}

pub(super) fn hover_bg() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06)
}

pub(super) fn press_bg() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E)
}

/// iOS secondary label (`#8E8E93` in dark mode).
pub(super) fn secondary_label() -> Color {
    Color::srgb_u8(0x8E, 0x8E, 0x93)
}

/// iOS switch on-track (`#30D158`) and off-track (`#39393D`).
pub(super) fn ios_green() -> Color {
    Color::srgb_u8(0x30, 0xD1, 0x58)
}

pub(super) fn ios_track_off() -> Color {
    Color::srgb_u8(0x39, 0x39, 0x3D)
}

/// Quiet neutral frosted material — no saturation cast, no glow.
pub(super) fn glass_blur() -> BackdropBlur {
    BackdropBlur::new(18.0)
}

/// One iOS grouped-table card: rounded rect, neutral fill, hairline rim.
pub(super) fn glass_card() -> El {
    col()
        .w_full()
        .radius(12.0)
        .continuous_corners()
        .backdrop_blur(glass_blur())
        .fill(card_bg())
        .border_gradient(1.0, card_top_border(), card_bottom_border())
        .clip_rounded(12.0)
        .motion(motion::SNAPPY)
}

pub(super) fn status_line(s: &State, _t: Theme) -> El {
    if s.settings.status.is_empty() {
        el().key("settings-status").size(0.0, 0.0)
    } else {
        text(s.settings.status.clone())
            .key("settings-status")
            .font(TextStyle::new(12.5, 500.0))
            .color(tg_blue())
            .ml(4.0)
            .wrap()
    }
}

pub(super) fn option_on(s: &State, name: &str) -> bool {
    s.settings.bool_options.get(name).copied().unwrap_or(false)
}

pub(super) fn days_label(days: i64) -> String {
    match days {
        30 => "1 месяц".into(),
        90 => "3 месяца".into(),
        180 => "6 месяцев".into(),
        365 => "12 месяцев".into(),
        730 => "24 месяца".into(),
        d => format!("{d} дн."),
    }
}

pub(super) fn cycle_row<F: Fn(&mut State) + 'static>(
    key: &str,
    label: &str,
    value: &str,
    action: F,
    t: Theme,
) -> El {
    row()
        .key(key.to_string())
        .role("button")
        .label(format!("{label}: {value}"))
        .w_full()
        .h(46.0)
        .px(16.0)
        .gap(10.0)
        .center_y()
        .hover(hover_bg())
        .press(press_bg())
        .motion(motion::SNAPPY)
        .on_press(action)
        .child(row_icon(key))
        .child(
            text(label.to_string())
                .font(TextStyle::new(15.0, 400.0))
                .color(t.text),
        )
        .child(el().grow(1.0))
        .child(
            text(value.to_string())
                .font(TextStyle::new(14.0, 400.0))
                .color(secondary_label())
                .truncate(),
        )
        .child(chevron_icon(Color::srgb_u8(0x48, 0x48, 0x4A)))
}

/// Navigation-style row: monochrome icon, label, muted value and chevron.
pub(super) fn nav_row<F: Fn(&mut State) + 'static>(
    key: &str,
    label: &str,
    value: &str,
    action: F,
) -> El {
    row()
        .key(key.to_string())
        .role("button")
        .label(if value.is_empty() {
            label.to_string()
        } else {
            format!("{label}: {value}")
        })
        .w_full()
        .h(46.0)
        .px(16.0)
        .gap(11.0)
        .center_y()
        .hover(hover_bg())
        .press(press_bg())
        .motion(motion::SNAPPY)
        .on_press(action)
        .child(row_icon(key))
        .child(
            text(label.to_string())
                .font(TextStyle::new(15.0, 400.0))
                .color(Color::srgb_u8(0xF2, 0xF2, 0xF7)),
        )
        .child(el().grow(1.0))
        .child(
            text(value.to_string())
                .font(TextStyle::new(14.0, 400.0))
                .color(secondary_label())
                .truncate(),
        )
        .child(chevron_icon(Color::srgb_u8(0x48, 0x48, 0x4A)))
}

pub(super) fn field(
    key: &'static str,
    label: &'static str,
    placeholder: &'static str,
    edit: &TextEdit,
    t: Theme,
    on_edit: fn(&mut State) -> &mut TextEdit,
) -> El {
    field_h(key, label, placeholder, edit, t, 42.0, on_edit)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn field_h(
    key: &'static str,
    label: &'static str,
    placeholder: &'static str,
    edit: &TextEdit,
    t: Theme,
    height: f32,
    on_edit: fn(&mut State) -> &mut TextEdit,
) -> El {
    col()
        .w_full()
        .gap(6.0)
        .child(
            text(label)
                .font(TextStyle::new(12.0, 500.0))
                .color(secondary_label())
                .ml(16.0),
        )
        .child(
            text_input(edit, TextStyle::new(15.0, 400.0))
                .selection_style(crate::state::selection_style())
                .key(key)
                .label(label)
                .placeholder(placeholder, Color::srgb_u8(0x58, 0x58, 0x5E))
                .color(t.text)
                .w_full()
                .h(height)
                .px(14.0)
                .py(8.0)
                .radius(10.0)
                .continuous_corners()
                .fill(input_bg())
                .border(0.5, hairline())
                .on_edit(on_edit),
        )
}

/// Custom content block inside a grouped card.
pub(super) fn card_box(rows: Vec<El>) -> El {
    let mut c = glass_card().padding(14.0).gap(12.0);
    for r in rows {
        c = c.child(r);
    }
    c
}

/// Rows of a settings section: one grouped inset table with hairline dividers.
pub(super) fn list_card(rows: Vec<El>) -> El {
    let mut card = glass_card();
    for (i, r) in rows.into_iter().enumerate() {
        if i > 0 {
            card = card.child(el().w_full().h(0.5).ml(16.0).fill(hairline()));
        }
        card = card.child(r);
    }
    card
}

pub(super) fn section_label(text_val: &str, _t: Theme) -> El {
    text(text_val.to_string())
        .font(TextStyle::new(12.5, 600.0))
        .color(secondary_label())
        .ml(16.0)
        .mt(2.0)
}

pub(super) fn switch_row<F: Fn(&mut State) + 'static>(
    key: &str,
    label: &str,
    on: bool,
    flip: F,
    t: Theme,
) -> El {
    switch_row_desc(key, label, "", on, flip, t)
}

/// Switch row with a secondary description line under the label.
pub(super) fn switch_row_desc<F: Fn(&mut State) + 'static>(
    key: &str,
    label: &str,
    desc: &str,
    on: bool,
    flip: F,
    t: Theme,
) -> El {
    let mut text_col = col().gap(1.0).child(
        text(label.to_string())
            .font(TextStyle::new(15.0, 400.0))
            .color(t.text),
    );
    if !desc.is_empty() {
        text_col = text_col.child(
            text(desc.to_string())
                .font(TextStyle::new(12.0, 400.0))
                .color(secondary_label())
                .truncate(),
        );
    }
    row()
        .key(key.to_string())
        .role("switch")
        .label(label)
        .checked(on)
        .w_full()
        .h(if desc.is_empty() { 46.0 } else { 56.0 })
        .px(16.0)
        .gap(12.0)
        .center_y()
        .hover(hover_bg())
        .press(press_bg())
        .motion(motion::SNAPPY)
        .on_press(flip)
        .child(row_icon(key))
        .child(text_col.grow(1.0))
        .child(toggle_switch(on))
}

/// iOS UISwitch: 51×31 pill, green when on, 27pt white knob with spring travel.
pub(super) fn toggle_switch(on: bool) -> El {
    let (w, h, k, inset) = (51.0, 31.0, 27.0, 2.0);
    let track = el()
        .size(w, h)
        .radius(h / 2.0)
        .fill(if on { ios_green() } else { ios_track_off() })
        .motion(motion::swiftui::BOUNCY);
    track.child(
        el().size(k, k)
            .radius(k / 2.0)
            .absolute(if on { w - k - inset } else { inset }, inset)
            .fill(Color::WHITE)
            .shadow(1.0, 3.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x3D))
            .motion(motion::swiftui::BOUNCY),
    )
}

pub(super) fn primary_btn(key: &'static str, label: &'static str, action: fn(&mut State)) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .grow(1.0)
        .h(44.0)
        .radius(10.0)
        .continuous_corners()
        .fill(tg_blue())
        .hover(tg_blue().alpha(0.88))
        .press_scale(0.97)
        .motion(motion::SNAPPY)
        .center()
        .child(text(label).font(TextStyle::new(15.0, 600.0)).color(Color::WHITE))
        .on_press(action)
}

pub(super) fn primary_wide(key: &'static str, label: &'static str, action: fn(&mut State)) -> El {
    primary_btn(key, label, action)
}

pub(super) fn secondary_btn<F: Fn(&mut State) + 'static>(
    key: &str,
    label: &'static str,
    action: F,
) -> El {
    el().key(key.to_string())
        .role("button")
        .label(label)
        .grow(1.0)
        .h(44.0)
        .radius(10.0)
        .continuous_corners()
        .fill(Color::srgb_u8(0x1C, 0x1C, 0x1E))
        .border(0.5, hairline())
        .hover(hover_bg())
        .press_scale(0.97)
        .motion(motion::SNAPPY)
        .center()
        .child(text(label).font(TextStyle::new(15.0, 400.0)).color(Color::srgb_u8(0xE5, 0xE5, 0xEA)))
        .on_press(action)
}

/// Round grey close button in the settings headers.
pub(super) fn close_small(_t: Theme) -> El {
    el()
        .key("settings-pane-close")
        .role("button")
        .label("Закрыть настройки")
        .size(30.0, 30.0)
        .radius(15.0)
        .fill(Color::srgb_u8(0x3A, 0x3A, 0x3C))
        .hover(Color::srgb_u8(0x4A, 0x4A, 0x4D))
        .press_scale(0.92)
        .motion(motion::SNAPPY)
        .center()
        .child(close_icon(Color::srgb_u8(0xE5, 0xE5, 0xEA)))
        .on_press(|s: &mut State| s.close_settings())
}

pub(super) type SegTab<'a> = (&'a str, bool, Box<dyn Fn(&mut State) + 'static>);

/// Compact iOS-style segmented control shared by Notifications, Data and Proxy tabs.
pub(super) fn segmented_tabs<const N: usize>(
    key_prefix: &str,
    items: [SegTab<'_>; N],
    t: Theme,
) -> El {
    let mut seg = row()
        .w_full()
        .h(36.0)
        .padding(3.0)
        .gap(3.0)
        .radius(11.0)
        .continuous_corners()
        .fill(input_bg())
        .border(0.5, hairline());
    for (i, (label, selected, on_press)) in items.into_iter().enumerate() {
        let mut pill = el()
            .key(format!("{key_prefix}-{i}"))
            .role("button")
            .label(label)
            .checked(selected)
            .grow(1.0)
            .shrink()
            .h(28.0)
            .radius(8.0)
            .continuous_corners()
            .motion(motion::SNAPPY)
            .center();
        pill = if selected {
            pill.fill(Color::srgb_u8(0x3A, 0x3A, 0x3C))
                .shadow(1.0, 3.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x30))
        } else {
            pill.fill(Color::TRANSPARENT).hover(hover_bg())
        };
        seg = seg.child(
            pill.press_scale(0.97)
                .child(
                    text(label.to_string())
                        .font(TextStyle::new(12.5, if selected { 600.0 } else { 500.0 }))
                        .color(if selected { Color::WHITE } else { t.text_secondary }),
                )
                .on_press(move |s: &mut State| on_press(s)),
        );
    }
    seg
}

/// Small pill badge (e.g. "Это устройство", "Не подтверждён").
pub(super) fn status_pill(label: &str, bg: Color, fg: Color) -> El {
    row()
        .h(20.0)
        .px(8.0)
        .radius(10.0)
        .continuous_corners()
        .fill(bg)
        .center_y()
        .child(
            text(label.to_string())
                .font(TextStyle::new(10.5, 600.0))
                .color(fg),
        )
}

/// Soft destructive action button spanning the full card width.
pub(super) fn soft_danger_wide<F: Fn(&mut State) + 'static>(
    key: &str,
    label: &'static str,
    action: F,
) -> El {
    el().key(key.to_string())
        .role("button")
        .label(label)
        .w_full()
        .h(42.0)
        .radius(11.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0xFF, 0x45, 0x3A, 0x12))
        .border(0.5, Color::srgba_u8(0xFF, 0x45, 0x3A, 0x26))
        .hover(Color::srgba_u8(0xFF, 0x45, 0x3A, 0x20))
        .press_scale(0.98)
        .motion(motion::SNAPPY)
        .center()
        .on_press(action)
        .child(
            text(label)
                .font(TextStyle::new(14.0, 500.0))
                .color(Color::srgb_u8(0xFF, 0x69, 0x61)),
        )
}

/// Compact pill toggle chip for per-session capabilities (calls / secret chats).
pub(super) fn chip_toggle<F: Fn(&mut State) + 'static>(
    key: &str,
    label: &'static str,
    on: bool,
    action: F,
) -> El {
    el().key(key.to_string())
        .role("switch")
        .label(label)
        .checked(on)
        .h(28.0)
        .px(11.0)
        .radius(9.0)
        .continuous_corners()
        .fill(if on {
            tg_blue().alpha(0.18)
        } else {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06)
        })
        .border(
            0.5,
            if on {
                tg_blue().alpha(0.45)
            } else {
                hairline()
            },
        )
        .hover(if on {
            tg_blue().alpha(0.26)
        } else {
            hover_bg()
        })
        .press_scale(0.96)
        .motion(motion::SNAPPY)
        .center()
        .on_press(action)
        .child(
            text(if on {
                format!("✓ {label}")
            } else {
                label.to_string()
            })
            .font(TextStyle::new(11.5, 600.0))
            .color(if on { tg_blue() } else { secondary_label() }),
        )
}
