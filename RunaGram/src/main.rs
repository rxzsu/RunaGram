#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod accounts;
mod auth_view;
mod bubble;
mod chat_pane;
mod clipboard;
mod demo;
mod emoji_atlas;
mod format;
mod i18n;
mod log;
mod markdown;
mod media;
mod miniapp;
mod overlays;
mod paths;
mod prefs;
mod profile_panel;
mod proxy;
mod settings_panel;
mod sidebar;
mod state;
mod tdlib;
mod title_bar;
mod updater;
mod wallet_sign;

use rune::tok::{self, type_};
use rune::{App, AppSpec, Chrome, Color, Cx, El, Key, KeyEvent, Titlebar, Tx, col, el, row, text};
use state::{Screen, State};

#[cfg(feature = "mem-bench")]
#[global_allocator]
static MEM_ALLOC: procwatch::alloc::Counting = procwatch::alloc::Counting::system();

/// Opt-in memory telemetry (feature `mem-bench`): logs RSS, live Rust heap and cache sizes
/// to stderr every ~2 s (or every 300 frames), so leak benches can diff the numbers.
#[cfg(feature = "mem-bench")]
fn mem_log_tick(s: &State) {
    use std::sync::atomic::{AtomicU64, Ordering};
    static FRAMES: AtomicU64 = AtomicU64::new(0);
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    static LAST: std::sync::OnceLock<std::sync::Mutex<std::time::Instant>> = std::sync::OnceLock::new();
    let frame = FRAMES.fetch_add(1, Ordering::Relaxed) + 1;
    let start = START.get_or_init(std::time::Instant::now);
    let last = LAST.get_or_init(|| std::sync::Mutex::new(std::time::Instant::now()));
    let Ok(mut l) = last.lock() else { return };
    if l.elapsed() < std::time::Duration::from_secs(2) && frame % 300 != 0 {
        return;
    }
    *l = std::time::Instant::now();
    let u = procwatch::memory_usage();
    let mb = |v: Option<u64>| v.map(|b| b / 1_048_576).unwrap_or(0);
    let heap_mb = procwatch::alloc::live_bytes().unwrap_or(0).max(0) / 1_048_576;
    let (photos, avatars, pending) = s.media.images.stats();
    let (lottie, raster, live) = s.media.lottie.stats();
    let (emoji, emoji_cache) = s.media.emoji_anims.stats();
    let msgs: usize = s.chat.messages.values().map(Vec::len).sum();
    eprintln!(
        "[mem] t={:.1}s f={frame} rss={}MB peak={}MB priv={}MB heap={}MB photos={photos} avatars={avatars} pending={pending} lottie={lottie}/{raster}/{live} emoji={emoji}/{emoji_cache} chats={} msgs={msgs}",
        start.elapsed().as_secs_f32(),
        mb(u.resident),
        mb(u.resident_peak),
        mb(u.anonymous_resident.or(u.private_commit)),
        heap_mb,
        s.sidebar.chats.len(),
    );
}

#[cfg(not(feature = "mem-bench"))]
fn mem_log_tick(_s: &State) {}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = tok::theme(true);
    let content = match &s.screen {
        Screen::Connecting => {
            el().w_full()
                .h_full()
                .fill(t.bg)
        }
        Screen::Error(err) => auth_view::auth_error(s, t, err),
        Screen::AuthPhone => auth_view::auth_phone(s, t),
        Screen::AuthCode => auth_view::auth_code(s, t),
        Screen::AuthPassword => auth_view::auth_password(s, t),
        Screen::AuthQr(link) => auth_view::auth_card(
            s,
            t,
            "Вход по QR-коду",
            "Откройте Telegram на телефоне → Настройки → Устройства → Подключить устройство",
            col()
                .w_full()
                .gap(12.0)
                .child(
                    el().w_full()
                        .padding(14.0)
                        .radius(14.0)
                        .fill(t.card)
                        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
                        .child(
                            text(link.clone())
                                .font(rune::tok::type_::LABEL)
                                .color(t.text_secondary)
                                .wrap(),
                        ),
                )
                .child(auth_view::primary_button(
                    "qr-back-to-phone",
                    "Войти по номеру телефона",
                    |s: &mut State| {
                        s.auth.phone_mode = true;
                        s.screen = Screen::AuthPhone;
                    },
                )),
        ),
        Screen::Ready => {
            let side = if s.settings.open {
                settings_panel::settings_pane(s, t)
            } else {
                sidebar::sidebar(s, t)
            };
            let pane = if s.settings.open {
                // Settings split view: the nav sidebar on the left, the selected
                // section's detail in the main pane.
                settings_panel::settings_detail_pane(s, t)
            } else if let Some(chat_id) = s.chat.selected_chat {
                if s.profile.open
                    && let Some(profile) = profile_panel::profile_panel(s, t, chat_id)
                {
                    profile
                } else if s.is_forum_chat(chat_id) && s.forum.active_topic.is_none() {
                    chat_pane::forum_empty_pane(s, t, chat_id)
                } else {
                    chat_pane::chat_pane(s, t, chat_id)
                }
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
            let topics = if !s.settings.open
                && !s.profile.open
                && let Some(chat_id) = s.chat.selected_chat
                && s.is_forum_chat(chat_id)
            {
                Some(sidebar::forum_topics_panel(s, t, chat_id))
            } else {
                None
            };
            let resizer = el()
                .key("sidebar-resizer")
                .role("separator")
                .label("Изменить ширину списка чатов")
                .w(6.0)
                .h_full()
                .fill(Color::srgb_u8(0x14, 0x15, 0x19))
                .hover(Color::srgba_u8(0x2D, 0x8C, 0xEB, 0x28))
                .center()
                .on_drag(|s: &mut State, d: &mut rune::Drag, _tx: &mut rune::Tx| match d.phase {
                    rune::Phase::Down => {
                        d.data = s.prefs.sidebar_width.clamp(72.0, 540.0);
                        if d.clicks >= 2 {
                            s.prefs.sidebar_width = 300.0;
                            let _ = prefs::save_prefs(&s.prefs);
                        }
                    }
                    rune::Phase::Move => {
                        let raw = (d.data + d.dx).clamp(72.0, 540.0);
                        // Snap smoothly into compact avatar-only rail below 140px.
                        s.prefs.sidebar_width = if raw < 140.0 { 72.0 } else { raw };
                    }
                    rune::Phase::Up => {
                        let _ = prefs::save_prefs(&s.prefs);
                    }
                })
                .child(
                    el().w(1.0)
                        .h_full()
                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A))
                        .a11y_hidden(),
                );
            let mut root = row().w_full().h_full().fill(t.bg).child(side);
            // The chat-list resizer is meaningless while the settings nav is up.
            if !s.settings.open {
                root = root.child(resizer);
            }
            if let Some(topics) = topics {
                root = root.child(topics);
            }
            root.child(pane)
        }
    };
    let mut body_stack = el()
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .child(content);
    if matches!(s.screen, Screen::Ready)
        && let Some(banners) = overlays::status_banners(s, t)
    {
        body_stack = body_stack.child(banners);
    }
    if let Some(path) = &s.media.lightbox_path {
        body_stack = body_stack.child(overlays::photo_lightbox(s, path));
    }
    if let Some(av_modal) = overlays::avatar_viewer_modal(s) {
        body_stack = body_stack.child(av_modal);
    }
    if s.profile.open
        && let Some(chat_id) = s.chat.selected_chat
        && let Some(idx) = s.profile.selected_gift
        && let Some(modal) = overlays::gift_modal(s, chat_id, idx)
    {
        body_stack = body_stack.child(modal);
    }
    if s.settings.open && !matches!(s.screen, Screen::Ready) {
        body_stack = body_stack.child(settings_panel::settings_modal(s));
    }
    if s.accounts_open {
        body_stack = body_stack.child(overlays::account_switcher(s, t));
    }
    if s.chat.context_menu.is_some() {
        body_stack = body_stack.child(overlays::message_context_menu(s, t));
    }
    if s.sidebar.chat_context_menu.is_some() {
        body_stack = body_stack.child(overlays::chat_context_menu(s, t));
    }
    if s.contacts.open {
        body_stack = body_stack.child(overlays::contacts_modal(s, t));
    }
    if s.chat.scheduled_open {
        body_stack = body_stack.child(overlays::scheduled_modal(s, t));
    }
    if s.profile.story_viewer.is_some() {
        body_stack = body_stack.child(overlays::story_viewer_modal(s, t));
    }
    if s.chat.instant_view.is_some() {
        body_stack = body_stack.child(overlays::instant_view_modal(s, t));
    }
    if s.chat.reactions_modal.is_some() {
        body_stack = body_stack.child(overlays::reactions_modal(s, t));
    }
    if s.profile.gift_shop_user.is_some() {
        body_stack = body_stack.child(overlays::gift_shop_modal(s, t));
    }
    if s.profile.premium_showcase_open {
        body_stack = body_stack.child(overlays::premium_showcase_modal(s, t));
    }
    if s.chat.sticker_set_modal_id.is_some() {
        body_stack = body_stack.child(overlays::sticker_set_modal(s, t));
    }
    if s.sidebar.peek_chat_id.is_some() {
        body_stack = body_stack.child(overlays::chat_peek_modal(s, t));
    }
    if s.profile.collectible_modal.is_some() {
        body_stack = body_stack.child(overlays::collectible_modal(s, t));
    }
    if s.media.photo_editor.is_some() {
        body_stack = body_stack.child(overlays::photo_editor_modal(s, t));
    }
    if s.settings.passcode_locked {
        body_stack = body_stack.child(settings_panel::passcode_lock_overlay(s));
    }
    body_stack = body_stack
        .child(overlays::location_modal(s, t))
        .child(overlays::contact_send_modal(s, t))
        .child(overlays::poll_modal(s, t))
        .child(overlays::checklist_modal(s, t))
        .child(overlays::read_date_modal(s, t))
        .child(overlays::article_modal(s, t))
        .child(overlays::invite_edit_modal(s, t));
    body_stack = body_stack.child(overlays::channel_edit_modal(s, t));
    if let Some(toast) = overlays::status_toast_pill(s) {
        body_stack = body_stack.child(toast);
    }
    if s.chat.forward_draft.is_some() {
        body_stack = body_stack.child(overlays::forward_modal(s, t));
    }
    if s.chat.comments_thread.is_some() {
        body_stack = body_stack.child(overlays::comments_modal(s, t));
    }
    if s.profile.event_log_open {
        body_stack = body_stack.child(overlays::event_log_modal(s, t));
    }
    if s.profile.stats_open {
        body_stack = body_stack.child(overlays::channel_stats_modal(s, t));
    }
    if s.profile.playlist_open {
        body_stack = body_stack.child(overlays::profile_playlist_modal(s, t));
    }
    if s.profile.rating_modal_open {
        body_stack = body_stack.child(overlays::rating_modal(s, t));
    }
    if s.profile.gram_card_open {
        body_stack = body_stack.child(overlays::gram_card_modal(s, t));
    }
    if s.settings.wallet_open {
        body_stack = body_stack.child(overlays::wallet_modal(s, t));
    }
    if s.video_overlay.is_some() {
        body_stack = body_stack.child(overlays::video_player_modal(s, t));
    }
    let active_title = s
        .chat
        .selected_chat
        .and_then(|id| s.sidebar.chats.get(&id))
        .map(|c| c.title.as_str());
    col()
        .key("app-root")
        .focusable(true)
        .w_full()
        .h_full()
        .min_h(0.0)
        .fill(Color::srgb_u8(0x0D, 0x0D, 0x11))
        .on_key_preview(|s: &mut State, ev: &KeyEvent, tx: &mut Tx| {
            let is_paste = ev.is_command('v')
                || ev.is_command('м')
                || (ev.mods.ctrl && matches!(&ev.key, Key::Text(t) if t.eq_ignore_ascii_case("v") || t.eq_ignore_ascii_case("м")))
                || (ev.mods.shift && ev.key == Key::Insert);
            if matches!(s.screen, Screen::Ready)
                && s.chat.selected_chat.is_some()
                && !s.settings.open
                && !tx.key_repeat()
                && is_paste
            {
                eprintln!("[clipboard] paste shortcut detected: key={:?} mods={:?}", ev.key, ev.mods);
                if s.start_clipboard_paste() {
                    return true;
                }
            }
            if ev.key == Key::Escape {
                if s.chat.voice_rec.is_some() {
                    s.cancel_voice_recording();
                    return true;
                }
                if s.video_overlay.is_some() {
                    s.close_video();
                    return true;
                }
                if s.media.lightbox_path.take().is_some() {
                    return true;
                }
            }
            if s.video_overlay.is_some() {
                match &ev.key {
                    Key::Text(t) if t == " " => {
                        s.toggle_video();
                        return true;
                    }
                    Key::Left => {
                        s.seek_video_by(-5.0);
                        return true;
                    }
                    Key::Right => {
                        s.seek_video_by(5.0);
                        return true;
                    }
                    Key::Text(t) if t.eq_ignore_ascii_case("m") => {
                        s.toggle_video_mute();
                        return true;
                    }
                    _ => {}
                }
            }
            if ev.key == Key::Escape && !tx.key_repeat() {
                if s.media.lightbox_path.take().is_some() {
                    return true;
                }
                if s.chat.context_menu.take().is_some() {
                    return true;
                }
                if s.sidebar.chat_context_menu.take().is_some() {
                    return true;
                }
                if s.contacts.open {
                    s.contacts.open = false;
                    return true;
                }
                if s.chat.scheduled_open {
                    s.chat.scheduled_open = false;
                    return true;
                }
                if s.profile.story_viewer.is_some() {
                    s.close_story_viewer();
                    return true;
                }
                if s.chat.reactions_modal.take().is_some() {
                    return true;
                }
                if s.chat.instant_view.take().is_some() {
                    return true;
                }
                if s.profile.gift_shop_user.take().is_some() {
                    return true;
                }
                if s.chat.forward_draft.take().is_some() {
                    return true;
                }
                if s.chat.comments_thread.take().is_some() {
                    return true;
                }
                if s.profile.event_log_open {
                    s.profile.event_log_open = false;
                    return true;
                }
                if s.profile.stats_open {
                    s.profile.stats_open = false;
                    return true;
                }
                if s.settings.wallet_open {
                    s.settings.wallet_open = false;
                    return true;
                }
                if s.chat.emoji_picker_open {
                    s.chat.emoji_picker_open = false;
                    return true;
                }
                if s.accounts_open {
                    s.accounts_open = false;
                    return true;
                }
                if s.settings.open {
                    // The split view has no drill-down; Esc just leaves settings.
                    s.close_settings();
                    return true;
                }
                if s.chat.chat_search_open {
                    s.chat.chat_search_open = false;
                    s.chat.chat_search_matches.clear();
                    s.chat.chat_search_index = 0;
                    s.chat.chat_search_last_query.clear();
                    return true;
                }
                if s.profile.gram_card_open {
                    s.profile.gram_card_open = false;
                    return true;
                }
                if s.profile.rating_modal_open {
                    s.profile.rating_modal_open = false;
                    return true;
                }
                if s.profile.playlist_open {
                    s.profile.playlist_open = false;
                    return true;
                }
                if s.profile.selected_gift.take().is_some() {
                    return true;
                }
                if s.profile.open {
                    s.profile.open = false;
                    return true;
                }
                if s.chat.selected_msg.take().is_some()
                    || s.chat.reply_to.take().is_some()
                    || s.chat.editing.take().is_some()
                {
                    return true;
                }
            }
            false
        })
        .child(title_bar::title_bar::<State>(
            cx.is_maximized(),
            active_title,
        ))
        .child(
            if let Some(bar) = overlays::voice_mini_player(s, t)
                .or_else(|| overlays::audio_mini_player(s, t))
            {
                bar
            } else {
                el().size(0.0, 0.0)
            },
        )
        .child(body_stack)
        .on_key(|s: &mut State, ev: &KeyEvent, _tx: &mut Tx| {
            if ev.key == Key::Escape {
                if s.video_overlay.is_some() {
                    s.close_video();
                    return true;
                }
                if s.media.lightbox_path.take().is_some() {
                    return true;
                }
            }
            false
        })
}

fn pending_notif_clicks() -> &'static std::sync::Mutex<std::collections::VecDeque<i64>> {
    static Q: std::sync::OnceLock<std::sync::Mutex<std::collections::VecDeque<i64>>> =
        std::sync::OnceLock::new();
    Q.get_or_init(|| std::sync::Mutex::new(std::collections::VecDeque::new()))
}

fn main_window_handle() -> &'static std::sync::Mutex<Option<rune::WindowHandle>> {
    static W: std::sync::OnceLock<std::sync::Mutex<Option<rune::WindowHandle>>> =
        std::sync::OnceLock::new();
    W.get_or_init(|| std::sync::Mutex::new(None))
}

fn last_taskbar_state() -> &'static std::sync::Mutex<Option<rune::Taskbar>> {
    static T: std::sync::OnceLock<std::sync::Mutex<Option<rune::Taskbar>>> =
        std::sync::OnceLock::new();
    T.get_or_init(|| std::sync::Mutex::new(None))
}

/// Russian names for the words Rune paints itself: text-field context menu
/// (Cut/Copy/Paste/…), link menu items and window caption buttons. Rune defaults
/// to English, so the app names them once at startup.
fn install_rune_labels() {
    rune::labels::set_locale("ru");
    rune::set_labels(|label| {
        use rune::Label;
        let text = match label {
            Label::Cut => "Вырезать",
            Label::Copy => "Копировать",
            Label::Paste => "Вставить",
            Label::SelectAll => "Выделить всё",
            Label::Undo => "Отменить",
            Label::Redo => "Повторить",
            Label::LearnSpelling => "Добавить в словарь",
            Label::NoGuesses => "Нет вариантов",
            Label::Spellcheck => "Проверка орфографии",
            Label::SpellcheckLanguages => "Языки проверки",
            Label::Minimize => "Свернуть",
            Label::Maximize => "Развернуть",
            Label::Restore => "Восстановить",
            Label::Close => "Закрыть",
            Label::OpenLink => "Открыть ссылку",
            Label::CopyLink => "Копировать ссылку",
            Label::SaveImageAs => "Сохранить изображение как…",
            Label::CopyImage => "Копировать изображение",
            Label::MoreNestedLines(n) => return Some(format!("… ещё {n} строк")),
            _ => return None,
        };
        Some(text.to_string())
    });
}

fn main() {
    updater::cleanup_old_binary();
    install_rune_labels();
    // Taskbar / Alt+Tab / titlebar icon for the frameless window (256 px PNG from logo.png).
    let _ = rune::set_app_icon(include_bytes!("../icon-256.png").to_vec());
    let _ = rune_notify::register(&rune_notify::Identity::new("rxzsu.RunaGram", "RunaGram"));
    crate::log::td(format!("rune webm_available={}", rune::webm_available()));
    rune_notify::on_click(|click| {
        if let Some(cid) = click
            .info
            .iter()
            .find(|(k, _)| k == "chat_id")
            .and_then(|(_, v)| v.parse::<i64>().ok())
            && let Ok(mut q) = pending_notif_clicks().lock()
        {
            q.push_back(cid);
        }
    });
    let mut spec = AppSpec::new("RunaGram", (1120.0, 720.0), State::default, view);
    spec.scenes = demo::SCENES;
    spec.setup = Some(|s: &mut State, waker| {
        if std::env::args().any(|a| a == "--snap") {
            return;
        }
        s.start_tdlib(waker);
    });
    spec.poll = Some(|s: &mut State, _, tx: &mut Tx| {
        let mut changed = false;
        mem_log_tick(s);
        if !s.font_applied {
            s.font_applied = true;
            tx.set_font_families("Inter", "ui-monospace");
            changed = true;
        }
        changed |= s.drain_events();
        if let Some(text) = s.chat.pending_copy.take() {
            tx.copy(text);
        }
        if let Some(url) = s.chat.pending_open_url.take() {
            let _ = tx.open_url(&url);
        }
        if let Some((cid, mid)) = s.chat.pending_jump {
            let selected = s.chat.selected_chat == Some(cid);
            let ready = selected
                && s.chat
                    .messages
                    .get(&cid)
                    .is_some_and(|list| list.iter().any(|m| m.id == mid));
            if ready {
                s.chat.pending_jump = None;
                s.jump_to_message(mid, tx);
                changed = true;
            } else if !selected {
                s.select_chat(cid);
                changed = true;
            }
        }
        changed |= s.poll_updater();
        if let Ok(mut q) = pending_notif_clicks().lock()
            && let Some(cid) = q.pop_front()
        {
            s.select_chat(cid);
            tx.focus("composer-input", false);
            changed = true;
        }
        changed |= s.sync_phone_format();
        let gifts_open = s.profile.open
            && s.profile.profile_tab == tdlib::ProfileTab::Gifts
            && s.prefs.gift_animations;
        let gift_path = |idx: Option<usize>| {
            idx.and_then(|idx| {
                let chat_id = s.chat.selected_chat?;
                s.profile.gifts.get(&chat_id)?.1.get(idx)
            })
            .and_then(|g| g.sticker_path.clone())
        };
        let (gift_changed, gift_wake) = if gifts_open {
            s.media.lottie.sync_and_step(gift_path(s.profile.selected_gift))
        } else {
            (s.media.lottie.clear_live(), None)
        };
        let (video_changed, video_wake) = s.poll_video();
        changed |= video_changed;
        if video_wake {
            let ms = if s.video_overlay.is_some() { 33 } else { 250 };
            tx.wake_after(std::time::Duration::from_millis(ms));
        }
        let (voice_changed, voice_wake) = s.poll_voice();
        changed |= voice_changed;
        if voice_wake {
            tx.wake_after(std::time::Duration::from_millis(33));
        }
        let (audio_changed, audio_wake) = s.poll_audio();
        changed |= audio_changed;
        if audio_wake {
            tx.wake_after(std::time::Duration::from_millis(200));
        }
        let (vrec_changed, vrec_wake) = s.poll_voice_recording(tx);
        changed |= vrec_changed;
        if vrec_wake {
            tx.wake_after(std::time::Duration::from_millis(150));
        }
        let (clip_changed, _clip_wake) = s.poll_clipboard_paste();
        changed |= clip_changed;
        let (geo_changed, _geo_wake) = s.poll_geolocation();
        changed |= geo_changed;
        let (wal_changed, _wal_wake) = s.poll_wallet_transfer();
        changed |= wal_changed;
        let (pe_changed, pe_wake) = s.poll_photo_editor();
        changed |= pe_changed;
        if pe_wake {
            tx.wake_after(std::time::Duration::from_millis(33));
        }
        // Keep the display awake while media plays or a voice note records.
        s.sync_keep_awake();
        let (conn_changed, conn_wake) = s.poll_connection();
        changed |= conn_changed;
        if conn_wake {
            tx.wake_after(std::time::Duration::from_millis(500));
        }
        let (cache_changed, cache_wake) = s.poll_chat_cache();
        changed |= cache_changed;
        if cache_wake {
            tx.wake_after(std::time::Duration::from_millis(1000));
        }
        // Sanitize OTP digits, stamp per-digit entrance times, and auto-submit on `code_length`.
        if matches!(s.screen, Screen::AuthCode) && s.auth.code_feedback != 1 {
            let target_len = s.auth.code_length.clamp(4, 8);
            let clean: String = s
                .auth
                .code
                .text
                .chars()
                .filter(|c| c.is_ascii_digit())
                .take(target_len)
                .collect();
            if clean != s.auth.code.text {
                s.auth.code.text = clean.clone();
                s.auth.code.focus = clean.len();
                s.auth.code.anchor = clean.len();
                changed = true;
            }
            let len = clean.len();
            for (i, slot) in s.auth.code_digit_at.iter_mut().enumerate() {
                if i < len {
                    if slot.is_none() {
                        *slot = Some(std::time::Instant::now());
                        changed = true;
                    }
                } else {
                    *slot = None;
                }
            }
            if s.auth
                .code_digit_at
                .iter()
                .flatten()
                .any(|ts| ts.elapsed() < std::time::Duration::from_millis(240))
            {
                changed = true;
                tx.wake_after(std::time::Duration::from_millis(16));
            }
            if len == target_len && clean != s.auth.code_last_submitted {
                s.auth.code_last_submitted = clean.clone();
                if let Some(td) = &s.td {
                    td.check_code(&clean);
                }
            }
        }
        // Hold success screen for 700ms so OTP boxes light up green sequentially (wave).
        if let Some(ok_at) = s.auth.code_success_at {
            if ok_at.elapsed() < std::time::Duration::from_millis(700) {
                changed = true;
                tx.wake_after(std::time::Duration::from_millis(16));
            } else {
                s.auth.code_success_at = None;
                let target = s.auth.code_success_target.take();
                if target == Some(1) {
                    s.screen = Screen::AuthPassword;
                } else if target == Some(2) {
                    s.screen = Screen::Ready;
                }
                changed = true;
            }
        }
        // Drive OTP wrong-code shake animation (~450ms) and auto-reset border color.
        if let Some(err_at) = s.auth.code_error_at {
            if err_at.elapsed() < std::time::Duration::from_millis(450) {
                changed = true;
                tx.wake_after(std::time::Duration::from_millis(16));
            } else {
                s.auth.code_error_at = None;
                if s.auth.code_feedback == 2 {
                    s.auth.code_feedback = 0;
                }
                changed = true;
            }
        }
        if let Some(spin_at) = s.profile.collectible_spin_start
            && s.profile.collectible_modal.is_some()
        {
            if spin_at.elapsed() < std::time::Duration::from_millis(1200) {
                changed = true;
                tx.wake_after(std::time::Duration::from_millis(16));
            } else {
                s.profile.collectible_spin_start = None;
            }
        }
        let load_older_cid = s
            .chat
            .pending_load_older
            .swap(0, std::sync::atomic::Ordering::Relaxed);
        if load_older_cid != 0 {
            s.load_older_messages(load_older_cid);
        }
        // Step twinkling spoiler particles smoothly when the open chat contains an unrevealed spoiler.
        if let Some(chat_id) = s.chat.selected_chat
            && let Some(list) = s.chat.messages.get(&chat_id)
            && list.iter().any(|m| {
                m.entities.iter().any(|e| {
                    matches!(e.kind, tdlib::EntityKind::Spoiler)
                        && !s.chat.revealed_spoilers.contains(&(m.id, e.offset))
                })
            })
        {
            if s.chat.spoiler_tick_at.elapsed() >= std::time::Duration::from_millis(160) {
                s.chat.spoiler_tick_at = std::time::Instant::now();
                s.chat.spoiler_frame = s.chat.spoiler_frame.wrapping_add(1) % 6;
                changed = true;
            }
            tx.wake_after(std::time::Duration::from_millis(160));
        }
        changed |= gift_changed;
        if let Some(delay) = gift_wake {
            tx.wake_after(delay);
        }
        // Sync Windows taskbar progress bar with active file downloads/uploads.
        let progress = if let Some((_, cur, total)) = s.media.file_transfers.values().next() {
            if *total > 0 {
                rune::TaskbarProgress::Value((*cur as f32 / *total as f32).clamp(0.0, 1.0))
            } else {
                rune::TaskbarProgress::Busy
            }
        } else {
            rune::TaskbarProgress::None
        };
        let desired = rune::Taskbar::new().progress(progress);
        let should_apply = last_taskbar_state()
            .lock()
            .ok()
            .map(|mut prev| {
                if prev.as_ref() != Some(&desired) {
                    *prev = Some(desired.clone());
                    true
                } else {
                    false
                }
            })
            .unwrap_or(false);
        if should_apply
            && let Ok(guard) = main_window_handle().lock()
            && let Some(win) = guard.as_ref()
        {
            win.set_taskbar(desired);
        }
        changed
    });
    let initial_trackpad_mult = prefs::load_prefs().trackpad_scroll_multiplier;
    App::new(spec)
        .trackpad_scroll_multiplier(initial_trackpad_mult)
        .prewarm_effects(rune::PrewarmEffects::BACKDROP_BLUR)
        // Opt-in UI-thread stall watchdog: logs phase + sampled stack when a single
        // turn blocks the UI thread longer than 500 ms (desktop only, no-op headless).
        .stall_watchdog(std::time::Duration::from_millis(500))
        .on_stall(|report| {
            eprintln!("[Rune] {}", report.details());
        })
        .on_window(|win: &rune::WindowHandle| {
            if let Ok(mut guard) = main_window_handle().lock() {
                *guard = Some(win.clone());
            }
        })
        .titlebar(Titlebar::new(title_bar::TITLEBAR_HEIGHT).controls(false))
        .chrome(Chrome {
            full_size_content: true,
            traffic_lights: None,
            drag_regions: true,
        })
        .run();
}
