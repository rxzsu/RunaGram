use super::*;
use super::icons::*;

pub(super) fn pane_bg() -> Color {
    Color::srgb_u8(0x11, 0x12, 0x17)
}

pub(super) fn pane_top() -> Color {
    Color::srgb_u8(0x18, 0x1A, 0x22)
}

pub(super) fn card_bg() -> Color {
    Color::srgb_u8(0x19, 0x1B, 0x23)
}

pub(super) fn card_top_border() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16)
}

pub(super) fn card_bottom_border() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x05)
}

pub(super) fn input_bg() -> Color {
    Color::srgb_u8(0x0D, 0x0F, 0x14)
}

pub(super) fn hairline() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A)
}

pub(super) fn hover_bg() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07)
}

pub(super) fn press_bg() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12)
}

pub(super) fn icon_tile_bg() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06)
}

/// Settings view rendered in place of the left chat-list pane (Telegram-style),
/// (root list + detail pages).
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
        .h(50.0)
        .px(16.0)
        .center_y()
        .hover(hover_bg())
        .press(press_bg())
        .motion(motion::SNAPPY)
        .on_press(action)
        .child(text(label.to_string()).font(BODY_13).color(t.text))
        .child(el().grow(1.0))
        .child(
            text(value.to_string())
                .font(TextStyle::new(12.5, 600.0))
                .color(tg_blue()),
        )
}

pub(super) fn field(
    key: &'static str,
    label: &'static str,
    placeholder: &'static str,
    edit: &TextEdit,
    t: Theme,
    on_edit: fn(&mut State) -> &mut TextEdit,
) -> El {
    field_h(key, label, placeholder, edit, t, 38.0, on_edit)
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
        .gap(5.0)
        .child(
            text(label)
                .font(TextStyle::new(11.5, 600.0))
                .color(t.text_secondary)
                .ml(2.0),
        )
        .child(
            text_input(edit, TextStyle::new(13.5, 400.0))
                .selection_style(crate::state::selection_style())
                .key(key)
                .label(label)
                .placeholder(placeholder, t.text_secondary)
                .color(t.text)
                .w_full()
                .h(height)
                .px(12.0)
                .py(8.0)
                .radius(11.0)
                .continuous_corners()
                .fill(input_bg())
                .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
                .on_edit(on_edit),
        )
}

pub(super) fn card_box(rows: Vec<El>) -> El {
    let mut c = col()
        .w_full()
        .gap(12.0)
        .padding(14.0)
        .radius(16.0)
        .continuous_corners()
        .fill(card_bg())
        .border_gradient(1.0, card_top_border(), card_bottom_border());
    for r in rows {
        c = c.child(r);
    }
    c
}

pub(super) fn list_card(rows: Vec<El>) -> El {
    let mut card = col()
        .w_full()
        .radius(16.0)
        .continuous_corners()
        .fill(card_bg())
        .border_gradient(1.0, card_top_border(), card_bottom_border())
        .clip_rounded(16.0);
    for (i, r) in rows.into_iter().enumerate() {
        if i > 0 {
            card = card.child(el().w_full().h(1.0).ml(16.0).mr(16.0).fill(hairline()));
        }
        card = card.child(r);
    }
    card
}

pub(super) fn section_label(text_val: &str, _t: Theme) -> El {
    text(text_val.to_uppercase())
        .font(TextStyle::new(11.0, 700.0))
        .color(Color::srgba_u8(0xA9, 0xB4, 0xC4, 0xDD))
        .ml(4.0)
}

pub(super) fn switch_row<F: Fn(&mut State) + 'static>(
    key: &str,
    label: &str,
    on: bool,
    flip: F,
    t: Theme,
) -> El {
    row()
        .key(key.to_string())
        .role("switch")
        .label(label)
        .checked(on)
        .w_full()
        .h(50.0)
        .px(16.0)
        .gap(10.0)
        .center_y()
        .hover(hover_bg())
        .press(press_bg())
        .motion(motion::SNAPPY)
        .on_press(flip)
        .child(text(label.to_string()).font(BODY_13).color(t.text))
        .child(el().grow(1.0))
        .child(toggle_switch(on))
}

pub(super) fn toggle_switch(on: bool) -> El {
    let (w, h, k) = (40.0, 24.0, 18.0);
    let inset = (h - k) / 2.0;
    el().size(w, h)
        .radius(h / 2.0)
        .fill(if on {
            tg_blue()
        } else {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16)
        })
        .border(
            1.0,
            if on {
                tg_blue()
            } else {
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C)
            },
        )
        .motion(motion::SNAPPY)
        .child(
            el().size(k, k)
                .radius(k / 2.0)
                .absolute(if on { w - k - inset } else { inset }, inset)
                .fill(Color::WHITE)
                .shadow(1.0, 3.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x55)),
        )
}

pub(super) fn primary_btn(key: &'static str, label: &'static str, action: fn(&mut State)) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .grow(1.0)
        .h(40.0)
        .radius(12.0)
        .continuous_corners()
        .fill(tg_blue())
        .hover(tg_blue().alpha(0.88))
        .press_scale(0.97)
        .motion(motion::SNAPPY)
        .shadow(4.0, 12.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x30))
        .center()
        .child(text(label).font(BTN_13).color(Color::WHITE))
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
        .h(40.0)
        .radius(12.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
        .press_scale(0.97)
        .motion(motion::SNAPPY)
        .center()
        .child(text(label).font(BTN_13).color(Color::srgb_u8(0xE6, 0xE8, 0xEE)))
        .on_press(action)
}

pub(super) fn back_btn(_t: Theme) -> El {
    row()
        .key("settings-back")
        .role("button")
        .label("Назад")
        .h(34.0)
        .px(10.0)
        .gap(3.0)
        .radius(12.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x09))
        .hover(hover_bg())
        .press_scale(0.96)
        .motion(motion::SNAPPY)
        .center_y()
        .on_press(|s: &mut State| s.select_settings_tab(SettingsTab::Root))
        .child(chevron_left(tg_blue()))
        .child(text("Назад").font(TextStyle::new(13.0, 500.0)).color(tg_blue()))
}
