//! Headless screenshot fixtures used exclusively via `--snap <path>.png --scene <name>`.
//! Never called during normal app startup.

use crate::state::{Screen, SettingsTab, State};
use crate::tdlib::{ChatFolderInfo, ChatMessage, ChatSummary, GiftItem, MeProfile, ReactionInfo};

pub const SCENES: &[(&str, fn(&mut State))] = &[
    ("auth", auth_scene),
    ("chats", demo_chats),
    ("search", search_scene),
    ("profile", profile_scene),
    ("gift", gift_scene),
    ("proxy", proxy_scene),
    ("settings", settings_scene),
    ("settings-list", settings_list_scene),
    ("notifications", notifications_scene),
    ("appearance", appearance_scene),
    ("chats-settings", chats_settings_scene),
    ("about", about_scene),
];

fn auth_scene(s: &mut State) {
    s.screen = Screen::AuthPhone;
    s.status_hint.clear();
}

fn search_scene(s: &mut State) {
    demo_chats(s);
    s.chat.chat_search_open = true;
    s.chat.chat_search_input = rune::TextEdit::new("Rune");
    s.chat.chat_search_matches = vec![10];
    s.chat.chat_search_index = 0;
}

fn profile_scene(s: &mut State) {
    demo_chats(s);
    s.profile.open = true;
}

fn gift_scene(s: &mut State) {
    demo_chats(s);
    s.profile.open = true;
    s.profile.selected_gift = Some(0);
}

fn proxy_scene(s: &mut State) {
    demo_chats(s);
    s.open_settings(SettingsTab::Proxy);
    s.proxy.active = Some("MTProto 127.0.0.1:1080".into());
    s.proxy.loaded = true;
}

fn settings_list_scene(s: &mut State) {
    demo_chats(s);
    s.settings.me = Some(MeProfile {
        id: 100,
        first_name: "Pavel".into(),
        last_name: "Durov".into(),
        username: "durov".into(),
        phone: "+7 999 000-00-00".into(),
        photo_file_id: None,
        photo_path: None,
    });
    s.settings.open = true;
    s.settings.tab = SettingsTab::Root;
}

fn settings_scene(s: &mut State) {
    demo_chats(s);
    let me = MeProfile {
        id: 100,
        first_name: "Pavel".into(),
        last_name: "Durov".into(),
        username: "durov".into(),
        phone: "+7 999 000-00-00".into(),
        photo_file_id: None,
        photo_path: None,
    };
    s.profile.user_full_profiles.insert(
        me.id,
        crate::tdlib::UserFullProfile {
            bio: "Нативный Telegram-клиент на Rust и Rune.".into(),
            birthdate: String::new(),
        },
    );
    s.settings.me = Some(me);
    s.settings.first_input = rune::TextEdit::new("Pavel");
    s.settings.last_input = rune::TextEdit::new("Durov");
    s.settings.username_input = rune::TextEdit::new("durov");
    s.settings.bio_input = rune::TextEdit::new("Rust + Rune + TDLib");
    s.settings.birth_input = rune::TextEdit::new("09.02.1984");
    s.settings.name_loaded = true;
    s.settings.username_loaded = true;
    s.settings.bio_loaded = true;
    s.settings.birth_loaded = true;
    s.settings.open = true;
    s.settings.tab = SettingsTab::Account;
}

fn about_scene(s: &mut State) {
    demo_chats(s);
    s.open_settings(SettingsTab::About);
}

fn notifications_scene(s: &mut State) {
    demo_chats(s);
    s.open_settings(SettingsTab::Notifications);
    for scope in crate::tdlib::NotifScope::ALL {
        s.settings.notifs.insert(
            scope.key().into(),
            crate::tdlib::ScopeNotif {
                mute_for: if scope == crate::tdlib::NotifScope::Groups {
                    2_147_483_647
                } else {
                    0
                },
                sound_id: -1,
                show_preview: scope != crate::tdlib::NotifScope::Channels,
                use_default_mute_stories: false,
                mute_stories: false,
                story_sound_id: -1,
                show_story_poster: true,
                disable_pinned_message_notifications: false,
                disable_mention_notifications: false,
            },
        );
    }
}

fn chats_settings_scene(s: &mut State) {
    demo_chats(s);
    s.open_settings(SettingsTab::Chats);
}

fn appearance_scene(s: &mut State) {
    demo_chats(s);
    s.open_settings(SettingsTab::Appearance);
}

fn demo_chats(s: &mut State) {
    s.screen = Screen::Ready;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(1_797_970_000);
    s.sidebar.folders = vec![
        ChatFolderInfo {
            id: 2,
            title: "Личные".into(),
        },
        ChatFolderInfo {
            id: 3,
            title: "Работа".into(),
        },
    ];
    s.sidebar.chats.insert(
        1,
        ChatSummary {
            id: 1,
            user_id: Some(100),
            supergroup_id: None,
            basic_group_id: None,
            title: "Pavel Durov".into(),
            last_message: "Rune выглядит очень бодро!".into(),
            last_message_id: 100,
            last_message_date: now - 240,
            last_message_outgoing: false,
            unread_count: 2,
            order: 300,
            is_pinned: true,
            folder_positions: std::collections::HashMap::from([(2, (300, true))]),
            last_read_outbox_message_id: 0,
            photo_file_id: None,
            photo_path: None,
        },
    );
    s.sidebar.chats.insert(
        2,
        ChatSummary {
            id: 2,
            user_id: None,
            supergroup_id: Some(200),
            basic_group_id: None,
            title: "RunaGram Dev".into(),
            last_message: "Закинул план по фичам в чат".into(),
            last_message_id: 13,
            last_message_date: now - 20,
            last_message_outgoing: true,
            unread_count: 0,
            order: 200,
            is_pinned: false,
            folder_positions: std::collections::HashMap::from([(3, (200, true))]),
            last_read_outbox_message_id: 13,
            photo_file_id: None,
            photo_path: None,
        },
    );
    s.sidebar.chats.insert(
        3,
        ChatSummary {
            id: 3,
            user_id: None,
            supergroup_id: Some(300),
            basic_group_id: None,
            title: "Rune Updates".into(),
            last_message: "perf: 40 новых коммитов за ночь".into(),
            last_message_id: 31,
            last_message_date: now - 3600,
            last_message_outgoing: true,
            unread_count: 5,
            order: 100,
            is_pinned: false,
            folder_positions: std::collections::HashMap::from([(3, (100, false))]),
            last_read_outbox_message_id: 0,
            photo_file_id: None,
            photo_path: None,
        },
    );
    s.chat.selected_chat = Some(2);
    s.profile.user_statuses.insert(100, "в сети".into());
    s.profile.user_statuses.insert(101, "в сети".into());
    s.profile.user_names.insert(100, "Pavel Durov".into());
    s.profile.user_bios
        .insert(101, "Нативный Telegram-клиент на Rust и Rune.".into());
    s.profile.group_full_profiles.insert(
        2,
        crate::tdlib::GroupFullProfile {
            description: "Нативный Telegram-клиент на Rust и Rune.".into(),
            member_count: 142,
        },
    );
    s.profile.gifts.insert(
        2,
        (
            3,
            vec![
                GiftItem {
                    title: "Plush Pepe".into(),
                    emoji: "🐸".into(),
                    star_count: 0,
                    number: 1024,
                    is_upgraded: true,
                    is_private: true,
                    date: 1_793_459_820,
                    text: String::new(),
                    sender_user_id: None,
                    sender_chat_id: None,
                    sticker_file_id: None,
                    sticker_path: None,
                    thumb_file_id: None,
                    thumb_path: None,
                },
                GiftItem {
                    title: "Star".into(),
                    emoji: "🎁".into(),
                    star_count: 50,
                    number: 0,
                    is_upgraded: false,
                    is_private: false,
                    date: 1_793_459_820,
                    text: "С релизом!".into(),
                    sender_user_id: Some(100),
                    sender_chat_id: None,
                    sticker_file_id: None,
                    sticker_path: None,
                    thumb_file_id: None,
                    thumb_path: None,
                },
                GiftItem {
                    title: "Durov Cap".into(),
                    emoji: "🧢".into(),
                    star_count: 0,
                    number: 42,
                    is_upgraded: true,
                    is_private: true,
                    date: 1_793_459_820,
                    text: String::new(),
                    sender_user_id: None,
                    sender_chat_id: None,
                    sticker_file_id: None,
                    sticker_path: None,
                    thumb_file_id: None,
                    thumb_path: None,
                },
            ],
        ),
    );
    s.chat.chat_actions.insert(1, "печатает…".into());
    s.chat.pinned_messages.insert(
        2,
        ChatMessage {
            id: 10,
            chat_id: 2,
            sender_user_id: Some(100),
            sender_chat_id: None,
            text: "Релиз RunaGram переехал на Rune!".into(),
            date: now - 86_400,
            is_outgoing: false,
            photo_file_id: None,
            photo_path: None,
            media_kind: None,
            file_name: None,
            file_size: None,
            duration: None,
            reply_to_message_id: None,
            reactions: Vec::new(),
        },
    );
    s.chat.messages.insert(
        2,
        vec![
            ChatMessage {
                id: 10,
                chat_id: 2,
                sender_user_id: Some(100),
                sender_chat_id: None,
                text: "Погнали переписывать TelegGo на Rune?".into(),
                date: now - 86_400,
                is_outgoing: false,
                photo_file_id: None,
                photo_path: None,
                media_kind: None,
                file_name: None,
                file_size: None,
                duration: None,
                reply_to_message_id: None,
                reactions: vec![ReactionInfo {
                    emoji: "🔥".into(),
                    count: 3,
                    is_chosen: true,
                }],
            },
            ChatMessage {
                id: 11,
                chat_id: 2,
                sender_user_id: None,
                sender_chat_id: None,
                text: "Уже собрали базовый shell с TDLib и headless-снепшотами!".into(),
                date: now - 120,
                is_outgoing: true,
                photo_file_id: None,
                photo_path: None,
                media_kind: None,
                file_name: None,
                file_size: None,
                duration: None,
                reply_to_message_id: Some(10),
                reactions: vec![
                    ReactionInfo {
                        emoji: "👍".into(),
                        count: 2,
                        is_chosen: true,
                    },
                    ReactionInfo {
                        emoji: "❤️".into(),
                        count: 1,
                        is_chosen: false,
                    },
                ],
            },
            ChatMessage {
                id: 12,
                chat_id: 2,
                sender_user_id: Some(100),
                sender_chat_id: None,
                text: "План по фичам".into(),
                date: now - 30,
                is_outgoing: false,
                photo_file_id: None,
                photo_path: None,
                media_kind: Some("document".into()),
                file_name: Some("runagram-roadmap.pdf".into()),
                file_size: Some(2_458_624),
                duration: None,
                reply_to_message_id: None,
                reactions: Vec::new(),
            },
            ChatMessage {
                id: 13,
                chat_id: 2,
                sender_user_id: None,
                sender_chat_id: None,
                text: "Закинул план по фичам в чат".into(),
                date: now - 20,
                is_outgoing: true,
                photo_file_id: None,
                photo_path: None,
                media_kind: None,
                file_name: None,
                file_size: None,
                duration: None,
                reply_to_message_id: None,
                reactions: Vec::new(),
            },
        ],
    );
    s.rebuild_chat_order();
}
