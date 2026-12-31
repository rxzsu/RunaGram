use super::*;

pub(super) fn action_btn<F: Fn(&mut State) + 'static>(
    key: &'static str,
    label: &'static str,
    icon: El,
    t: Theme,
    primary: bool,
    on_press: F,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(label)
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h(40.0)
        .px(10.0)
        .gap(7.0)
        .radius(12.0)
        .continuous_corners()
        .fill(if primary {
            tg_blue().alpha(0.20)
        } else {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06)
        })
        .border(
            1.0,
            if primary {
                tg_blue().alpha(0.42)
            } else {
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A)
            },
        )
        .hover(if primary {
            tg_blue().alpha(0.28)
        } else {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10)
        })
        .press_scale(0.97)
        .motion(motion::SNAPPY)
        .center()
        .on_press(on_press)
        .child(icon)
        .child(
            text(label.to_string())
                .font(TextStyle::new(12.5, 500.0))
                .color(if primary { t.text } else { t.text_secondary })
                .truncate(),
        )
}

pub(super) fn action_btn_tx<F: Fn(&mut State, &mut rune::Tx) + 'static>(
    key: &'static str,
    label: &'static str,
    icon: El,
    t: Theme,
    primary: bool,
    on_press: F,
) -> El {
    action_btn_el_base(key, label, t, primary)
        .on_press(on_press)
        .child(icon)
        .child(
            text(label.to_string())
                .font(TextStyle::new(12.5, 500.0))
                .color(if primary { t.text } else { t.text_secondary })
                .truncate(),
        )
}

fn action_btn_el_base(key: &'static str, label: &str, _t: Theme, primary: bool) -> El {
    row()
        .key(key)
        .role("button")
        .label(label.to_string())
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h(40.0)
        .px(10.0)
        .gap(7.0)
        .radius(12.0)
        .continuous_corners()
        .fill(if primary {
            tg_blue().alpha(0.20)
        } else {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06)
        })
        .border(
            1.0,
            if primary {
                tg_blue().alpha(0.42)
            } else {
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A)
            },
        )
        .hover(if primary {
            tg_blue().alpha(0.28)
        } else {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10)
        })
        .press_scale(0.97)
        .motion(motion::SNAPPY)
        .center()
}
