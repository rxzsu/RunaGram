use crate::format;
use crate::sidebar::with_online_dot;
use crate::state::{State, tg_blue};
use crate::tdlib::{ChatMessage, GiftItem, GroupMeta, ProfileTab};
use rune::tok::{Theme, motion, type_};
use rune::{
    Color, El, GrowthSpec, LineCap, ScrollSpec, Shape, SurfaceFit, TextStyle, Transition, col, el,
    open_path, row, text, text_input,
};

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
                return Some(el().size(size, size).pixels_fit(pix, SurfaceFit::Fit));
            }
            if let Some(pix) = s.media.lottie.pixels(path) {
                return Some(el().size(size, size).pixels_fit(pix, SurfaceFit::Fit));
            }
            if let Some(dec) = s
                .media
                .images
                .get(path, true)
                .or_else(|| s.media.images.get(path, false))
            {
                return Some(
                    el().size(size, size)
                        .pixels_fit(&dec.pixels, SurfaceFit::Fit),
                );
            }
        }
        // User has a custom/NFT emoji status; do not fall back to the generic Premium star.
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

pub fn profile_panel(s: &State, t: Theme, chat_id: i64) -> Option<El> {
    let chat = s.sidebar.chats.get(&chat_id)?;
    let avatar_size = 112.0;
    let avatar_el = if let Some(path) = &chat.photo_path
        && let Some(decoded) = s.media.images.get(path, true)
    {
        el().size(avatar_size, avatar_size)
            .radius(avatar_size * 0.5)
            .clip_rounded(avatar_size * 0.5)
            .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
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
            .fill(tg_blue())
            .center()
            .child(text(initial).font(type_::TITLE).color(Color::WHITE))
    };

    let group_info = s.profile.group_full_profiles.get(&chat_id);
    let user_full = chat
        .user_id
        .and_then(|uid| s.profile.user_full_profiles.get(&uid));
    let identity = chat
        .user_id
        .and_then(|uid| s.profile.user_identities.get(&uid));

    let status_text = if let Some(uid) = chat.user_id {
        s.profile.user_statuses
            .get(&uid)
            .cloned()
            .unwrap_or_else(|| "был(а) недавно".into())
    } else {
        let gm = s.profile.group_meta.get(&chat_id);
        let is_channel = chat.is_channel || gm.is_some_and(|m| m.is_channel);
        let is_forum = chat.is_forum || gm.is_some_and(|m| m.is_forum);
        let count = group_info.map(|g| g.member_count).unwrap_or(0);
        if is_channel {
            if count > 0 {
                format!("Канал · {count} подписчиков")
            } else {
                "Канал".into()
            }
        } else if is_forum {
            if count > 0 {
                format!("Форум · {count} участников")
            } else {
                "Форум".into()
            }
        } else if count > 0 {
            format!("Группа · {count} участников")
        } else {
            "Группа".into()
        }
    };
    let is_online = status_text == "онлайн"
        || status_text == "в сети"
        || s.chat.chat_actions.contains_key(&chat_id);
    let hero_bg = Color::srgb_u8(0x1C, 0x1E, 0x24);
    let page_bg = Color::srgb_u8(0x13, 0x15, 0x1B);
    let card_bg = Color::srgb_u8(0x1C, 0x1E, 0x24);
    let status_bg_grad = chat
        .user_id
        .and_then(|uid| s.profile.user_emoji_status_bg.get(&uid).copied());

    let avatar_el = with_online_dot(avatar_el, avatar_size, is_online, hero_bg);
    let avatar_stage = avatar_with_orbit_gifts(s, t, chat_id, avatar_el, avatar_size);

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
    let group_meta = s.profile.group_meta.get(&chat_id);
    let username = if chat.user_id.is_some() {
        identity.map(|i| i.0.as_str()).unwrap_or("")
    } else {
        group_meta.map(|m| m.username.as_str()).unwrap_or("")
    };
    let phone = identity.map(|i| i.1.as_str()).unwrap_or("");
    let birthdate = user_full.map(|u| u.birthdate.as_str()).unwrap_or("");

    let muted = chat.notif.muted();
    let is_group = chat.user_id.is_none();
    let mut header_actions = row()
        .w_full()
        .max_w(820.0)
        .gap(8.0)
        .child(action_btn(
            "profile-act-chat",
            "Открыть чат",
            chat_icon(t.text),
            t,
            false,
            |s: &mut State| s.profile.open = false,
        ))
        .child(action_btn(
            "profile-act-search",
            "Поиск",
            search_icon(t.text),
            t,
            false,
            |s: &mut State| {
                s.profile.open = false;
                s.chat.chat_search_open = true;
            },
        ))
        .child(action_btn(
            "profile-act-mute",
            if muted { "Вкл. звук" } else { "Убрать звук" },
            bell_icon(if !muted { t.text } else { t.text_secondary }),
            t,
            false,
            move |s: &mut State| s.toggle_chat_notif_mute(chat_id),
        ));
    if is_group {
        let is_member = group_meta.map(GroupMeta::is_member).unwrap_or(true);
        if let Some(linked) = group_info.and_then(|g| g.linked_chat_id) {
            header_actions = header_actions.child(action_btn(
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
            header_actions = header_actions.child(action_btn_tx(
                "profile-act-invite",
                "Ссылка",
                at_icon(t.text),
                t,
                false,
                move |s: &mut State, tx: &mut rune::Tx| {
                    s.profile.chat_status = "Ссылка скопирована".into();
                    tx.copy(link.clone());
                },
            ));
        }
        header_actions = header_actions.child(action_btn(
            "profile-act-member",
            if is_member { "Покинуть" } else { "Вступить" },
            info_icon(if !is_member { tg_blue() } else { t.text }),
            t,
            false,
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
            header_actions = header_actions.child(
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
                    .press_scale(0.96)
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
                            .font(type_::LABEL)
                            .color(Color::WHITE)
                            .truncate(),
                    ),
            );
        }
        if !username.is_empty() {
            let uname_copy = username.to_string();
            header_actions = header_actions.child(action_btn_tx(
                "profile-act-copy-uname",
                "@username",
                at_icon(t.text),
                t,
                false,
                move |s: &mut State, tx: &mut rune::Tx| {
                    s.profile.chat_status = "Имя пользователя скопировано".into();
                    tx.copy(format!("@{uname_copy}"));
                },
            ));
        }
        header_actions = header_actions.child(action_btn(
            "profile-act-gifts",
            "Подарки",
            gift_icon(t.text),
            t,
            false,
            |s: &mut State| s.set_profile_tab(ProfileTab::Gifts),
        ));
    }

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
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
                .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1E))
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x26))
                .press_scale(0.94)
                .motion(motion::SNAPPY)
                .center()
                .on_press(|s: &mut State| {
                    s.profile.rating_modal_open = true;
                    s.profile.rating_show_pending = false;
                })
                .child(
                    text(lvl.to_string())
                        .font(TextStyle::new(10.0, 700.0))
                        .color(t.text),
                ),
        );
    }
    status_row = status_row.child(text(status_text).font(type_::LABEL).color(if is_online {
        tg_blue()
    } else {
        t.text_secondary
    }));

    let mut hero_pills = row().gap(8.0).flex_wrap().center();
    let mut has_hero_pills = false;
    if let Some(audio) = user_full.and_then(|u| u.first_audio.as_ref()) {
        has_hero_pills = true;
        let label = match (audio.title.is_empty(), audio.performer.is_empty()) {
            (false, false) => format!("{} — {}", audio.title, audio.performer),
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
                .px(10.0)
                .gap(5.0)
                .radius(13.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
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
                .px(10.0)
                .gap(4.0)
                .radius(13.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
                .press_scale(0.96)
                .motion(motion::SNAPPY)
                .center_y()
                .on_press(|s: &mut State| {
                    s.profile.gram_card_open = true;
                })
                .child(
                    text("Баланс:")
                        .font(TextStyle::new(11.5, 400.0))
                        .color(t.text_secondary),
                )
                .child(
                    text("◆")
                        .font(TextStyle::new(10.0, 700.0))
                        .color(tg_blue()),
                )
                .child(
                    text(formatted_gram)
                        .font(TextStyle::new(11.5, 700.0))
                        .color(t.text),
                ),
        );
    }

    let mut hero = col()
        .w_full()
        .pt(10.0)
        .pb(if has_hero_pills { 14.0 } else { 20.0 })
        .px(24.0)
        .gap(12.0)
        .items_center();
    if let Some((c1, c2)) = status_bg_grad {
        let to_c = |rgb: u32| {
            Color::srgb_u8(
                ((rgb >> 16) & 0xFF) as u8,
                ((rgb >> 8) & 0xFF) as u8,
                (rgb & 0xFF) as u8,
            )
        };
        hero = hero.linear_gradient(std::f32::consts::PI, [(0.0, to_c(c1)), (1.0, to_c(c2))]);
    } else {
        hero = hero.fill(hero_bg);
    }
    hero = hero
        .child(
            row()
                .w_full()
                .max_w(820.0)
                .justify_start()
                .child(
                    el().key("profile-close")
                        .role("button")
                        .label("Назад к чату")
                        .size(34.0, 34.0)
                        .radius(17.0)
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                        .press_scale(0.92)
                        .motion(motion::SNAPPY)
                        .center()
                        .child(back_icon(t.text))
                        .on_press(|s: &mut State| s.profile.open = false),
                ),
        )
        .child(avatar_stage)
        .child(
            col()
                .w_full()
                .gap(3.0)
                .center()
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
        .child(header_actions);
    if has_hero_pills {
        hero = hero.child(hero_pills);
    }

    let mut content = col()
        .w_full()
        .max_w(820.0)
        .gap(8.0)
        .px(24.0)
        .pt(16.0)
        .pb(32.0);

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
            && let Some(decoded) = s.media.images.get(path, true).or_else(|| s.media.images.get(path, false))
        {
            el().size(44.0, 44.0)
                .radius(22.0)
                .clip_rounded(22.0)
                .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
        } else {
            let init = ch
                .title
                .chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .to_string();
            el().size(44.0, 44.0)
                .radius(22.0)
                .fill(tg_blue())
                .center()
                .child(text(init).font(TextStyle::new(16.0, 600.0)).color(Color::WHITE))
        };
        let mut hdr = row().w_full().gap(8.0).center_y().child(
            text("Канал")
                .font(TextStyle::new(13.0, 600.0))
                .color(t.text),
        );
        if sub_count > 0 {
            hdr = hdr.child(
                el().h(18.0)
                    .px(7.0)
                    .radius(9.0)
                    .fill(tg_blue().alpha(0.28))
                    .center()
                    .child(
                        text(format!("{} подписчиков", format_spaced_int(sub_count)))
                            .font(TextStyle::new(10.5, 600.0))
                            .color(Color::srgb_u8(0xD8, 0xEE, 0xFF)),
                    ),
            );
        }
        let preview_txt = if !ch.last_message.is_empty() {
            ch.last_message.clone()
        } else {
            "Открыть канал".into()
        };
        content = content.child(
            col()
                .key("profile-personal-channel")
                .w_full()
                .gap(6.0)
                .child(hdr)
                .child(
                    row()
                        .key(format!("profile-pchan-{pcid}"))
                        .role("button")
                        .label(ch.title.clone())
                        .w_full()
                        .px(14.0)
                        .py(10.0)
                        .gap(12.0)
                        .radius(10.0)
                        .fill(card_bg)
                        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x05))
                        .hover(Color::srgb_u8(0x2B, 0x31, 0x3D))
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
                                    text(preview_txt)
                                        .font(type_::LABEL)
                                        .color(t.text_secondary)
                                        .truncate(),
                                ),
                        )
                        .child(text("›").font(TextStyle::new(18.0, 400.0)).color(t.text_secondary)),
                ),
        );
    }

    if !bio.is_empty() {
        content = content.child(bio_info_card(
            "profile-info-bio",
            if is_group { "Описание" } else { "О себе" },
            bio,
            info_icon(t.text_secondary),
            t,
        ));
    }
    if !phone.is_empty() {
        let formatted = format_phone(phone);
        content = content.child(info_card(
            "profile-info-phone",
            "Телефон",
            &formatted,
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
        let mut inner = col().grow(1.0).shrink().min_w(0.0).gap(3.0);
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
                    .child(text(format!("@{username}")).font(type_::BODY).color(t.text)),
            );
        }
        if let Some(names) = collectibles
            && !names.is_empty()
        {
            let mut also_row = row()
                .w_full()
                .gap(4.0)
                .flex_wrap()
                .center_y()
                .child(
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
                            s.open_profile_by_username(&copy_u);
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
        content = content.child(
            row()
                .key("profile-info-username")
                .w_full()
                .min_w(0.0)
                .px(16.0)
                .py(12.0)
                .gap(16.0)
                .radius(10.0)
                .fill(card_bg)
                .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x05))
                .center_y()
                .child(at_icon(t.text_secondary))
                .child(inner),
        );
    }
    if !birthdate.is_empty() {
        let formatted_bday = format_birthdate_ru(birthdate);
        content = content.child(info_card(
            "profile-info-birthdate",
            "День рождения",
            &formatted_bday,
            cake_icon(t.text_secondary),
            t,
            false,
        ));
    }

    let tabs = [
        ProfileTab::Gifts,
        ProfileTab::Media,
        ProfileTab::Files,
        ProfileTab::Voice,
        ProfileTab::Links,
    ];
    let mut tab_bar = row()
        .key("profile-tabs")
        .gap(2.0)
        .padding(4.0)
        .radius(20.0)
        .fill(Color::srgb_u8(0x27, 0x2C, 0x38))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06))
        .center();
    for tab in tabs {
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
                .child(
                    text(tab.label())
                        .font(TextStyle::new(13.0, if active { 600.0 } else { 500.0 }))
                        .color(if active {
                            Color::srgb_u8(0xD8, 0xEE, 0xFF)
                        } else {
                            t.text_secondary
                        }),
                )
                .on_press(move |s: &mut State| s.set_profile_tab(tab)),
        );
    }
    content = content.child(
        row()
            .key("profile-tabs-row")
            .w_full()
            .pt(10.0)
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
            content = content.child(info_card(
                "profile-info-slowmode",
                "Медленный режим",
                &format!("Не чаще чем раз в {} сек", gi.slow_mode_delay),
                info_icon(t.text_secondary),
                t,
                false,
            ));
        }
        if gi.admin_count > 0 {
            content = content.child(info_card(
                "profile-info-admins",
                "Администраторы",
                &gi.admin_count.to_string(),
                info_icon(t.text_secondary),
                t,
                false,
            ));
        }
    }

    for el_sec in chat_extra_sections(s, t, chat_id, chat.notif.show_preview, !chat.notif.disable_mention_notifications, !chat.notif.disable_pinned_message_notifications, chat.notif.muted(), is_group) {
        content = content.child(el_sec);
    }

    Some(
        col()
            .key(format!("profile-panel-{chat_id}"))
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .h_full()
            .min_h(0.0)
            .fill(page_bg)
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
                            .items_center()
                            .child(hero)
                            .child(
                                el().w_full()
                                    .h(1.0)
                                    .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06)),
                            )
                            .child(content),
                    ),
            ),
    )
}

fn action_btn<F: Fn(&mut State) + 'static>(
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

fn action_btn_tx<F: Fn(&mut State, &mut rune::Tx) + 'static>(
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

fn chat_extra_sections(
    s: &State,
    t: Theme,
    chat_id: i64,
    show_preview: bool,
    mentions: bool,
    pinned: bool,
    muted: bool,
    is_group: bool,
) -> Vec<El> {
    let mut out = Vec::new();
    let mut notif_rows = vec![
        group_switch(
            &format!("cnotif-mute-{chat_id}"),
            "Уведомления чата",
            !muted,
            move |s: &mut State| s.toggle_chat_notif_mute(chat_id),
            t,
        ),
        group_switch(
            &format!("cnotif-preview-{chat_id}"),
            "Показывать текст",
            show_preview,
            move |s: &mut State| s.toggle_chat_notif_preview(chat_id),
            t,
        ),
        group_switch(
            &format!("cnotif-mentions-{chat_id}"),
            "Упоминания",
            mentions,
            move |s: &mut State| s.toggle_chat_notif_mentions(chat_id),
            t,
        ),
    ];
    if is_group {
        notif_rows.push(group_switch(
            &format!("cnotif-pinned-{chat_id}"),
            "Уведомления о закрепах",
            pinned,
            move |s: &mut State| s.toggle_chat_notif_pinned(chat_id),
            t,
        ));
    }
    out.push(card_with_title(
        &format!("cnotif-card-{chat_id}"),
        "Уведомления этого чата",
        notif_rows,
    ));

    if is_group {
        let gm = s.profile.group_meta.get(&chat_id);
        let can_edit = gm.map(|m| m.can_change_info).unwrap_or(false);
        if can_edit {
            let title_txt = if gm.map(|m| m.is_channel).unwrap_or(false) {
                "Настройки канала"
            } else {
                "Настройки группы"
            };
            out.push(
                row()
                    .key(format!("group-edit-toggle-{chat_id}"))
                    .role("button")
                    .label(title_txt)
                    .w_full()
                    .h(44.0)
                    .px(14.0)
                    .radius(10.0)
                    .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                    .motion(motion::SNAPPY)
                    .center_y()
                    .on_press(|s: &mut State| {
                        s.profile.group_edit_open = !s.profile.group_edit_open;
                    })
                    .child(
                        text(title_txt)
                            .font(type_::LABEL)
                            .color(tg_blue()),
                    )
                    .child(el().grow(1.0))
                    .child(
                        text(if s.profile.group_edit_open {
                            "Скрыть"
                        } else {
                            "Открыть"
                        })
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                    ),
            );
            if s.profile.group_edit_open {
                let group_info = s.profile.group_full_profiles.get(&chat_id);
                let is_channel_chat = s
                    .sidebar
                    .chats
                    .get(&chat_id)
                    .is_some_and(|c| c.is_channel);
                let banned_count = group_info.map(|g| g.banned_count).unwrap_or(0);
                let admin_count = group_info.map(|g| g.admin_count).unwrap_or(0);
                let member_count = group_info.map(|g| g.member_count).unwrap_or(0);
                let can_stats = group_info.is_some_and(|g| g.can_get_statistics);
                let nav_row = |key: String, label: &'static str, right: String, danger: bool, on_press: Box<dyn Fn(&mut State)>| {
                    row()
                        .key(key)
                        .role("button")
                        .label(label)
                        .w_full()
                        .h(42.0)
                        .px(14.0)
                        .radius(10.0)
                        .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                        .press_scale(0.99)
                        .motion(motion::SNAPPY)
                        .center_y()
                        .justify_between()
                        .on_press(move |s: &mut State| on_press(s))
                        .child(text(label).font(type_::BODY).color(if danger {
                            Color::srgb_u8(0xFF, 0x62, 0x5A)
                        } else {
                            t.text
                        }))
                        .child(
                            row()
                                .gap(6.0)
                                .center_y()
                                .child(text(right).font(type_::LABEL).color(t.text_secondary))
                                .child(text("›").font(type_::BODY).color(t.text_secondary)),
                        )
                };
                let mut mgmt_rows = vec![
                    nav_row(
                        format!("ch-admins-{chat_id}"),
                        "Администраторы",
                        admin_count.to_string(),
                        false,
                        Box::new(move |s: &mut State| {
                            s.profile.group_members_open = true;
                        }),
                    ),
                    nav_row(
                        format!("ch-subs-{chat_id}"),
                        "Подписчики",
                        member_count.to_string(),
                        false,
                        Box::new(move |s: &mut State| {
                            s.profile.group_members_open = true;
                        }),
                    ),
                    nav_row(
                        format!("ch-banned-{chat_id}"),
                        "Чёрный список",
                        banned_count.to_string(),
                        false,
                        Box::new(|_s: &mut State| {}),
                    ),
                ];
                if can_stats || is_channel_chat {
                    mgmt_rows.push(nav_row(
                        format!("ch-stats-{chat_id}"),
                        "Статистика",
                        String::new(),
                        false,
                        Box::new(move |s: &mut State| s.open_channel_stats(chat_id)),
                    ));
                }
                mgmt_rows.push(nav_row(
                    format!("ch-event-log-{chat_id}"),
                    "Недавние действия",
                    String::new(),
                    false,
                    Box::new(move |s: &mut State| s.open_channel_event_log(chat_id)),
                ));
                mgmt_rows.push(nav_row(
                    format!("ch-delete-{chat_id}"),
                    "Удалить канал",
                    String::new(),
                    true,
                    Box::new(move |s: &mut State| s.delete_channel_chat(chat_id)),
                ));
                let mut mgmt_col = col().w_full().gap(6.0);
                for r in mgmt_rows {
                    mgmt_col = mgmt_col.child(r);
                }
                out.push(mgmt_col);
                out.push(
                    col()
                        .key(format!("group-edit-fields-{chat_id}"))
                        .w_full()
                        .gap(10.0)
                        .px(16.0)
                        .py(12.0)
                        .radius(10.0)
                        .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
                        .child(
                            text("Название")
                                .font(type_::LABEL)
                                .color(t.text_secondary),
                        )
                        .child(
                            text_input(&s.profile.group_title_input, type_::BODY)
                                .key("group-title-edit")
                                .label("Название группы или канала")
                                .color(t.text)
                                .w_full()
                                .h(38.0)
                                .px(10.0)
                                .py(8.0)
                                .radius(9.0)
                                .fill(Color::srgb_u8(0x12, 0x14, 0x18))
                                .on_edit(|s: &mut State| {
                                    s.profile.group_title_dirty = true;
                                    &mut s.profile.group_title_input
                                }),
                        )
                        .child(
                            text("Описание")
                                .font(type_::LABEL)
                                .color(t.text_secondary),
                        )
                        .child(
                            text_input(&s.profile.group_desc_input, type_::BODY)
                                .key("group-desc-edit")
                                .label("Описание группы или канала")
                                .color(t.text)
                                .w_full()
                                .h(44.0)
                                .px(10.0)
                                .py(8.0)
                                .radius(9.0)
                                .fill(Color::srgb_u8(0x12, 0x14, 0x18))
                                .on_edit(|s: &mut State| {
                                    s.profile.group_desc_dirty = true;
                                    &mut s.profile.group_desc_input
                                }),
                        )
                        .child(
                            row()
                                .key("group-info-save")
                                .role("button")
                                .label("Сохранить название и описание")
                                .w_full()
                                .h(38.0)
                                .radius(10.0)
                                .fill(tg_blue())
                                .press_scale(0.98)
                                .motion(motion::SNAPPY)
                                .center()
                                .on_press(move |s: &mut State| s.save_group_info(chat_id))
                                .child(
                                    text("Сохранить")
                                        .font(type_::LABEL)
                                        .color(Color::WHITE),
                                ),
                        ),
                );

                if !gm.map(|m| m.is_channel).unwrap_or(false) {
                    let perms = s
                        .sidebar
                        .chats
                        .get(&chat_id)
                        .map(|c| c.permissions)
                        .unwrap_or_default();
                    let fields: [(&str, &str); 9] = [
                        ("can_send_basic_messages", "Писать сообщения"),
                        ("can_send_photos", "Отправлять фото"),
                        ("can_send_videos", "Отправлять видео"),
                        ("can_send_documents", "Отправлять файлы"),
                        ("can_send_voice_notes", "Отправлять голосовые"),
                        ("can_add_link_previews", "Ссылки с превью"),
                        ("can_invite_users", "Приглашать людей"),
                        ("can_pin_messages", "Закреплять сообщения"),
                        ("can_change_info", "Менять инфо группы"),
                    ];
                    let rows: Vec<El> = fields
                        .into_iter()
                        .map(|(key, label)| {
                            group_switch(
                                &format!("gperm-{key}-{chat_id}"),
                                label,
                                perms.get(key),
                                move |s: &mut State| s.toggle_chat_perm(chat_id, key),
                                t,
                            )
                        })
                        .collect();
                    out.push(card_with_title(
                        &format!("group-perms-card-{chat_id}"),
                        "Права участников",
                        rows,
                    ));
                }
            }
        }

        if !s.profile.chat_status.is_empty() {
            let is_err = s.profile.chat_status.starts_with("Ошибка");
            out.push(
                text(s.profile.chat_status.clone())
                    .key("profile-chat-status")
                    .font(type_::LABEL)
                    .color(if is_err {
                        Color::srgb_u8(0xF0, 0x7A, 0x72)
                    } else {
                        tg_blue()
                    })
                    .px(8.0),
            );
        }

        let gi = s.profile.group_full_profiles.get(&chat_id);
        let count = gi.map(|g| g.member_count).unwrap_or(0);
        let is_channel = gm.map(|m| m.is_channel).unwrap_or(false);
        let can_get_members = gi.map(|g| g.can_get_members).unwrap_or(false);
        let has_cached_members = s
            .profile
            .group_members
            .get(&chat_id)
            .is_some_and(|m| !m.is_empty());
        let open = s.profile.group_members_open;
        if !is_channel || can_get_members || has_cached_members {
            out.push(
            row()
                .key(format!("members-toggle-{chat_id}"))
                .role("button")
                .label("Участники")
                .w_full()
                .h(44.0)
                .px(14.0)
                .radius(10.0)
                .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                .motion(motion::SNAPPY)
                .center_y()
                .on_press(|s: &mut State| s.toggle_group_members_section())
                .child(
                    text(if count > 0 {
                        format!("Участники · {count}")
                    } else {
                        "Участники".into()
                    })
                    .font(type_::LABEL)
                    .color(t.text),
                )
                .child(el().grow(1.0))
                .child(
                    text(if open { "Скрыть" } else { "Показать" })
                        .font(type_::LABEL)
                        .color(tg_blue()),
                ),
        );
        if open {
            let members = s
                .profile
                .group_members
                .get(&chat_id)
                .cloned()
                .unwrap_or_default();
            let rows: Vec<El> = if members.is_empty() {
                vec![text("Загрузка участников…")
                    .key("members-loading")
                    .font(type_::LABEL)
                    .color(t.text_secondary)
                    .px(14.0)
                    .py(10.0)]
            } else {
                members
                    .iter()
                    .take(50)
                    .map(|m| member_row(s, t, m.user_id, &m.role))
                    .collect()
            };
            out.push(
                col()
                    .key(format!("members-card-{chat_id}"))
                    .w_full()
                    .gap(2.0)
                    .radius(10.0)
                    .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
                    .children(rows),
            );
        }
        }
    } else if !s.profile.chat_status.is_empty() {
        let is_err = s.profile.chat_status.starts_with("Ошибка");
        out.push(
            text(s.profile.chat_status.clone())
                .key("profile-chat-status-private")
                .font(type_::LABEL)
                .color(if is_err {
                    Color::srgb_u8(0xF0, 0x7A, 0x72)
                } else {
                    tg_blue()
                })
                .px(8.0),
        );
    }
    out
}

fn card_with_title(key: &str, title: &str, rows: Vec<El>) -> El {
    let mut c = col()
        .key(key.to_string())
        .w_full()
        .gap(2.0)
        .radius(10.0)
        .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x05))
        .child(
            text(title.to_string())
                .font(TextStyle::new(12.0, 600.0))
                .color(tg_blue())
                .px(14.0)
                .pt(10.0)
                .pb(4.0),
        );
    for r in rows {
        c = c.child(r);
    }
    c.pb(6.0)
}

fn group_switch<F: Fn(&mut State) + 'static>(
    key: &str,
    label: &str,
    on: bool,
    flip: F,
    t: Theme,
) -> El {
    let (w, h, k) = (34.0, 20.0, 16.0);
    row()
        .key(key.to_string())
        .role("switch")
        .label(label.to_string())
        .checked(on)
        .w_full()
        .h(42.0)
        .px(14.0)
        .center_y()
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06))
        .motion(motion::SNAPPY)
        .on_press(flip)
        .child(text(label.to_string()).font(type_::LABEL).color(t.text))
        .child(el().grow(1.0))
        .child(
            el().size(w, h)
                .radius(h / 2.0)
                .fill(if on {
                    tg_blue()
                } else {
                    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1C)
                })
                .child(
                    el().size(k, k)
                        .radius(k / 2.0)
                        .absolute(if on { w - k - 2.0 } else { 2.0 }, 2.0)
                        .fill(Color::WHITE),
                ),
        )
}

fn member_row(s: &State, t: Theme, user_id: i64, role: &str) -> El {
    let name = s
        .profile
        .user_names
        .get(&user_id)
        .filter(|n| !n.is_empty())
        .cloned()
        .or_else(|| {
            s.profile
                .user_identities
                .get(&user_id)
                .map(|i| format!("{} {}", i.0, "").trim().to_string())
                .filter(|n| !n.is_empty())
        })
        .unwrap_or_else(|| format!("ID {user_id}"));
    let initial = name.chars().next().unwrap_or('?').to_uppercase().to_string();
    let (role_lbl, role_col) = match role {
        "creator" => ("Владелец".to_string(), tg_blue()),
        "admin" => ("Админ".to_string(), tg_blue()),
        "restricted" => ("Ограничен".to_string(), t.text_secondary),
        "banned" => ("Забанен".to_string(), Color::srgb_u8(0xF0, 0x7A, 0x72)),
        _ => (String::new(), t.text_secondary),
    };
    let mut r = row()
        .key(format!("gm-{user_id}"))
        .w_full()
        .h(46.0)
        .px(12.0)
        .gap(10.0)
        .center_y()
        .child(
            el().size(30.0, 30.0)
                .radius(15.0)
                .fill(tg_blue().alpha(0.7))
                .center()
                .child(text(initial).font(type_::LABEL).color(Color::WHITE)),
        )
        .child(text(name).font(type_::LABEL).color(t.text).truncate())
        .child(el().grow(1.0));
    if !role_lbl.is_empty() {
        r = r.child(text(role_lbl).font(type_::LABEL).color(role_col));
    }
    r
}

fn bio_info_card(key: &'static str, label: &str, value: &str, icon: El, t: Theme) -> El {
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
                tok.trim_end_matches(|c: char| matches!(c, ',' | '.' | ';' | ':' | ')' | ']'));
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
        .gap(16.0)
        .radius(10.0)
        .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x05))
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

fn info_card(key: &'static str, label: &str, value: &str, icon: El, t: Theme, accent: bool) -> El {
    row()
        .key(key)
        .w_full()
        .min_w(0.0)
        .px(16.0)
        .py(12.0)
        .gap(16.0)
        .radius(10.0)
        .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x05))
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

fn format_gram_amount(nano: i64) -> String {
    let val = nano as f64 / 1_000_000_000.0;
    format!("{val:.2}").replace('.', ",")
}

fn format_spaced_int(n: i32) -> String {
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

fn format_birthdate_ru(raw: &str) -> String {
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

fn format_phone(raw: &str) -> String {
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

fn avatar_with_orbit_gifts(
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
                el().size(sz, sz).pixels_fit(pix, SurfaceFit::Fit)
            } else if let Some(p) = &g.thumb_path
                && let Some(dec) = s.media.images.get(p, true).or_else(|| s.media.images.get(p, false))
            {
                el().size(sz, sz).pixels_fit(&dec.pixels, SurfaceFit::Fit)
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

fn format_compact_count(n: i32) -> String {
    if n >= 1_000_000 {
        format!("{}M", n / 1_000_000)
    } else if n >= 1_000 {
        format!("{}K", n / 1_000)
    } else {
        n.to_string()
    }
}

fn gift_filter_key(g: &GiftItem) -> String {
    if !g.is_upgraded {
        "__regular__".into()
    } else if !g.title.is_empty() {
        g.title.clone()
    } else {
        "__upgraded__".into()
    }
}

fn gifts_grid(s: &State, t: Theme, chat_id: i64) -> El {
    let Some((_, list)) = s.profile.gifts.get(&chat_id) else {
        return empty_state("Подарков пока нет", t);
    };
    if list.is_empty() {
        return empty_state("Подарков пока нет", t);
    }

    // Build filter chips from the actual gifts of this chat.
    let mut chip_order: Vec<(Option<String>, String)> = vec![(None, "Все подарки".into())];
    let mut seen_titles = std::collections::HashSet::new();
    let mut has_regular = false;
    for g in list {
        if !g.is_upgraded {
            has_regular = true;
            continue;
        }
        if !g.title.is_empty() && seen_titles.insert(g.title.clone()) && chip_order.len() < 8 {
            chip_order.push((Some(g.title.clone()), g.title.clone()));
        }
    }
    if has_regular && chip_order.len() > 1 {
        chip_order.push((Some("__regular__".into()), "Не улучшенные".into()));
    }

    let active_filter = s
        .profile
        .gift_filter
        .as_deref()
        .filter(|f| chip_order.iter().any(|(k, _)| k.as_deref() == Some(*f)))
        .map(str::to_string);

    let filtered_indices: Vec<usize> = list
        .iter()
        .enumerate()
        .filter(|(_, g)| match active_filter.as_deref() {
            None => true,
            Some(f) => gift_filter_key(g) == f,
        })
        .map(|(i, _)| i)
        .collect();

    let mut wrapper = col().w_full().min_w(0.0).gap(10.0);
    if chip_order.len() > 1 {
        let mut chips_row = row().key("gift-filter-bar").w_full().gap(6.0).flex_wrap().center();
        for (idx, (key, label)) in chip_order.into_iter().enumerate() {
            let is_active = active_filter == key;
            let key_set = key.clone();
            chips_row = chips_row.child(
                el().key(format!("gfilter-{idx}"))
                    .role("button")
                    .label(label.clone())
                    .h(26.0)
                    .px(12.0)
                    .radius(13.0)
                    .fill(if is_active {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x13)
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover(if is_active {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x18)
                    } else {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07)
                    })
                    .press_scale(0.96)
                    .motion(motion::SNAPPY)
                    .center()
                    .on_press(move |s: &mut State| {
                        s.profile.gift_filter = key_set.clone();
                    })
                    .child(
                        text(label)
                            .font(TextStyle::new(12.0, if is_active { 600.0 } else { 400.0 }))
                            .color(if is_active {
                                t.text
                            } else {
                                t.text_secondary
                            }),
                    ),
            );
        }
        wrapper = wrapper.child(chips_row);
    }

    s.media.lottie.begin_visible_frame();
    let row_count = filtered_indices.len().div_ceil(5);
    let active_clone = active_filter.clone();
    let vgrid = col()
        .key(format!("gifts-vgrid-{chat_id}"))
        .w_full()
        .min_w(0.0)
        .gap(8.0)
        .growth(GrowthSpec::default())
        .virtual_rows(
            row_count,
            140.0,
            move |_s: &State, row_idx| format!("gift-row-{chat_id}-{row_idx}").into(),
            move |s: &State, row_idx| {
                let Some((_, list)) = s.profile.gifts.get(&chat_id) else {
                    return el().h(132.0);
                };
                let indices: Vec<usize> = list
                    .iter()
                    .enumerate()
                    .filter(|(_, g)| match active_clone.as_deref() {
                        None => true,
                        Some(f) => gift_filter_key(g) == f,
                    })
                    .map(|(i, _)| i)
                    .collect();
                let start = row_idx * 5;
                if start >= indices.len() {
                    return el().h(132.0);
                }
                let end = (start + 5).min(indices.len());
                let t = rune::tok::theme(true);
                let mut r = row().w_full().min_w(0.0).gap(8.0);
                for &orig_idx in &indices[start..end] {
                    r = r.child(gift_card(s, t, &list[orig_idx], orig_idx));
                }
                for _ in (end - start)..5 {
                    r = r.child(el().grow(1.0).shrink().min_w(0.0));
                }
                r
            },
        );
    wrapper.child(vgrid)
}

fn gift_card(s: &State, t: Theme, g: &GiftItem, idx: usize) -> El {
    if let Some(p) = &g.sticker_path {
        s.media.lottie.note_visible(p);
    }
    let visual = if let Some(p) = &g.sticker_path
        && let Some(pix) = s.media.lottie.pixels(p)
    {
        el().size(78.0, 78.0).pixels_fit(pix, SurfaceFit::Fit)
    } else if let Some(p) = &g.thumb_path
        && let Some(decoded) = s.media.images.get(p, true).or_else(|| s.media.images.get(p, false))
    {
        el().size(78.0, 78.0)
            .radius(10.0)
            .clip_rounded(10.0)
            .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
    } else {
        el().size(78.0, 78.0)
            .center()
            .child(text(g.emoji.clone()).font(TextStyle::new(40.0, 400.0)).color(t.text))
    };
    let live = g
        .sticker_path
        .as_ref()
        .is_some_and(|p| s.media.lottie.pixels(p).is_some());
    let visual = visual.key(if live {
        "gift-visual-live"
    } else {
        "gift-visual-static"
    });

    let mut card = col()
        .key(format!("gift-{idx}"))
        .role("button")
        .label(g.title.clone())
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h(132.0)
        .radius(10.0)
        .clip_rounded(10.0)
        .press_scale(0.96)
        .motion(motion::SNAPPY)
        .center()
        .on_press(move |s: &mut State| {
            s.profile.selected_gift = Some(idx);
        });
    if let (Some(c1), Some(c2)) = (g.backdrop_center_rgb, g.backdrop_edge_rgb) {
        let to_c = |rgb: u32| {
            Color::srgb_u8(
                ((rgb >> 16) & 0xFF) as u8,
                ((rgb >> 8) & 0xFF) as u8,
                (rgb & 0xFF) as u8,
            )
        };
        card = card.linear_gradient(std::f32::consts::PI, [(0.0, to_c(c1)), (1.0, to_c(c2))]);
    } else {
        card = card
            .fill(Color::srgb_u8(0x28, 0x2F, 0x3C))
            .hover(Color::srgb_u8(0x31, 0x39, 0x48));
    }

    // Subtle background pattern symbols for upgraded NFT gifts.
    if g.is_upgraded
        && let Some(sp) = &g.symbol_thumb_path
        && let Some(dec) = s.media.images.get(sp, true).or_else(|| s.media.images.get(sp, false))
    {
        for (px, py, sz, rot) in [
            (10.0, 20.0, 16.0, -0.35),
            (120.0, 48.0, 16.0, 0.28),
            (16.0, 96.0, 15.0, 0.22),
            (106.0, 100.0, 15.0, -0.25),
        ] {
            card = card.child(
                el().absolute(px, py)
                    .size(sz, sz)
                    .opacity(0.16)
                    .rotate(rot)
                    .pixels_fit(&dec.pixels, SurfaceFit::Fit)
                    .a11y_hidden(),
            );
        }
    }

    // Top-left NFT badge.
    if g.is_upgraded {
        card = card.child(
            el().absolute(6.0, 6.0)
                .size(16.0, 16.0)
                .radius(8.0)
                .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x26))
                .center()
                .a11y_hidden()
                .child(text("◆").font(TextStyle::new(8.0, 700.0)).color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xDD))),
        );
    }

    // Top-right diagonal supply ribbon for upgraded NFT gifts.
    if g.is_upgraded {
        let ribbon_txt = if g.total_upgraded_count > 0 {
            format!("1 из {}", format_compact_count(g.total_upgraded_count))
        } else if g.number > 0 {
            format!("#{}", g.number)
        } else {
            "NFT".into()
        };
        card = card.child(
            el().absolute(92.0, 14.0)
                .w(88.0)
                .h(18.0)
                .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x36))
                .rotate(std::f32::consts::FRAC_PI_4)
                .center()
                .a11y_hidden()
                .child(
                    text(ribbon_txt)
                        .font(TextStyle::new(10.0, 600.0))
                        .color(Color::WHITE),
                ),
        );
    }

    card = card.child(visual);

    if !g.is_upgraded && g.star_count > 0 {
        card = card.child(
            el().absolute(0.0, 104.0)
                .w_full()
                .center()
                .child(
                    el().px(8.0)
                        .h(18.0)
                        .radius(9.0)
                        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x42))
                        .center()
                        .child(
                            text(format!("★ {}", g.star_count))
                                .font(TextStyle::new(10.0, 600.0))
                                .color(Color::WHITE),
                        ),
                ),
        );
    }
    card
}

fn tab_messages<'a>(s: &'a State, chat_id: i64, tab: ProfileTab) -> Vec<&'a ChatMessage> {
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
            ProfileTab::Gifts => false,
        })
        .collect()
}

fn media_grid(s: &State, t: Theme, chat_id: i64) -> El {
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
                .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
                .center();
            if let Some(p) = &path
                && let Some(decoded) = s.media.images.get(p, false)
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
                .padding(10.0)
                .gap(12.0)
                .radius(10.0)
                .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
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
                .padding(10.0)
                .gap(12.0)
                .radius(10.0)
                .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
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
                .padding(12.0)
                .gap(2.0)
                .radius(10.0)
                .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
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

fn empty_state(label: &str, t: Theme) -> El {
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

fn back_icon(color: Color) -> El {
    let s = Shape::new().stroke_svg("M12 4 L6 10 L12 16", 1.8, LineCap::Round, color);
    el().size(20.0, 20.0).shape(s)
}

fn chat_icon(color: Color) -> El {
    let s = Shape::new().stroke_svg(
        "M3.5 5.0 C3.5 4.2 4.2 3.5 5.0 3.5 L15.0 3.5 C15.8 3.5 16.5 4.2 16.5 5.0 L16.5 12.0 C16.5 12.8 15.8 13.5 15.0 13.5 L8.0 13.5 L4.5 16.5 L4.5 13.5 L5.0 13.5 C4.2 13.5 3.5 12.8 3.5 12.0 Z",
        1.4,
        LineCap::Round,
        color,
    );
    el().size(18.0, 18.0).shape(s)
}

fn phone_icon(color: Color) -> El {
    let s = Shape::new().stroke_svg(
        "M5.5 3.5 L8.0 3.5 L9.2 6.8 L7.3 8.0 C8.2 10.0 10.0 11.8 12.0 12.7 L13.2 10.8 L16.5 12.0 L16.5 14.5 C16.5 15.6 15.6 16.5 14.5 16.5 C8.5 16.2 3.8 11.5 3.5 5.5 C3.5 4.4 4.4 3.5 5.5 3.5 Z",
        1.4,
        LineCap::Round,
        color,
    );
    el().size(18.0, 18.0).shape(s)
}

fn bell_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M10.0 3.0 C7.5 3.0 5.5 5.0 5.5 7.5 L5.5 11.5 L4.0 13.5 L16.0 13.5 L14.5 11.5 L14.5 7.5 C14.5 5.0 12.5 3.0 10.0 3.0 Z",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M8.2 15.8 C8.7 16.5 9.3 16.8 10.0 16.8 C10.7 16.8 11.3 16.5 11.8 15.8", 1.4, LineCap::Round, color);
    el().size(18.0, 18.0).shape(s)
}

fn info_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M10.0 2.8 A7.2 7.2 0 1 0 10.0 17.2 A7.2 7.2 0 1 0 10.0 2.8",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M10.0 9.0 L10.0 13.8", 1.5, LineCap::Round, color)
        .stroke_svg("M10.0 6.2 L10.0 6.4", 1.8, LineCap::Round, color);
    el().size(20.0, 20.0).shape(s)
}

fn at_icon(color: Color) -> El {
    let s = Shape::new().stroke_svg(
        "M13.2 10.0 A3.2 3.2 0 1 0 10.0 13.2 C11.8 13.2 13.2 11.8 13.2 10.0 L13.2 11.8 C13.2 12.8 14.0 13.5 15.0 13.5 C16.4 13.5 17.2 12.0 17.2 10.0 A7.2 7.2 0 1 0 13.8 16.1",
        1.4,
        LineCap::Round,
        color,
    );
    el().size(20.0, 20.0).shape(s)
}

fn cake_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M4.0 10.5 L16.0 10.5 L16.0 16.2 L4.0 16.2 Z",
            1.4,
            LineCap::Round,
            color,
        )
        .stroke_svg("M10.0 5.5 L10.0 10.5", 1.4, LineCap::Round, color)
        .stroke_svg("M6.5 7.2 L6.5 10.5", 1.4, LineCap::Round, color)
        .stroke_svg("M13.5 7.2 L13.5 10.5", 1.4, LineCap::Round, color);
    el().size(20.0, 20.0).shape(s)
}

fn search_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg(
            "M8.8 3.6 A5.2 5.2 0 1 0 8.8 14.0 A5.2 5.2 0 1 0 8.8 3.6",
            1.5,
            LineCap::Round,
            color,
        )
        .stroke_svg("M12.6 12.6 L16.5 16.5", 1.6, LineCap::Round, color);
    el().size(18.0, 18.0).shape(s)
}

fn gift_icon(color: Color) -> El {
    let s = Shape::new()
        .stroke_svg("M3.5 8.0 L16.5 8.0 L16.5 11.0 L3.5 11.0 Z", 1.3, LineCap::Round, color)
        .stroke_svg("M4.8 11.0 L15.2 11.0 L15.2 16.5 L4.8 16.5 Z", 1.3, LineCap::Round, color)
        .stroke_svg("M10.0 8.0 L10.0 16.5", 1.3, LineCap::Round, color)
        .stroke_svg("M10.0 8.0 C8.4 4.2 5.4 5.2 6.8 8.0", 1.3, LineCap::Round, color)
        .stroke_svg("M10.0 8.0 C11.6 4.2 14.6 5.2 13.2 8.0", 1.3, LineCap::Round, color);
    el().size(18.0, 18.0).shape(s)
}
