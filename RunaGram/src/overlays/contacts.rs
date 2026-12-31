use super::*;
use rune::{ScrollSpec, text_input};

pub fn contacts_modal(s: &State, t: Theme) -> El {
    let mut list = col().w_full().gap(4.0);
    if !s.contacts.loaded {
        list = list.child(
            el().py(16.0).center().child(
                text("Загрузка контактов…")
                    .font(type_::LABEL)
                    .color(t.text_secondary),
            ),
        );
    } else if s.contacts.user_ids.is_empty() {
        list = list.child(
            el().py(16.0).center().child(
                text("Список контактов пуст")
                    .font(type_::LABEL)
                    .color(t.text_secondary),
            ),
        );
    } else {
        for &uid in &s.contacts.user_ids {
            let name = s
                .profile
                .user_names
                .get(&uid)
                .cloned()
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| format!("Пользователь {uid}"));
            let sub = s
                .profile
                .user_statuses
                .get(&uid)
                .cloned()
                .unwrap_or_default();
            let initial = name
                .chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .to_string();
            list = list.child(
                row()
                    .key(format!("contact-row-{uid}"))
                    .role("button")
                    .label(name.clone())
                    .w_full()
                    .h(48.0)
                    .px(10.0)
                    .gap(10.0)
                    .radius(10.0)
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                    .press_scale(0.98)
                    .motion(motion::SNAPPY)
                    .center_y()
                    .on_press(move |s: &mut State| {
                        s.contacts.open = false;
                        if let Some(td) = &s.td {
                            td.create_private_chat(uid);
                        }
                        s.select_chat(uid);
                    })
                    .child(
                        el().size(32.0, 32.0)
                            .radius(16.0)
                            .fill(tg_blue().alpha(0.35))
                            .center()
                            .child(text(initial).font(type_::LABEL).color(Color::WHITE)),
                    )
                    .child(
                        col()
                            .gap(1.0)
                            .grow(1.0)
                            .shrink()
                            .child(
                                text(name)
                                    .font(TextStyle::new(13.0, 600.0))
                                    .color(t.text)
                                    .truncate(),
                            )
                            .child(
                                text(if sub.is_empty() {
                                    "Написать".to_string()
                                } else {
                                    sub
                                })
                                .font(TextStyle::new(11.0, 400.0))
                                .color(t.text_secondary)
                                .truncate(),
                            ),
                    ),
            );
        }
    }

    let add_form = col()
        .w_full()
        .gap(8.0)
        .padding(12.0)
        .radius(12.0)
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x05))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
        .child(
            text("Добавить контакт")
                .font(TextStyle::new(12.0, 600.0))
                .color(t.text_secondary),
        )
        .child(
            text_input(&s.contacts.phone_input, type_::BODY)
                .selection_style(crate::state::selection_style())
                .key("contact-phone-input")
                .label("Номер телефона контакта")
                .placeholder("+79991234567", t.text_secondary)
                .color(t.text)
                .w_full()
                .h(34.0)
                .px(10.0)
                .radius(9.0)
                .fill(t.card)
                .on_edit(|s: &mut State| &mut s.contacts.phone_input),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    text_input(&s.contacts.first_input, type_::BODY)
                        .selection_style(crate::state::selection_style())
                        .key("contact-first-input")
                        .label("Имя контакта")
                        .placeholder("Имя", t.text_secondary)
                        .color(t.text)
                        .grow(1.0)
                        .h(34.0)
                        .px(10.0)
                        .radius(9.0)
                        .fill(t.card)
                        .on_edit(|s: &mut State| &mut s.contacts.first_input),
                )
                .child(
                    text_input(&s.contacts.last_input, type_::BODY)
                        .selection_style(crate::state::selection_style())
                        .key("contact-last-input")
                        .label("Фамилия контакта")
                        .placeholder("Фамилия", t.text_secondary)
                        .color(t.text)
                        .grow(1.0)
                        .h(34.0)
                        .px(10.0)
                        .radius(9.0)
                        .fill(t.card)
                        .on_edit(|s: &mut State| &mut s.contacts.last_input),
                ),
        )
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(
                    text(s.contacts.status.clone())
                        .font(TextStyle::new(11.5, 500.0))
                        .color(t.text_secondary),
                )
                .child(
                    el().key("contact-add-btn")
                        .role("button")
                        .label("Добавить контакт")
                        .h(32.0)
                        .px(14.0)
                        .radius(16.0)
                        .fill(tg_blue())
                        .press_scale(0.95)
                        .motion(motion::SNAPPY)
                        .center()
                        .on_press(|s: &mut State| s.add_new_contact())
                        .child(
                            text("Добавить")
                                .font(TextStyle::new(12.5, 600.0))
                                .color(Color::WHITE),
                        ),
                ),
        );

    let card = col()
        .key("contacts-modal")
        .w(420.0)
        .max_h(560.0)
        .padding(16.0)
        .gap(12.0)
        .radius(18.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0x16, 0x18, 0x20, 0xE6))
        .backdrop_blur(BackdropBlur::new(24.0).saturate(1.4).brightness(1.02))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x18))
        .shadow(16.0, 40.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x66))
        .on_press(|_: &mut State| {})
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(
                    text("Контакты")
                        .font(TextStyle::new(16.0, 700.0))
                        .color(t.text),
                )
                .child(
                    el().key("contacts-close-btn")
                        .role("button")
                        .label("Закрыть контакты")
                        .size(28.0, 28.0)
                        .radius(14.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| s.contacts.open = false)
                        .child(text("✕").font(type_::LABEL).color(t.text_secondary)),
                ),
        )
        .child(add_form)
        .child(
            col().w_full()
                .grow(1.0)
                .shrink()
                .min_h(120.0)
                .max_h(300.0)
                .scroll(ScrollSpec { stick_bottom: false })
                .child(list),
        );

    el().key("contacts-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x55))
        .center()
        .on_press(|s: &mut State| s.contacts.open = false)
        .child(card)
}
