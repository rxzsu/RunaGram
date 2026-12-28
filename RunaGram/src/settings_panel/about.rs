use super::*;

pub(super) fn about_detail(t: Theme) -> El {
    col()
        .w_full()
        .gap(12.0)
        .child(list_card(vec![
            info_row("Версия", "0.1.0", t),
            info_row("Интерфейс", "Rune (Rust)", t),
            info_row("Telegram API", "TDLib 1.8.73", t),
        ]))
        .child(
            text("Нативный Telegram-клиент на Rust, Rune и TDLib.")
                .font(SMALL_12)
                .color(t.text_secondary),
        )
}

fn info_row(label: &str, value: &str, t: Theme) -> El {
    row()
        .w_full()
        .h(42.0)
        .px(14.0)
        .center_y()
        .child(text(label.to_string()).font(BODY_13).color(t.text))
        .child(el().grow(1.0))
        .child(text(value.to_string()).font(SMALL_12).color(t.text_secondary))
}
