mod auth_view;
mod bubble;
mod chat_pane;
mod format;
mod media;
mod overlays;
mod paths;
mod profile_panel;
mod proxy;
mod sidebar;
mod state;
mod tdlib;
mod title_bar;

use rune::tok::{self, type_};
use rune::{App, AppSpec, Chrome, Color, Cx, El, Key, KeyEvent, Titlebar, Tx, col, el, row, text};
use state::{Screen, State};
use tdlib::{ChatFolderInfo, ChatKind, ChatMessage, ChatSummary, GiftItem, ReactionInfo};

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = tok::theme(true);
    let connected = matches!(s.screen, Screen::Ready);
    let content = match &s.screen {
        Screen::Connecting => {
            auth_view::auth_card(t, "RunaGram", &s.status_hint, el().size(0.0, 0.0))
        }
        Screen::Error(err) => {
            auth_view::auth_card(t, "RunaGram — ошибка", err, el().size(0.0, 0.0))
        }
        Screen::AuthPhone => auth_view::auth_phone(s, t),
        Screen::AuthCode => auth_view::auth_code(s, t),
        Screen::AuthPassword => auth_view::auth_password(s, t),
        Screen::AuthQr(link) => {
            auth_view::auth_card(t, "Вход по QR-коду", link, el().size(0.0, 0.0))
        }
        Screen::Ready => {
            let side = sidebar::sidebar(s, t);
            let pane = if let Some(chat_id) = s.selected_chat {
                chat_pane::chat_pane(s, t, chat_id)
            } else {
                col()
                    .grow(1.0)
                    .h_full()
                    .center()
                    .fill(Color::srgb_u8(0x0D, 0x0D, 0x11))
                    .child(
                        text("Выберите чат, чтобы начать общение")
                            .font(type_::BODY)
                            .color(t.text_secondary),
                    )
            };
            let mut root = row().w_full().h_full().fill(t.bg).child(side).child(pane);
            if s.profile_open
                && let Some(chat_id) = s.selected_chat
                && let Some(profile) = profile_panel::profile_panel(s, t, chat_id)
            {
                root = root.child(profile);
            }
            root
        }
    };
    let mut body_stack = el()
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .child(content);
    if let Some(path) = &s.lightbox_path {
        body_stack = body_stack.child(overlays::photo_lightbox(s, path));
    }
    if s.proxy_open {
        body_stack = body_stack.child(overlays::proxy_modal(s));
    }
    let active_title = s
        .selected_chat
        .and_then(|id| s.chats.get(&id))
        .map(|c| c.title.as_str());
    col()
        .w_full()
        .h_full()
        .min_h(0.0)
        .fill(Color::srgb_u8(0x0D, 0x0D, 0x11))
        .on_key_preview(|s: &mut State, ev: &KeyEvent, tx: &mut Tx| {
            if ev.key == Key::Escape && !tx.key_repeat() {
                if s.lightbox_path.take().is_some() {
                    return true;
                }
                if s.proxy_open {
                    s.proxy_open = false;
                    return true;
                }
                if s.chat_search_open {
                    s.chat_search_open = false;
                    s.chat_search_matches.clear();
                    s.chat_search_index = 0;
                    s.chat_search_last_query.clear();
                    return true;
                }
                if s.profile_open {
                    s.profile_open = false;
                    return true;
                }
                if s.selected_msg.take().is_some()
                    || s.reply_to.take().is_some()
                    || s.editing.take().is_some()
                {
                    return true;
                }
            }
            false
        })
        .child(title_bar::title_bar::<State>(
            cx.is_maximized(),
            connected,
            active_title,
        ))
        .child(body_stack)
}

fn demo_chats(s: &mut State) {
    s.screen = Screen::Ready;
    s.folders = vec![
        ChatFolderInfo {
            id: 2,
            title: "Личные".into(),
        },
        ChatFolderInfo {
            id: 3,
            title: "Работа".into(),
        },
    ];
    s.chats.insert(
        1,
        ChatSummary {
            id: 1,
            user_id: Some(100),
            supergroup_id: None,
            basic_group_id: None,
            kind: ChatKind::Private,
            title: "Pavel Durov".into(),
            last_message: "Rune выглядит очень бодро!".into(),
            unread_count: 2,
            order: 300,
            is_pinned: true,
            folder_positions: std::collections::HashMap::from([(2, (300, true))]),
            last_read_outbox_message_id: 0,
            photo_file_id: None,
            photo_path: None,
        },
    );
    s.chats.insert(
        2,
        ChatSummary {
            id: 2,
            user_id: None,
            supergroup_id: Some(200),
            basic_group_id: None,
            kind: ChatKind::Group,
            title: "RunaGram Dev".into(),
            last_message: "Собрали первый каркас на commit 080b6271".into(),
            unread_count: 0,
            order: 200,
            is_pinned: false,
            folder_positions: std::collections::HashMap::from([(3, (200, true))]),
            last_read_outbox_message_id: 11,
            photo_file_id: None,
            photo_path: None,
        },
    );
    s.chats.insert(
        3,
        ChatSummary {
            id: 3,
            user_id: None,
            supergroup_id: Some(300),
            basic_group_id: None,
            kind: ChatKind::Channel,
            title: "Rune Updates".into(),
            last_message: "perf: 40 новых коммитов за ночь".into(),
            unread_count: 5,
            order: 100,
            is_pinned: false,
            folder_positions: std::collections::HashMap::from([(3, (100, false))]),
            last_read_outbox_message_id: 0,
            photo_file_id: None,
            photo_path: None,
        },
    );
    s.selected_chat = Some(2);
    s.user_statuses.insert(100, "в сети".into());
    s.user_statuses.insert(101, "в сети".into());
    s.user_bios
        .insert(101, "Нативный Telegram-клиент на Rust и Rune.".into());
    s.gifts.insert(
        2,
        (
            3,
            vec![
                GiftItem {
                    id: "g1".into(),
                    title: "Plush Pepe".into(),
                    emoji: "🐸".into(),
                    star_count: 0,
                    number: 1024,
                    is_upgraded: true,
                    is_tgs: false,
                    sticker_file_id: None,
                    sticker_path: None,
                    thumb_file_id: None,
                    thumb_path: None,
                },
                GiftItem {
                    id: "g2".into(),
                    title: "Star".into(),
                    emoji: "🎁".into(),
                    star_count: 50,
                    number: 0,
                    is_upgraded: false,
                    is_tgs: false,
                    sticker_file_id: None,
                    sticker_path: None,
                    thumb_file_id: None,
                    thumb_path: None,
                },
                GiftItem {
                    id: "g3".into(),
                    title: "Durov Cap".into(),
                    emoji: "🧢".into(),
                    star_count: 0,
                    number: 42,
                    is_upgraded: true,
                    is_tgs: false,
                    sticker_file_id: None,
                    sticker_path: None,
                    thumb_file_id: None,
                    thumb_path: None,
                },
            ],
        ),
    );
    s.chat_actions.insert(1, "печатает…".into());
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(1_797_970_000);
    s.pinned_messages.insert(
        2,
        ChatMessage {
            id: 10,
            chat_id: 2,
            text: "Релиз RunaGram переехал на Rune!".into(),
            date: now - 86_400,
            is_outgoing: false,
            photo_file_id: None,
            photo_path: None,
            media_kind: None,
            file_name: None,
            file_size: None,
            duration: None,
            video_file_id: None,
            video_path: None,
            reply_to_message_id: None,
            reactions: Vec::new(),
        },
    );
    s.messages.insert(
        2,
        vec![
            ChatMessage {
                id: 10,
                chat_id: 2,
                text: "Погнали переписывать TelegGo на Rune?".into(),
                date: now - 86_400,
                is_outgoing: false,
                photo_file_id: None,
                photo_path: None,
                media_kind: None,
                file_name: None,
                file_size: None,
                duration: None,
                video_file_id: None,
                video_path: None,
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
                text: "Уже собрали базовый shell с TDLib и headless-снепшотами!".into(),
                date: now - 120,
                is_outgoing: true,
                photo_file_id: None,
                photo_path: None,
                media_kind: None,
                file_name: None,
                file_size: None,
                duration: None,
                video_file_id: None,
                video_path: None,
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
                text: "План по фичам".into(),
                date: now - 30,
                is_outgoing: false,
                photo_file_id: None,
                photo_path: None,
                media_kind: Some("document".into()),
                file_name: Some("runagram-roadmap.pdf".into()),
                file_size: Some(2_458_624),
                duration: None,
                video_file_id: None,
                video_path: None,
                reply_to_message_id: None,
                reactions: Vec::new(),
            },
        ],
    );
    s.rebuild_chat_order();
}

fn main() {
    let mut spec = AppSpec::new("RunaGram", (1120.0, 720.0), State::default, view);
    spec.scenes = &[
        ("auth", |s: &mut State| {
            s.screen = Screen::AuthPhone;
            s.status_hint.clear();
        }),
        ("chats", demo_chats),
        ("search", |s: &mut State| {
            demo_chats(s);
            s.chat_search_open = true;
            s.chat_search_input = rune::TextEdit::new("Rune");
            s.chat_search_matches = vec![10];
            s.chat_search_index = 0;
        }),
        ("profile", |s: &mut State| {
            demo_chats(s);
            s.profile_open = true;
        }),
        ("proxy", |s: &mut State| {
            demo_chats(s);
            s.proxy_open = true;
        }),
    ];
    spec.setup = Some(|s: &mut State, waker| {
        s.start_tdlib(waker);
    });
    spec.poll = Some(|s: &mut State, _, tx: &mut Tx| {
        let mut changed = false;
        if !s.font_applied {
            s.font_applied = true;
            tx.set_font_families("Inter", "ui-monospace");
            changed = true;
        }
        changed |= s.drain_events();
        if s.profile_open && s.lottie.has_active() {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs_f64())
                .unwrap_or(0.0);
            s.lottie.step_all(now);
            changed = true;
        }
        changed
    });
    App::new(spec)
        .titlebar(Titlebar::new(title_bar::TITLEBAR_HEIGHT).controls(false))
        .chrome(Chrome {
            full_size_content: true,
            traffic_lights: None,
            drag_regions: true,
        })
        .run();
}
