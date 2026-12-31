use crate::format;
use crate::sidebar::with_online_dot;
use crate::state::{State, tg_blue};
use crate::tdlib::{ChatMessage, GiftItem, GroupMeta, ProfileTab};
use rune::tok::{Theme, motion, type_};
use rune::{
    Color, El, GrowthSpec, LineCap, ScrollSpec, Shape, SurfaceFit, TextStyle, Transition, col, el,
    open_path, row, text, text_input,
};

pub use self::icons::gram_gem_icon;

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
        header_actions = header_actions.child(action_btn(
            "profile-act-more",
            "Ещё",
            text("⋯").font(TextStyle::new(16.0, 700.0)).color(t.text),
            t,
            s.profile.more_menu_open,
            |s: &mut State| s.profile.more_menu_open = !s.profile.more_menu_open,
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

    if s.profile.more_menu_open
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
        #[allow(clippy::type_complexity)]
        let menu_item = |key: &'static str, label: String, color: Color, on_press: Box<dyn Fn(&mut State, &mut rune::Tx)>| {
            row()
                .key(key)
                .role("button")
                .label(label.clone())
                .w_full()
                .h(36.0)
                .px(12.0)
                .radius(9.0)
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
                .press_scale(0.98)
                .motion(motion::SNAPPY)
                .center_y()
                .child(text(label).font(TextStyle::new(13.0, 500.0)).color(color))
                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                    s.profile.more_menu_open = false;
                    on_press(s, tx);
                })
        };
        content = content.child(
            col()
                .key("profile-more-menu")
                .w(260.0)
                .padding(8.0)
                .gap(2.0)
                .radius(14.0)
                .continuous_corners()
                .fill(Color::srgba_u8(0x16, 0x18, 0x20, 0xE6))
                .backdrop_blur(rune::BackdropBlur::new(22.0).saturate(1.4).brightness(1.02))
                .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
                .shadow(12.0, 28.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x55))
                .child(menu_item(
                    "pm-autodelete",
                    ad_label,
                    t.text,
                    Box::new(move |s: &mut State, _tx: &mut rune::Tx| s.cycle_chat_auto_delete(chat_id)),
                ))
                .child(menu_item(
                    "pm-share",
                    "Поделиться контактом".into(),
                    t.text,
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
                .child(menu_item(
                    "pm-block",
                    if is_blocked { "Разблокировать" } else { "Заблокировать" }.into(),
                    t.text,
                    Box::new(move |s: &mut State, _tx: &mut rune::Tx| s.toggle_block_user(uid)),
                ))
                .child(menu_item(
                    "pm-edit-contact",
                    "Изменить контакт".into(),
                    t.text,
                    Box::new(move |s: &mut State, _tx: &mut rune::Tx| s.open_contacts()),
                ))
                .child(menu_item(
                    "pm-del-contact",
                    "Удалить контакт".into(),
                    Color::srgb_u8(0xFF, 0x5E, 0x55),
                    Box::new(move |s: &mut State, _tx: &mut rune::Tx| s.remove_user_contact(uid)),
                ))
                .child(menu_item(
                    "pm-gift",
                    "Отправить подарок".into(),
                    t.text,
                    Box::new(move |s: &mut State, _tx: &mut rune::Tx| s.open_gift_shop(uid)),
                ))
                .child(menu_item(
                    "pm-money",
                    "Деньги (GRAM)".into(),
                    tg_blue(),
                    Box::new(move |s: &mut State, _tx: &mut rune::Tx| {
                        s.open_wallet_send_to(wallet_addr.clone());
                    }),
                ))
                .child(menu_item(
                    "pm-secret",
                    "Начать секретный чат".into(),
                    t.text,
                    Box::new(move |s: &mut State, _tx: &mut rune::Tx| s.start_secret_chat(uid)),
                ))
                .child(menu_item(
                    "pm-protect",
                    if is_protected {
                        "Разрешить копирование"
                    } else {
                        "Запретить копирование"
                    }
                    .into(),
                    t.text,
                    Box::new(move |s: &mut State, _tx: &mut rune::Tx| {
                        s.toggle_protected_content(chat_id);
                    }),
                )),
        );
    }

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
    if let Some(note) = s
        .profile
        .user_full_profiles
        .get(&chat_id)
        .map(|p| p.note.as_str())
        .filter(|n| !n.is_empty())
    {
        content = content.child(bio_info_card(
            "profile-info-note",
            "Заметка",
            note,
            info_icon(tg_blue()),
            t,
        ));
    }
    if let Some(uid) = chat.user_id {
        let common = s.chat.groups_in_common.get(&uid);
        let mut cg_card = col()
            .key(format!("common-groups-{uid}"))
            .w_full()
            .px(14.0)
            .py(10.0)
            .gap(6.0)
            .radius(12.0)
            .fill(Color::srgb_u8(0x1C, 0x1E, 0x24))
            .child(
                row()
                    .w_full()
                    .center_y()
                    .justify_between()
                    .child(
                        text("Общие группы")
                            .font(TextStyle::new(12.0, 600.0))
                            .color(tg_blue()),
                    )
                    .child(
                        el().key(format!("common-load-{uid}"))
                            .role("button")
                            .label("Загрузить общие группы")
                            .px(8.0)
                            .h(22.0)
                            .radius(6.0)
                            .fill(tg_blue().alpha(0.18))
                            .center()
                            .on_press(move |s: &mut State| {
                                if let Some(td) = &s.td {
                                    td.get_groups_in_common(uid, 20);
                                }
                            })
                            .child(
                                text("Обновить")
                                    .font(TextStyle::new(10.5, 600.0))
                                    .color(tg_blue()),
                            ),
                    ),
            );
        if let Some(ids) = common {
            if ids.is_empty() {
                cg_card = cg_card.child(
                    text("Общих групп нет")
                        .font(TextStyle::new(11.5, 400.0))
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
                            .py(5.0)
                            .radius(7.0)
                            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                            .on_press(move |s: &mut State| {
                                s.select_chat(gcid_val);
                            })
                            .child(
                                text(gtitle)
                                    .font(TextStyle::new(12.5, 500.0))
                                    .color(t.text)
                                    .truncate(),
                            ),
                    );
                }
            }
        }
        content = content.child(cg_card);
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


mod actions;
mod cards;
mod gifts;
mod group;
mod icons;
mod tabs;

use self::actions::{action_btn, action_btn_tx};
use self::cards::{
    avatar_with_orbit_gifts, bio_info_card, format_birthdate_ru, format_gram_amount,
    format_phone, format_spaced_int, info_card,
};
use self::gifts::gifts_grid;
use self::group::chat_extra_sections;
use self::icons::{
    at_icon, back_icon, bell_icon, cake_icon, chat_icon, gift_icon, info_icon, phone_icon,
    search_icon,
};
use self::tabs::{files_list, links_list, media_grid, voice_list};
