use super::*;

pub(super) fn action_btn<F: Fn(&mut State) + 'static>(
    key: &'static str,
    label: &'static str,
    icon: El,
    t: Theme,
    primary: bool,
    on_press: F,
) -> El {
    col()
        .key(key)
        .role("button")
        .label(label)
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h(58.0)
        .gap(5.0)
        .radius(10.0)
        .continuous_corners()
        .fill(if primary {
            tg_blue().alpha(0.22)
        } else {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07)
        })
        .border(
            1.0,
            if primary {
                tg_blue().alpha(0.40)
            } else {
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x05)
            },
        )
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
        .press_scale(0.96)
        .motion(motion::SNAPPY)
        .center()
        .on_press(on_press)
        .child(icon)
        .child(
            text(label.to_string())
                .font(type_::LABEL)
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
                .font(type_::LABEL)
                .color(if primary { t.text } else { t.text_secondary })
                .truncate(),
        )
}

fn action_btn_el_base(key: &'static str, label: &str, _t: Theme, primary: bool) -> El {
    col()
        .key(key)
        .role("button")
        .label(label.to_string())
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h(58.0)
        .gap(5.0)
        .radius(10.0)
        .continuous_corners()
        .fill(if primary {
            tg_blue().alpha(0.22)
        } else {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07)
        })
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x05))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
        .press_scale(0.96)
        .motion(motion::SNAPPY)
        .center()
}
