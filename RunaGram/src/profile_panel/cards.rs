use super::*;

#[allow(dead_code)]
pub(super) fn bio_info_card(key: &'static str, label: &str, value: &str, icon: El, t: Theme) -> El {
    let mut lines_col = col().w_full().min_w(0.0).gap(2.0);
    for (li, line) in value.split('\n').enumerate() {
        let mut flow = row().w_full().gap(4.0).flex_wrap().center_y();
        let mut buf = String::new();
        let flush_buf = |flow: El, buf: &mut String| {
            if !buf.is_empty() {
                let s = std::mem::take(buf);
                flow.child(text(s).font(type_::BODY).color(t.text))
            } else {
                flow
            }
        };
        for (ti, tok) in line.split(' ').enumerate() {
            if tok.is_empty() {
                continue;
            }
            let stripped =
                tok.trim_end_matches([',', '.', ';', ':', ')', ']']);
            let trail = &tok[stripped.len()..];
            if stripped.starts_with('@')
                && stripped.len() > 2
                && stripped[1..]
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_')
            {
                flow = flush_buf(flow, &mut buf);
                let uname = stripped.to_string();
                let uname_click = uname.clone();
                flow = flow.child(
                    el().key(format!("bio-m-{li}-{ti}-{uname}"))
                        .role("button")
                        .label(format!("Открыть профиль {uname}"))
                        .hover(tg_blue().alpha(0.18))
                        .radius(4.0)
                        .on_press(move |s: &mut State| {
                            s.open_profile_by_username(&uname_click);
                        })
                        .child(text(uname).font(type_::BODY).color(tg_blue())),
                );
                if !trail.is_empty() {
                    flow = flow.child(text(trail.to_string()).font(type_::BODY).color(t.text));
                }
            } else {
                if !buf.is_empty() {
                    buf.push(' ');
                }
                buf.push_str(tok);
            }
        }
        flow = flush_buf(flow, &mut buf);
        lines_col = lines_col.child(flow);
    }
    row()
        .key(key)
        .w_full()
        .min_w(0.0)
        .px(16.0)
        .py(12.0)
        .gap(14.0)
        .radius(14.0)
        .fill(Color::srgb_u8(0x16, 0x19, 0x22))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0B))
        .center_y()
        .child(icon)
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .gap(2.0)
                .child(lines_col)
                .child(
                    text(label.to_string())
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                ),
        )
}

#[allow(dead_code)]
pub(super) fn info_card(key: &'static str, label: &str, value: &str, icon: El, t: Theme, accent: bool) -> El {
    row()
        .key(key)
        .w_full()
        .min_w(0.0)
        .px(16.0)
        .py(12.0)
        .gap(14.0)
        .radius(14.0)
        .fill(Color::srgb_u8(0x16, 0x19, 0x22))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0B))
        .center_y()
        .child(icon)
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .gap(2.0)
                .child(
                    text(value.to_string())
                        .font(type_::BODY)
                        .color(if accent { tg_blue() } else { t.text })
                        .w_full()
                        .wrap(),
                )
                .child(
                    text(label.to_string())
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                ),
        )
}

pub(super) fn format_gram_amount(nano: i64) -> String {
    let val = nano as f64 / 1_000_000_000.0;
    format!("{val:.2}").replace('.', ",")
}

pub(super) fn format_spaced_int(n: i32) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

pub(super) fn format_birthdate_ru(raw: &str) -> String {
    let parts: Vec<&str> = raw.split('.').collect();
    if parts.len() < 2 {
        return raw.to_string();
    }
    let (Ok(d), Ok(m)) = (parts[0].parse::<u32>(), parts[1].parse::<u32>()) else {
        return raw.to_string();
    };
    let month = match m {
        1 => "янв",
        2 => "фев",
        3 => "мар",
        4 => "апр",
        5 => "май",
        6 => "июн",
        7 => "июл",
        8 => "авг",
        9 => "сен",
        10 => "окт",
        11 => "ноя",
        12 => "дек",
        _ => return raw.to_string(),
    };
    if parts.len() >= 3
        && let Ok(y) = parts[2].parse::<i32>()
        && y > 1900
    {
        let now_secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        // Approximate civil year/month/day from UNIX seconds.
        let days = now_secs.div_euclid(86_400);
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let cur_y = (yoe + era * 400) as i32;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let cur_d = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let cur_m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let mut age = cur_y - y;
        if (cur_m, cur_d) < (m, d) {
            age -= 1;
        }
        let unit = match (age % 100, age % 10) {
            (11..=14, _) => "лет",
            (_, 1) => "год",
            (_, 2..=4) => "года",
            _ => "лет",
        };
        if age >= 0 {
            return format!("{d:02} {month} {y} ({age} {unit})");
        }
        return format!("{d:02} {month} {y}");
    }
    format!("{d:02} {month}")
}

pub(super) fn format_phone(raw: &str) -> String {
    let digits: String = raw.chars().filter(char::is_ascii_digit).collect();
    if digits.len() == 11 && (digits.starts_with('7') || digits.starts_with('8')) {
        format!(
            "+7 {} {} {} {}",
            &digits[1..4],
            &digits[4..7],
            &digits[7..9],
            &digits[9..11]
        )
    } else if raw.starts_with('+') {
        raw.to_string()
    } else {
        format!("+{raw}")
    }
}

pub(super) fn avatar_with_orbit_gifts(
    s: &State,
    t: Theme,
    chat_id: i64,
    avatar_el: El,
    avatar_size: f32,
) -> El {
    let stage_w = 420.0;
    let stage_h = avatar_size + 26.0;
    let mut stage = el()
        .key("profile-avatar-stage")
        .size(stage_w, stage_h)
        .center()
        .child(avatar_el);

    if let Some((_, list)) = s.profile.gifts.get(&chat_id)
        && !list.is_empty()
    {
        // Only show pinned NFT (upgraded) gifts around the avatar, max 6.
        let orbit: Vec<&GiftItem> = list
            .iter()
            .filter(|g| g.is_upgraded && g.is_pinned)
            .take(6)
            .collect();
        // Hand-tuned arc slots around the centered avatar (left & right).
        let slots: [(f32, f32, f32, f32); 6] = [
            (108.0, 14.0, 26.0, 0.92),
            (288.0, 16.0, 26.0, 0.92),
            (72.0, 56.0, 28.0, 0.78),
            (322.0, 58.0, 28.0, 0.78),
            (102.0, 98.0, 24.0, 0.84),
            (294.0, 96.0, 24.0, 0.84),
        ];
        for (i, g) in orbit.into_iter().enumerate() {
            let (ox, oy, sz, op) = slots[i];
            if let Some(p) = &g.sticker_path {
                s.media.lottie.note_visible(p);
            }
            let icon = if let Some(p) = &g.sticker_path
                && let Some(pix) = s.media.lottie.pixels(p)
            {
                el().size(sz, sz).pixels_fit(pix, SurfaceFit::ScaleDown)
            } else if let Some(p) = &g.thumb_path
                && let Some(dec) = s.media.images.get(p, true).or_else(|| s.media.images.get(p, false))
            {
                el().size(sz, sz).pixels_fit(&dec.pixels, SurfaceFit::ScaleDown)
            } else {
                el().size(sz, sz)
                    .center()
                    .child(text(g.emoji.clone()).font(TextStyle::new(sz * 0.72, 400.0)).color(t.text))
            };
            stage = stage.child(
                el().absolute(ox, oy)
                    .size(sz, sz)
                    .opacity(op)
                    .a11y_hidden()
                    .child(icon),
            );
        }
    }
    stage
}
