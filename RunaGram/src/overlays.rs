use crate::format;
use crate::state::{State, tg_blue};
use rune::tok::{self, Theme, motion, type_};
use rune::{
    Color, Drag, El, LineCap, Phase, Shape, SurfaceFit, TextStyle, Transition, VectorFit, col, el,
    lottie_fit, row, text,
};
use std::path::PathBuf;

pub fn photo_lightbox(s: &State, path: &PathBuf) -> El {
    let t = tok::theme(true);
    let image_el = if let Some(decoded) = s.media.images.get(path, false) {
        let (pw, ph) = s.media.images.fit_size(path, 960.0, 620.0);
        el().key("lightbox-img")
            .size(pw, ph)
            .radius(12.0)
            .clip_rounded(12.0)
            .transition(Transition::scale(0.92).combined(Transition::opacity()))
            .motion(motion::SNAPPY)
            .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
    } else {
        el().size(320.0, 200.0)
            .radius(12.0)
            .fill(t.card)
            .center()
            .child(
                text("Загрузка изображения…")
                    .font(type_::BODY)
                    .color(t.text_secondary),
            )
    };

    let close_btn = el()
        .key("lightbox-close")
        .role("button")
        .label("Закрыть просмотр фото")
        .px(14.0)
        .h(34.0)
        .radius(17.0)
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1A))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x28))
        .press_scale(0.94)
        .motion(motion::SNAPPY)
        .center()
        .child(text("Esc  ·  Закрыть").font(type_::LABEL).color(Color::WHITE))
        .on_press(|s: &mut State| s.media.lightbox_path = None);

    col()
        .key("lightbox-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0xD8))
        .transition(Transition::opacity())
        .motion(motion::SNAPPY)
        .on_press(|s: &mut State| s.media.lightbox_path = None)
        .child(
            row()
                .w_full()
                .h(56.0)
                .px(20.0)
                .center_y()
                .justify_end()
                .child(close_btn),
        )
        .child(
            el().w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .center()
                .child(image_el),
        )
}

pub fn gift_modal(s: &State, chat_id: i64, idx: usize) -> Option<El> {
    let t = tok::theme(true);
    let (_, list) = s.profile.gifts.get(&chat_id)?;
    let g = list.get(idx)?;

    let visual = if let Some(p) = &g.sticker_path
        && let Some(pix) = s.media.lottie.pixels(p)
    {
        el().size(120.0, 120.0).pixels_fit(pix, SurfaceFit::Fit)
    } else if let Some(p) = &g.sticker_path
        && s.media.lottie.is_raster_failed(p)
        && let Some(ctrl) = s.media.lottie.control(p)
    {
        el().size(120.0, 120.0)
            .child(lottie_fit(&ctrl, VectorFit::Contain).w_full().h_full())
    } else if let Some(p) = &g.thumb_path
        && let Some(decoded) = s.media.images.get(p, true).or_else(|| s.media.images.get(p, false))
    {
        el().size(120.0, 120.0)
            .radius(16.0)
            .clip_rounded(16.0)
            .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
    } else {
        el().size(120.0, 120.0)
            .center()
            .child(text(g.emoji.clone()).font(type_::TITLE).color(t.text))
    };

    let title = if g.is_upgraded && g.number > 0 {
        format!("{} #{}", g.title, g.number)
    } else {
        g.title.clone()
    };

    let is_anon = g.is_private || (g.sender_user_id.is_none() && g.sender_chat_id.is_none());
    let sender_row = if is_anon {
        row()
            .gap(8.0)
            .center_y()
            .child(
                el().size(24.0, 24.0)
                    .radius(12.0)
                    .fill(tg_blue())
                    .center()
                    .child(text("?").font(type_::LABEL).color(Color::WHITE)),
            )
            .child(text("Аноним").font(type_::BODY).color(tg_blue()))
    } else if let Some(uid) = g.sender_user_id {
        let name = s
            .profile
            .user_names
            .get(&uid)
            .cloned()
            .unwrap_or_else(|| "Пользователь".into());
        let avatar_path = s
            .sidebar
            .chats
            .values()
            .find(|c| c.user_id == Some(uid))
            .and_then(|c| c.photo_path.as_ref());
        let avatar = if let Some(p) = avatar_path
            && let Some(decoded) = s.media.images.get(p, true)
        {
            el().size(24.0, 24.0)
                .radius(12.0)
                .clip_rounded(12.0)
                .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
        } else {
            let ch = name
                .chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .to_string();
            el().size(24.0, 24.0)
                .radius(12.0)
                .fill(tg_blue())
                .center()
                .child(text(ch).font(type_::LABEL).color(Color::WHITE))
        };
        row()
            .gap(8.0)
            .center_y()
            .child(avatar)
            .child(text(name).font(type_::BODY).color(tg_blue()).truncate())
    } else {
        let cid = g.sender_chat_id.unwrap_or(0);
        let name = s
            .sidebar
            .chats
            .get(&cid)
            .map(|c| c.title.clone())
            .unwrap_or_else(|| "Чат".into());
        let avatar = if let Some(p) = s.sidebar.chats.get(&cid).and_then(|c| c.photo_path.as_ref())
            && let Some(decoded) = s.media.images.get(p, true)
        {
            el().size(24.0, 24.0)
                .radius(12.0)
                .clip_rounded(12.0)
                .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
        } else {
            let ch = name
                .chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .to_string();
            el().size(24.0, 24.0)
                .radius(12.0)
                .fill(tg_blue())
                .center()
                .child(text(ch).font(type_::LABEL).color(Color::WHITE))
        };
        row()
            .gap(8.0)
            .center_y()
            .child(avatar)
            .child(text(name).font(type_::BODY).color(tg_blue()).truncate())
    };

    let mut table = col()
        .w_full()
        .radius(10.0)
        .clip_rounded(10.0)
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
        .child(gift_info_row("От", sender_row, t, false));

    let date_str = format::format_date_time(g.date);
    if !date_str.is_empty() {
        table = table.child(gift_info_row(
            "Дата",
            text(date_str).font(type_::BODY).color(t.text),
            t,
            true,
        ));
    }

    if g.star_count > 0 {
        table = table.child(gift_info_row(
            "Стоимость",
            text(format!("★ {}", g.star_count))
                .font(type_::BODY)
                .color(t.text),
            t,
            true,
        ));
    } else if g.is_upgraded && g.number > 0 {
        table = table.child(gift_info_row(
            "Номер",
            text(format!("#{}", g.number))
                .font(type_::BODY)
                .color(t.text),
            t,
            true,
        ));
    }

    if !g.text.is_empty() {
        table = table.child(gift_info_row(
            "Сообщение",
            text(g.text.clone()).font(type_::BODY).color(t.text),
            t,
            true,
        ));
    }

    let card = col()
        .key("gift-modal-card")
        .w(360.0)
        .radius(16.0)
        .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
        .transition(Transition::scale(0.92).combined(Transition::opacity()))
        .motion(motion::SNAPPY)
        .on_press(|_s: &mut State| {})
        .child(
            col()
                .w_full()
                .px(20.0)
                .pt(14.0)
                .pb(18.0)
                .gap(12.0)
                .items_center()
                .child(
                    row().w_full().justify_end().child(
                        el().key("gift-modal-close")
                            .role("button")
                            .label("Закрыть")
                            .size(28.0, 28.0)
                            .radius(14.0)
                            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                            .center()
                            .child(text("✕").font(type_::LABEL).color(t.text_secondary))
                            .on_press(|s: &mut State| s.profile.selected_gift = None),
                    ),
                )
                .child(visual)
                .child(text(title).font(type_::TITLE).color(t.text))
                .child(table),
        )
        .child(
            el().w_full()
                .px(20.0)
                .py(14.0)
                .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x18))
                .child(
                    el().key("gift-modal-ok")
                        .role("button")
                        .label("OK")
                        .w_full()
                        .h(38.0)
                        .radius(10.0)
                        .fill(tg_blue())
                        .hover(tg_blue().alpha(0.88))
                        .press_scale(0.97)
                        .motion(motion::SNAPPY)
                        .center()
                        .child(text("OK").font(type_::BODY).color(Color::WHITE))
                        .on_press(|s: &mut State| s.profile.selected_gift = None),
                ),
        );

    Some(
        el().key("gift-modal-backdrop")
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0xA8))
            .transition(Transition::opacity())
            .motion(motion::SNAPPY)
            .center()
            .on_press(|s: &mut State| s.profile.selected_gift = None)
            .child(card),
    )
}

fn gift_info_row(label: &str, value: El, t: Theme, top_border: bool) -> El {
    let r = row()
        .w_full()
        .min_h(40.0)
        .child(
            el().w(104.0)
                .px(12.0)
                .py(8.0)
                .center_y()
                .child(text(label.to_string()).font(type_::LABEL).color(t.text_secondary)),
        )
        .child(
            el().w(1.0)
                .h_full()
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E)),
        )
        .child(
            el().grow(1.0)
                .shrink()
                .min_w(0.0)
                .px(12.0)
                .py(8.0)
                .center_y()
                .child(value),
        );
    if top_border {
        col()
            .w_full()
            .child(
                el().w_full()
                    .h(1.0)
                    .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E)),
            )
            .child(r)
    } else {
        r
    }
}

pub fn account_switcher(s: &State, t: Theme) -> El {
    let mut list = col().w_full().gap(4.0);
    for (idx, slot) in s.accounts.iter().enumerate() {
        let active = idx == s.active;
        let raw_name = slot.meta.display_name();
        let name = if raw_name == "Аккаунт" {
            "Новый аккаунт".to_string()
        } else {
            raw_name
        };
        let sub = if !slot.ready {
            "Вход не выполнен".to_string()
        } else if !slot.meta.username.is_empty() {
            format!("@{}", slot.meta.username)
        } else if !slot.meta.phone.is_empty() {
            slot.meta.phone.clone()
        } else {
            "Аккаунт".to_string()
        };
        let avatar = if let Some(p) = &slot.meta.photo_path
            && let Some(decoded) = s.media.images.get(p, true)
        {
            el().size(42.0, 42.0)
                .radius(21.0)
                .clip_rounded(21.0)
                .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
        } else {
            el().size(42.0, 42.0)
                .radius(21.0)
                .fill(if active {
                    tg_blue()
                } else {
                    Color::srgb_u8(0x2A, 0x2F, 0x3A)
                })
                .center()
                .child(
                    text(slot.meta.initial())
                        .font(TextStyle::new(16.0, 600.0))
                        .color(if active {
                            Color::WHITE
                        } else {
                            Color::srgb_u8(0xC8, 0xD0, 0xDC)
                        }),
                )
        };
        let slot_id = slot.id;
        let mut row_el = row()
            .key(format!("account-row-{slot_id}"))
            .role("button")
            .label(format!("Переключиться на {name}"))
            .w_full()
            .h(62.0)
            .px(10.0)
            .gap(11.0)
            .radius(14.0)
            .continuous_corners()
            .fill(if active {
                tg_blue().alpha(0.14)
            } else {
                Color::TRANSPARENT
            })
            .border(
                1.0,
                if active {
                    tg_blue().alpha(0.35)
                } else {
                    Color::TRANSPARENT
                },
            )
            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
            .press_scale(0.985)
            .motion(motion::SNAPPY)
            .center_y()
            .on_press(move |s: &mut State| s.switch_account(slot_id))
            .child(avatar)
            .child(
                col()
                    .grow(1.0)
                    .gap(2.0)
                    .child(
                        text(name)
                            .font(TextStyle::new(14.0, 600.0))
                            .color(t.text),
                    )
                    .child(
                        text(sub)
                            .font(TextStyle::new(12.0, 400.0))
                            .color(t.text_secondary),
                    ),
            );
        if active {
            row_el = row_el.child(check_icon(tg_blue()));
        } else if slot.ready {
            let dot = match slot.connection {
                crate::tdlib::ConnectionStatus::Ready => Color::srgb_u8(0x34, 0xC7, 0x59),
                crate::tdlib::ConnectionStatus::Updating => tg_blue(),
                crate::tdlib::ConnectionStatus::Connecting
                | crate::tdlib::ConnectionStatus::WaitingForNetwork => {
                    Color::srgb_u8(0xFF, 0x9F, 0x0A)
                }
                crate::tdlib::ConnectionStatus::ConnectingToProxy => {
                    Color::srgb_u8(0xFF, 0x45, 0x3A)
                }
            };
            row_el = row_el.child(el().size(8.0, 8.0).radius(4.0).fill(dot));
        }
        list = list.child(row_el);
    }

    let add = row()
        .key("account-add")
        .role("button")
        .label("Добавить аккаунт")
        .w_full()
        .h(50.0)
        .px(10.0)
        .gap(11.0)
        .radius(14.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x04))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
        .press_scale(0.985)
        .motion(motion::SNAPPY)
        .center_y()
        .on_press(|s: &mut State| s.add_account())
        .child(
            el().size(42.0, 42.0)
                .radius(21.0)
                .border(1.0, tg_blue().alpha(0.4))
                .center()
                .child(plus_icon(tg_blue())),
        )
        .child(
            text("Добавить аккаунт")
                .font(TextStyle::new(14.0, 600.0))
                .color(tg_blue()),
        );

    let close_btn = el()
        .key("accounts-close")
        .role("button")
        .label("Закрыть список аккаунтов")
        .size(30.0, 30.0)
        .radius(15.0)
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
        .motion(motion::SNAPPY)
        .center()
        .child(
            text("✕")
                .font(TextStyle::new(13.0, 600.0))
                .color(t.text_secondary),
        )
        .on_press(|s: &mut State| s.accounts_open = false);

    let card = col()
        .w(360.0)
        .padding(16.0)
        .gap(10.0)
        .radius(20.0)
        .continuous_corners()
        .fill(Color::srgb_u8(0x18, 0x1A, 0x22))
        .border_gradient(
            1.0,
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16),
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x05),
        )
        .shadow(18.0, 44.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x66))
        .on_press(|_: &mut State| {})
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(
                    text("Аккаунты")
                        .font(TextStyle::new(17.0, 700.0))
                        .color(t.text),
                )
                .child(close_btn),
        )
        .child(list)
        .child(add);

    col()
        .key("accounts-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x88))
        .transition(Transition::opacity())
        .motion(motion::SNAPPY)
        .on_press(|s: &mut State| s.accounts_open = false)
        .center()
        .child(card)
}

fn plus_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg("M10.0 5.0 L10.0 15.0", 1.8, LineCap::Round, color)
        .stroke_svg("M5.0 10.0 L15.0 10.0", 1.8, LineCap::Round, color);
    el().size(16.0, 16.0).shape(s)
}

fn check_icon(color: Color) -> El {
    let s = Shape::new().stroke_svg("M5.5 10.5 L8.8 13.6 L14.5 7.2", 1.9, LineCap::Round, color);
    el().size(18.0, 18.0).shape(s)
}

const VIDEO_W: f32 = 808.0;
const VIDEO_H: f32 = 454.0;
const SCRUB_H: f32 = 20.0;
const SCRUB_KNOB: f32 = 12.0;
const SCRUB_TRACK_H: f32 = 4.0;

pub fn video_player_modal(s: &State, t: Theme) -> El {
    let Some(v) = &s.video_overlay else {
        return el().size(0.0, 0.0);
    };
    let title = if v.title.chars().count() > 56 {
        format!("{}…", v.title.chars().take(55).collect::<String>())
    } else {
        v.title.clone()
    };
    let close_btn = el()
        .key("video-close")
        .role("button")
        .label("Закрыть видеоплеер")
        .px(12.0)
        .h(32.0)
        .radius(16.0)
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x18))
        .press_scale(0.94)
        .motion(motion::SNAPPY)
        .center()
        .child(
            text("Esc · Закрыть")
                .font(TextStyle::new(12.0, 600.0))
                .color(t.text_secondary),
        )
        .on_press(|s: &mut State| s.close_video());

    let video_area = if let Some(p) = &v.player {
        el()
            .key("video-frame")
            .size(VIDEO_W, VIDEO_H)
            .radius(14.0)
            .clip_rounded(14.0)
            .fill(Color::BLACK)
            .on_press(|s: &mut State| s.toggle_video())
            .video(p, SurfaceFit::Fit)
    } else {
        el()
            .key("video-placeholder")
            .size(VIDEO_W, VIDEO_H)
            .radius(14.0)
            .fill(Color::BLACK)
            .center()
            .child(
                col()
                    .gap(10.0)
                    .center()
                    .child(
                        el().size(56.0, 56.0)
                            .radius(28.0)
                            .border(2.0, tg_blue())
                            .center()
                            .child(
                                el().size(20.0, 20.0)
                                    .shape(Shape::new().stroke_svg(
                                        "M5.0 3.5 L15.0 10.0 L5.0 16.5 Z",
                                        1.6,
                                        LineCap::Round,
                                        tg_blue(),
                                    )),
                            ),
                    )
                    .child(
                        text(v.status_text())
                            .font(TextStyle::new(14.0, 600.0))
                            .color(t.text),
                    )
                    .child(
                        text("Видео скачивается в фоне, плеер запустится автоматически")
                            .font(SMALL_12_STYLE)
                            .color(t.text_secondary),
                    ),
            )
    };

    let scrub = if v.player.is_some() {
        video_scrub_bar(v, t)
    } else {
        el().size(VIDEO_W, SCRUB_H)
    };

    let playing = v.player.as_ref().is_some_and(|p| p.is_playing());
    let (cur_s, dur_s, muted) = v
        .player
        .as_ref()
        .map(|p| (p.time(), p.duration().unwrap_or(0.0), p.muted()))
        .unwrap_or((0.0, 0.0, false));
    let shown_time = v.scrub_target.unwrap_or(cur_s).clamp(0.0, dur_s.max(0.0));

    let toggle_btn = row()
        .key("video-toggle")
        .role("button")
        .label(if playing { "Пауза" } else { "Смотреть" })
        .w(112.0)
        .h(38.0)
        .radius(11.0)
        .continuous_corners()
        .fill(tg_blue())
        .hover(tg_blue().alpha(0.88))
        .press_scale(0.97)
        .motion(motion::SNAPPY)
        .center()
        .child(
            text(if playing { "Пауза" } else { "Смотреть" })
                .font(TextStyle::new(13.0, 600.0))
                .color(Color::WHITE),
        )
        .on_press(|s: &mut State| s.toggle_video());

    let mute_btn = row()
        .key("video-mute")
        .role("button")
        .label(if muted { "Включить звук" } else { "Выключить звук" })
        .h(38.0)
        .px(12.0)
        .radius(11.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
        .press_scale(0.97)
        .motion(motion::SNAPPY)
        .center()
        .child(
            text(if muted { "Без звука" } else { "Звук вкл." })
                .font(TextStyle::new(12.5, 600.0))
                .color(t.text),
        )
        .on_press(|s: &mut State| s.toggle_video_mute());

    let status = v.status_text();
    let status_color = if status.starts_with("Ошибка") {
        Color::srgb_u8(0xF0, 0x7A, 0x72)
    } else {
        t.text_secondary
    };

    let controls = row()
        .w_full()
        .h(42.0)
        .gap(12.0)
        .center_y()
        .child(toggle_btn)
        .child(
            text(format!("{} / {}", clock_label(shown_time), clock_label(dur_s)))
                .font(TextStyle::new(13.0, 500.0))
                .color(t.text),
        )
        .child(mute_btn)
        .child(el().grow(1.0))
        .child(text(status).font(SMALL_12_STYLE).color(status_color));

    let card = col()
        .w(VIDEO_W + 36.0)
        .padding(18.0)
        .gap(12.0)
        .radius(22.0)
        .continuous_corners()
        .fill(Color::srgb_u8(0x16, 0x18, 0x20))
        .border_gradient(
            1.0,
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16),
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x05),
        )
        .shadow(20.0, 48.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x70))
        .on_press(|_: &mut State| {})
        .child(
            row()
                .w_full()
                .h(32.0)
                .center_y()
                .justify_between()
                .child(
                    text(title)
                        .font(TextStyle::new(14.5, 600.0))
                        .color(t.text)
                        .truncate(),
                )
                .child(close_btn),
        )
        .child(video_area)
        .child(scrub)
        .child(controls)
        .child(
            text("Пробел — пауза · ←/→ — ±5 сек · M — звук")
                .font(TextStyle::new(11.5, 400.0))
                .color(t.text_secondary),
        );

    col()
        .key("video-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0xDC))
        .transition(Transition::opacity())
        .motion(motion::SNAPPY)
        .on_press(|s: &mut State| s.close_video())
        .center()
        .child(card)
}

const SMALL_12_STYLE: TextStyle = TextStyle::new(12.0, 400.0);

fn video_scrub_bar(v: &crate::state::VideoOverlay, _t: Theme) -> El {
    let duration = v
        .player
        .as_ref()
        .and_then(|p| p.duration())
        .filter(|d| *d > 0.0)
        .unwrap_or(0.0);
    let shown = v
        .scrub_target
        .unwrap_or_else(|| v.player.as_ref().map_or(0.0, |p| p.time()))
        .clamp(0.0, duration.max(0.0));
    let progress = if duration > 0.0 {
        (shown / duration).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    let travel = VIDEO_W - SCRUB_KNOB;
    let to_frac = move |x: f32| ((x - SCRUB_KNOB / 2.0) / travel).clamp(0.0, 1.0);
    el().key("video-scrub")
        .role("slider")
        .label("Позиция видео")
        .range_value(shown, 0.0, duration.max(1e-6))
        .on_step(|s: &mut State, steps, _| {
            s.seek_video_by(steps as f64 * 5.0);
        })
        .on_set_value(|s: &mut State, value, _| {
            s.seek_video_to(value);
        })
        .size(VIDEO_W, SCRUB_H)
        .on_drag(move |s: &mut State, d: &mut Drag, _tx| {
            let frac = to_frac(d.x);
            match d.phase {
                Phase::Down => s.video_scrub_begin(frac),
                Phase::Move => s.video_scrub_move(frac),
                Phase::Up => s.video_scrub_end(frac, d.cancelled()),
            }
        })
        .child(
            el().key("video-scrub-track")
                .size(VIDEO_W, SCRUB_TRACK_H)
                .absolute(0.0, (SCRUB_H - SCRUB_TRACK_H) / 2.0)
                .radius(SCRUB_TRACK_H / 2.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1C))
                .a11y_hidden(),
        )
        .child(
            el().key("video-scrub-fill")
                .size(SCRUB_KNOB / 2.0 + progress * travel, SCRUB_TRACK_H)
                .absolute(0.0, (SCRUB_H - SCRUB_TRACK_H) / 2.0)
                .radius(SCRUB_TRACK_H / 2.0)
                .fill(tg_blue())
                .a11y_hidden(),
        )
        .child(
            el().key("video-scrub-knob")
                .size(SCRUB_KNOB, SCRUB_KNOB)
                .absolute(progress * travel, (SCRUB_H - SCRUB_KNOB) / 2.0)
                .radius(SCRUB_KNOB / 2.0)
                .fill(tg_blue())
                .a11y_hidden(),
        )
}

fn clock_label(secs: f64) -> String {
    let total = secs.max(0.0).round() as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let sec = total % 60;
    if h > 0 {
        format!("{h}:{m:02}:{sec:02}")
    } else {
        format!("{m:02}:{sec:02}")
    }
}
