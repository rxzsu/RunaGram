use crate::format;
use crate::sidebar::with_online_dot;
use crate::state::{State, tg_blue};
use crate::tdlib::{ChatMessage, GiftItem, ProfileTab};
use rune::tok::{Theme, motion, type_};
use rune::{
    Color, El, ScrollSpec, SurfaceFit, Transition, VectorFit, col, el, lottie_fit, open_path, row,
    text,
};

pub fn profile_panel(s: &State, t: Theme, chat_id: i64) -> Option<El> {
    let chat = s.chats.get(&chat_id)?;
    let avatar_el = if let Some(path) = &chat.photo_path
        && let Some(decoded) = s.images.get(path, true)
    {
        el().size(80.0, 80.0)
            .radius(40.0)
            .clip_rounded(40.0)
            .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
    } else {
        let initial = chat
            .title
            .chars()
            .next()
            .unwrap_or('?')
            .to_uppercase()
            .to_string();
        el().size(80.0, 80.0)
            .radius(40.0)
            .fill(tg_blue())
            .center()
            .child(text(initial).font(type_::TITLE).color(Color::WHITE))
    };

    let group_info = s.group_full_profiles.get(&chat_id);
    let user_full = chat
        .user_id
        .and_then(|uid| s.user_full_profiles.get(&uid));
    let identity = chat
        .user_id
        .and_then(|uid| s.user_identities.get(&uid));

    let status_text = if let Some(uid) = chat.user_id {
        s.user_statuses
            .get(&uid)
            .cloned()
            .unwrap_or_else(|| "не в сети".into())
    } else if let Some(gi) = group_info
        && gi.member_count > 0
    {
        format!("{} участников", gi.member_count)
    } else {
        "Чат".into()
    };
    let is_online = status_text == "в сети";
    let avatar_el = with_online_dot(avatar_el, 80.0, is_online, Color::srgb_u8(0x14, 0x15, 0x19));

    let bio = user_full
        .map(|u| u.bio.as_str())
        .filter(|b| !b.is_empty())
        .or_else(|| {
            chat.user_id
                .and_then(|uid| s.user_bios.get(&uid).map(String::as_str))
                .filter(|b| !b.is_empty())
        })
        .or_else(|| group_info.map(|g| g.description.as_str()).filter(|b| !b.is_empty()))
        .unwrap_or("");
    let username = identity.map(|i| i.0.as_str()).unwrap_or("");
    let phone = identity.map(|i| i.1.as_str()).unwrap_or("");
    let birthdate = user_full.map(|u| u.birthdate.as_str()).unwrap_or("");

    let mut body = col()
        .w_full()
        .min_w(0.0)
        .gap(12.0)
        .px(12.0)
        .pb(18.0)
        .child(row().w_full().center().pt(6.0).child(avatar_el))
        .child(
            col()
                .w_full()
                .gap(3.0)
                .center()
                .child(
                    text(chat.title.clone())
                        .font(type_::TITLE)
                        .color(t.text)
                        .truncate(),
                )
                .child(text(status_text).font(type_::LABEL).color(if is_online {
                    tg_blue()
                } else {
                    t.text_secondary
                })),
        );

    let has_info = !bio.is_empty()
        || !username.is_empty()
        || !phone.is_empty()
        || !birthdate.is_empty();
    if has_info {
        let mut card = col()
            .w_full()
            .padding(12.0)
            .gap(10.0)
            .radius(12.0)
            .fill(t.card);
        if !bio.is_empty() {
            card = card.child(info_row("О себе", bio, t, false));
        }
        if !username.is_empty() {
            card = card.child(info_row("Имя пользователя", &format!("@{username}"), t, true));
        }
        if !phone.is_empty() {
            let formatted = if phone.starts_with('+') {
                phone.to_string()
            } else {
                format!("+{phone}")
            };
            card = card.child(info_row("Телефон", &formatted, t, false));
        }
        if !birthdate.is_empty() {
            card = card.child(info_row("День рождения", birthdate, t, false));
        }
        body = body.child(card);
    }

    let tabs = [
        ProfileTab::Gifts,
        ProfileTab::Media,
        ProfileTab::Files,
        ProfileTab::Voice,
        ProfileTab::Links,
    ];
    let mut tab_bar = row().key("profile-tabs").w_full().min_w(0.0).gap(0.0);
    for tab in tabs {
        let active = s.profile_tab == tab;
        tab_bar = tab_bar.child(
            col()
                .key(format!("ptab-{}", tab.key()))
                .role("button")
                .label(tab.label())
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .h(34.0)
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                .press_scale(0.96)
                .motion(motion::SNAPPY)
                .justify_between()
                .child(
                    el().w_full()
                        .grow(1.0)
                        .center()
                        .px(2.0)
                        .child(
                            text(tab.label())
                                .font(type_::LABEL)
                                .color(if active {
                                    tg_blue()
                                } else {
                                    t.text_secondary
                                })
                                .truncate(),
                        ),
                )
                .child(
                    el().w_full()
                        .h(2.0)
                        .radius(1.0)
                        .fill(if active {
                            tg_blue()
                        } else {
                            Color::TRANSPARENT
                        }),
                )
                .on_press(move |s: &mut State| s.set_profile_tab(tab)),
        );
    }
    body = body.child(
        col()
            .w_full()
            .min_w(0.0)
            .child(tab_bar)
            .child(
                el().w_full()
                    .h(1.0)
                    .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C)),
            ),
    );

    let tab_content = match s.profile_tab {
        ProfileTab::Gifts => gifts_grid(s, t, chat_id),
        ProfileTab::Media => media_grid(s, t, chat_id),
        ProfileTab::Files => files_list(s, t, chat_id),
        ProfileTab::Voice => voice_list(s, t, chat_id),
        ProfileTab::Links => links_list(s, t, chat_id),
    };
    body = body.child(tab_content);

    Some(
        col()
            .key("profile-panel")
            .w(348.0)
            .shrink()
            .h_full()
            .min_h(0.0)
            .fill(Color::srgb_u8(0x14, 0x15, 0x19))
            .transition(Transition::offset(32.0, 0.0).combined(Transition::opacity()))
            .motion(motion::SNAPPY)
            .child(
                row()
                    .w_full()
                    .h(52.0)
                    .px(16.0)
                    .justify_between()
                    .center_y()
                    .child(text("Профиль").font(type_::TITLE).color(t.text))
                    .child(
                        el().key("profile-close")
                            .role("button")
                            .label("Закрыть профиль")
                            .size(28.0, 28.0)
                            .radius(14.0)
                            .hover(t.card)
                            .center()
                            .child(text("✕").font(type_::LABEL).color(t.text_secondary))
                            .on_press(|s: &mut State| s.profile_open = false),
                    ),
            )
            .child(
                el().w_full()
                    .grow(1.0)
                    .shrink()
                    .min_h(0.0)
                    .scroll(ScrollSpec {
                        stick_bottom: false,
                    })
                    .child(body),
            ),
    )
}

fn info_row(label: &str, value: &str, t: Theme, accent: bool) -> El {
    col()
        .w_full()
        .gap(2.0)
        .child(
            text(value.to_string())
                .font(type_::BODY)
                .color(if accent { tg_blue() } else { t.text }),
        )
        .child(
            text(label.to_string())
                .font(type_::LABEL)
                .color(t.text_secondary),
        )
}

fn gifts_grid(s: &State, t: Theme, chat_id: i64) -> El {
    let Some((_, list)) = s.gifts.get(&chat_id) else {
        return empty_state("Подарков пока нет", t);
    };
    if list.is_empty() {
        return empty_state("Подарков пока нет", t);
    }
    let mut grid = col().w_full().min_w(0.0).gap(8.0);
    for chunk in list.chunks(3) {
        let mut r = row().w_full().min_w(0.0).gap(8.0);
        for g in chunk {
            r = r.child(gift_card(s, t, g));
        }
        for _ in chunk.len()..3 {
            r = r.child(el().grow(1.0).shrink().min_w(0.0));
        }
        grid = grid.child(r);
    }
    grid
}

fn gift_card(s: &State, t: Theme, g: &GiftItem) -> El {
    let visual = if let Some(p) = &g.sticker_path
        && let Some(ctrl) = s.lottie.control(p)
    {
        el().size(56.0, 56.0)
            .child(lottie_fit(&ctrl, VectorFit::Contain).w_full().h_full())
    } else if let Some(p) = &g.thumb_path
        && let Some(decoded) = s.images.get(p, true).or_else(|| s.images.get(p, false))
    {
        el().size(56.0, 56.0)
            .radius(10.0)
            .clip_rounded(10.0)
            .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
    } else {
        el().size(56.0, 56.0)
            .center()
            .child(text(g.emoji.clone()).font(type_::TITLE).color(t.text))
    };

    let badge = if g.is_upgraded && g.number > 0 {
        format!("#{}", g.number)
    } else if g.star_count > 0 {
        format!("★ {}", g.star_count)
    } else {
        g.title.clone()
    };

    col()
        .key(format!("gift-{}", g.id))
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h(98.0)
        .padding(8.0)
        .gap(6.0)
        .radius(12.0)
        .fill(if g.is_upgraded {
            tg_blue().alpha(0.16)
        } else {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x05)
        })
        .center()
        .child(visual)
        .child(
            text(badge)
                .font(type_::LABEL)
                .color(if g.is_upgraded {
                    tg_blue()
                } else {
                    t.text_secondary
                })
                .truncate(),
        )
}

fn tab_messages<'a>(s: &'a State, chat_id: i64, tab: ProfileTab) -> Vec<&'a ChatMessage> {
    if let Some(items) = s.profile_tab_items.get(&(chat_id, tab))
        && !items.is_empty()
    {
        return items.iter().collect();
    }
    let Some(msgs) = s.messages.get(&chat_id) else {
        return Vec::new();
    };
    msgs.iter()
        .rev()
        .filter(|m| match tab {
            ProfileTab::Media => {
                matches!(m.media_kind.as_deref(), Some("photo" | "video" | "gif"))
            }
            ProfileTab::Files => {
                m.media_kind.as_deref() == Some("document") || m.file_name.is_some()
            }
            ProfileTab::Voice => m.media_kind.as_deref() == Some("voice"),
            ProfileTab::Links => extract_urls(&m.text).into_iter().next().is_some(),
            ProfileTab::Gifts => false,
        })
        .collect()
}

fn media_grid(s: &State, t: Theme, chat_id: i64) -> El {
    let items = tab_messages(s, chat_id, ProfileTab::Media);
    if items.is_empty() {
        return empty_state("Нет медиафайлов", t);
    }
    let mut grid = col().w_full().min_w(0.0).gap(4.0);
    for chunk in items.chunks(3) {
        let mut r = row().w_full().min_w(0.0).gap(4.0);
        for m in chunk {
            let path = m.photo_path.clone();
            let mut tile = el()
                .key(format!("pmedia-{}", m.id))
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .h(88.0)
                .radius(8.0)
                .clip_rounded(8.0)
                .fill(t.card)
                .center();
            if let Some(p) = &path
                && let Some(decoded) = s.images.get(p, false)
            {
                tile = tile.pixels_fit(&decoded.pixels, SurfaceFit::Fit);
            } else {
                let lbl = match m.media_kind.as_deref() {
                    Some("video") => "Видео",
                    Some("gif") => "GIF",
                    _ => "Фото",
                };
                tile = tile.child(text(lbl).font(type_::LABEL).color(t.text_secondary));
            }
            if let Some(p) = path {
                tile = tile.on_press(move |s: &mut State| {
                    s.lightbox_path = Some(p.clone());
                });
            }
            r = r.child(tile);
        }
        for _ in chunk.len()..3 {
            r = r.child(el().grow(1.0));
        }
        grid = grid.child(r);
    }
    grid
}

fn files_list(s: &State, t: Theme, chat_id: i64) -> El {
    let items = tab_messages(s, chat_id, ProfileTab::Files);
    if items.is_empty() {
        return empty_state("Нет файлов", t);
    }
    let mut list = col().w_full().gap(6.0);
    for m in items {
        let name = m.file_name.clone().unwrap_or_else(|| "Документ".into());
        let ext = name
            .rsplit('.')
            .next()
            .filter(|e| e.len() <= 4 && !e.is_empty())
            .unwrap_or("FILE")
            .to_uppercase();
        let meta = m
            .file_size
            .map(format::format_size)
            .unwrap_or_else(|| format::format_time(m.date));
        let fid = m.photo_file_id;
        let path = m.photo_path.clone();
        list = list.child(
            row()
                .key(format!("pfile-{}", m.id))
                .role("button")
                .label(name.clone())
                .w_full()
                .padding(8.0)
                .gap(10.0)
                .radius(10.0)
                .fill(t.card)
                .hover(t.control_off)
                .press_scale(0.98)
                .motion(motion::SNAPPY)
                .center_y()
                .on_press(move |s: &mut State| {
                    s.open_document(fid, path.clone());
                })
                .child(
                    el().size(36.0, 36.0)
                        .radius(18.0)
                        .fill(tg_blue())
                        .center()
                        .child(text(ext).font(type_::LABEL).color(Color::WHITE)),
                )
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(2.0)
                        .child(text(name).font(type_::BODY).color(t.text).truncate())
                        .child(
                            text(meta)
                                .font(type_::LABEL)
                                .color(t.text_secondary)
                                .truncate(),
                        ),
                ),
        );
    }
    list
}

fn voice_list(s: &State, t: Theme, chat_id: i64) -> El {
    let items = tab_messages(s, chat_id, ProfileTab::Voice);
    if items.is_empty() {
        return empty_state("Нет голосовых сообщений", t);
    }
    let mut list = col().w_full().gap(6.0);
    for m in items {
        let secs = m.duration.unwrap_or(0);
        let dur = format!("{}:{:02}", secs / 60, secs % 60);
        let meta = format!("{} · {}", dur, format::format_time(m.date));
        let fid = m.photo_file_id;
        let path = m.photo_path.clone();
        list = list.child(
            row()
                .key(format!("pvoice-{}", m.id))
                .role("button")
                .label(format!("Голосовое сообщение {dur}"))
                .w_full()
                .padding(8.0)
                .gap(10.0)
                .radius(10.0)
                .fill(t.card)
                .hover(t.control_off)
                .press_scale(0.98)
                .motion(motion::SNAPPY)
                .center_y()
                .on_press(move |s: &mut State| {
                    s.open_document(fid, path.clone());
                })
                .child(
                    el().size(36.0, 36.0)
                        .radius(18.0)
                        .fill(tg_blue())
                        .center()
                        .child(text("▶").font(type_::LABEL).color(Color::WHITE)),
                )
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(2.0)
                        .child(
                            text("Голосовое сообщение")
                                .font(type_::BODY)
                                .color(t.text),
                        )
                        .child(text(meta).font(type_::LABEL).color(t.text_secondary)),
                ),
        );
    }
    list
}

fn links_list(s: &State, t: Theme, chat_id: i64) -> El {
    let items = tab_messages(s, chat_id, ProfileTab::Links);
    let mut urls = Vec::new();
    for m in items {
        for u in extract_urls(&m.text) {
            urls.push((m.id, u, format::format_time(m.date)));
        }
    }
    if urls.is_empty() {
        return empty_state("Нет ссылок", t);
    }
    let mut list = col().w_full().gap(6.0);
    for (i, (mid, url, time)) in urls.into_iter().enumerate() {
        let url_open = url.clone();
        list = list.child(
            col()
                .key(format!("plink-{mid}-{i}"))
                .role("button")
                .label(url.clone())
                .w_full()
                .padding(10.0)
                .gap(2.0)
                .radius(10.0)
                .fill(t.card)
                .hover(t.control_off)
                .press_scale(0.98)
                .motion(motion::SNAPPY)
                .on_press(move |_s: &mut State| {
                    let _ = open_path(&url_open);
                })
                .child(
                    text(url)
                        .font(type_::BODY)
                        .color(tg_blue())
                        .truncate(),
                )
                .child(text(time).font(type_::LABEL).color(t.text_secondary)),
        );
    }
    list
}

fn empty_state(label: &str, t: Theme) -> El {
    el().w_full().py(24.0).center().child(
        text(label.to_string())
            .font(type_::LABEL)
            .color(t.text_secondary),
    )
}

fn extract_urls(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for word in text.split_whitespace() {
        let clean = word.trim_matches(|c: char| matches!(c, ',' | '.' | ')' | '(' | ']' | '[' | '"' | '\''));
        if clean.starts_with("https://") || clean.starts_with("http://") {
            out.push(clean.to_string());
        }
    }
    out
}
