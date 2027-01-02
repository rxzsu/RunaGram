//! Headless screenshot fixtures used exclusively via `--snap <path>.png --scene <name>`.
//! Never called during normal app startup.

use crate::state::{
    ChecklistDraft, ContactDraft, LocationDraft, PollDraft, Screen, SettingsTab, State,
};
use crate::tdlib::{
    ChatBoostItem, ChatFolderInfo, ChatMessage, ChatSummary, ChecklistTaskItem,
    CommentSenderItem, GiftItem, MeProfile, MessageExtra, ProfileTab, ReactionInfo,
};
use rune::TextEdit;

pub type SceneFn = fn(&mut State);
pub const SCENES: &[(&str, SceneFn)] = &[
    ("auth", auth_scene),
    ("chats", demo_chats),
    ("search", search_scene),
    ("profile", profile_scene),
    ("gift", gift_scene),
    ("proxy", proxy_scene),
    ("settings", settings_scene),
    ("settings-list", settings_list_scene),
    ("settings-search", settings_search_scene),
    ("notifications", notifications_scene),
    ("appearance", appearance_scene),
    ("chats-settings", chats_settings_scene),
    ("privacy", privacy_scene),
    ("devices", devices_scene),
    ("data", data_scene),
    ("stars", stars_scene),
    ("accounts", accounts_scene),
    ("video", video_scene),
    ("channel-profile", channel_profile_scene),
    ("group-edit", group_edit_scene),
    ("about", about_scene),
    ("about-update", about_update_scene),
    ("about-progress", about_progress_scene),
    ("voice-recording", voice_recording_scene),
    ("offline", offline_scene),
    ("proxy-down", proxy_down_scene),
    ("voice-player", voice_player_scene),
    ("forum", forum_scene),
    ("attach-menu", attach_menu_scene),
    ("poll-modal", poll_modal_scene),
    ("checklist-modal", checklist_modal_scene),
    ("location-modal", location_modal_scene),
    ("contact-modal", contact_modal_scene),
    ("new-cards", new_cards_scene),
    ("channel-settings", channel_settings_scene),
    ("saved-messages", saved_messages_scene),
    ("channel-edit", channel_edit_scene),
    ("channel-monetization", channel_monetization_scene),
];

fn offline_scene(s: &mut State) {
    demo_chats(s);
    s.note_connection(crate::tdlib::ConnectionStatus::WaitingForNetwork);
    s.connection_attempts = 2;
}

fn proxy_down_scene(s: &mut State) {
    demo_chats(s);
    s.note_connection(crate::tdlib::ConnectionStatus::ConnectingToProxy);
    s.connection_attempts = 1;
    s.proxy.status = "Не удалось применить прокси: proxy not responding".into();
    s.proxy.status_is_error = true;
}

fn forum_scene(s: &mut State) {
    demo_chats(s);
    let Some(mut chat) = s.sidebar.chats.get(&2).cloned() else {
        return;
    };
    chat.id = 4;
    chat.title = "тто ФОРУМ".into();
    chat.user_id = None;
    chat.supergroup_id = Some(400);
    chat.is_channel = false;
    chat.is_forum = true;
    chat.unread_count = 0;
    chat.last_message = "Последнее сообщение в теме".into();
    s.sidebar.chats.insert(4, chat);
    let now = 1_798_470_000i64;
    let mk = |id: i32, name: &str, color: i32, unread: i32, last: &str, date: i64, pinned: bool, closed: bool, muted: bool| {
        crate::tdlib::ForumTopicItem {
            chat_id: 4,
            id,
            name: name.into(),
            icon_color: color,
            icon_emoji_id: 0,
            is_general: id == 1,
            is_closed: closed,
            is_pinned: pinned,
            order: (100 - id) as i64,
            unread_count: unread,
            unread_mention_count: if unread > 0 { 1 } else { 0 },
            is_muted: muted,
            last_message: last.into(),
            last_message_date: date,
            last_message_outgoing: false,
            last_message_sender_id: Some(100 + (id as i64 % 4)),
            last_message_entities: Vec::new(),
        }
    };
    s.forum.topics.insert(
        4,
        vec![
            mk(1, "FAQ", 0x6FB9F0, 0, "Частые вопросы | TikTok You FAQ: Частые вопросы пере…", now - 86_400 * 12, true, false, false),
            mk(2, "Новости", 0xE887AD, 0, "Сделаем пропуск рекламы в TikTok You точнее вм…", now - 3600 * 3, true, false, true),
            mk(3, "Обновления", 0x89B4F8, 0, "TikTok You 5.3 (48.2.4) Наш форум Ответы на ч…", now - 3600 * 5, false, false, false),
            mk(4, "Оффтоп", 0x6BCB97, 30717, "Какой нахуй ирис", now - 1800, false, false, false),
            mk(5, "Добро пожаловать", 0x9E8DFF, 599, "Добро пожаловать, grechka! Открой помо…", now - 2000, false, false, false),
            mk(6, "Творчество", 0x54C7C7, 31, "Verity You", now - 2600, false, false, false),
            mk(7, "Мемы и кеки", 0xF28C76, 89, "Фотография", now - 3400, false, false, false),
            mk(8, "Предложения", 0x7A9BF5, 14, "Топик «Предложения» закрыт, теперь предложить свою…", now - 5000, false, true, false),
        ],
    );
    s.forum.loaded.insert(4);
    s.chat.selected_chat = Some(4);
    s.profile.open = false;
}

fn voice_player_scene(s: &mut State) {
    demo_chats(s);
    s.chat.selected_chat = Some(2);
    let fixture = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("vendor/rune/crates/rune/tests/fixtures/sine-opus.ogg");
    let msg_id = 901;
    s.chat.messages.entry(2).or_default().push(ChatMessage {
        video_file_id: None,
        video_path: None,
        id: msg_id,
        chat_id: 2,
        topic_id: 0,
        thread_id: 0,
        sender_user_id: None,
        sender_chat_id: None,
        text: String::new(),
        date: 1_798_470_000,
        edit_date: 0,
        is_outgoing: true,
        photo_file_id: None,
        photo_path: None,
        media_kind: Some("voice".into()),
        file_name: None,
        file_size: None,
        duration: Some(9),
        reply_to_message_id: None,
        reactions: Vec::new(),
        entities: Vec::new(),
        link_preview: None,
        voice_file_id: None,
        voice_path: Some(fixture.clone()),
        waveform: vec![8, 18, 28, 14, 22, 30, 12, 20, 26, 10, 18, 24],
        sticker_file_id: None,
        sticker_path: None,
        sticker_is_tgs: false,
            sticker_set_id: None,
        view_count: 0,
        forward_count: 0,
        reply_count: 0,
        recent_replier_ids: Vec::new(),
        author_signature: String::new(),
        media_album_id: 0,
        gift_info: None,
        ton_transfer: None,
        poll: None,
        extra: None,
        forward_origin: None,
        reply_markup: Vec::new(),
        reply_keyboard: Vec::new(),
        rich_tables: Vec::new(),
        rich_partial: false,
        has_spoiler: false,
        self_destruct_seconds: 0,
        via_bot_user_id: 0,
        is_content_opened: true,
    });
    if let Ok(clip) = rune::AudioClip::from_file(&fixture)
        && let Ok(p) = rune::AudioClipPlayer::open_silent(clip)
    {
        p.set_looping(false);
        s.media.active_voice = Some((2, msg_id, p));
    }
}

fn voice_recording_scene(s: &mut State) {
    demo_chats(s);
    s.start_voice_recording();
}

fn channel_profile_scene(s: &mut State) {
    demo_chats(s);
    s.chat.selected_chat = Some(3);
    s.profile.open = true;
    s.profile.profile_tab = ProfileTab::Media;
}

fn group_edit_scene(s: &mut State) {
    profile_scene(s);
    s.profile.profile_tab = ProfileTab::Media;
    s.profile.group_edit_open = true;
    s.profile.group_members_open = true;
}

fn video_scene(s: &mut State) {
    demo_chats(s);
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("vendor/rune/crates/rune/tests/fixtures/rgbw.mp4");
    let player = rune::Player::file(path.clone());
    player.set_muted(true);
    player.set_looping(true);
    player.play();
    s.video_overlay = Some(crate::state::VideoOverlay {
        chat_id: 2,
        message_id: 14,
        file_id: 99001,
        file_path: Some(path),
        player: Some(player),
        waiting: false,
        scrub_target: None,
        scrub_origin: None,
        last_time: 0.0,
        last_duration: 0.0,
        last_playing: true,
        last_muted: true,
        last_status: String::new(),
        last_activity: std::time::Instant::now(),
    });
}

fn accounts_scene(s: &mut State) {
    demo_chats(s);
    s.accounts_open = true;
}

fn auth_scene(s: &mut State) {
    s.screen = Screen::AuthPhone;
    s.status_hint.clear();
    s.auth.phone = rune::TextEdit::new("+7-999-123-45-67");
    s.accounts = vec![
        crate::state::AccountSlot {
            id: 9101,
            slot: 2,
            td: None,
            ui: crate::state::AccountUi::default(),
            pending: std::collections::VecDeque::new(),
            meta: crate::state::AccountMeta::default(),
            connection: crate::tdlib::ConnectionStatus::Connecting,
            ready: false,
            pending_remove: false,
        },
        crate::state::AccountSlot {
            id: 9102,
            slot: 0,
            td: None,
            ui: crate::state::AccountUi::default(),
            pending: std::collections::VecDeque::new(),
            meta: crate::state::AccountMeta {
                first_name: "Pavel".into(),
                last_name: "Durov".into(),
                username: "durov".into(),
                phone: "+7 999 000-00-00".into(),
                photo_file_id: None,
                photo_path: None,
            },
            connection: crate::tdlib::ConnectionStatus::Ready,
            ready: true,
            pending_remove: false,
        },
    ];
    s.active = 0;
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
    s.profile.profile_tab = ProfileTab::Media;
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
    s.settings.bool_options.insert("prefer_ipv6".into(), true);
    s.settings.bool_options.insert("use_pfs".into(), false);
    s.settings.bool_options.insert("use_quick_ack".into(), true);
}

fn settings_list_scene(s: &mut State) {
    demo_chats(s);
    s.settings.me = Some(MeProfile {
        id: 100,
        first_name: "Pavel".into(),
        last_name: "Durov".into(),
        username: "durov".into(),
        active_usernames: vec!["durov".into(), "pavel".into()],
        disabled_usernames: vec!["old_durov".into()],
        collectible_usernames: vec!["pavel".into()],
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
        active_usernames: vec!["durov".into(), "pavel".into()],
        disabled_usernames: vec!["old_durov".into()],
        collectible_usernames: vec!["pavel".into()],
        phone: "+7 999 000-00-00".into(),
        photo_file_id: None,
        photo_path: None,
    };
    s.profile.user_full_profiles.insert(
        me.id,
        crate::tdlib::UserFullProfile {
            bio: "Нативный Telegram-клиент на Rust и Rune.".into(),
            birthdate: String::new(),
            ..Default::default()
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

fn settings_search_scene(s: &mut State) {
    settings_scene(s);
    s.settings.query = rune::TextEdit::new("уведомл");
}

fn about_scene(s: &mut State) {
    demo_chats(s);
    s.open_settings(SettingsTab::About);
}

fn about_update_scene(s: &mut State) {
    demo_chats(s);
    s.open_settings(SettingsTab::About);
    let manifest = crate::updater::UpdateManifest {
        version: "0.2.2".into(),
        tag: "v0.2.2".into(),
        exe_url: "https://github.com/rxzsu/RunaGram/releases/download/v0.2.2/runagram.exe".into(),
        exe_sha256: "0".repeat(64),
        exe_size: 18_874_368,
        tdlib_sha256: "0".repeat(64),
        setup_url: String::new(),
        setup_sha256: String::new(),
        chunk_size: crate::updater::DEFAULT_CHUNK_SIZE,
        chunks: vec![],
    };
    s.settings.updater.status = "Доступно обновление v0.2.2".into();
    s.settings.updater.plan = Some(crate::updater::UpdatePlan {
        manifest,
        need_full_setup: false,
        changed_chunks: 9,
        total_chunks: 72,
        download_bytes: 2_359_296,
        full_bytes: 18_874_368,
    });
}

fn about_progress_scene(s: &mut State) {
    about_update_scene(s);
    s.settings.updater.downloading = true;
    s.settings.updater.status = "Дельта-загрузка изменённых блоков…".into();
    s.settings.updater.progress_done = 1_572_864;
    s.settings.updater.progress_total = 2_359_296;
}

fn notifications_scene(s: &mut State) {
    demo_chats(s);
    s.open_settings(SettingsTab::Notifications);
    s.settings.sounds = vec![
        crate::tdlib::SavedSound {
            id: 1001,
            title: "Стандартный".into(),
        },
        crate::tdlib::SavedSound {
            id: 1002,
            title: "Мягкий".into(),
        },
    ];
    s.settings.sounds_loaded = true;
    s.settings
        .bool_options
        .insert("disable_contact_registered_notifications".into(), false);
    s.settings
        .bool_options
        .insert("disable_sent_scheduled_message_notifications".into(), true);
    for scope in crate::tdlib::NotifScope::ALL {
        s.settings.notifs.insert(
            scope.key().into(),
            crate::tdlib::ScopeNotif {
                mute_for: if scope == crate::tdlib::NotifScope::Groups {
                    2_147_483_647
                } else {
                    0
                },
                sound_id: if scope == crate::tdlib::NotifScope::Groups {
                    1001
                } else {
                    -1
                },
                show_preview: scope != crate::tdlib::NotifScope::Channels,
                use_default_mute_stories: false,
                mute_stories: false,
                story_sound_id: if scope == crate::tdlib::NotifScope::Channels {
                    0
                } else {
                    -1
                },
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
    s.settings.archive.archive_and_mute_new_chats_from_unknown_users = true;
    s.settings.archive.keep_unmuted_chats_archived = false;
    s.settings.archive.keep_chats_from_folders_archived = true;
    s.settings.archive_loaded = true;
    s.settings.default_auto_delete = 7 * 86_400;
    s.settings.auto_delete_loaded = true;
    s.settings.default_reaction = "🔥".into();
    s.settings.folder_tags_enabled = true;
}

fn privacy_scene(s: &mut State) {
    demo_chats(s);
    s.open_settings(SettingsTab::Privacy);
    use crate::tdlib::{PrivacyKind, PrivacyMode};
    for kind in PrivacyKind::ALL {
        let mode = match kind {
            PrivacyKind::ShowPhoneNumber | PrivacyKind::ShowBirthdate => PrivacyMode::Nobody,
            PrivacyKind::ShowStatus
            | PrivacyKind::ShowProfilePhoto
            | PrivacyKind::AllowCalls
            | PrivacyKind::AllowPeerToPeerCalls => PrivacyMode::Contacts,
            _ => PrivacyMode::Everyone,
        };
        s.settings
            .privacy
            .insert(kind.key().to_string(), mode);
    }
    s.settings.read_date = true;
    s.settings.read_date_loaded = true;
    s.settings.allow_new_chats = false;
    s.settings.new_chats_loaded = true;
    s.settings.account_ttl_days = 180;
    s.settings.account_ttl_loaded = true;
    s.chat.password_state = Some(crate::tdlib::PasswordStateInfo {
        has_password: true,
        password_hint: "моя подсказка".into(),
        has_recovery_email: true,
        login_email_pattern: String::new(),
    });
    s.settings.blocked_senders = vec![
        crate::tdlib::BlockedSenderInfo { is_user: true, id: 42 },
        crate::tdlib::BlockedSenderInfo { is_user: false, id: -100123456 },
    ];
    s.settings.blocked_senders_loaded = true;
    s.settings.connected_websites = vec![crate::tdlib::ConnectedWebsiteInfo {
        id: 7,
        domain: "web.telegram.org".into(),
        browser: "Edge".into(),
        platform: "Windows".into(),
        ip_address: "95.165.0.1".into(),
        location: "Москва, Россия".into(),
        log_in_date: 1_797_900_000,
        last_active_date: 1_797_970_000,
    }];
    s.settings.connected_websites_loaded = true;
}

fn devices_scene(s: &mut State) {
    demo_chats(s);
    s.open_settings(SettingsTab::Devices);
    s.settings.sessions = vec![
        crate::tdlib::SessionInfo {
            id: 1,
            is_current: true,
            is_unconfirmed: false,
            can_accept_calls: true,
            can_accept_secret_chats: true,
            is_official_application: false,
            app_name: "RunaGram".into(),
            app_version: env!("CARGO_PKG_VERSION").into(),
            device_model: "Desktop".into(),
            platform: "Windows".into(),
            system_version: "11".into(),
            ip_address: "127.0.0.1".into(),
            location: "Москва, Россия".into(),
            log_in_date: 1_797_100_000,
            last_active_date: 1_797_970_000,
        },
        crate::tdlib::SessionInfo {
            id: 2,
            is_current: false,
            is_unconfirmed: false,
            can_accept_calls: true,
            can_accept_secret_chats: false,
            is_official_application: true,
            app_name: "Telegram".into(),
            app_version: "11.5".into(),
            device_model: "iPhone 15 Pro".into(),
            platform: "iOS".into(),
            system_version: "18.1".into(),
            ip_address: "95.165.0.1".into(),
            location: "Москва, Россия".into(),
            log_in_date: 1_796_800_000,
            last_active_date: 1_797_950_000,
        },
        crate::tdlib::SessionInfo {
            id: 3,
            is_current: false,
            is_unconfirmed: true,
            can_accept_calls: false,
            can_accept_secret_chats: false,
            is_official_application: true,
            app_name: "Telegram Android".into(),
            app_version: "11.4".into(),
            device_model: "Pixel 8".into(),
            platform: "Android".into(),
            system_version: "15".into(),
            ip_address: "31.170.0.2".into(),
            location: "Санкт-Петербург, Россия".into(),
            log_in_date: 1_797_850_000,
            last_active_date: 1_797_900_000,
        },
        crate::tdlib::SessionInfo {
            id: 4,
            is_current: false,
            is_unconfirmed: false,
            can_accept_calls: true,
            can_accept_secret_chats: true,
            is_official_application: true,
            app_name: "Telegram Desktop".into(),
            app_version: "5.9".into(),
            device_model: "PC".into(),
            platform: "Linux".into(),
            system_version: "6.8".into(),
            ip_address: "188.170.0.3".into(),
            location: "Казань, Россия".into(),
            log_in_date: 1_795_000_000,
            last_active_date: 1_797_800_000,
        },
    ];
    s.settings.sessions_loaded = true;
    s.settings.inactive_ttl_days = 180;
}

fn stars_scene(s: &mut State) {
    demo_chats(s);
    s.settings.open = true;
    s.settings.tab = crate::state::SettingsTab::Stars;
    s.settings.star_count = 253;
    s.settings.nanostar_count = 400_000_000;
    s.settings.star_count_loaded = true;
    s.settings.star_txs_loaded = true;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    s.settings.star_txs = vec![
        crate::tdlib::StarTransactionItem {
            id: "1".into(),
            star_count: 150,
            nanostar_count: 0,
            date: now - 300,
            label: "Подарок Вам".into(),
            is_refund: false,
            peer_user_id: 0,
            peer_chat_id: 0,
            title_is_action: false,
        },
        crate::tdlib::StarTransactionItem {
            id: "2".into(),
            star_count: -50,
            nanostar_count: 0,
            date: now - 900,
            label: "Подарок".into(),
            is_refund: false,
            peer_user_id: 0,
            peer_chat_id: 0,
            title_is_action: false,
        },
        crate::tdlib::StarTransactionItem {
            id: "3".into(),
            star_count: -1,
            nanostar_count: 0,
            date: now - 3600,
            label: "Покупка в приложении".into(),
            is_refund: false,
            peer_user_id: 0,
            peer_chat_id: 0,
            title_is_action: false,
        },
    ];
    s.settings.star_subs = vec![crate::tdlib::StarSubscriptionItem {
        id: "s1".into(),
        chat_id: -100,
        expiration_date: now + 86400 * 30,
        is_canceled: true,
        star_count: 100,
    }];
}

fn data_scene(s: &mut State) {
    demo_chats(s);
    s.open_settings(SettingsTab::Data);
    use crate::tdlib::{AutoDownload, AutoDownloadPresets};
    let preset = |enabled: bool, videos: bool, audio: bool, stories: bool, less: bool| AutoDownload {
        is_auto_download_enabled: enabled,
        max_photo_file_size: 10 * 1024 * 1024,
        max_video_file_size: 100 * 1024 * 1024,
        max_other_file_size: 50 * 1024 * 1024,
        video_upload_bitrate: 1_500_000,
        preload_large_videos: videos,
        preload_next_audio: audio,
        preload_stories: stories,
        use_less_data_for_calls: less,
    };
    s.settings.auto_download = AutoDownloadPresets {
        low: preset(true, false, false, false, true),
        medium: preset(true, true, true, false, false),
        high: preset(true, true, true, true, false),
    };
    s.settings.auto_download_loaded = true;
    s.settings
        .bool_options
        .insert("use_storage_optimizer".into(), true);
    s.settings
        .bool_options
        .insert("disable_persistent_network_statistics".into(), false);
    s.settings.autosave = crate::tdlib::AutosaveSettings {
        private_chat_settings: crate::tdlib::ScopeAutosave {
            autosave_photos: true,
            autosave_videos: true,
            max_video_file_size: 20 * 1024 * 1024,
        },
        group_settings: crate::tdlib::ScopeAutosave {
            autosave_photos: true,
            autosave_videos: false,
            max_video_file_size: 10 * 1024 * 1024,
        },
        channel_settings: crate::tdlib::ScopeAutosave {
            autosave_photos: false,
            autosave_videos: false,
            max_video_file_size: 5 * 1024 * 1024,
        },
        exceptions_count: 3,
    };
    s.settings.autosave_loaded = true;
    s.settings.network_stats = Some(crate::tdlib::NetworkStats {
        since_date: 1_795_000_000,
        sent_bytes: 184 * 1024 * 1024,
        received_bytes: 1_420 * 1024 * 1024,
        call_duration_secs: 5400.0,
    });
    s.settings.storage_stats = Some((482 * 1024 * 1024, 1284));
}

fn appearance_scene(s: &mut State) {
    demo_chats(s);
    s.open_settings(SettingsTab::Appearance);
    s.settings
        .bool_options
        .insert("disable_animated_emoji".into(), false);
    s.settings.custom_accents = vec![
        crate::tdlib::AccentSwatch {
            id: 7,
            rgb: 0x7C_5C_FF,
        },
        crate::tdlib::AccentSwatch {
            id: 8,
            rgb: 0xFF_7A_45,
        },
        crate::tdlib::AccentSwatch {
            id: 9,
            rgb: 0x20_B8_A6,
        },
    ];
}

fn channel_settings_scene(s: &mut State) {
    demo_chats(s);
    s.chat.selected_chat = Some(3);
    s.profile.open = true;
    s.profile.group_edit_open = true;
    if let Some(m) = s.profile.group_meta.get_mut(&3) {
        m.status = "creator".into();
        m.can_change_info = true;
        m.sign_messages = true;
    }
    if let Some(g) = s.profile.group_full_profiles.get_mut(&3) {
        g.is_all_history_available = true;
        g.can_toggle_aggressive_anti_spam = true;
        g.linked_chat_id = Some(2);
    }
    s.profile.chat_boosts.insert(
        3,
        vec![
            ChatBoostItem {
                user_id: 100,
                count: 2,
                source: "premium".into(),
                expiration_date: 0,
            },
            ChatBoostItem {
                user_id: 101,
                count: 1,
                source: "gift".into(),
                expiration_date: 0,
            },
        ],
    );
    s.profile.chat_boost_total.insert(3, 3);
    s.profile.comment_senders = vec![
        CommentSenderItem {
            kind: "user".into(),
            id: 1,
        },
        CommentSenderItem {
            kind: "chat".into(),
            id: 3,
        },
    ];
}

fn attach_menu_scene(s: &mut State) {
    demo_chats(s);
    s.chat.attach_menu_open = true;
    s.chat.attach_bots = vec![
        crate::tdlib::AttachBotItem {
            bot_user_id: 501,
            name: "TestAttach".into(),
            is_added: true,
            request_write_access: false,
            show_in_attachment_menu: true,
            icon_file_id: None,
            icon_path: None,
        },
        crate::tdlib::AttachBotItem {
            bot_user_id: 502,
            name: "Walt".into(),
            is_added: true,
            request_write_access: true,
            show_in_attachment_menu: true,
            icon_file_id: None,
            icon_path: None,
        },
    ];
}

fn saved_messages_scene(s: &mut State) {
    demo_chats(s);
    s.settings.me = Some(MeProfile {
        id: 100,
        first_name: "Pavel".into(),
        last_name: "Durov".into(),
        username: "durov".into(),
        active_usernames: vec!["durov".into(), "pavel".into()],
        disabled_usernames: vec!["old_durov".into()],
        collectible_usernames: vec!["pavel".into()],
        phone: "+7 999 000-00-00".into(),
        photo_file_id: None,
        photo_path: None,
    });
    s.chat.selected_chat = Some(1);
    s.chat.saved_tab = 0;
    s.profile.open = false;
}

fn channel_edit_scene(s: &mut State) {
    demo_chats(s);
    s.chat.selected_chat = Some(3);
    if let Some(m) = s.profile.group_meta.get_mut(&3) {
        m.status = "creator".into();
        m.can_change_info = true;
        m.has_automatic_translation = true;
        m.has_direct_messages_group = false;
    }
    if let Some(g) = s.profile.group_full_profiles.get_mut(&3) {
        g.linked_chat_id = Some(2);
        g.member_count = 150;
        g.admin_count = 3;
        g.banned_count = 12;
    }
    s.profile.group_title_input = rune::TextEdit::new("Rune Updates");
    s.profile.group_desc_input =
        rune::TextEdit::new("Свежее из мира Rune и анонсы релизов.");
    s.profile.group_username_input = rune::TextEdit::new("rune_updates");
    s.profile.channel_edit_open = true;
    s.profile.open = true;
}

fn channel_monetization_scene(s: &mut State) {
    demo_chats(s);
    s.chat.selected_chat = Some(3);
    if let Some(m) = s.profile.group_meta.get_mut(&3) {
        m.status = "creator".into();
        m.can_change_info = true;
    }
    let labels: Vec<String> = (1..=20).map(|d| format!("дек. {d}")).collect();
    let mut values = vec![0.0; 20];
    values[0] = 11.0;
    values[1] = 11.0;
    values[5] = 3.0;
    values[11] = 4.0;
    values[18] = 2.0;
    s.profile.star_revenue.insert(
        3,
        crate::tdlib::StarRevenueInfo {
            graph: Some(crate::tdlib::StatGraph {
                labels,
                series: vec![crate::tdlib::StatGraphSeries {
                    label: "Stars".into(),
                    color_hex: "#FFC83D".into(),
                    values,
                }],
                is_stacked_bar: false,
                is_step: false,
            }),
            status: crate::tdlib::StarRevenueStatusInfo {
                total_stars: 22,
                total_nano: 0,
                current_stars: 22,
                current_nano: 0,
                available_stars: 22,
                available_nano: 0,
                withdrawal_enabled: true,
                next_withdrawal_in: 0,
            },
            usd_rate: 0.0127,
        },
    );
    s.profile.user_names.insert(100, "Pavel Durov".into());
    s.profile.user_names.insert(101, "Alex".into());
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(1_797_970_000);
    s.profile.channel_star_txs.insert(
        3,
        vec![
            crate::tdlib::StarTransactionItem {
                id: "tx1".into(),
                star_count: 15,
                nanostar_count: 0,
                date: now - 3600,
                label: "Покупка медиаконтента".into(),
                is_refund: false,
                peer_user_id: 100,
                peer_chat_id: 0,
                title_is_action: true,
            },
            crate::tdlib::StarTransactionItem {
                id: "tx2".into(),
                star_count: 7,
                nanostar_count: 0,
                date: now - 7200,
                label: "Звёздная реакция".into(),
                is_refund: false,
                peer_user_id: 101,
                peer_chat_id: 0,
                title_is_action: false,
            },
        ],
    );
    s.profile.chat_revenue.insert(
        3,
        crate::tdlib::ChatRevenueInfo {
            graph: None,
            by_hour_graph: None,
            amount: crate::tdlib::ChatRevenueAmountInfo {
                cryptocurrency: "TON".into(),
                total_amount: 1_500_000_000,
                balance_amount: 500_000_000,
                available_amount: 500_000_000,
                withdrawal_enabled: false,
            },
            usd_rate: 5.2,
        },
    );
    s.profile.chat_revenue_txs.insert(
        3,
        vec![crate::tdlib::ChatRevenueTxItem {
            cryptocurrency: "TON".into(),
            amount: 500_000_000,
            label: "Доход от рекламы (спонсорские посты)".into(),
        }],
    );
    s.profile.stats_open = true;
    s.profile.stats_tab = 2;
    s.profile.open = true;
}

fn poll_modal_scene(s: &mut State) {
    demo_chats(s);
    let mut d = PollDraft::new();
    d.question = TextEdit::new("Какой UI-фреймворк использует RunaGram?");
    d.options = vec![
        TextEdit::new("Rune"),
        TextEdit::new("Skia"),
        TextEdit::new("Qt"),
    ];
    d.quiz = true;
    d.correct = Some(0);
    d.explanation = TextEdit::new("Интерфейс рисуется на GPU через Rune.");
    s.chat.poll_draft = Some(d);
}

fn checklist_modal_scene(s: &mut State) {
    demo_chats(s);
    let mut d = ChecklistDraft::new();
    d.title = TextEdit::new("План релиза");
    d.tasks = vec![
        TextEdit::new("Собрать установщик"),
        TextEdit::new("Проверить обновление"),
        TextEdit::new("Опубликовать релиз"),
    ];
    s.chat.checklist_draft = Some(d);
}

fn location_modal_scene(s: &mut State) {
    demo_chats(s);
    s.chat.location_draft = Some(LocationDraft {
        lat: TextEdit::new("55.7558"),
        lon: TextEdit::new("37.6173"),
    });
}

fn contact_modal_scene(s: &mut State) {
    demo_chats(s);
    s.chat.contact_draft = Some(ContactDraft {
        phone: TextEdit::new("+7 999 000-00-00"),
        first: TextEdit::new("Pavel"),
        last: TextEdit::new("Durov"),
    });
}

fn demo_extra_card(
    template: &ChatMessage,
    id: i64,
    now: i64,
    kind: &str,
    extra: MessageExtra,
) -> ChatMessage {
    let mut m = template.clone();
    m.id = id;
    m.chat_id = 2;
    m.sender_user_id = Some(100);
    m.sender_chat_id = None;
    m.is_outgoing = false;
    m.text = String::new();
    m.media_kind = Some(kind.to_string());
    m.extra = Some(extra);
    m.reactions = Vec::new();
    m.entities = Vec::new();
    m.reply_to_message_id = None;
    m.link_preview = None;
    m.date = now;
    m
}

fn new_cards_scene(s: &mut State) {
    demo_chats(s);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(1_797_970_000);
    let Some(template) = s.chat.messages.get(&2).and_then(|l| l.first().cloned()) else {
        return;
    };
    let cards = vec![
        demo_extra_card(
            &template,
            9001,
            now - 40,
            "location",
            MessageExtra::Location {
                latitude: 55.7558,
                longitude: 37.6173,
                title: "Кремль".into(),
                address: "Москва, Красная площадь".into(),
            },
        ),
        demo_extra_card(
            &template,
            9002,
            now - 30,
            "contact",
            MessageExtra::Contact {
                phone_number: "+7 999 000-00-00".into(),
                first_name: "Pavel".into(),
                last_name: "Durov".into(),
                user_id: 100,
            },
        ),
        demo_extra_card(
            &template,
            9003,
            now - 20,
            "dice",
            MessageExtra::Dice {
                emoji: "🎲".into(),
                value: 6,
            },
        ),
        demo_extra_card(
            &template,
            9004,
            now - 10,
            "checklist",
            MessageExtra::Checklist {
                title: "План релиза".into(),
                tasks: vec![
                    ChecklistTaskItem {
                        text: "Собрать установщик".into(),
                        done: true,
                    },
                    ChecklistTaskItem {
                        text: "Проверить обновление".into(),
                        done: true,
                    },
                    ChecklistTaskItem {
                        text: "Опубликовать релиз".into(),
                        done: false,
                    },
                ],
            },
        ),
    ];
    s.chat.messages.insert(2, cards);
}

fn demo_chats(s: &mut State) {
    s.screen = Screen::Ready;
    s.accounts = vec![
        crate::state::AccountSlot {
            id: 9001,
            slot: 0,
            td: None,
            ui: crate::state::AccountUi::default(),
            pending: std::collections::VecDeque::new(),
            meta: crate::state::AccountMeta {
                first_name: "Pavel".into(),
                last_name: "Durov".into(),
                username: "durov".into(),
                phone: "+7 999 000-00-00".into(),
                photo_file_id: None,
                photo_path: None,
            },
            connection: crate::tdlib::ConnectionStatus::Ready,
            ready: true,
            pending_remove: false,
        },
        crate::state::AccountSlot {
            id: 9002,
            slot: 1,
            td: None,
            ui: crate::state::AccountUi::default(),
            pending: std::collections::VecDeque::new(),
            meta: crate::state::AccountMeta {
                first_name: "Мария".into(),
                last_name: "Иванова".into(),
                username: "maria".into(),
                phone: "+7 999 111-22-33".into(),
                photo_file_id: None,
                photo_path: None,
            },
            connection: crate::tdlib::ConnectionStatus::Ready,
            ready: true,
            pending_remove: false,
        },
        crate::state::AccountSlot {
            id: 9003,
            slot: 2,
            td: None,
            ui: crate::state::AccountUi::default(),
            pending: std::collections::VecDeque::new(),
            meta: crate::state::AccountMeta::default(),
            connection: crate::tdlib::ConnectionStatus::Connecting,
            ready: false,
            pending_remove: false,
        },
    ];
    s.active = 0;
    s.accounts_open = false;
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
            is_channel: false,
            is_forum: false,
            permissions: Default::default(),
            notif: Default::default(),
            unread_mention_count: 0,
            is_marked_as_unread: false,
            is_archived: false,
            draft_text: String::new(),
            has_scheduled_messages: false,
            accent_color_id: 5,
            reactions_mode: 0,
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
            is_channel: false,
            is_forum: false,
            permissions: Default::default(),
            notif: Default::default(),
            unread_mention_count: 0,
            is_marked_as_unread: false,
            is_archived: false,
            draft_text: String::new(),
            has_scheduled_messages: false,
            accent_color_id: 6,
            reactions_mode: 0,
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
            is_channel: true,
            is_forum: false,
            permissions: Default::default(),
            notif: Default::default(),
            unread_mention_count: 0,
            is_marked_as_unread: false,
            is_archived: false,
            draft_text: String::new(),
            has_scheduled_messages: false,
            accent_color_id: 3,
            reactions_mode: 0,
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
    s.profile.user_statuses.insert(100, "онлайн".into());
    s.profile.user_statuses.insert(101, "онлайн".into());
    s.profile.user_names.insert(100, "Pavel Durov".into());
    s.profile.user_bios
        .insert(101, "Нативный Telegram-клиент на Rust и Rune.".into());
    s.profile.group_full_profiles.insert(
        2,
        crate::tdlib::GroupFullProfile {
            description: "Нативный Telegram-клиент на Rust и Rune. Канал разработки и обсуждения.".into(),
            member_count: 142,
            invite_link: "https://t.me/+runegramdev".into(),
            linked_chat_id: Some(3),
            slow_mode_delay: 0,
            admin_count: 6,
            banned_count: 0,
            can_get_members: true,
            can_get_statistics: false,
            can_get_revenue_statistics: false,
            is_all_history_available: true,
            has_aggressive_anti_spam_enabled: false,
            can_toggle_aggressive_anti_spam: true,
            has_hidden_members: false,
            can_hide_members: true,
            can_get_star_revenue_statistics: true,
            direct_messages_chat_id: 0,
        },

    );
    s.profile.group_full_profiles.insert(
        3,
        crate::tdlib::GroupFullProfile {
            description: "Свежее из мира Rune и анонсы релизов.".into(),
            member_count: 18420,
            invite_link: "https://t.me/rune_updates".into(),
            linked_chat_id: None,
            slow_mode_delay: 0,
            admin_count: 4,
            banned_count: 12,
            can_get_members: false,
            can_get_statistics: true,
            can_get_revenue_statistics: true,
            is_all_history_available: true,
            has_aggressive_anti_spam_enabled: false,
            can_toggle_aggressive_anti_spam: true,
            has_hidden_members: false,
            can_hide_members: true,
            can_get_star_revenue_statistics: true,
            direct_messages_chat_id: 0,
        },
    );
    s.profile.group_meta.insert(
        2,
        crate::tdlib::GroupMeta {
            is_channel: false,
            is_forum: false,
            status: "creator".into(),
            can_change_info: true,
            username: "runagram_dev".into(),
                sign_messages: true,
                show_message_sender: true,
                join_by_request: false,
                join_to_send_messages: false,
                has_automatic_translation: false,
                has_direct_messages_group: false,
        },
    );
    s.profile.group_meta.insert(
        3,
        crate::tdlib::GroupMeta {
            is_channel: true,
            is_forum: false,
            status: "member".into(),
            can_change_info: false,
            username: "rune_updates".into(),
                sign_messages: true,
                show_message_sender: true,
                join_by_request: false,
                join_to_send_messages: false,
                has_automatic_translation: false,
                has_direct_messages_group: false,
        },
    );
    s.profile.group_members.insert(
        2,
        vec![
            crate::tdlib::GroupMemberItem { user_id: 100, role: "creator".into() },
            crate::tdlib::GroupMemberItem { user_id: 101, role: "admin".into() },
            crate::tdlib::GroupMemberItem { user_id: 102, role: "member".into() },
            crate::tdlib::GroupMemberItem { user_id: 103, role: "member".into() },
        ],
    );
    s.profile.user_names.insert(100, "Pavel Durov".into());
    s.profile.user_names.insert(101, "Alex".into());
    s.profile.user_names.insert(102, "Никита".into());
    s.profile.user_names.insert(103, "Dana".into());
    s.profile.group_title_input = rune::TextEdit::new("RunaGram Dev");
    s.profile.group_desc_input = rune::TextEdit::new(
        "Нативный Telegram-клиент на Rust и Rune. Канал разработки и обсуждения.",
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
                    is_pinned: true,
                    is_private: true,
                    date: 1_793_459_820,
                    text: String::new(),
                    sender_user_id: None,
                    sender_chat_id: None,
                    sticker_file_id: None,
                    sticker_path: None,
                    thumb_file_id: None,
                    thumb_path: None,
                    model_name: String::new(),
                    model_rarity_pm: 0,
                    backdrop_name: String::new(),
                    backdrop_rarity_pm: 0,
                    backdrop_center_rgb: None,
                    backdrop_edge_rgb: None,
                    symbol_name: String::new(),
                    symbol_rarity_pm: 0,
                    symbol_thumb_file_id: None,
                    symbol_thumb_path: None,
                    owner_address: String::new(),
                    owner_name: String::new(),
                    total_upgraded_count: 0,
                    max_upgraded_count: 0,
                    value_currency: String::new(),
                    value_amount: 0,
                    slug_name: String::new(),
                    gift_address: String::new(),
                    uses_on_chain_resale: false,
                    resale_star_price: 0,
                    resale_gram_cent_price: 0,
                    resale_gram_amount: 0,
                    resale_gram_only: false,
                },
                GiftItem {
                    title: "Star".into(),
                    emoji: "🎁".into(),
                    star_count: 50,
                    number: 0,
                    is_upgraded: false,
                    is_pinned: false,
                    is_private: false,
                    date: 1_793_459_820,
                    text: "С релизом!".into(),
                    sender_user_id: Some(100),
                    sender_chat_id: None,
                    sticker_file_id: None,
                    sticker_path: None,
                    thumb_file_id: None,
                    thumb_path: None,
                    model_name: String::new(),
                    model_rarity_pm: 0,
                    backdrop_name: String::new(),
                    backdrop_rarity_pm: 0,
                    backdrop_center_rgb: None,
                    backdrop_edge_rgb: None,
                    symbol_name: String::new(),
                    symbol_rarity_pm: 0,
                    symbol_thumb_file_id: None,
                    symbol_thumb_path: None,
                    owner_address: String::new(),
                    owner_name: String::new(),
                    total_upgraded_count: 0,
                    max_upgraded_count: 0,
                    value_currency: String::new(),
                    value_amount: 0,
                    slug_name: String::new(),
                    gift_address: String::new(),
                    uses_on_chain_resale: false,
                    resale_star_price: 0,
                    resale_gram_cent_price: 0,
                    resale_gram_amount: 0,
                    resale_gram_only: false,
                },
                GiftItem {
                    title: "Durov Cap".into(),
                    emoji: "🧢".into(),
                    star_count: 0,
                    number: 42,
                    is_upgraded: true,
                    is_pinned: true,
                    is_private: true,
                    date: 1_793_459_820,
                    text: String::new(),
                    sender_user_id: None,
                    sender_chat_id: None,
                    sticker_file_id: None,
                    sticker_path: None,
                    thumb_file_id: None,
                    thumb_path: None,
                    model_name: String::new(),
                    model_rarity_pm: 0,
                    backdrop_name: String::new(),
                    backdrop_rarity_pm: 0,
                    backdrop_center_rgb: None,
                    backdrop_edge_rgb: None,
                    symbol_name: String::new(),
                    symbol_rarity_pm: 0,
                    symbol_thumb_file_id: None,
                    symbol_thumb_path: None,
                    owner_address: String::new(),
                    owner_name: String::new(),
                    total_upgraded_count: 0,
                    max_upgraded_count: 0,
                    value_currency: String::new(),
                    value_amount: 0,
                    slug_name: String::new(),
                    gift_address: String::new(),
                    uses_on_chain_resale: false,
                    resale_star_price: 0,
                    resale_gram_cent_price: 0,
                    resale_gram_amount: 0,
                    resale_gram_only: false,
                },
            ],
        ),
    );
    s.chat.chat_actions.insert(1, "печатает…".into());
    s.chat.pinned_messages.insert(
        2,
        ChatMessage {
            video_file_id: None,
            video_path: None,
            id: 10,
            chat_id: 2,
            topic_id: 0,
        thread_id: 0,
            sender_user_id: Some(100),
            sender_chat_id: None,
            text: "Релиз RunaGram переехал на Rune!".into(),
            date: now - 86_400,
            edit_date: 0,
            is_outgoing: false,
            photo_file_id: None,
            photo_path: None,
            media_kind: None,
            file_name: None,
            file_size: None,
            duration: None,
            reply_to_message_id: None,
            reactions: Vec::new(),
            entities: Vec::new(),
            link_preview: None,
            voice_file_id: None,
            voice_path: None,
            waveform: Vec::new(),
            sticker_file_id: None,
            sticker_path: None,
            sticker_is_tgs: false,
            sticker_set_id: None,
            view_count: 27,
            forward_count: 0,
            reply_count: 2,
            recent_replier_ids: Vec::new(),
            author_signature: "nsvl".into(),
            media_album_id: 0,
            gift_info: None,
        ton_transfer: None,
        poll: None,
        extra: None,
            forward_origin: None,
            reply_markup: Vec::new(),
            reply_keyboard: Vec::new(),
            rich_tables: Vec::new(),
            rich_partial: false,
        has_spoiler: false,
        self_destruct_seconds: 0,
        via_bot_user_id: 0,
        is_content_opened: true,
        },
    );
    s.chat.messages.insert(
        2,
        vec![
            ChatMessage {
                video_file_id: None,
                video_path: None,
                id: 10,
                chat_id: 2,
                topic_id: 0,
        thread_id: 0,
                sender_user_id: Some(100),
                sender_chat_id: None,
                text: "Погнали переписывать TelegGo на Rune?".into(),
                date: now - 86_400,
                edit_date: 0,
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
                    is_paid: false,
                    custom_emoji_id: None,
                }],
                entities: Vec::new(),
                link_preview: None,
                voice_file_id: None,
                voice_path: None,
                waveform: Vec::new(),
                sticker_file_id: None,
                sticker_path: None,
                sticker_is_tgs: false,
            sticker_set_id: None,
                view_count: 0,
                forward_count: 0,
                reply_count: 0,
                recent_replier_ids: Vec::new(),
                author_signature: String::new(),
                media_album_id: 0,
                gift_info: None,
        ton_transfer: None,
        poll: None,
        extra: None,
            forward_origin: None,
            reply_markup: Vec::new(),
            reply_keyboard: Vec::new(),
            rich_tables: Vec::new(),
            rich_partial: false,
        has_spoiler: false,
        self_destruct_seconds: 0,
        via_bot_user_id: 0,
        is_content_opened: true,
            },
            ChatMessage {
                video_file_id: None,
                video_path: None,
                id: 11,
                chat_id: 2,
                topic_id: 0,
        thread_id: 0,
                sender_user_id: None,
                sender_chat_id: None,
                text: "Уже собрали базовый shell с TDLib и headless-снепшотами!".into(),
                date: now - 120,
                edit_date: 0,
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
                        is_paid: false,
                        custom_emoji_id: None,
                    },
                    ReactionInfo {
                        emoji: "❤️".into(),
                        count: 1,
                        is_chosen: false,
                        is_paid: false,
                        custom_emoji_id: None,
                    },
                ],
                entities: vec![crate::tdlib::TextEntity {
                    offset: 12,
                    length: 13,
                    kind: crate::tdlib::EntityKind::Bold,
                }],
                link_preview: None,
                voice_file_id: None,
                voice_path: None,
                waveform: Vec::new(),
                sticker_file_id: None,
                sticker_path: None,
                sticker_is_tgs: false,
            sticker_set_id: None,
                view_count: 0,
                forward_count: 0,
                reply_count: 0,
                recent_replier_ids: Vec::new(),
                author_signature: String::new(),
                media_album_id: 0,
                gift_info: None,
        ton_transfer: None,
        poll: None,
        extra: None,
            forward_origin: None,
            reply_markup: Vec::new(),
            reply_keyboard: Vec::new(),
            rich_tables: Vec::new(),
            rich_partial: false,
        has_spoiler: false,
        self_destruct_seconds: 0,
        via_bot_user_id: 0,
        is_content_opened: true,
            },
            ChatMessage {
                video_file_id: None,
                video_path: None,
                id: 12,
                chat_id: 2,
                topic_id: 0,
        thread_id: 0,
                sender_user_id: Some(100),
                sender_chat_id: None,
                text: "План по фичам".into(),
                date: now - 30,
                edit_date: 0,
                is_outgoing: false,
                photo_file_id: None,
                photo_path: None,
                media_kind: Some("document".into()),
                file_name: Some("runagram-roadmap.pdf".into()),
                file_size: Some(2_458_624),
                duration: None,
                reply_to_message_id: None,
                reactions: Vec::new(),
                entities: Vec::new(),
                link_preview: None,
                voice_file_id: None,
                voice_path: None,
                waveform: Vec::new(),
                sticker_file_id: None,
                sticker_path: None,
                sticker_is_tgs: false,
            sticker_set_id: None,
                view_count: 0,
                forward_count: 0,
                reply_count: 0,
                recent_replier_ids: Vec::new(),
                author_signature: String::new(),
                media_album_id: 0,
                gift_info: None,
        ton_transfer: None,
        poll: None,
        extra: None,
            forward_origin: None,
            reply_markup: Vec::new(),
            reply_keyboard: Vec::new(),
            rich_tables: Vec::new(),
            rich_partial: false,
        has_spoiler: false,
        self_destruct_seconds: 0,
        via_bot_user_id: 0,
        is_content_opened: true,
            },
            ChatMessage {
                video_file_id: None,
                video_path: None,
                id: 13,
                chat_id: 2,
                topic_id: 0,
        thread_id: 0,
                sender_user_id: None,
                sender_chat_id: None,
                text: "Закинул план по фичам в чат".into(),
                date: now - 20,
                edit_date: 0,
                is_outgoing: true,
                photo_file_id: None,
                photo_path: None,
                media_kind: None,
                file_name: None,
                file_size: None,
                duration: None,
                reply_to_message_id: None,
                reactions: Vec::new(),
                entities: Vec::new(),
                link_preview: None,
                voice_file_id: None,
                voice_path: None,
                waveform: Vec::new(),
                sticker_file_id: None,
                sticker_path: None,
                sticker_is_tgs: false,
            sticker_set_id: None,
                view_count: 0,
                forward_count: 0,
                reply_count: 0,
                recent_replier_ids: Vec::new(),
                author_signature: String::new(),
                media_album_id: 0,
                gift_info: None,
        ton_transfer: None,
        poll: None,
        extra: None,
            forward_origin: None,
            reply_markup: Vec::new(),
            reply_keyboard: Vec::new(),
            rich_tables: Vec::new(),
            rich_partial: false,
        has_spoiler: false,
        self_destruct_seconds: 0,
        via_bot_user_id: 0,
        is_content_opened: true,
            },
            ChatMessage {
                video_file_id: Some(99001),
                video_path: None,
                id: 14,
                chat_id: 2,
                topic_id: 0,
        thread_id: 0,
                sender_user_id: Some(100),
                sender_chat_id: None,
                text: "Короткое видео по клиенту".into(),
                date: now - 5,
                edit_date: 0,
                is_outgoing: false,
                photo_file_id: None,
                photo_path: None,
                media_kind: Some("video".into()),
                file_name: Some("intro-runagram.mp4".into()),
                file_size: Some(18_874_368),
                duration: Some(42),
                reply_to_message_id: None,
                reactions: Vec::new(),
                entities: Vec::new(),
                link_preview: None,
                voice_file_id: None,
                voice_path: None,
                waveform: Vec::new(),
                sticker_file_id: None,
                sticker_path: None,
                sticker_is_tgs: false,
            sticker_set_id: None,
                view_count: 0,
                forward_count: 0,
                reply_count: 0,
                recent_replier_ids: Vec::new(),
                author_signature: String::new(),
                media_album_id: 0,
                gift_info: None,
        ton_transfer: None,
        poll: None,
        extra: None,
            forward_origin: None,
            reply_markup: Vec::new(),
            reply_keyboard: Vec::new(),
            rich_tables: Vec::new(),
            rich_partial: false,
        has_spoiler: false,
        self_destruct_seconds: 0,
        via_bot_user_id: 0,
        is_content_opened: true,
            },
        ],
    );
    s.rebuild_chat_order();
}
