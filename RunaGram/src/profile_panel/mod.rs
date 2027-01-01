use crate::format;
use crate::sidebar::{peer_avatar_color, with_online_dot};
use crate::state::{State, tg_blue};
use crate::tdlib::{ChatMessage, GiftItem, GroupMeta, ProfileTab};
use rune::tok::{Theme, motion, type_};
use rune::{
    Color, El, GrowthSpec, LineCap, ScrollSpec, Shape, SurfaceFit, TextStyle, Transition, col, el,
    open_path, row, text, text_input,
};

pub use self::icons::gram_gem_icon;

fn page_bg() -> Color {
    Color::srgb_u8(0x12, 0x14, 0x1A)
}
fn hero_bg() -> Color {
    Color::srgb_u8(0x1A, 0x1D, 0x25)
}
fn card_bg() -> Color {
    Color::srgb_u8(0x1A, 0x1D, 0x25)
}
fn card_hover() -> Color {
    Color::srgb_u8(0x22, 0x26, 0x31)
}
fn menu_bg() -> Color {
    Color::srgb_u8(0x1E, 0x21, 0x2B)
}
fn hairline_color() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A)
}
fn row_divider_color() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07)
}
fn tile_bg() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07)
}
fn tile_hover() -> Color {
    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E)
}

pub fn status_emoji_el(
    s: &State,
    user_id: Option<i64>,
    supergroup_id: Option<i64>,
    size: f32,
) -> Option<El> {
    let ce_id = user_id
        .and_then(|uid| s.profile.user_emoji_status.get(&uid).copied())
        .or_else(|| supergroup_id.and_then(|sgid| s.profile.group_emoji_status.get(&sgid).copied()));
    if let Some(id) = ce_id {
        if let Some(path) = s.media.custom_emoji_paths.get(&id) {
            if let Some(pix) = s.media.emoji_anims.pixels(path) {
                return Some(el().size(size, size).pixels_fit(pix, SurfaceFit::ScaleDown));
            }
            if let Some(pix) = s.media.lottie.pixels(path) {
                return Some(el().size(size, size).pixels_fit(pix, SurfaceFit::ScaleDown));
            }
            if let Some(dec) = s
                .media
                .images
                .get(path, true)
                .or_else(|| s.media.images.get(path, false))
            {
                return Some(
                    el().size(size, size)
                        .pixels_fit(&dec.pixels, SurfaceFit::ScaleDown),
                );
            }
        }
        return None;
    }
    if let Some(uid) = user_id
        && s.profile.user_is_premium.contains(&uid)
    {
        return Some(
            el().size(size, size)
                .center()
                .child(
                    text("★")
                        .font(TextStyle::new(size * 0.92, 700.0))
                        .color(tg_blue()),
                ),
        );
    }
    None
}

fn action_tile<F: Fn(&mut State) + 'static>(
    key: &'static str,
    label: &'static str,
    icon: El,
    t: Theme,
    active: bool,
    on_press: F,
) -> El {
    col()
        .key(key)
        .role("button")
        .label(label)
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h(54.0)
        .gap(4.0)
        .radius(10.0)
        .continuous_corners()
        .fill(if active {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12)
        } else {
            tile_bg()
        })
        .border(1.0, hairline_color())
        .hover(tile_hover())
        .press_scale(0.97)
        .motion(motion::SNAPPY)
        .center()
        .on_press(on_press)
        .child(icon)
        .child(
            text(label.to_string())
                .font(TextStyle::new(11.5, 500.0))
                .color(if active { t.text } else { t.text_secondary })
                .truncate(),
        )
}

fn info_card_row(
    key: &'static str,
    label: &str,
    value: &str,
    icon: El,
    t: Theme,
    accent: bool,
) -> El {
    row()
        .key(key)
        .w_full()
        .min_w(0.0)
        .px(16.0)
        .py(12.0)
        .gap(16.0)
        .radius(10.0)
        .fill(card_bg())
        .border(1.0, hairline_color())
        .center_y()
        .child(el().size(22.0, 22.0).center().child(icon))
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .gap(2.0)
                .child(
                    text(value.to_string())
                        .font(TextStyle::new(14.0, 500.0))
                        .color(if accent { tg_blue() } else { t.text })
                        .w_full()
                        .wrap(),
                )
                .child(
                    text(label.to_string())
                        .font(TextStyle::new(12.0, 400.0))
                        .color(t.text_secondary),
                ),
        )
}

fn bio_card_row(key: &'static str, label: &str, value: &str, icon: El, t: Theme) -> El {
    let mut lines_col = col().w_full().min_w(0.0).gap(2.0);
    for (li, line) in value.split('\n').enumerate() {
        let mut flow = row().w_full().gap(4.0).flex_wrap().center_y();
        let mut buf = String::new();
        let flush = |flow: El, buf: &mut String| {
            if !buf.is_empty() {
                let s = std::mem::take(buf);
                flow.child(text(s).font(TextStyle::new(14.0, 500.0)).color(t.text))
            } else {
                flow
            }
        };
        for (ti, tok) in line.split(' ').enumerate() {
            if tok.is_empty() {
                continue;
            }
            let stripped = tok.trim_end_matches([',', '.', ';', ':', ')', ']']);
            let trail = &tok[stripped.len()..];
            if stripped.starts_with('@')
                && stripped.len() > 2
                && stripped[1..]
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_')
            {
                flow = flush(flow, &mut buf);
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
                        .child(text(uname).font(TextStyle::new(14.0, 500.0)).color(tg_blue())),
                );
                if !trail.is_empty() {
                    flow = flow.child(
                        text(trail.to_string())
                            .font(TextStyle::new(14.0, 500.0))
                            .color(t.text),
                    );
                }
            } else {
                if !buf.is_empty() {
                    buf.push(' ');
                }
                buf.push_str(tok);
            }
        }
        flow = flush(flow, &mut buf);
        lines_col = lines_col.child(flow);
    }
    row()
        .key(key)
        .w_full()
        .min_w(0.0)
        .px(16.0)
        .py(12.0)
        .gap(16.0)
        .radius(10.0)
        .fill(card_bg())
        .border(1.0, hairline_color())
        .center_y()
        .child(el().size(22.0, 22.0).center().child(icon))
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .gap(2.0)
                .child(lines_col)
                .child(
                    text(label.to_string())
                        .font(TextStyle::new(12.0, 400.0))
                        .color(t.text_secondary),
                ),
        )
}

fn menu_divider() -> El {
    el().w_full()
        .h(1.0)
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
}

#[allow(clippy::type_complexity)]
fn menu_item_row(
    key: &'static str,
    icon: &'static str,
    label: String,
    color: Color,
    trailing: Option<&'static str>,
    on_press: Box<dyn Fn(&mut State, &mut rune::Tx)>,
) -> El {
    let mut r = row()
        .key(key)
        .role("button")
        .label(label.clone())
        .w_full()
        .h(36.0)
        .px(12.0)
        .gap(10.0)
        .justify_between()
        .center_y()
        .radius(8.0)
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0B))
        .press_scale(0.99)
        .motion(motion::SNAPPY)
        .on_press(move |s: &mut State, tx: &mut rune::Tx| {
            s.profile.more_menu_open = false;
            on_press(s, tx);
        })
        .child(
            row()
                .gap(10.0)
                .center_y()
                .child(
                    el().size(18.0, 18.0).center().child(
                        text(icon)
                            .font(TextStyle::new(13.0, 500.0))
                            .color(color),
                    ),
                )
                .child(text(label).font(TextStyle::new(13.5, 500.0)).color(color)),
        );
    if let Some(ch) = trailing {
        r = r.child(
            text(ch)
                .font(TextStyle::new(15.0, 500.0))
                .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x45)),
        );
    }
    r
}

pub fn profile_panel(s: &State, t: Theme, chat_id: i64) -> Option<El> {
    let chat = s.sidebar.chats.get(&chat_id)?;
    let group_info = s.profile.group_full_profiles.get(&chat_id);
    let user_full = chat
        .user_id
        .and_then(|uid| s.profile.user_full_profiles.get(&uid));
    let identity = chat
        .user_id
        .and_then(|uid| s.profile.user_identities.get(&uid));
    let group_meta = s.profile.group_meta.get(&chat_id);
    let is_group = chat.user_id.is_none();
    let is_channel_now =
        is_group && (chat.is_channel || group_meta.is_some_and(|m| m.is_channel));

    let status_text = if let Some(uid) = chat.user_id {
        s.profile
            .user_statuses
            .get(&uid)
            .cloned()
            .unwrap_or_else(|| "был(а) недавно".into())
    } else {
        let is_channel = chat.is_channel || group_meta.is_some_and(|m| m.is_channel);
        let is_forum = chat.is_forum || group_meta.is_some_and(|m| m.is_forum);
        let count = group_info.map(|g| g.member_count).unwrap_or(0);
        if is_channel {
            if count > 0 {
                format!("{} подписчиков", format_spaced_int(count))
            } else {
                "Канал".into()
            }
        } else if count > 0 {
            format!("{} участников", format_spaced_int(count))
        } else if is_forum {
            "Форум".into()
        } else {
            "Группа".into()
        }
    };

    let is_online = chat.user_id.is_some_and(|uid| {
        let st = s.profile.user_statuses.get(&uid).map(String::as_str);
        if st == Some("бот") {
            return false;
        }
        matches!(st, Some("онлайн" | "в сети")) || s.chat.chat_actions.contains_key(&chat_id)
    });

    let avatar_size = 112.0;
    let avatar_base = if let Some(path) = &chat.photo_path
        && let Some(decoded) = s.media.images.get(path, true)
    {
        el().size(avatar_size, avatar_size)
            .radius(avatar_size * 0.5)
            .clip_rounded(avatar_size * 0.5)
            .pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown)
    } else {
        let initial = chat
            .title
            .chars()
            .next()
            .unwrap_or('?')
            .to_uppercase()
            .to_string();
        el().size(avatar_size, avatar_size)
            .radius(avatar_size * 0.5)
            .fill(peer_avatar_color(chat.id, chat.accent_color_id))
            .center()
            .child(text(initial).font(type_::TITLE).color(Color::WHITE))
    };
    let avatar_el = with_online_dot(avatar_base, avatar_size, is_online, hero_bg());
    let av_uid = chat.user_id;
    let avatar_stage = el()
        .key("profile-avatar-open")
        .role("button")
        .label("Открыть аватарку")
        .press_scale(0.97)
        .motion(motion::INSTANT)
        .on_press(move |s: &mut State| {
            s.open_avatar_viewer(chat_id, av_uid);
        })
        .child(avatar_with_orbit_gifts(s, t, chat_id, avatar_el, avatar_size));

    let bio = user_full
        .map(|u| u.bio.as_str())
        .filter(|b| !b.is_empty())
        .or_else(|| {
            chat.user_id
                .and_then(|uid| s.profile.user_bios.get(&uid).map(String::as_str))
                .filter(|b| !b.is_empty())
        })
        .or_else(|| group_info.map(|g| g.description.as_str()).filter(|b| !b.is_empty()))
        .unwrap_or("");
    let username = if chat.user_id.is_some() {
        identity.map(|i| i.0.as_str()).unwrap_or("")
    } else {
        group_meta.map(|m| m.username.as_str()).unwrap_or("")
    };
    let phone = identity.map(|i| i.1.as_str()).unwrap_or("");
    let birthdate = user_full.map(|u| u.birthdate.as_str()).unwrap_or("");
    let muted = chat.notif.muted();

    // ── Rating shield + status line ──
    let rating_level = user_full
        .and_then(|u| u.rating.as_ref())
        .map(|r| r.level)
        .filter(|&l| l > 0);
    let mut status_row = row().gap(6.0).center_y();
    if let Some(lvl) = rating_level {
        status_row = status_row.child(
            el().key("profile-rating-badge")
                .role("button")
                .label(format!("Рейтинг уровень {lvl}"))
                .h(18.0)
                .px(6.0)
                .radius(5.0)
                .fill(tg_blue().alpha(0.32))
                .hover(tg_blue().alpha(0.42))
                .press_scale(0.94)
                .motion(motion::SNAPPY)
                .center()
                .on_press(|s: &mut State| {
                    s.profile.rating_modal_open = true;
                    s.profile.rating_show_pending = false;
                })
                .child(
                    text(lvl.to_string())
                        .font(TextStyle::new(10.5, 700.0))
                        .color(Color::srgb_u8(0xD8, 0xEE, 0xFF)),
                ),
        );
    }
    status_row = status_row.child(
        text(status_text)
            .font(TextStyle::new(12.5, 500.0))
            .color(if is_online {
                tg_blue()
            } else {
                t.text_secondary
            }),
    );

    // ── Full-width 5-button action bar ──
    let mut action_bar = row()
        .w_full()
        .gap(8.0)
        .child(action_tile(
            "profile-act-chat",
            "Открыть чат",
            chat_icon(t.text),
            t,
            false,
            |s: &mut State| s.profile.open = false,
        ))
        .child(action_tile(
            "profile-act-search",
            "Поиск",
            search_icon(t.text),
            t,
            false,
            |s: &mut State| {
                s.profile.open = false;
                s.chat.chat_search_open = true;
            },
        ));
    if is_channel_now {
        let can_edit = group_meta.is_some_and(|m| m.can_change_info);
        let is_member = group_meta.map(GroupMeta::is_member).unwrap_or(true);
        if can_edit {
            action_bar = action_bar.child(action_tile(
                "profile-act-edit",
                "Изменить",
                info_icon(t.text),
                t,
                false,
                move |s: &mut State| s.open_channel_edit(chat_id),
            ));
        }
        action_bar = action_bar.child(action_tile(
            "profile-act-mute",
            if muted { "Вкл. звук" } else { "Убрать звук" },
            bell_icon(if muted { t.text_secondary } else { t.text }),
            t,
            false,
            move |s: &mut State| s.toggle_chat_notif_mute(chat_id),
        ));
        action_bar = action_bar.child(action_tile(
            "profile-act-member",
            if is_member { "Покинуть" } else { "Вступить" },
            info_icon(if !is_member { tg_blue() } else { t.text }),
            t,
            !is_member,
            move |s: &mut State| s.toggle_chat_membership(chat_id),
        ));
    } else if is_group {
        let is_member = group_meta.map(GroupMeta::is_member).unwrap_or(true);
        if let Some(linked) = group_info.and_then(|g| g.linked_chat_id) {
            action_bar = action_bar.child(action_tile(
                "profile-act-discussion",
                "Обсуждение",
                chat_icon(t.text),
                t,
                false,
                move |s: &mut State| s.open_discussion_chat(linked),
            ));
        }
        if let Some(link) = group_info
            .map(|g| g.invite_link.clone())
            .filter(|l| !l.is_empty())
        {
            action_bar = action_bar.child(
                col()
                    .key("profile-act-invite")
                    .role("button")
                    .label("Ссылка")
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0)
                    .h(58.0)
                    .gap(5.0)
                    .radius(10.0)
                    .continuous_corners()
                    .fill(tile_bg())
                    .border(1.0, hairline_color())
                    .hover(tile_hover())
                    .press_scale(0.97)
                    .motion(motion::SNAPPY)
                    .center()
                    .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                        s.profile.chat_status = "Ссылка скопирована".into();
                        tx.copy(link.clone());
                    })
                    .child(at_icon(t.text))
                    .child(
                        text("Ссылка")
                            .font(TextStyle::new(11.5, 500.0))
                            .color(t.text_secondary)
                            .truncate(),
                    ),
            );
        }
        action_bar = action_bar
            .child(action_tile(
                "profile-act-mute",
                if muted { "Вкл. звук" } else { "Убрать звук" },
                bell_icon(if muted { t.text_secondary } else { t.text }),
                t,
                false,
                move |s: &mut State| s.toggle_chat_notif_mute(chat_id),
            ))
            .child(action_tile(
                "profile-act-member",
                if is_member { "Покинуть" } else { "Вступить" },
                info_icon(if !is_member { tg_blue() } else { t.text }),
                t,
                !is_member,
                move |s: &mut State| s.toggle_chat_membership(chat_id),
            ));
    } else {
        if let Some((btn_label, btn_url)) = user_full
            .and_then(|u| u.bot_menu_button.as_ref())
            .cloned()
            && let Some(bot_uid) = chat.user_id
        {
            let lbl_static = if btn_label.chars().count() > 14 {
                format!("{}…", btn_label.chars().take(12).collect::<String>())
            } else {
                btn_label.clone()
            };
            action_bar = action_bar.child(
                col()
                    .key("profile-act-webapp")
                    .role("button")
                    .label(format!("Открыть {btn_label}"))
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0)
                    .h(58.0)
                    .gap(5.0)
                    .radius(10.0)
                    .continuous_corners()
                    .fill(tg_blue().alpha(0.24))
                    .border(1.0, tg_blue().alpha(0.45))
                    .hover(tg_blue().alpha(0.34))
                    .press_scale(0.97)
                    .motion(motion::SNAPPY)
                    .center()
                    .on_press(move |s: &mut State| {
                        if let Some(td) = &s.td {
                            td.open_web_app(chat_id, bot_uid, &btn_url);
                        }
                    })
                    .child(text("⌘").font(TextStyle::new(16.0, 600.0)).color(Color::WHITE))
                    .child(
                        text(lbl_static)
                            .font(TextStyle::new(11.5, 500.0))
                            .color(Color::WHITE)
                            .truncate(),
                    ),
            );
        }
        action_bar = action_bar
            .child(action_tile(
                "profile-act-gifts",
                "Подарки",
                gift_icon(t.text),
                t,
                false,
                |s: &mut State| s.set_profile_tab(ProfileTab::Gifts),
            ))
            .child(action_tile(
                "profile-act-mute",
                if muted { "Вкл. звук" } else { "Убрать звук" },
                bell_icon(if muted { t.text_secondary } else { t.text }),
                t,
                false,
                move |s: &mut State| s.toggle_chat_notif_mute(chat_id),
            ))
            .child(action_tile(
                "profile-act-more",
                "Ещё",
                text("⋯").font(TextStyle::new(16.0, 700.0)).color(t.text),
                t,
                s.profile.more_menu_open,
                |s: &mut State| s.profile.more_menu_open = !s.profile.more_menu_open,
            ));
    }

    // ── Centered pills below action bar (Music & GRAM Balance) ──
    let mut hero_pills = row().gap(8.0).flex_wrap().center();
    let mut has_hero_pills = false;
    if let Some(audio) = user_full.and_then(|u| u.first_audio.as_ref()) {
        has_hero_pills = true;
        let label = match (audio.title.is_empty(), audio.performer.is_empty()) {
            (false, false) => format!("{} - {}", audio.title, audio.performer),
            (false, true) => audio.title.clone(),
            (true, false) => audio.performer.clone(),
            (true, true) => audio.file_name.clone(),
        };
        let uid_opt = chat.user_id;
        hero_pills = hero_pills.child(
            row()
                .key("profile-audio-pill")
                .role("button")
                .label(format!("Плейлист: {label}"))
                .h(26.0)
                .px(11.0)
                .gap(5.0)
                .radius(13.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x09))
                .border(1.0, hairline_color())
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
                .press_scale(0.96)
                .motion(motion::SNAPPY)
                .center_y()
                .on_press(move |s: &mut State| {
                    s.profile.playlist_open = true;
                    if let Some(u) = uid_opt
                        && let Some(td) = &s.td
                    {
                        td.get_user_profile_audios(u, 0, 50);
                    }
                })
                .child(text("♪").font(TextStyle::new(12.0, 600.0)).color(t.text))
                .child(
                    text(label)
                        .font(TextStyle::new(11.5, 600.0))
                        .color(t.text)
                        .truncate(),
                )
                .child(text("›").font(TextStyle::new(13.0, 500.0)).color(t.text_secondary)),
        );
    }
    if let Some(gram_amt) = user_full.and_then(|u| u.ton_wallet_gram_amount) {
        has_hero_pills = true;
        let formatted_gram = format_gram_amount(gram_amt);
        hero_pills = hero_pills.child(
            row()
                .key("profile-gram-pill")
                .role("button")
                .label(format!("Баланс: {formatted_gram} GRAM"))
                .h(26.0)
                .px(11.0)
                .gap(4.0)
                .radius(13.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x09))
                .border(1.0, hairline_color())
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
                .press_scale(0.96)
                .motion(motion::SNAPPY)
                .center_y()
                .on_press(|s: &mut State| s.profile.gram_card_open = true)
                .child(
                    text("Баланс:")
                        .font(TextStyle::new(11.5, 400.0))
                        .color(t.text_secondary),
                )
                .child(text("◆").font(TextStyle::new(10.0, 700.0)).color(tg_blue()))
                .child(
                    text(formatted_gram)
                        .font(TextStyle::new(11.5, 700.0))
                        .color(t.text),
                ),
        );
    }

    // ── Full-width flat Hero ──
    let mut hero = col()
        .key("profile-hero")
        .w_full()
        .px(24.0)
        .pt(12.0)
        .pb(if has_hero_pills { 14.0 } else { 18.0 })
        .gap(12.0)
        .items_center()
        .fill(hero_bg())
        .child(
            row().w_full().justify_start().child(
                el().key("profile-close")
                    .role("button")
                    .label("Назад к чату")
                    .size(34.0, 34.0)
                    .radius(17.0)
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                    .press_scale(0.92)
                    .motion(motion::SNAPPY)
                    .center()
                    .on_press(|s: &mut State| s.profile.open = false)
                    .child(back_icon(t.text)),
            ),
        )
        .child(avatar_stage)
        .child(
            col()
                .w_full()
                .gap(3.0)
                .items_center()
                .child(
                    row()
                        .gap(6.0)
                        .center()
                        .child(
                            text(chat.title.clone())
                                .font(TextStyle::new(20.0, 700.0))
                                .color(t.text)
                                .truncate(),
                        )
                        .child(
                            status_emoji_el(s, chat.user_id, chat.supergroup_id, 20.0)
                                .unwrap_or_else(|| el().size(0.0, 0.0)),
                        ),
                )
                .child(status_row),
        )
        .child(action_bar);
    if has_hero_pills {
        hero = hero.child(hero_pills);
    }

    // ── Full-width Content ──
    let mut content = col()
        .w_full()
        .gap(8.0)
        .px(24.0)
        .pt(14.0)
        .pb(32.0);

    // Build floating «Ещё» overlay (rendered above scroll content with zero layout shift)
    let more_menu_overlay: Option<El> = if s.profile.more_menu_open
        && let Some(uid) = chat.user_id
    {
        let ad_days = s.profile.auto_delete_days.get(&chat_id).copied().unwrap_or(0);
        let ad_label = if ad_days == 0 {
            "Автоудаление".to_string()
        } else {
            format!("Автоудаление ({ad_days} дн.)")
        };
        let is_blocked = s.profile.blocked_users.contains(&uid);
        let is_protected = s.profile.protected_chats.contains(&chat_id);
        let wallet_addr = user_full
            .and_then(|u| u.ton_wallet_address.clone())
            .unwrap_or_default();
        let share_uname = username.to_string();
        let popup = col()
            .key("profile-more-menu")
            .w(252.0)
            .padding(6.0)
            .gap(1.0)
            .radius(12.0)
            .continuous_corners()
            .fill(menu_bg())
            .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
            .shadow(14.0, 32.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x58))
            .on_press(|_: &mut State| {})
            .child(menu_item_row(
                "pm-autodelete",
                "◷",
                ad_label,
                t.text,
                Some("›"),
                Box::new(move |s: &mut State, _tx: &mut rune::Tx| {
                    s.cycle_chat_auto_delete(chat_id)
                }),
            ))
            .child(menu_divider())
            .child(menu_item_row(
                "pm-share",
                "↗",
                "Поделиться контактом".into(),
                t.text,
                None,
                Box::new(move |s: &mut State, tx: &mut rune::Tx| {
                    let link = if share_uname.is_empty() {
                        format!("tg://user?id={uid}")
                    } else {
                        format!("https://t.me/{share_uname}")
                    };
                    tx.copy(link);
                    s.toast("Ссылка на контакт скопирована".into());
                }),
            ))
            .child(menu_item_row(
                "pm-block",
                "⊘",
                if is_blocked {
                    "Разблокировать"
                } else {
                    "Заблокировать"
                }
                .into(),
                t.text,
                None,
                Box::new(move |s: &mut State, _tx: &mut rune::Tx| s.toggle_block_user(uid)),
            ))
            .child(menu_item_row(
                "pm-edit-contact",
                "✎",
                "Изменить контакт".into(),
                t.text,
                None,
                Box::new(move |s: &mut State, _tx: &mut rune::Tx| s.open_contacts()),
            ))
            .child(menu_item_row(
                "pm-del-contact",
                "⊗",
                "Удалить контакт".into(),
                Color::srgb_u8(0xF0, 0x5E, 0x56),
                None,
                Box::new(move |s: &mut State, _tx: &mut rune::Tx| s.remove_user_contact(uid)),
            ))
            .child(menu_item_row(
                "pm-gift",
                "★",
                "Отправить подарок".into(),
                t.text,
                None,
                Box::new(move |s: &mut State, _tx: &mut rune::Tx| s.open_gift_shop(uid)),
            ))
            .child(menu_item_row(
                "pm-money",
                "◆",
                "Деньги".into(),
                t.text,
                None,
                Box::new(move |s: &mut State, _tx: &mut rune::Tx| {
                    s.open_wallet_send_to(wallet_addr.clone());
                }),
            ))
            .child(menu_item_row(
                "pm-secret",
                "⚿",
                "Начать секретный чат".into(),
                t.text,
                None,
                Box::new(move |s: &mut State, _tx: &mut rune::Tx| s.start_secret_chat(uid)),
            ))
            .child(menu_item_row(
                "pm-protect",
                "⛨",
                if is_protected {
                    "Разрешить копирование"
                } else {
                    "Запретить копирование"
                }
                .into(),
                t.text,
                None,
                Box::new(move |s: &mut State, _tx: &mut rune::Tx| {
                    s.toggle_protected_content(chat_id);
                }),
            ));
        Some(
            el().key("profile-more-backdrop")
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .on_press(|s: &mut State| s.profile.more_menu_open = false)
                .child(
                    col()
                        .w_full()
                        .h_full()
                        .pt(if has_hero_pills { 318.0 } else { 286.0 })
                        .pr(24.0)
                        .items_end()
                        .child(popup),
                ),
        )
    } else {
        None
    };

    if !s.profile.chat_status.is_empty() {
        let is_err = s.profile.chat_status.contains("не существует")
            || s.profile.chat_status.starts_with("Ошибка");
        content = content.child(
            row()
                .key("profile-status-banner")
                .w_full()
                .px(14.0)
                .py(10.0)
                .radius(10.0)
                .fill(if is_err {
                    Color::srgba_u8(0xE5, 0x48, 0x4D, 0x1E)
                } else {
                    tg_blue().alpha(0.16)
                })
                .border(
                    1.0,
                    if is_err {
                        Color::srgba_u8(0xE5, 0x48, 0x4D, 0x40)
                    } else {
                        tg_blue().alpha(0.35)
                    },
                )
                .center_y()
                .justify_between()
                .child(
                    text(s.profile.chat_status.clone())
                        .font(TextStyle::new(12.5, 500.0))
                        .color(if is_err {
                            Color::srgb_u8(0xFF, 0x8F, 0x8F)
                        } else {
                            Color::srgb_u8(0xD8, 0xEE, 0xFF)
                        }),
                )
                .child(
                    el().key("profile-status-close")
                        .role("button")
                        .label("Скрыть уведомление")
                        .size(22.0, 22.0)
                        .radius(11.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .center()
                        .on_press(|s: &mut State| s.profile.chat_status.clear())
                        .child(text("✕").font(TextStyle::new(11.0, 600.0)).color(t.text_secondary)),
                ),
        );
    }

    if !bio.is_empty() {
        content = content.child(bio_card_row(
            "profile-info-bio",
            if is_group { "Описание" } else { "О себе" },
            bio,
            info_icon(t.text_secondary),
            t,
        ));
    }
    if let Some(note) = s
        .profile
        .user_full_profiles
        .get(&chat_id)
        .map(|p| p.note.as_str())
        .filter(|n| !n.is_empty())
    {
        content = content.child(bio_card_row(
            "profile-info-note",
            "Заметка",
            note,
            info_icon(tg_blue()),
            t,
        ));
    }
    if !phone.is_empty() {
        content = content.child(info_card_row(
            "profile-info-phone",
            "Телефон",
            &format_phone(phone),
            phone_icon(t.text_secondary),
            t,
            false,
        ));
    }
    let collectibles: Option<&Vec<String>> = if let Some(uid) = chat.user_id {
        s.profile.user_collectibles.get(&uid)
    } else if let Some(sgid) = chat.supergroup_id {
        s.profile.group_collectibles.get(&sgid)
    } else {
        None
    };
    let has_collectibles = collectibles.is_some_and(|names| !names.is_empty());
    if !username.is_empty() || has_collectibles {
        let mut inner = col().grow(1.0).shrink().min_w(0.0).gap(2.0);
        if !username.is_empty() {
            let uname_copy = username.to_string();
            inner = inner.child(
                row()
                    .key("profile-username-copy")
                    .role("button")
                    .label(format!("@{username}"))
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x05))
                    .radius(4.0)
                    .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                        s.profile.chat_status = "Имя пользователя скопировано".into();
                        tx.copy(format!("@{uname_copy}"));
                    })
                    .child(
                        text(username.to_string())
                            .font(TextStyle::new(14.0, 500.0))
                            .color(t.text),
                    ),
            );
        }
        if let Some(names) = collectibles
            && !names.is_empty()
        {
            let mut also_row = row().w_full().gap(4.0).flex_wrap().center_y().child(
                text("а также")
                    .font(TextStyle::new(12.0, 400.0))
                    .color(t.text_secondary),
            );
            for (idx, n) in names.iter().enumerate() {
                let copy_u = format!("@{n}");
                let label_u = if idx + 1 < names.len() {
                    format!("@{n},")
                } else {
                    format!("@{n}")
                };
                also_row = also_row.child(
                    el().key(format!("nft-uname-{n}"))
                        .role("button")
                        .label(format!("NFT юзернейм @{n}"))
                        .hover(tg_blue().alpha(0.14))
                        .radius(4.0)
                        .on_press(move |s: &mut State, _tx: &mut rune::Tx| {
                            s.open_collectible_info(chat_id, copy_u.clone(), true);
                        })
                        .child(
                            text(label_u)
                                .font(TextStyle::new(12.0, 500.0))
                                .color(tg_blue()),
                        ),
                );
            }
            inner = inner.child(also_row);
        }
        inner = inner.child(
            text("Имя пользователя")
                .font(TextStyle::new(12.0, 400.0))
                .color(t.text_secondary),
        );
        let uname_btn = username.to_string();
        content = content.child(
            row()
                .key("profile-info-username")
                .w_full()
                .min_w(0.0)
                .px(16.0)
                .py(12.0)
                .gap(16.0)
                .radius(10.0)
                .fill(card_bg())
                .border(1.0, hairline_color())
                .center_y()
                .child(el().size(22.0, 22.0).center().child(at_icon(t.text_secondary)))
                .child(inner)
                .child(
                    el().key("profile-username-copy-btn")
                        .role("button")
                        .label("Копировать юзернейм")
                        .size(28.0, 28.0)
                        .radius(8.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
                        .center()
                        .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                            if !uname_btn.is_empty() {
                                s.profile.chat_status = "Имя пользователя скопировано".into();
                                tx.copy(format!("@{uname_btn}"));
                            }
                        })
                        .child(text("⧉").font(TextStyle::new(14.0, 500.0)).color(tg_blue())),
                ),
        );
    }
    if is_channel_now {
        let member_count = group_info.map(|g| g.member_count).unwrap_or(0);
        let admin_count = group_info.map(|g| g.admin_count).unwrap_or(0);
        let star_bal = s
            .profile
            .star_revenue
            .get(&chat_id)
            .map(|r| r.status.available_stars.max(r.status.total_stars))
            .unwrap_or(0);
        let nav = |key: String, label: &'static str, right: String, icon: El, on_press: Box<dyn Fn(&mut State)>| {
            row()
                .key(key)
                .role("button")
                .label(label)
                .w_full()
                .px(14.0)
                .py(11.0)
                .gap(12.0)
                .radius(10.0)
                .fill(card_bg())
                .border(1.0, hairline_color())
                .hover(card_hover())
                .press_scale(0.99)
                .motion(motion::SNAPPY)
                .center_y()
                .on_press(move |s: &mut State| on_press(s))
                .child(el().size(22.0, 22.0).center().child(icon))
                .child(
                    text(label)
                        .font(TextStyle::new(14.0, 500.0))
                        .color(t.text)
                        .grow(1.0),
                )
                .child(
                    text(right)
                        .font(TextStyle::new(13.0, 400.0))
                        .color(t.text_secondary),
                )
                .child(text("›").font(TextStyle::new(17.0, 400.0)).color(t.text_secondary))
        };
        content = content.child(nav(
            format!("ch-row-subs-{chat_id}"),
            "Подписчики",
            format_spaced_int(member_count),
            info_icon(t.text_secondary),
            Box::new(move |s: &mut State| s.open_group_members_list()),
        ));
        content = content.child(nav(
            format!("ch-row-admins-{chat_id}"),
            "Администраторы",
            format_spaced_int(admin_count),
            info_icon(t.text_secondary),
            Box::new(move |s: &mut State| s.open_group_members_list()),
        ));
        content = content.child(nav(
            format!("ch-row-balance-{chat_id}"),
            "Баланс",
            if star_bal > 0 {
                format!("★ {}", format_spaced_int(star_bal as i32))
            } else {
                "★ —".into()
            },
            info_icon(t.text_secondary),
            Box::new(move |s: &mut State| s.open_monetization(chat_id)),
        ));
        if group_meta.is_some_and(|m| m.can_change_info) {
            content = content.child(nav(
                format!("ch-row-settings-{chat_id}"),
                "Настройки канала",
                String::new(),
                info_icon(t.text_secondary),
                Box::new(move |s: &mut State| s.open_channel_edit(chat_id)),
            ));
        }
    }
    if !birthdate.is_empty() {
        content = content.child(info_card_row(
            "profile-info-birthdate",
            "День рождения",
            &format_birthdate_ru(birthdate),
            cake_icon(t.text_secondary),
            t,
            false,
        ));
    }

    if let Some(pcid) = user_full.and_then(|u| u.personal_chat_id)
        && let Some(ch) = s.sidebar.chats.get(&pcid)
    {
        let sub_count = s
            .profile
            .group_full_profiles
            .get(&pcid)
            .map(|g| g.member_count)
            .unwrap_or(0);
        let ch_avatar = if let Some(path) = &ch.photo_path
            && let Some(decoded) = s
                .media
                .images
                .get(path, true)
                .or_else(|| s.media.images.get(path, false))
        {
            el().size(42.0, 42.0)
                .radius(21.0)
                .clip_rounded(21.0)
                .pixels_fit(&decoded.pixels, SurfaceFit::ScaleDown)
        } else {
            let init = ch
                .title
                .chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .to_string();
            el().size(42.0, 42.0)
                .radius(21.0)
                .fill(peer_avatar_color(ch.id, ch.accent_color_id))
                .center()
                .child(text(init).font(TextStyle::new(15.0, 600.0)).color(Color::WHITE))
        };
        let subtitle = if sub_count > 0 {
            format!("Канал · {} подписчиков", format_spaced_int(sub_count))
        } else if !ch.last_message.is_empty() {
            ch.last_message.clone()
        } else {
            "Личный канал".into()
        };
        content = content.child(
            row()
                .key(format!("profile-pchan-{pcid}"))
                .role("button")
                .label(ch.title.clone())
                .w_full()
                .px(14.0)
                .py(10.0)
                .gap(12.0)
                .radius(10.0)
                .fill(card_bg())
                .border(1.0, hairline_color())
                .hover(card_hover())
                .press_scale(0.99)
                .motion(motion::SNAPPY)
                .center_y()
                .on_press(move |s: &mut State| {
                    s.profile.open = false;
                    s.select_chat(pcid);
                })
                .child(ch_avatar)
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .min_w(0.0)
                        .gap(2.0)
                        .child(
                            text(ch.title.clone())
                                .font(TextStyle::new(14.0, 600.0))
                                .color(t.text)
                                .truncate(),
                        )
                        .child(
                            text(subtitle)
                                .font(TextStyle::new(12.0, 400.0))
                                .color(t.text_secondary)
                                .truncate(),
                        ),
                )
                .child(text("›").font(TextStyle::new(18.0, 400.0)).color(t.text_secondary)),
        );
    }

    if let Some(uid) = chat.user_id {
        let common = s.chat.groups_in_common.get(&uid);
        let mut cg_card = col()
            .key(format!("common-groups-{uid}"))
            .w_full()
            .px(16.0)
            .py(10.0)
            .gap(6.0)
            .radius(10.0)
            .fill(card_bg())
            .border(1.0, hairline_color())
            .child(
                row()
                    .w_full()
                    .center_y()
                    .justify_between()
                    .child(
                        text("Общие группы")
                            .font(TextStyle::new(12.5, 600.0))
                            .color(tg_blue()),
                    )
                    .child(
                        el().key(format!("common-load-{uid}"))
                            .role("button")
                            .label("Обновить общие группы")
                            .px(9.0)
                            .h(24.0)
                            .radius(6.0)
                            .fill(tg_blue().alpha(0.16))
                            .hover(tg_blue().alpha(0.24))
                            .center()
                            .on_press(move |s: &mut State| {
                                if let Some(td) = &s.td {
                                    td.get_groups_in_common(uid, 20);
                                }
                            })
                            .child(
                                text("Обновить")
                                    .font(TextStyle::new(11.0, 600.0))
                                    .color(tg_blue()),
                            ),
                    ),
            );
        if let Some(ids) = common {
            if ids.is_empty() {
                cg_card = cg_card.child(
                    text("Общих групп нет")
                        .font(TextStyle::new(12.0, 400.0))
                        .color(t.text_secondary),
                );
            } else {
                for gcid in ids.iter().take(6) {
                    let gcid_val = *gcid;
                    let gtitle = s
                        .sidebar
                        .chats
                        .get(gcid)
                        .map(|c| c.title.clone())
                        .unwrap_or_else(|| format!("Чат {gcid_val}"));
                    cg_card = cg_card.child(
                        row()
                            .key(format!("cg-row-{gcid_val}"))
                            .role("button")
                            .label(gtitle.clone())
                            .w_full()
                            .px(8.0)
                            .py(6.0)
                            .radius(7.0)
                            .hover(card_hover())
                            .on_press(move |s: &mut State| s.select_chat(gcid_val))
                            .child(
                                text(gtitle)
                                    .font(TextStyle::new(13.0, 500.0))
                                    .color(t.text)
                                    .truncate(),
                            ),
                    );
                }
            }
        }
        content = content.child(cg_card);
    }

    // ── Centered Pill Tabs Bar ──
    let tabs: &[ProfileTab] = if is_channel_now {
        &[
            ProfileTab::Media,
            ProfileTab::Links,
            ProfileTab::Music,
            ProfileTab::Polls,
            ProfileTab::Voice,
        ]
    } else {
        &[
            ProfileTab::Gifts,
            ProfileTab::Media,
            ProfileTab::Files,
            ProfileTab::Voice,
            ProfileTab::Links,
        ]
    };
    let mut tab_bar = row()
        .key("profile-tabs")
        .gap(2.0)
        .padding(4.0)
        .radius(20.0)
        .fill(card_bg())
        .border(1.0, hairline_color())
        .center();
    for &tab in tabs {
        let active = s.profile.profile_tab == tab;
        tab_bar = tab_bar.child(
            el().key(format!("ptab-{}", tab.key()))
                .role("button")
                .label(tab.label())
                .h(30.0)
                .px(16.0)
                .radius(15.0)
                .fill(if active {
                    tg_blue().alpha(0.30)
                } else {
                    Color::TRANSPARENT
                })
                .hover(if active {
                    tg_blue().alpha(0.36)
                } else {
                    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08)
                })
                .press_scale(0.96)
                .motion(motion::SNAPPY)
                .center()
                .on_press(move |s: &mut State| s.set_profile_tab(tab))
                .child(
                    text(tab.label())
                        .font(TextStyle::new(13.0, if active { 600.0 } else { 500.0 }))
                        .color(if active {
                            Color::srgb_u8(0xD8, 0xEE, 0xFF)
                        } else {
                            t.text_secondary
                        }),
                ),
        );
    }
    content = content.child(
        row()
            .key("profile-tabs-row")
            .w_full()
            .pt(6.0)
            .pb(4.0)
            .center()
            .child(tab_bar),
    );

    let tab_content = match s.profile.profile_tab {
        ProfileTab::Gifts => gifts_grid(s, t, chat_id),
        ProfileTab::Media => media_grid(s, t, chat_id),
        ProfileTab::Files => files_list(s, t, chat_id),
        ProfileTab::Voice => voice_list(s, t, chat_id),
        ProfileTab::Links => links_list(s, t, chat_id),
        ProfileTab::Music => music_list(s, t, chat_id),
        ProfileTab::Polls => polls_list(s, t, chat_id),
    };
    content = content.child(
        col()
            .key(format!("profile-tab-content-{}", s.profile.profile_tab.key()))
            .w_full()
            .min_w(0.0)
            .child(tab_content),
    );

    if is_group
        && let Some(gi) = group_info
    {
        if gi.slow_mode_delay > 0 {
            content = content.child(info_card_row(
                "profile-info-slowmode",
                "Медленный режим",
                &format!("Не чаще чем раз в {} сек", gi.slow_mode_delay),
                info_icon(t.text_secondary),
                t,
                false,
            ));
        }
        if gi.admin_count > 0 {
            content = content.child(info_card_row(
                "profile-info-admins",
                "Администраторы",
                &gi.admin_count.to_string(),
                info_icon(t.text_secondary),
                t,
                false,
            ));
        }
    }

    for el_sec in chat_extra_sections(
        s,
        t,
        chat_id,
        chat.notif.show_preview,
        !chat.notif.disable_mention_notifications,
        !chat.notif.disable_pinned_message_notifications,
        chat.notif.muted(),
        is_group,
    ) {
        content = content.child(el_sec);
    }

    let mut root = col()
        .key(format!("profile-panel-{chat_id}"))
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h_full()
        .min_h(0.0)
        .fill(page_bg())
        .transition(Transition::opacity())
        .motion(motion::SNAPPY)
        .child(
            col()
                .key("profile-scroll")
                .w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(
                    col()
                        .w_full()
                        .child(hero)
                        .child(el().w_full().h(1.0).fill(row_divider_color()))
                        .child(content),
                ),
        );
    if let Some(overlay) = more_menu_overlay {
        root = root.child(overlay);
    }
    Some(root)
}

mod cards;
mod gifts;
mod group;
mod icons;
mod tabs;

use self::cards::{
    avatar_with_orbit_gifts, format_birthdate_ru, format_gram_amount, format_phone,
    format_spaced_int,
};
use self::gifts::gifts_grid;
use self::group::chat_extra_sections;
use self::icons::{
    at_icon, back_icon, bell_icon, cake_icon, chat_icon, gift_icon, info_icon, phone_icon,
    search_icon,
};
use self::tabs::{files_list, links_list, media_grid, music_list, polls_list, voice_list};
