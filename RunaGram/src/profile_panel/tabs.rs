use super::*;

fn tab_messages(s: &State, chat_id: i64, tab: ProfileTab) -> Vec<&ChatMessage> {
    if let Some(items) = s.profile.profile_tab_items.get(&(chat_id, tab))
        && !items.is_empty()
    {
        return items.iter().collect();
    }
    let Some(msgs) = s.chat.messages.get(&chat_id) else {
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
            ProfileTab::Music => m.media_kind.as_deref() == Some("audio"),
            ProfileTab::Polls => m.poll.is_some(),
            ProfileTab::Gifts => false,
        })
        .collect()
}

pub(super) fn media_grid(s: &State, t: Theme, chat_id: i64) -> El {
    let items = tab_messages(s, chat_id, ProfileTab::Media);
    if items.is_empty() {
        return empty_state("Нет медиафайлов", t);
    }
    let mut grid = col().w_full().min_w(0.0).gap(6.0);
    for chunk in items.chunks(5) {
        let mut r = row().w_full().min_w(0.0).gap(6.0);
        for m in chunk {
            let path = m.photo_path.clone();
            let mut tile = el()
                .key(format!("pmedia-{}", m.id))
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .h(112.0)
                .radius(8.0)
                .clip_rounded(8.0)
                .fill(Color::srgb_u8(0x16, 0x19, 0x22))
                .center();
            if let Some(p) = &path
                && let Some(decoded) = s.media.images.get(p, false)
            {
                tile = tile.pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown);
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
                    s.media.lightbox_path = Some(p.clone());
                });
            }
            r = r.child(tile);
        }
        for _ in chunk.len()..5 {
            r = r.child(el().grow(1.0).shrink().min_w(0.0));
        }
        grid = grid.child(r);
    }
    grid
}

pub(super) fn files_list(s: &State, t: Theme, chat_id: i64) -> El {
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
                .padding(10.0)
                .gap(12.0)
                .radius(10.0)
                .fill(Color::srgb_u8(0x16, 0x19, 0x22))
                .hover(Color::srgb_u8(0x23, 0x26, 0x2E))
                .press_scale(0.99)
                .motion(motion::SNAPPY)
                .center_y()
                .on_press(move |s: &mut State| {
                    s.open_document(fid, path.clone());
                })
                .child(
                    el().size(40.0, 40.0)
                        .radius(20.0)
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

pub(super) fn voice_list(s: &State, t: Theme, chat_id: i64) -> El {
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
                .padding(10.0)
                .gap(12.0)
                .radius(10.0)
                .fill(Color::srgb_u8(0x16, 0x19, 0x22))
                .hover(Color::srgb_u8(0x23, 0x26, 0x2E))
                .press_scale(0.99)
                .motion(motion::SNAPPY)
                .center_y()
                .on_press(move |s: &mut State| {
                    s.open_document(fid, path.clone());
                })
                .child(
                    el().size(40.0, 40.0)
                        .radius(20.0)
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

pub(super) fn links_list(s: &State, t: Theme, chat_id: i64) -> El {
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
                .padding(12.0)
                .gap(2.0)
                .radius(10.0)
                .fill(Color::srgb_u8(0x16, 0x19, 0x22))
                .hover(Color::srgb_u8(0x23, 0x26, 0x2E))
                .press_scale(0.99)
                .motion(motion::SNAPPY)
                .on_press(move |_s: &mut State| {
                    let _ = open_path(&url_open);
                })
                .child(text(url).font(type_::BODY).color(tg_blue()).truncate())
                .child(text(time).font(type_::LABEL).color(t.text_secondary)),
        );
    }
    list
}

pub(super) fn music_list(s: &State, t: Theme, chat_id: i64) -> El {
    let items = tab_messages(s, chat_id, ProfileTab::Music);
    if items.is_empty() {
        return empty_state("Нет музыки", t);
    }
    let mut list = col().w_full().gap(6.0);
    for m in items {
        let title = if m.text.trim().is_empty() {
            m.file_name.clone().unwrap_or_else(|| "Аудио".into())
        } else {
            m.text.clone()
        };
        let meta = format::format_time(m.date);
        let fid = m.photo_file_id;
        let path = m.photo_path.clone();
        list = list.child(
            row()
                .key(format!("pmusic-{}", m.id))
                .role("button")
                .label(title.clone())
                .w_full()
                .padding(10.0)
                .gap(12.0)
                .radius(10.0)
                .fill(Color::srgb_u8(0x16, 0x19, 0x22))
                .hover(Color::srgb_u8(0x23, 0x26, 0x2E))
                .press_scale(0.99)
                .motion(motion::SNAPPY)
                .center_y()
                .on_press(move |s: &mut State| {
                    s.open_document(fid, path.clone());
                })
                .child(
                    el().size(40.0, 40.0)
                        .radius(20.0)
                        .fill(tg_blue())
                        .center()
                        .child(text("♪").font(type_::LABEL).color(Color::WHITE)),
                )
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .min_w(0.0)
                        .gap(2.0)
                        .child(text(title).font(type_::BODY).color(t.text).truncate())
                        .child(text(meta).font(type_::LABEL).color(t.text_secondary)),
                ),
        );
    }
    list
}

pub(super) fn polls_list(s: &State, t: Theme, chat_id: i64) -> El {
    let items = tab_messages(s, chat_id, ProfileTab::Polls);
    if items.is_empty() {
        return empty_state("Нет опросов", t);
    }
    let mut list = col().w_full().gap(6.0);
    for m in items {
        let question = m
            .poll
            .as_ref()
            .map(|p| p.question.clone())
            .filter(|q| !q.is_empty())
            .unwrap_or_else(|| m.text.clone());
        let meta = m
            .poll
            .as_ref()
            .map(|p| {
                format!(
                    "{} · {} голосов",
                    if p.is_quiz { "Викторина" } else { "Опрос" },
                    p.total_voter_count
                )
            })
            .unwrap_or_default();
        let mid = m.id;
        list = list.child(
            col()
                .key(format!("ppoll-{mid}"))
                .role("button")
                .label(question.clone())
                .w_full()
                .padding(12.0)
                .gap(2.0)
                .radius(10.0)
                .fill(Color::srgb_u8(0x16, 0x19, 0x22))
                .hover(Color::srgb_u8(0x23, 0x26, 0x2E))
                .press_scale(0.99)
                .motion(motion::SNAPPY)
                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                    s.profile.open = false;
                    s.jump_to_message(mid, tx);
                })
                .child(text(question).font(type_::BODY).color(t.text).wrap())
                .child(text(meta).font(type_::LABEL).color(t.text_secondary)),
        );
    }
    list
}

pub(super) fn empty_state(label: &str, t: Theme) -> El {
    el().w_full().py(28.0).center().child(
        text(label.to_string())
            .font(type_::LABEL)
            .color(t.text_secondary),
    )
}

fn extract_urls(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for word in text.split_whitespace() {
        let clean = word.trim_matches(|c: char| {
            matches!(c, ',' | '.' | ')' | '(' | ']' | '[' | '"' | '\'')
        });
        if clean.starts_with("https://") || clean.starts_with("http://") {
            out.push(clean.to_string());
        }
    }
    out
}
