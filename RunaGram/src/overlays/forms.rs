use super::*;
use crate::state::{ChecklistDraft, ContactDraft, LocationDraft, PollDraft};
use rune::{ScrollSpec, TextEdit, text_input};

fn shell(key: &str, title: &str, t: Theme, body: El, close: fn(&mut State)) -> El {
    let card = col()
        .key(format!("{key}-card"))
        .w(460.0)
        .max_h(620.0)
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
                    text(title.to_string())
                        .font(TextStyle::new(16.0, 700.0))
                        .color(t.text),
                )
                .child(
                    el().key(format!("{key}-close"))
                        .role("button")
                        .label("Закрыть")
                        .size(28.0, 28.0)
                        .radius(14.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(close)
                        .child(text("✕").font(type_::LABEL).color(t.text_secondary)),
                ),
        )
        .child(body);
    el().key(format!("{key}-backdrop"))
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x55))
        .center()
        .on_press(close)
        .child(card)
}

fn input_row(edit: &TextEdit, key: &str, label: &str, ph: &str, t: Theme) -> El {
    text_input(edit, type_::BODY)
        .selection_style(crate::state::selection_style())
        .key(key)
        .label(label)
        .placeholder(ph, t.text_secondary)
        .color(t.text)
        .w_full()
        .h(38.0)
        .px(12.0)
        .radius(10.0)
        .fill(Color::srgba_u8(0x10, 0x12, 0x18, 0xE6))
}

fn action_btn(key: &str, label: &str, text_label: &str, accent: bool, t: Theme) -> El {
    let (bg, fg) = if accent {
        (tg_blue(), Color::WHITE)
    } else {
        (Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A), t.text)
    };
    el().key(key)
        .role("button")
        .label(label)
        .h(36.0)
        .px(14.0)
        .radius(10.0)
        .fill(bg)
        .press_scale(0.97)
        .motion(motion::SNAPPY)
        .center()
        .child(
            text(text_label.to_string())
                .font(TextStyle::new(12.5, 600.0))
                .color(fg),
        )
}

/// Popup menu shown above the composer after pressing "+".
pub fn attach_menu(_s: &State, t: Theme) -> El {
    let items: [(&str, &str, u8); 6] = [
        ("file", "📎 Фото или файл", 5),
        ("loc", "📍 Геолокация", 0),
        ("contact", "👤 Контакт", 1),
        ("dice", "🎲 Кубик", 2),
        ("poll", "📊 Опрос", 3),
        ("check", "☑️ Чек-лист", 4),
    ];
    let mut bar = row().gap(6.0).px(8.0).py(8.0);
    for (id, label, kind) in items {
        bar = bar.child(
            el().key(format!("attach-menu-{id}"))
                .role("button")
                .label(label)
                .h(32.0)
                .px(12.0)
                .radius(10.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
                .press_scale(0.96)
                .motion(motion::SNAPPY)
                .center()
                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                    s.chat.attach_menu_open = false;
                    match kind {
                        5 => {
                            let options = rune::FileDialogOptions {
                                title: "Отправить фото или файл".into(),
                                ..Default::default()
                            };
                            tx.open_files(options, |s: &mut State, result, tx: &mut rune::Tx| {
                                if let Ok(Some(paths)) = result
                                    && !paths.is_empty()
                                {
                                    s.send_attached_files(paths, tx);
                                }
                            });
                        }
                        0 => {
                            s.chat.location_draft = Some(LocationDraft {
                                lat: TextEdit::new(""),
                                lon: TextEdit::new(""),
                            })
                        }
                        1 => {
                            s.chat.contact_draft = Some(ContactDraft {
                                phone: TextEdit::new(""),
                                first: TextEdit::new(""),
                                last: TextEdit::new(""),
                            })
                        }
                        2 => s.send_dice_emoji("🎲"),
                        3 => s.chat.poll_draft = Some(PollDraft::new()),
                        _ => s.chat.checklist_draft = Some(ChecklistDraft::new()),
                    }
                })
                .child(
                    text(label.to_string())
                        .font(TextStyle::new(12.0, 500.0))
                        .color(t.text),
                ),
        );
    }
    el().key("attach-menu")
        .w_full()
        .radius(14.0)
        .fill(Color::srgba_u8(0x18, 0x1B, 0x22, 0xEE))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
        .shadow(12.0, 28.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x55))
        .child(bar)
}

pub fn location_modal(s: &State, t: Theme) -> El {
    let Some(d) = s.chat.location_draft.as_ref() else {
        return el().size(0.0, 0.0);
    };
    let body = col()
        .w_full()
        .gap(10.0)
        .child(
            text("Введите координаты в десятичных градусах")
                .font(TextStyle::new(11.5, 400.0))
                .color(t.text_secondary),
        )
        .child(
            input_row(&d.lat, "loc-lat", "Широта", "55.7558", t)
                .on_edit(|s: &mut State| &mut s.chat.location_draft.as_mut().expect("loc").lat),
        )
        .child(
            input_row(&d.lon, "loc-lon", "Долгота", "37.6173", t)
                .on_edit(|s: &mut State| &mut s.chat.location_draft.as_mut().expect("loc").lon),
        )
        .child(
            row().w_full().justify_between().center_y()
                .child(
                    el().key("loc-geo-btn")
                        .role("button")
                        .label("Моё местоположение")
                        .h(36.0)
                        .px(14.0)
                        .radius(10.0)
                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
                        .press_scale(0.97)
                        .motion(motion::SNAPPY)
                        .center()
                        .on_press(|s: &mut State| s.request_current_location())
                        .child(
                            text(if s.media.geo_rx.is_some() {
                                "Определяем…"
                            } else {
                                "📍 Моё местоположение"
                            })
                            .font(TextStyle::new(12.5, 500.0))
                            .color(t.text),
                        ),
                )
                .child(
                    action_btn("loc-send", "Отправить геолокацию", "Отправить", true, t)
                        .on_press(|s: &mut State| s.send_location_draft()),
                ),
        );
    shell(
        "loc-modal",
        "Отправить геолокацию",
        t,
        body,
        |s| s.chat.location_draft = None,
    )
}

pub fn contact_send_modal(s: &State, t: Theme) -> El {
    let Some(d) = s.chat.contact_draft.as_ref() else {
        return el().size(0.0, 0.0);
    };
    let body = col()
        .w_full()
        .gap(10.0)
        .child(
            input_row(&d.phone, "csend-phone", "Телефон", "+7 999 000-00-00", t)
                .on_edit(|s: &mut State| &mut s.chat.contact_draft.as_mut().expect("c").phone),
        )
        .child(
            input_row(&d.first, "csend-first", "Имя", "Имя", t)
                .on_edit(|s: &mut State| &mut s.chat.contact_draft.as_mut().expect("c").first),
        )
        .child(
            input_row(&d.last, "csend-last", "Фамилия", "Фамилия", t)
                .on_edit(|s: &mut State| &mut s.chat.contact_draft.as_mut().expect("c").last),
        )
        .child(
            row().w_full().justify_end().child(
                action_btn("csend-send", "Отправить контакт", "Отправить", true, t)
                    .on_press(|s: &mut State| s.send_contact_draft()),
            ),
        );
    shell(
        "csend-modal",
        "Отправить контакт",
        t,
        body,
        |s| s.chat.contact_draft = None,
    )
}

pub fn poll_modal(s: &State, t: Theme) -> El {
    let Some(d) = s.chat.poll_draft.as_ref() else {
        return el().size(0.0, 0.0);
    };
    let mut opts = col().w_full().gap(8.0);
    for (idx, opt) in d.options.iter().enumerate() {
        let mut r = row().w_full().gap(6.0).center_y().child(
            el().grow(1.0).shrink().min_w(0.0).child(
                input_row(opt, &format!("poll-opt-{idx}"), "Вариант ответа", &format!("Вариант {}", idx + 1), t)
                    .on_edit(move |s: &mut State| {
                        &mut s.chat.poll_draft.as_mut().expect("poll").options[idx]
                    }),
            ),
        );
        if d.quiz {
            let chosen = d.correct == Some(idx);
            r = r.child(
                el().key(format!("poll-opt-correct-{idx}"))
                    .role("button")
                    .label("Правильный вариант")
                    .size(28.0, 28.0)
                    .radius(14.0)
                    .fill(if chosen {
                        tg_blue().alpha(0.35)
                    } else {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A)
                    })
                    .hover(tg_blue().alpha(0.24))
                    .center()
                    .on_press(move |s: &mut State| {
                        if let Some(p) = s.chat.poll_draft.as_mut() {
                            p.correct = if p.correct == Some(idx) { None } else { Some(idx) };
                        }
                    })
                    .child(
                        text("✓")
                            .font(TextStyle::new(12.0, 700.0))
                            .color(if chosen { tg_blue() } else { t.text_secondary }),
                    ),
            );
        }
        if d.options.len() > 2 {
            let idx_c = idx;
            r = r.child(
                el().key(format!("poll-opt-del-{idx}"))
                    .role("button")
                    .label("Удалить вариант")
                    .size(28.0, 28.0)
                    .radius(14.0)
                    .hover(Color::srgba_u8(0xFF, 0x7A, 0x70, 0x22))
                    .center()
                    .on_press(move |s: &mut State| {
                        if let Some(p) = s.chat.poll_draft.as_mut()
                            && idx_c < p.options.len()
                        {
                            p.options.remove(idx_c);
                        }
                    })
                    .child(text("✕").font(type_::LABEL).color(t.text_secondary)),
            );
        }
        opts = opts.child(r);
    }
    let toggle = |key: &str, label: &str, on: bool, kind: u8| -> El {
        el().key(key)
            .role("button")
            .label(label)
            .h(30.0)
            .px(12.0)
            .radius(9.0)
            .fill(if on {
                tg_blue().alpha(0.28)
            } else {
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A)
            })
            .center()
            .on_press(move |s: &mut State| {
                if let Some(p) = s.chat.poll_draft.as_mut() {
                    match kind {
                        0 => p.anonymous = !p.anonymous,
                        1 => p.multiple = !p.multiple,
                        _ => {
                            p.quiz = !p.quiz;
                            if p.quiz {
                                p.multiple = false;
                                p.anonymous = true;
                            } else {
                                p.correct = None;
                            }
                        }
                    }
                }
            })
            .child(
                text(label.to_string())
                    .font(TextStyle::new(11.5, 500.0))
                    .color(if on { tg_blue() } else { t.text }),
            )
    };
    let mut body_col = col()
        .w_full()
        .gap(10.0)
        .child(
            input_row(&d.question, "poll-question", "Вопрос", "Задайте вопрос", t)
                .on_edit(|s: &mut State| &mut s.chat.poll_draft.as_mut().expect("poll").question),
        )
        .child(
            col().w_full().max_h(260.0).scroll(ScrollSpec { stick_bottom: false }).child(opts),
        )
        .child(
            row().w_full().gap(6.0).child(
                el().key("poll-add-opt")
                    .role("button")
                    .label("Добавить вариант")
                    .h(30.0)
                    .px(12.0)
                    .radius(9.0)
                    .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                    .center()
                    .on_press(|s: &mut State| {
                        if let Some(p) = s.chat.poll_draft.as_mut()
                            && p.options.len() < 10
                        {
                            p.options.push(TextEdit::new(""));
                        }
                    })
                    .child(
                        text("+ Вариант")
                            .font(TextStyle::new(11.5, 600.0))
                            .color(tg_blue()),
                    ),
            ),
        )
        .child(
            row().w_full().gap(6.0)
                .child(toggle("poll-anon", "Анонимный", d.anonymous, 0))
                .child(toggle("poll-multi", "Несколько ответов", d.multiple, 1))
                .child(toggle("poll-quiz", "Викторина", d.quiz, 2)),
        );
    if d.quiz {
        body_col = body_col.child(
            input_row(
                &d.explanation,
                "poll-explanation",
                "Пояснение к ответу",
                "Пояснение (необязательно)",
                t,
            )
            .on_edit(|s: &mut State| &mut s.chat.poll_draft.as_mut().expect("poll").explanation),
        );
    }
    let body = body_col
        .child(
            row().w_full().justify_end().child(
                action_btn("poll-send", "Отправить опрос", "Отправить опрос", true, t)
                    .on_press(|s: &mut State| s.send_poll_draft()),
            ),
        );
    shell("poll-modal", "Новый опрос", t, body, |s| s.chat.poll_draft = None)
}

pub fn checklist_modal(s: &State, t: Theme) -> El {
    let Some(d) = s.chat.checklist_draft.as_ref() else {
        return el().size(0.0, 0.0);
    };
    let mut tasks = col().w_full().gap(8.0);
    for (idx, task) in d.tasks.iter().enumerate() {
        let mut r = row().w_full().gap(6.0).center_y().child(
            el().grow(1.0).shrink().min_w(0.0).child(
                input_row(
                    task,
                    &format!("chk-task-{idx}"),
                    "Пункт чек-листа",
                    &format!("Пункт {}", idx + 1),
                    t,
                )
                .on_edit(move |s: &mut State| {
                    &mut s.chat.checklist_draft.as_mut().expect("chk").tasks[idx]
                }),
            ),
        );
        if d.tasks.len() > 1 {
            let idx_c = idx;
            r = r.child(
                el().key(format!("chk-task-del-{idx}"))
                    .role("button")
                    .label("Удалить пункт")
                    .size(28.0, 28.0)
                    .radius(14.0)
                    .hover(Color::srgba_u8(0xFF, 0x7A, 0x70, 0x22))
                    .center()
                    .on_press(move |s: &mut State| {
                        if let Some(c) = s.chat.checklist_draft.as_mut()
                            && idx_c < c.tasks.len()
                        {
                            c.tasks.remove(idx_c);
                        }
                    })
                    .child(text("✕").font(type_::LABEL).color(t.text_secondary)),
            );
        }
        tasks = tasks.child(r);
    }
    let body = col()
        .w_full()
        .gap(10.0)
        .child(
            input_row(&d.title, "chk-title", "Название чек-листа", "Название", t).on_edit(
                |s: &mut State| &mut s.chat.checklist_draft.as_mut().expect("chk").title,
            ),
        )
        .child(
            col().w_full().max_h(280.0).scroll(ScrollSpec { stick_bottom: false }).child(tasks),
        )
        .child(
            row().w_full().gap(6.0).child(
                el().key("chk-add-task")
                    .role("button")
                    .label("Добавить пункт")
                    .h(30.0)
                    .px(12.0)
                    .radius(9.0)
                    .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                    .center()
                    .on_press(|s: &mut State| {
                        if let Some(c) = s.chat.checklist_draft.as_mut()
                            && c.tasks.len() < 30
                        {
                            c.tasks.push(TextEdit::new(""));
                        }
                    })
                    .child(
                        text("+ Пункт")
                            .font(TextStyle::new(11.5, 600.0))
                            .color(tg_blue()),
                    ),
            ),
        )
        .child(
            row().w_full().justify_end().child(
                action_btn("chk-send", "Отправить чек-лист", "Отправить чек-лист", true, t)
                    .on_press(|s: &mut State| s.send_checklist_draft()),
            ),
        );
    shell(
        "chk-modal",
        "Новый чек-лист",
        t,
        body,
        |s| s.chat.checklist_draft = None,
    )
}

pub fn read_date_modal(s: &State, t: Theme) -> El {
    let Some(text_value) = s.chat.read_date_text.as_ref() else {
        return el().size(0.0, 0.0);
    };
    let body = col()
        .w_full()
        .gap(12.0)
        .child(
            text(text_value.clone())
                .font(TextStyle::new(13.0, 500.0))
                .color(t.text)
                .wrap(),
        )
        .child(
            row().w_full().justify_end().child(
                action_btn("readdate-ok", "Понятно", "Понятно", true, t)
                    .on_press(|s: &mut State| s.chat.read_date_text = None),
            ),
        );
    shell(
        "readdate-modal",
        "Кто прочитал",
        t,
        body,
        |s| s.chat.read_date_text = None,
    )
}

pub fn invite_edit_modal(s: &State, t: Theme) -> El {
    let Some(d) = s.chat.invite_edit.as_ref() else {
        return el().size(0.0, 0.0);
    };
    let body = col()
        .w_full()
        .gap(10.0)
        .child(
            text(d.link.clone())
                .font(TextStyle::new(11.0, 400.0))
                .color(t.text_secondary),
        )
        .child(
            input_row(&d.name, "inv-edit-name", "Название ссылки", "Например, RunaGram", t)
                .on_edit(|s: &mut State| &mut s.chat.invite_edit.as_mut().expect("inv").name),
        )
        .child(
            input_row(&d.limit, "inv-edit-limit", "Лимит участников (0 — без лимита)", "0", t)
                .on_edit(|s: &mut State| &mut s.chat.invite_edit.as_mut().expect("inv").limit),
        )
        .child(
            row().w_full().justify_end().child(
                action_btn("inv-edit-save", "Сохранить ссылку", "Сохранить", true, t)
                    .on_press(|s: &mut State| s.save_invite_edit()),
            ),
        );
    shell(
        "inv-edit-modal",
        "Изменить ссылку",
        t,
        body,
        |s| s.chat.invite_edit = None,
    )
}
