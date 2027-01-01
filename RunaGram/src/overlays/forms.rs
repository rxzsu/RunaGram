use super::*;
use crate::state::{ChecklistDraft, ContactDraft, LocationDraft};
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

fn menu_icon(kind: u8, color: Color) -> El {
    let path: &str = match kind {
        0 => "M3 5.5 L15 5.5 C15.6 5.5 16 5.9 16 6.5 L16 14.5 C16 15.1 15.6 15.5 15 15.5 L3 15.5 C2.4 15.5 2 15.1 2 14.5 L2 6.5 C2 5.9 2.4 5.5 3 5.5 Z M2.5 13 L6.5 9.5 L9.5 12 L12 10 L15.5 13 M12 8 A0.9 0.9 0 1 0 12 8.2",
        1 => "M4.5 3 L11 3 L14.5 6.5 L14.5 16 L4.5 16 Z M11 3 L11 6.5 L14.5 6.5",
        2 => "M9 3.2 L14.2 8.4 L9 13.6 L3.8 8.4 Z M9 6.2 L11.2 8.4 L9 10.6 L6.8 8.4 Z",
        3 => "M7 14.5 L7 4.5 L14 3 L14 13 M7 6.5 L14 5 M4.5 14.5 A2 2 0 1 0 8.5 14.5 A2 2 0 1 0 4.5 14.5 M11.5 13 A2 2 0 1 0 15.5 13 A2 2 0 1 0 11.5 13",
        4 => "M3 4.5 L15 4.5 L15 15 L3 15 Z M5 8 L10 8 M5 11 L13 11 M5 13 L11 13",
        5 => "M9 16 C9 16 14.5 11.5 14.5 7.5 A5.5 5.5 0 1 0 3.5 7.5 C3.5 11.5 9 16 9 16 Z M9 7.5 A1.8 1.8 0 1 0 9 7.6",
        6 => "M3.5 3.5 L14.5 3.5 L14.5 14.5 L3.5 14.5 Z M6 9.5 L8.2 11.8 L12.5 6.8",
        _ => "M9 9 A3.5 3.5 0 1 0 9 9.1 M3.5 16 C3.8 12.8 6 11.2 9 11.2 C12 11.2 14.2 12.8 14.5 16",
    };
    el().size(22.0, 22.0).center().child(
        el().size(18.0, 18.0).shape(Shape::new().stroke_svg(path, 1.35, LineCap::Round, color)),
    )
}

/// Vertical attachment menu shown above the composer after pressing "+" (Telegram-style),
/// followed by bot entries received via `updateAttachmentMenuBots`.
pub fn attach_menu(s: &State, t: Theme) -> El {
    let items: [(&str, &str, u8); 8] = [
        ("photo", "Фото или видео", 0),
        ("file", "Файл", 1),
        ("money", "Деньги", 2),
        ("music", "Музыка", 3),
        ("article", "Статья", 4),
        ("loc", "Геопозиция", 5),
        ("check", "Список", 6),
        ("contact", "Контакт", 7),
    ];
    let mut menu = col().w(236.0).padding(6.0).gap(1.0);
    for (id, label, kind) in items {
        menu = menu.child(
            row()
                .key(format!("attach-menu-{id}"))
                .role("button")
                .label(label)
                .w_full()
                .h(42.0)
                .px(10.0)
                .gap(12.0)
                .radius(9.0)
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0D))
                .press_scale(0.985)
                .motion(motion::SNAPPY)
                .center_y()
                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                    s.chat.attach_menu_open = false;
                    match kind {
                        0 => {
                            let options = rune::FileDialogOptions {
                                title: "Фото или видео".into(),
                                filters: vec![(
                                    "Фото и видео".into(),
                                    vec![
                                        "png".into(), "jpg".into(), "jpeg".into(), "webp".into(),
                                        "gif".into(), "mp4".into(), "mov".into(), "mkv".into(),
                                        "webm".into(),
                                    ],
                                )],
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
                        1 => {
                            let options = rune::FileDialogOptions {
                                title: "Файл".into(),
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
                        2 => s.settings.wallet_open = true,
                        3 => {
                            let options = rune::FileDialogOptions {
                                title: "Музыка".into(),
                                filters: vec![(
                                    "Аудио".into(),
                                    vec![
                                        "mp3".into(), "flac".into(), "wav".into(), "ogg".into(),
                                        "m4a".into(), "aac".into(), "opus".into(),
                                    ],
                                )],
                                ..Default::default()
                            };
                            tx.open_files(options, |s: &mut State, result, _tx: &mut rune::Tx| {
                                if let Ok(Some(paths)) = result
                                    && !paths.is_empty()
                                {
                                    s.send_music_files(paths);
                                }
                            });
                        }
                        4 => s.chat.article_draft = Some(crate::state::ArticleDraft::new()),
                        5 => {
                            s.chat.location_draft = Some(LocationDraft {
                                lat: TextEdit::new(""),
                                lon: TextEdit::new(""),
                            })
                        }
                        6 => s.chat.checklist_draft = Some(ChecklistDraft::new()),
                        _ => {
                            s.chat.contact_draft = Some(ContactDraft {
                                phone: TextEdit::new(""),
                                first: TextEdit::new(""),
                                last: TextEdit::new(""),
                            })
                        }
                    }
                })
                .child(menu_icon(kind, t.text_secondary))
                .child(
                    text(label.to_string())
                        .font(TextStyle::new(13.5, 500.0))
                        .color(t.text),
                ),
        );
    }

    let bots: Vec<_> = s
        .chat
        .attach_bots
        .iter()
        .filter(|b| b.show_in_attachment_menu)
        .cloned()
        .collect();
    if !bots.is_empty() {
        menu = menu.child(
            el().w_full().px(8.0).py(4.0).child(
                el().w_full().h(1.0).fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12)),
            ),
        );
        for bot in bots {
            let bot_id = bot.bot_user_id;
            let icon = if let Some(path) = &bot.icon_path
                && let Some(decoded) = s.media.images.get(path, false)
            {
                el().size(22.0, 22.0)
                    .radius(11.0)
                    .clip_rounded(11.0)
                    .pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown)
            } else {
                let initial = bot
                    .name
                    .chars()
                    .next()
                    .unwrap_or('?')
                    .to_uppercase()
                    .to_string();
                el().size(22.0, 22.0)
                    .radius(11.0)
                    .fill(tg_blue().alpha(0.30))
                    .center()
                    .child(
                        text(initial)
                            .font(TextStyle::new(11.0, 700.0))
                            .color(Color::WHITE),
                    )
            };
            menu = menu.child(
                row()
                    .key(format!("attach-menu-bot-{bot_id}"))
                    .role("button")
                    .label(bot.name.clone())
                    .w_full()
                    .h(42.0)
                    .px(10.0)
                    .gap(12.0)
                    .radius(9.0)
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0D))
                    .press_scale(0.985)
                    .motion(motion::SNAPPY)
                    .center_y()
                    .on_press(move |s: &mut State| s.open_attach_bot(bot_id))
                    .child(el().size(22.0, 22.0).center().child(icon))
                    .child(
                        text(bot.name)
                            .font(TextStyle::new(13.5, 500.0))
                            .color(t.text)
                            .truncate(),
                    ),
            );
        }
    }

    row()
        .key("attach-menu-row")
        .w_full()
        .px(12.0)
        .pb(8.0)
        .child(
            el().key("attach-menu")
                .radius(14.0)
                .continuous_corners()
                .fill(Color::srgba_u8(0x1E, 0x1F, 0x22, 0xF7))
                .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
                .shadow(14.0, 32.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x66))
                .child(menu),
        )
}

/// "Статья": composes a rich message (`inputMessageRichMessage`) with a heading and paragraphs.
pub fn article_modal(s: &State, t: Theme) -> El {
    let Some(d) = s.chat.article_draft.as_ref() else {
        return el().size(0.0, 0.0);
    };
    let body_field = text_input(&d.body, type_::BODY)
        .selection_style(crate::state::selection_style())
        .key("article-body")
        .label("Текст статьи")
        .placeholder("Текст статьи (абзацы разделяйте пустой строкой)", t.text_secondary)
        .color(t.text)
        .w_full()
        .on_edit(|s: &mut State| &mut s.chat.article_draft.as_mut().expect("article").body);
    let body = col()
        .w_full()
        .gap(10.0)
        .child(
            input_row(&d.title, "article-title", "Заголовок", "Заголовок статьи", t)
                .on_edit(|s: &mut State| &mut s.chat.article_draft.as_mut().expect("article").title),
        )
        .child(
            el()
                .w_full()
                .padding(10.0)
                .radius(10.0)
                .fill(Color::srgba_u8(0x10, 0x12, 0x18, 0xE6))
                .child(rune::auto_grow(body_field, 5, 12)),
        )
        .child(
            row().w_full().justify_end().child(
                action_btn("article-send", "Отправить статью", "Опубликовать", true, t)
                    .on_press(|s: &mut State| s.send_article_draft()),
            ),
        );
    shell(
        "article-modal",
        "Статья",
        t,
        body,
        |s| s.chat.article_draft = None,
    )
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
