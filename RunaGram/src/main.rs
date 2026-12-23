mod format;
mod media;
mod overlays;
mod paths;
mod proxy;
mod tdlib;
mod title_bar;

use media::ImageCache;
use proxy::{ProxySettings, ProxyType};
use rune::tok::{self, Theme, motion, radius, type_};
use rune::{
    App, AppSpec, Chrome, Color, Cx, El, FileDialogOptions, GrowthSpec, ScrollSpec, SurfaceFit,
    TextEdit, Titlebar, Transition, Tx, Waker, auto_grow, col, el, open_path, row, text,
    text_input,
};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, mpsc};
use tdlib::{AuthStateEvent, ChatKind, ChatMessage, ChatSummary, TdClient, TdEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum ChatFilter {
    #[default]
    All,
    Private,
    Groups,
    Channels,
    Unread,
}

impl ChatFilter {
    fn label(self) -> &'static str {
        match self {
            ChatFilter::All => "Все",
            ChatFilter::Private => "Личные",
            ChatFilter::Groups => "Группы",
            ChatFilter::Channels => "Каналы",
            ChatFilter::Unread => "Новые",
        }
    }
}

fn tg_blue() -> Color {
    Color::srgb_u8(0x2A, 0xAB, 0xEE)
}

#[derive(Debug, Clone)]
enum Screen {
    Connecting,
    AuthPhone,
    AuthCode,
    AuthPassword,
    AuthQr(String),
    Ready,
    Error(String),
}

struct State {
    screen: Screen,
    status_hint: String,
    td: Option<Arc<TdClient>>,
    rx: Option<mpsc::Receiver<TdEvent>>,
    phone: TextEdit,
    code: TextEdit,
    password: TextEdit,
    composer: TextEdit,
    search: TextEdit,
    chats: HashMap<i64, ChatSummary>,
    chat_order: Vec<i64>,
    last_search_text: String,
    chat_filter: ChatFilter,
    selected_chat: Option<i64>,
    messages: HashMap<i64, Vec<ChatMessage>>,
    loading_more: HashSet<i64>,
    history_exhausted: HashSet<i64>,
    user_statuses: HashMap<i64, String>,
    user_bios: HashMap<i64, String>,
    chat_actions: HashMap<i64, String>,
    pinned_messages: HashMap<i64, ChatMessage>,
    reply_to: Option<(i64, String)>,
    editing: Option<(i64, String)>,
    selected_msg: Option<i64>,
    profile_open: bool,
    next_temp_id: i64,
    stable_msg_keys: HashMap<i64, i64>,
    images: ImageCache,
    requested_files: HashSet<i32>,
    pending_open_files: HashSet<i32>,
    last_typing_sent: Option<(i64, std::time::Instant)>,
    lightbox_path: Option<PathBuf>,
    proxy_open: bool,
    proxy_type: ProxyType,
    proxy_server: TextEdit,
    proxy_port: TextEdit,
    proxy_user: TextEdit,
    proxy_pass: TextEdit,
    proxy_secret: TextEdit,
    proxy_status: String,
}

impl Default for State {
    fn default() -> Self {
        let p = proxy::load_proxy_settings();
        Self {
            screen: Screen::Connecting,
            status_hint: "Подключение к TDLib…".into(),
            td: None,
            rx: None,
            phone: TextEdit::new("+7"),
            code: TextEdit::new(""),
            password: TextEdit::new(""),
            composer: TextEdit::new(""),
            search: TextEdit::new(""),
            chats: HashMap::new(),
            chat_order: Vec::new(),
            last_search_text: String::new(),
            chat_filter: ChatFilter::All,
            selected_chat: None,
            messages: HashMap::new(),
            loading_more: HashSet::new(),
            history_exhausted: HashSet::new(),
            user_statuses: HashMap::new(),
            user_bios: HashMap::new(),
            chat_actions: HashMap::new(),
            pinned_messages: HashMap::new(),
            reply_to: None,
            editing: None,
            selected_msg: None,
            profile_open: false,
            next_temp_id: -1,
            stable_msg_keys: HashMap::new(),
            images: ImageCache::default(),
            requested_files: HashSet::new(),
            pending_open_files: HashSet::new(),
            last_typing_sent: None,
            lightbox_path: None,
            proxy_open: false,
            proxy_type: p.proxy_type,
            proxy_server: TextEdit::new(p.server),
            proxy_port: TextEdit::new(p.port.to_string()),
            proxy_user: TextEdit::new(p.username),
            proxy_pass: TextEdit::new(p.password),
            proxy_secret: TextEdit::new(p.secret),
            proxy_status: String::new(),
        }
    }
}

impl State {
    fn start_tdlib(&mut self, waker: Waker) {
        self.images.set_waker(waker.clone());
        if self.td.is_some() || self.rx.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        match TdClient::start(tx, Some(waker)) {
            Ok(client) => {
                let p = proxy::load_proxy_settings();
                if !p.server.trim().is_empty() && p.port > 0 {
                    client.add_proxy(&p);
                }
                self.td = Some(client);
            }
            Err(err) => {
                self.screen = Screen::Error(err.clone());
                self.status_hint = err;
            }
        }
    }

    fn request_file(&mut self, file_id: i32, priority: i32) {
        if file_id == 0 || !self.requested_files.insert(file_id) {
            return;
        }
        if let Some(td) = &self.td {
            td.download_file(file_id, priority);
        }
    }

    fn attach_file_path(&mut self, file_id: i32, path: &PathBuf) {
        let mut need_avatar = false;
        for chat in self.chats.values_mut() {
            if chat.photo_file_id == Some(file_id) {
                chat.photo_path = Some(path.clone());
                need_avatar = true;
            }
        }
        if need_avatar {
            self.images.request(path.clone(), true);
        }
        let mut need_photo = false;
        for msgs in self.messages.values_mut() {
            for msg in msgs.iter_mut() {
                if msg.photo_file_id == Some(file_id) {
                    msg.photo_path = Some(path.clone());
                    if msg.media_kind.as_deref() != Some("document") {
                        need_photo = true;
                    }
                }
            }
        }
        if need_photo {
            self.images.request(path.clone(), false);
        }
        if self.pending_open_files.remove(&file_id) {
            let _ = open_path(path);
        }
    }

    fn drain_events(&mut self) -> bool {
        let mut changed = self.images.drain();
        let Some(rx) = self.rx.as_ref() else {
            return changed;
        };
        let mut drained = Vec::new();
        while let Ok(ev) = rx.try_recv() {
            drained.push(ev);
        }
        if !drained.is_empty() {
            changed = true;
            for ev in drained {
                self.apply_event(ev);
            }
            self.rebuild_chat_order();
        }
        if self.search.text != self.last_search_text {
            self.last_search_text = self.search.text.clone();
            self.rebuild_chat_order();
        }
        changed
    }

    fn apply_event(&mut self, ev: TdEvent) {
        match ev {
            TdEvent::AuthState(auth) => match auth {
                AuthStateEvent::WaitPhoneNumber => {
                    self.screen = Screen::AuthPhone;
                    self.status_hint.clear();
                }
                AuthStateEvent::WaitCode => {
                    self.screen = Screen::AuthCode;
                    self.status_hint.clear();
                }
                AuthStateEvent::WaitPassword => {
                    self.screen = Screen::AuthPassword;
                    self.status_hint.clear();
                }
                AuthStateEvent::WaitOtherDeviceConfirmation(link) => {
                    self.screen = Screen::AuthQr(link);
                }
                AuthStateEvent::Ready => {
                    self.screen = Screen::Ready;
                    self.status_hint.clear();
                    if let Some(td) = &self.td {
                        td.load_chats(50);
                    }
                }
                AuthStateEvent::Closed => {
                    self.screen = Screen::Error("Сессия TDLib закрыта".into());
                }
            },
            TdEvent::ChatUpdate(chat) => {
                if let Some(p) = &chat.photo_path {
                    self.images.request(p.clone(), true);
                } else if let Some(fid) = chat.photo_file_id {
                    self.request_file(fid, 4);
                }
                self.chats.insert(chat.id, chat);
            }
            TdEvent::ChatLastMessage {
                chat_id,
                text,
                order,
                is_pinned,
            } => {
                if let Some(c) = self.chats.get_mut(&chat_id) {
                    if !text.is_empty() {
                        c.last_message = text;
                    }
                    if let Some(o) = order {
                        c.order = o;
                    }
                    if let Some(p) = is_pinned {
                        c.is_pinned = p;
                    }
                }
            }
            TdEvent::ChatUnreadCount {
                chat_id,
                unread_count,
            } => {
                if let Some(c) = self.chats.get_mut(&chat_id) {
                    c.unread_count = unread_count;
                }
            }
            TdEvent::ChatReadOutbox {
                chat_id,
                last_read_outbox_message_id,
            } => {
                if let Some(c) = self.chats.get_mut(&chat_id) {
                    c.last_read_outbox_message_id = last_read_outbox_message_id;
                }
            }
            TdEvent::UserBio { user_id, bio } => {
                self.user_bios.insert(user_id, bio);
            }
            TdEvent::PinnedMessage { chat_id, message } => {
                self.pinned_messages.insert(chat_id, message);
            }
            TdEvent::FileDownloaded { file_id, path } => {
                self.attach_file_path(file_id, &path);
            }
            TdEvent::UserStatus { user_id, status } => {
                self.user_statuses.insert(user_id, status);
            }
            TdEvent::ChatAction { chat_id, action } => {
                if let Some(a) = action {
                    self.chat_actions.insert(chat_id, a);
                } else {
                    self.chat_actions.remove(&chat_id);
                }
            }
            TdEvent::ChatPosition {
                chat_id,
                order,
                is_pinned,
            } => {
                if let Some(c) = self.chats.get_mut(&chat_id) {
                    c.order = order;
                    c.is_pinned = is_pinned;
                }
            }
            TdEvent::MessagesLoaded {
                chat_id,
                messages,
                is_empty,
            } => {
                self.loading_more.remove(&chat_id);
                if is_empty {
                    self.history_exhausted.insert(chat_id);
                }
                let mut to_download = Vec::new();
                let mut to_decode = Vec::new();
                let entry = self.messages.entry(chat_id).or_default();
                for msg in messages {
                    let is_doc = msg.media_kind.as_deref() == Some("document");
                    if !is_doc {
                        if let Some(p) = &msg.photo_path {
                            to_decode.push(p.clone());
                        } else if let Some(fid) = msg.photo_file_id {
                            to_download.push(fid);
                        }
                    }
                    if !entry.iter().any(|m| m.id == msg.id) {
                        entry.push(msg);
                    }
                }
                entry.sort_by_key(|m| (m.date, m.id));
                for p in to_decode {
                    self.images.request(p, false);
                }
                for fid in to_download {
                    self.request_file(fid, 12);
                }
                if self.selected_chat == Some(chat_id) {
                    self.mark_chat_read(chat_id);
                }
            }
            TdEvent::NewMessage(msg) => {
                let chat_id = msg.chat_id;
                let is_doc = msg.media_kind.as_deref() == Some("document");
                if !is_doc {
                    if let Some(p) = &msg.photo_path {
                        self.images.request(p.clone(), false);
                    } else if let Some(fid) = msg.photo_file_id {
                        self.request_file(fid, 12);
                    }
                }
                let entry = self.messages.entry(chat_id).or_default();
                if let Some(existing) = entry.iter_mut().find(|m| m.id == msg.id) {
                    *existing = msg;
                } else if msg.is_outgoing
                    && let Some(pos) = entry
                        .iter()
                        .position(|m| m.id < 0 && m.text == msg.text)
                {
                    let local_id = entry[pos].id;
                    let stable_key = self
                        .stable_msg_keys
                        .remove(&local_id)
                        .unwrap_or(local_id);
                    self.stable_msg_keys.insert(msg.id, stable_key);
                    entry[pos] = msg;
                } else {
                    entry.push(msg);
                    entry.sort_by_key(|m| (m.date, m.id));
                }
                if self.selected_chat == Some(chat_id) {
                    self.mark_chat_read(chat_id);
                }
            }
            TdEvent::MessageSendSucceeded {
                old_message_id,
                message,
            } => {
                // Keep the optimistic bubble's Rune key so it does not remount
                // or re-animate when TDLib assigns the real server message ID.
                let stable_key = self
                    .stable_msg_keys
                    .remove(&old_message_id)
                    .unwrap_or(old_message_id);
                self.stable_msg_keys.insert(message.id, stable_key);
                let entry = self.messages.entry(message.chat_id).or_default();
                if let Some(pos) = entry.iter().position(|m| m.id == old_message_id) {
                    entry[pos] = message;
                } else if !entry.iter().any(|m| m.id == message.id) {
                    entry.push(message);
                }
                entry.sort_by_key(|m| (m.date, m.id));
            }
            TdEvent::MessagesDeleted {
                chat_id,
                message_ids,
            } => {
                if let Some(entry) = self.messages.get_mut(&chat_id) {
                    entry.retain(|m| !message_ids.contains(&m.id));
                }
            }
            TdEvent::Error(err) => {
                self.status_hint = err;
            }
            _ => {}
        }
    }

    fn rebuild_chat_order(&mut self) {
        let q = self.search.text.trim().to_lowercase();
        let mut list: Vec<(bool, i64, &str, i64)> = self
            .chats
            .values()
            .filter(|c| {
                let matches_filter = match self.chat_filter {
                    ChatFilter::All => true,
                    ChatFilter::Private => c.kind == ChatKind::Private,
                    ChatFilter::Groups => c.kind == ChatKind::Group,
                    ChatFilter::Channels => c.kind == ChatKind::Channel,
                    ChatFilter::Unread => c.unread_count > 0,
                };
                if !matches_filter {
                    return false;
                }
                if !q.is_empty() {
                    c.title.to_lowercase().contains(&q)
                } else {
                    c.order != 0 || c.is_pinned || !c.last_message.is_empty()
                }
            })
            .map(|c| (c.is_pinned, c.order, c.title.as_str(), c.id))
            .collect();
        list.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| b.1.cmp(&a.1))
                .then_with(|| a.2.cmp(b.2))
        });
        self.chat_order = list.into_iter().map(|t| t.3).collect();
    }

    fn set_chat_filter(&mut self, filter: ChatFilter) {
        self.chat_filter = filter;
        self.rebuild_chat_order();
    }

    fn mark_chat_read(&mut self, chat_id: i64) {
        let ids: Vec<i64> = self
            .messages
            .get(&chat_id)
            .map(|list| {
                list.iter()
                    .rev()
                    .take(25)
                    .filter(|m| m.id > 0 && !m.is_outgoing)
                    .map(|m| m.id)
                    .collect()
            })
            .unwrap_or_default();
        if let Some(td) = &self.td
            && !ids.is_empty()
        {
            td.view_messages(chat_id, ids);
        }
        if let Some(c) = self.chats.get_mut(&chat_id)
            && c.unread_count > 0
        {
            c.unread_count = 0;
        }
    }

    fn load_older_messages(&mut self, chat_id: i64) {
        if self.loading_more.contains(&chat_id) || self.history_exhausted.contains(&chat_id) {
            return;
        }
        let Some(oldest_id) = self
            .messages
            .get(&chat_id)
            .and_then(|list| list.iter().find(|m| m.id > 0))
            .map(|m| m.id)
        else {
            return;
        };
        if let Some(td) = &self.td {
            self.loading_more.insert(chat_id);
            td.get_chat_history(chat_id, oldest_id, 40);
        }
    }

    fn maybe_send_typing(&mut self) {
        let Some(chat_id) = self.selected_chat else {
            return;
        };
        if self.composer.text.trim().is_empty() {
            return;
        }
        let now = std::time::Instant::now();
        let should_send = match self.last_typing_sent {
            Some((prev_chat, at)) if prev_chat == chat_id => {
                now.duration_since(at).as_secs_f32() >= 4.0
            }
            _ => true,
        };
        if should_send {
            self.last_typing_sent = Some((chat_id, now));
            if let Some(td) = &self.td {
                td.send_chat_action(chat_id, "chatActionTyping");
            }
        }
    }

    fn open_document(&mut self, file_id: Option<i32>, path: Option<PathBuf>) {
        if let Some(p) = path
            && p.exists()
        {
            let _ = open_path(p);
            return;
        }
        if let Some(fid) = file_id
            && fid != 0
        {
            self.pending_open_files.insert(fid);
            if let Some(td) = &self.td {
                td.download_file(fid, 24);
            }
        }
    }

    fn send_attached_files(&mut self, paths: Vec<PathBuf>, tx: &mut Tx) {
        let Some(chat_id) = self.selected_chat else {
            return;
        };
        let caption = self.composer.text.trim().to_string();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let mut last_temp_id = None;
        for (idx, path) in paths.into_iter().enumerate() {
            let cap = if idx == 0 { caption.as_str() } else { "" };
            let path_str = path.to_string_lossy().to_string();
            let file_name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "Файл".into());
            let file_size = std::fs::metadata(&path).ok().map(|m| m.len() as i64);
            let lower = path_str.to_lowercase();
            let is_image = lower.ends_with(".png")
                || lower.ends_with(".jpg")
                || lower.ends_with(".jpeg")
                || lower.ends_with(".webp");
            if is_image {
                self.images.request(path.clone(), false);
            }
            let temp_id = self.next_temp_id;
            self.next_temp_id -= 1;
            last_temp_id = Some(temp_id);
            self.messages.entry(chat_id).or_default().push(ChatMessage {
                id: temp_id,
                chat_id,
                text: cap.to_string(),
                date: now,
                is_outgoing: true,
                photo_file_id: None,
                photo_path: if is_image { Some(path) } else { None },
                media_kind: Some(if is_image { "photo" } else { "document" }.into()),
                file_name: if is_image { None } else { Some(file_name) },
                file_size: if is_image { None } else { file_size },
                duration: None,
                video_file_id: None,
                video_path: None,
                reply_to_message_id: None,
            });
            if let Some(td) = &self.td {
                td.send_file_message(chat_id, &path_str, cap);
            }
        }
        if let Some(tid) = last_temp_id {
            tx.launch_rising("attach-btn", format!("msg-{tid}"), 18.0);
            self.composer = TextEdit::new("");
        }
    }

    fn select_chat(&mut self, chat_id: i64) {
        self.selected_chat = Some(chat_id);
        self.selected_msg = None;
        self.reply_to = None;
        self.editing = None;
        let user_id = self.chats.get(&chat_id).and_then(|c| c.user_id);
        if let Some(td) = &self.td {
            td.get_chat_history(chat_id, 0, 40);
            td.get_chat_pinned_message(chat_id);
            if let Some(uid) = user_id {
                td.get_user_full_info(uid);
            }
        }
        self.mark_chat_read(chat_id);
    }

    fn send_current_message(&mut self, tx: &mut Tx) {
        let body = self.composer.text.trim().to_string();
        if body.is_empty() {
            return;
        }
        let Some(chat_id) = self.selected_chat else {
            return;
        };
        if let Some((edit_id, _)) = self.editing.take() {
            if let Some(td) = &self.td {
                td.edit_message_text(chat_id, edit_id, &body);
            }
            if let Some(list) = self.messages.get_mut(&chat_id)
                && let Some(m) = list.iter_mut().find(|m| m.id == edit_id)
            {
                m.text = body;
            }
        } else {
            let reply_id = self.reply_to.take().map(|(id, _)| id);
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            let temp_id = self.next_temp_id;
            self.next_temp_id -= 1;

            // Insert optimistic message so `tx.launch_rising` can fly the bubble
            // straight out of the composer in this exact commit.
            self.messages.entry(chat_id).or_default().push(ChatMessage {
                id: temp_id,
                chat_id,
                text: body.clone(),
                date: now,
                is_outgoing: true,
                photo_file_id: None,
                photo_path: None,
                media_kind: None,
                file_name: None,
                file_size: None,
                duration: None,
                video_file_id: None,
                video_path: None,
                reply_to_message_id: reply_id,
            });
            if let Some(chat) = self.chats.get_mut(&chat_id) {
                chat.last_message = body.clone();
            }
            tx.launch_rising("composer-input", format!("msg-{temp_id}"), 18.0);

            if let Some(td) = &self.td {
                td.send_text_message_reply(chat_id, &body, reply_id);
            }
        }
        self.composer = TextEdit::new("");
    }

    fn save_and_apply_proxy(&mut self) {
        let port = self.proxy_port.text.trim().parse::<u16>().unwrap_or(0);
        let settings = ProxySettings {
            proxy_type: self.proxy_type,
            server: self.proxy_server.text.trim().to_string(),
            port,
            username: self.proxy_user.text.trim().to_string(),
            password: self.proxy_pass.text.clone(),
            secret: self.proxy_secret.text.trim().to_string(),
        };
        if let Err(err) = proxy::save_proxy_settings(&settings) {
            self.proxy_status = err;
            return;
        }
        if let Some(td) = &self.td {
            td.add_proxy(&settings);
        }
        self.proxy_status = "Сохранено и применено".into();
        self.proxy_open = false;
    }
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = tok::theme(true);
    let connected = matches!(s.screen, Screen::Ready);
    let content = match &s.screen {
        Screen::Connecting => auth_card(
            t,
            "RunaGram",
            &s.status_hint,
            el().size(0.0, 0.0),
        ),
        Screen::Error(err) => auth_card(
            t,
            "RunaGram — ошибка",
            err,
            el().size(0.0, 0.0),
        ),
        Screen::AuthPhone => auth_card(
            t,
            "Вход в Telegram",
            if s.status_hint.is_empty() {
                "Введите номер телефона в международном формате"
            } else {
                &s.status_hint
            },
            col()
                .w_full()
                .gap(10.0)
                .child(
                    text_input(&s.phone, type_::BODY)
                        .key("phone-input")
                        .label("Номер телефона")
                        .placeholder("+7 999 000 00 00", t.text_secondary)
                        .color(t.text)
                        .w_full()
                        .h(42.0)
                        .px(12.0)
                        .py(11.0)
                        .radius(radius::SM)
                        .fill(t.card)
                        .on_edit(|s: &mut State| &mut s.phone)
                        .on_submit(|s: &mut State, _| {
                            if let Some(td) = &s.td {
                                td.set_phone_number(&s.phone.text);
                            }
                        }),
                )
                .child(primary_button("phone-submit", "Продолжить", |s: &mut State| {
                    if let Some(td) = &s.td {
                        td.set_phone_number(&s.phone.text);
                    }
                })),
        ),
        Screen::AuthCode => auth_card(
            t,
            "Код подтверждения",
            if s.status_hint.is_empty() {
                "Введите код из Telegram"
            } else {
                &s.status_hint
            },
            col()
                .w_full()
                .gap(10.0)
                .child(
                    text_input(&s.code, type_::BODY)
                        .key("code-input")
                        .label("Код подтверждения")
                        .placeholder("12345", t.text_secondary)
                        .color(t.text)
                        .w_full()
                        .h(42.0)
                        .px(12.0)
                        .py(11.0)
                        .radius(radius::SM)
                        .fill(t.card)
                        .on_edit(|s: &mut State| &mut s.code)
                        .on_submit(|s: &mut State, _| {
                            if let Some(td) = &s.td {
                                td.check_code(&s.code.text);
                            }
                        }),
                )
                .child(primary_button("code-submit", "Подтвердить", |s: &mut State| {
                    if let Some(td) = &s.td {
                        td.check_code(&s.code.text);
                    }
                })),
        ),
        Screen::AuthPassword => auth_card(
            t,
            "Облачный пароль",
            if s.status_hint.is_empty() {
                "Введите пароль двухфакторной аутентификации"
            } else {
                &s.status_hint
            },
            col()
                .w_full()
                .gap(10.0)
                .child(
                    text_input(&s.password, type_::BODY)
                        .key("password-input")
                        .label("Облачный пароль")
                        .placeholder("Пароль", t.text_secondary)
                        .color(t.text)
                        .w_full()
                        .h(42.0)
                        .px(12.0)
                        .py(11.0)
                        .radius(radius::SM)
                        .fill(t.card)
                        .on_edit(|s: &mut State| &mut s.password)
                        .on_submit(|s: &mut State, _| {
                            if let Some(td) = &s.td {
                                td.check_password(&s.password.text);
                            }
                        }),
                )
                .child(primary_button("password-submit", "Войти", |s: &mut State| {
                    if let Some(td) = &s.td {
                        td.check_password(&s.password.text);
                    }
                })),
        ),
        Screen::AuthQr(link) => auth_card(
            t,
            "Вход по QR-коду",
            link,
            el().size(0.0, 0.0),
        ),
        Screen::Ready => main_layout(s, t),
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
    col()
        .w_full()
        .h_full()
        .min_h(0.0)
        .fill(Color::srgb_u8(0x0D, 0x0D, 0x11))
        .child(title_bar::title_bar::<State>(cx.is_maximized(), connected))
        .child(body_stack)
}

fn auth_card(t: Theme, title: &str, subtitle: &str, body: El) -> El {
    let badge = el()
        .size(56.0, 56.0)
        .radius(28.0)
        .fill(tg_blue())
        .center()
        .child(text("R").font(type_::TITLE).color(Color::WHITE));
    let card = col()
        .w(400.0)
        .padding(28.0)
        .gap(14.0)
        .radius(18.0)
        .fill(t.bg)
        .child(row().w_full().center().child(badge))
        .child(
            row()
                .w_full()
                .center()
                .child(text(title).font(type_::TITLE).color(t.text)),
        )
        .child(
            row()
                .w_full()
                .center()
                .child(
                    text(subtitle)
                        .font(type_::BODY)
                        .color(t.text_secondary)
                        .shrink(),
                ),
        )
        .child(body)
        .child(
            row().w_full().center().pt(4.0).child(
                el().key("auth-proxy-btn")
                    .role("button")
                    .label("Настроить прокси")
                    .px(12.0)
                    .h(28.0)
                    .radius(14.0)
                    .hover(t.card)
                    .center()
                    .child(
                        text("Настроить прокси")
                            .font(type_::LABEL)
                            .color(t.text_secondary),
                    )
                    .on_press(|s: &mut State| {
                        s.proxy_status.clear();
                        s.proxy_open = true;
                    }),
            ),
        );
    col().w_full().h_full().center().fill(Color::srgb_u8(0x0D, 0x0D, 0x11)).child(card)
}

fn primary_button(key: &'static str, label: &'static str, on_press: fn(&mut State)) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .w_full()
        .h(42.0)
        .radius(radius::SM)
        .fill(tg_blue())
        .press_scale(0.97)
        .motion(motion::SNAPPY)
        .center()
        .child(text(label).font(type_::LABEL).color(Color::WHITE))
        .on_press(on_press)
}

fn main_layout(s: &State, t: Theme) -> El {
    let unread_chats = s.chats.values().filter(|c| c.unread_count > 0).count();
    let chat_list = if s.chat_order.is_empty() {
        col().key("chat-list-empty").w_full().center().py(24.0).child(
            text("Нет чатов в этой категории")
                .font(type_::LABEL)
                .color(t.text_secondary),
        )
    } else {
        col()
            .key("chat-list")
            .w_full()
            .gap(2.0)
            .px(8.0)
            .pb(8.0)
            .growth(GrowthSpec::default())
            .virtual_rows(
                s.chat_order.len(),
                60.0,
                |s: &State, i| format!("chat-{}", s.chat_order[i]).into(),
                |s: &State, i| chat_row_view(s, s.chat_order[i]),
            )
    };

    let sidebar = col()
        .key("sidebar")
        .w(300.0)
        .h_full()
        .min_h(0.0)
        .fill(Color::srgb_u8(0x14, 0x15, 0x19))
        .child(
            row()
                .w_full()
                .h(54.0)
                .px(14.0)
                .center_y()
                .justify_between()
                .child(text("Чаты").font(type_::TITLE).color(t.text))
                .child(
                    el().key("proxy-open-btn")
                        .role("button")
                        .label("Настройки прокси")
                        .px(10.0)
                        .h(28.0)
                        .radius(14.0)
                        .fill(t.card)
                        .hover(t.control_off)
                        .press_scale(0.94)
                        .motion(motion::SNAPPY)
                        .center()
                        .child(text("Прокси").font(type_::LABEL).color(t.text_secondary))
                        .on_press(|s: &mut State| {
                            s.proxy_status.clear();
                            s.proxy_open = true;
                        }),
                ),
        )
        .child(
            el().w_full().px(10.0).pb(8.0).child(
                text_input(&s.search, type_::BODY)
                    .key("search-input")
                    .label("Поиск чатов")
                    .placeholder("Поиск чатов…", t.text_secondary)
                    .color(t.text)
                    .w_full()
                    .h(34.0)
                    .px(12.0)
                    .py(7.0)
                    .radius(17.0)
                    .fill(t.card)
                    .on_edit(|s: &mut State| &mut s.search),
            ),
        )
        .child(
            row()
                .key("chat-filters")
                .w_full()
                .px(10.0)
                .pb(8.0)
                .gap(4.0)
                .child(filter_pill(s.chat_filter, ChatFilter::All, 0, t))
                .child(filter_pill(s.chat_filter, ChatFilter::Private, 0, t))
                .child(filter_pill(s.chat_filter, ChatFilter::Groups, 0, t))
                .child(filter_pill(s.chat_filter, ChatFilter::Channels, 0, t))
                .child(filter_pill(
                    s.chat_filter,
                    ChatFilter::Unread,
                    unread_chats,
                    t,
                )),
        )
        .child(
            el().w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(chat_list),
        );

    let pane = if let Some(chat_id) = s.selected_chat {
        let title = s
            .chats
            .get(&chat_id)
            .map(|c| c.title.as_str())
            .unwrap_or("Чат");
        let header_avatar = if let Some(chat) = s.chats.get(&chat_id) {
            if let Some(path) = &chat.photo_path
                && let Some(decoded) = s.images.get(path, true)
            {
                el().size(34.0, 34.0)
                    .radius(17.0)
                    .clip_rounded(17.0)
                    .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
            } else {
                let initial = chat
                    .title
                    .chars()
                    .next()
                    .unwrap_or('?')
                    .to_uppercase()
                    .to_string();
                el().size(34.0, 34.0)
                    .radius(17.0)
                    .fill(tg_blue())
                    .center()
                    .child(text(initial).font(type_::LABEL).color(Color::WHITE))
            }
        } else {
            el().size(0.0, 0.0)
        };
        let status_info = s
            .chat_actions
            .get(&chat_id)
            .map(|a| (a.clone(), true))
            .or_else(|| {
                s.chats
                    .get(&chat_id)
                    .and_then(|c| c.user_id)
                    .and_then(|uid| s.user_statuses.get(&uid))
                    .map(|st| (st.clone(), st == "в сети"))
            });
        let header_meta = if let Some((sub, accent)) = status_info {
            col()
                .gap(1.0)
                .child(text(title).font(type_::LABEL).color(t.text).truncate())
                .child(
                    text(sub)
                        .font(type_::LABEL)
                        .color(if accent { tg_blue() } else { t.text_secondary })
                        .truncate(),
                )
        } else {
            col().child(text(title).font(type_::TITLE).color(t.text).truncate())
        };
        let header = row()
            .key("chat-header")
            .w_full()
            .h(54.0)
            .px(18.0)
            .gap(10.0)
            .center_y()
            .fill(Color::srgb_u8(0x14, 0x15, 0x19))
            .hover(Color::srgb_u8(0x19, 0x1B, 0x21))
            .on_press(|s: &mut State| s.profile_open = !s.profile_open)
            .child(header_avatar)
            .child(header_meta);

        let pinned_banner = if let Some(pin) = s.pinned_messages.get(&chat_id) {
            let pin_id = pin.id;
            let preview = if pin.text.is_empty() {
                pin.media_kind
                    .clone()
                    .unwrap_or_else(|| "Сообщение".into())
            } else {
                pin.text.clone()
            };
            row()
                .key("pinned-banner")
                .w_full()
                .h(42.0)
                .px(16.0)
                .gap(10.0)
                .center_y()
                .fill(Color::srgb_u8(0x13, 0x15, 0x1B))
                .transition(Transition::offset(0.0, -10.0).combined(Transition::opacity()))
                .motion(motion::SNAPPY)
                .child(el().w(3.0).h(26.0).radius(2.0).fill(tg_blue()))
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(1.0)
                        .child(
                            text("Закреплённое сообщение")
                                .font(type_::LABEL)
                                .color(tg_blue()),
                        )
                        .child(
                            text(preview)
                                .font(type_::LABEL)
                                .color(t.text_secondary)
                                .truncate(),
                        ),
                )
                .child(
                    el().key("unpin-btn")
                        .role("button")
                        .label("Открепить сообщение")
                        .size(26.0, 26.0)
                        .radius(13.0)
                        .hover(t.card)
                        .center()
                        .child(text("✕").font(type_::LABEL).color(t.text_secondary))
                        .on_press(move |s: &mut State| {
                            if let Some(td) = &s.td {
                                td.unpin_chat_message(chat_id, pin_id);
                            }
                            s.pinned_messages.remove(&chat_id);
                        }),
                )
        } else {
            el().size(0.0, 0.0)
        };

        let last_read_outbox = s
            .chats
            .get(&chat_id)
            .map(|c| c.last_read_outbox_message_id)
            .unwrap_or(0);

        let mut msg_col = col().key("messages").w_full().gap(6.0).padding(16.0);
        if let Some(list) = s.messages.get(&chat_id) {
            if !list.is_empty() && !s.history_exhausted.contains(&chat_id) {
                let loading = s.loading_more.contains(&chat_id);
                msg_col = msg_col.child(
                    row().w_full().center().pb(6.0).child(
                        el().key("load-older-btn")
                            .role("button")
                            .label("Загрузить ещё сообщения")
                            .px(14.0)
                            .h(28.0)
                            .radius(14.0)
                            .fill(t.card)
                            .hover(t.control_off)
                            .press_scale(0.95)
                            .motion(motion::SNAPPY)
                            .center()
                            .child(
                                text(if loading {
                                    "Загрузка…"
                                } else {
                                    "Загрузить ещё"
                                })
                                .font(type_::LABEL)
                                .color(t.text_secondary),
                            )
                            .on_press(move |s: &mut State| s.load_older_messages(chat_id)),
                    ),
                );
            }
            let mut last_day: Option<i64> = None;
            for msg in list {
                let dkey = format::day_key(msg.date);
                if msg.date > 0 && last_day != Some(dkey) {
                    last_day = Some(dkey);
                    let dlabel = format::format_date_label(msg.date);
                    msg_col = msg_col.child(
                        row().w_full().center().py(4.0).child(
                            el().px(12.0)
                                .h(24.0)
                                .radius(12.0)
                                .fill(Color::srgba_u8(0x18, 0x1A, 0x20, 0xD8))
                                .center()
                                .child(
                                    text(dlabel)
                                        .font(type_::LABEL)
                                        .color(t.text_secondary),
                                ),
                        ),
                    );
                }
                let msg_id = msg.id;
                let render_key = s.stable_msg_keys.get(&msg_id).copied().unwrap_or(msg_id);
                let msg_text_copy = msg.text.clone();
                let is_out = msg.is_outgoing;
                let is_selected = s.selected_msg == Some(msg_id);
                let bubble_fill = if is_out {
                    Color::srgb_u8(0x1E, 0x5A, 0x8A)
                } else {
                    Color::srgb_u8(0x1E, 0x20, 0x26)
                };
                let mut bubble = col()
                    .key(format!("msg-{render_key}"))
                    .max_w(520.0)
                    .px(10.0)
                    .py(8.0)
                    .gap(4.0)
                    .radius(14.0)
                    .fill(bubble_fill)
                    .hover(if is_out {
                        Color::srgb_u8(0x23, 0x67, 0x9C)
                    } else {
                        Color::srgb_u8(0x25, 0x28, 0x30)
                    })
                    .press_scale(0.985)
                    .motion(motion::SNAPPY)
                    .on_press(move |s: &mut State| {
                        s.selected_msg = if s.selected_msg == Some(msg_id) {
                            None
                        } else {
                            Some(msg_id)
                        };
                    });
                if let Some(rid) = msg.reply_to_message_id {
                    let quote_text = list
                        .iter()
                        .find(|m| m.id == rid)
                        .map(|m| {
                            if !m.text.is_empty() {
                                m.text.clone()
                            } else if let Some(fn_) = &m.file_name {
                                fn_.clone()
                            } else {
                                m.media_kind
                                    .clone()
                                    .unwrap_or_else(|| "Сообщение".into())
                            }
                        })
                        .unwrap_or_else(|| "Сообщение".into());
                    bubble = bubble.child(
                        row()
                            .key(format!("reply-quote-{render_key}"))
                            .gap(8.0)
                            .px(8.0)
                            .py(4.0)
                            .radius(6.0)
                            .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x22))
                            .center_y()
                            .child(el().w(2.0).h(18.0).radius(1.0).fill(tg_blue()))
                            .child(
                                text(quote_text)
                                    .font(type_::LABEL)
                                    .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xB8))
                                    .truncate(),
                            ),
                    );
                }
                let is_doc = msg.media_kind.as_deref() == Some("document") || msg.file_name.is_some();
                if !is_doc {
                    if let Some(path) = &msg.photo_path
                        && let Some(decoded) = s.images.get(path, false)
                    {
                        let (pw, ph) = s.images.fit_size(path, 380.0, 320.0);
                        let click_path = path.clone();
                        bubble = bubble.child(
                            el().size(pw, ph)
                                .radius(10.0)
                                .clip_rounded(10.0)
                                .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
                                .on_press(move |s: &mut State| {
                                    s.lightbox_path = Some(click_path.clone());
                                }),
                        );
                    } else if msg.photo_file_id.is_some() {
                        bubble = bubble.child(
                            el().size(220.0, 140.0)
                                .radius(10.0)
                                .fill(Color::srgb_u8(0x28, 0x2B, 0x33))
                                .center()
                                .child(
                                    text("Загрузка фото…")
                                        .font(type_::LABEL)
                                        .color(t.text_secondary),
                                ),
                        );
                    }
                }
                if let Some(fname) = &msg.file_name {
                    let fsize = msg
                        .file_size
                        .map(format::format_size)
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| "Файл".into());
                    let ext = fname
                        .rsplit('.')
                        .next()
                        .filter(|e| e.len() <= 4 && !e.is_empty())
                        .unwrap_or("FILE")
                        .to_uppercase();
                    let doc_fid = msg.photo_file_id;
                    let doc_path = msg.photo_path.clone();
                    bubble = bubble.child(
                        row()
                            .key(format!("doc-{render_key}"))
                            .role("button")
                            .label(format!("Открыть файл {fname}"))
                            .gap(10.0)
                            .center_y()
                            .px(8.0)
                            .py(6.0)
                            .radius(10.0)
                            .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x26))
                            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0F))
                            .press_scale(0.97)
                            .motion(motion::SNAPPY)
                            .on_press(move |s: &mut State| {
                                s.open_document(doc_fid, doc_path.clone());
                            })
                            .child(
                                el().size(38.0, 38.0)
                                    .radius(10.0)
                                    .fill(tg_blue())
                                    .center()
                                    .child(text(ext).font(type_::LABEL).color(Color::WHITE)),
                            )
                            .child(
                                col()
                                    .shrink()
                                    .gap(1.0)
                                    .child(
                                        text(fname.clone())
                                            .font(type_::LABEL)
                                            .color(t.text)
                                            .truncate(),
                                    )
                                    .child(
                                        text(fsize)
                                            .font(type_::LABEL)
                                            .color(t.text_secondary),
                                    ),
                            ),
                    );
                }
                if !msg.text.is_empty() {
                    bubble = bubble.child(text(msg.text.clone()).font(type_::BODY).color(t.text));
                } else if msg.photo_file_id.is_none() && msg.file_name.is_none() {
                    let fallback = msg
                        .media_kind
                        .clone()
                        .unwrap_or_else(|| "Сообщение".into());
                    bubble = bubble.child(text(fallback).font(type_::BODY).color(t.text));
                }
                let ts = format::format_time(msg.date);
                if !ts.is_empty() || is_out {
                    let mut meta_row = row().w_full().gap(5.0).justify_end().center_y();
                    if !ts.is_empty() {
                        meta_row = meta_row.child(
                            text(ts)
                                .font(type_::LABEL)
                                .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x80)),
                        );
                    }
                    if is_out {
                        let read = last_read_outbox >= msg_id;
                        meta_row = meta_row.child(
                            text(if read { "✓✓" } else { "✓" })
                                .font(type_::LABEL)
                                .color(if read {
                                    Color::srgb_u8(0x74, 0xD0, 0xFF)
                                } else {
                                    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x80)
                                }),
                        );
                    }
                    bubble = bubble.child(meta_row);
                }

                let mut block = col()
                    .key(format!("msg-block-{render_key}"))
                    .gap(4.0)
                    .transition(
                        Transition::offset(0.0, 14.0)
                            .combined(Transition::scale(0.94))
                            .combined(Transition::opacity()),
                    )
                    .motion(motion::SNAPPY)
                    .child(bubble);
                if is_selected {
                    let r_text = msg_text_copy.clone();
                    let e_text = msg_text_copy.clone();
                    let p_msg = msg.clone();
                    let mut acts = row()
                        .key(format!("msg-actions-{msg_id}"))
                        .gap(4.0)
                        .transition(Transition::opacity())
                        .motion(motion::SNAPPY)
                        .child(action_pill("Ответить", t, move |s: &mut State| {
                            s.editing = None;
                            s.reply_to = Some((msg_id, r_text.clone()));
                            s.selected_msg = None;
                        }));
                    if is_out && !msg.text.is_empty() {
                        acts = acts.child(action_pill("Изм.", t, move |s: &mut State| {
                            s.reply_to = None;
                            s.editing = Some((msg_id, e_text.clone()));
                            s.composer = TextEdit::new(e_text.clone());
                            s.selected_msg = None;
                        }));
                    }
                    acts = acts
                        .child(action_pill("Закрепить", t, move |s: &mut State| {
                            if let Some(td) = &s.td {
                                td.pin_chat_message(chat_id, msg_id);
                            }
                            s.pinned_messages.insert(chat_id, p_msg.clone());
                            s.selected_msg = None;
                        }))
                        .child(action_pill("Удалить", t, move |s: &mut State| {
                            if let Some(td) = &s.td {
                                td.delete_messages(chat_id, vec![msg_id], true);
                            }
                            if let Some(list) = s.messages.get_mut(&chat_id) {
                                list.retain(|m| m.id != msg_id);
                            }
                            s.selected_msg = None;
                        }));
                    block = block.child(acts);
                }

                let line = if is_out {
                    row().w_full().justify_end().child(block)
                } else {
                    row().w_full().child(block)
                };
                msg_col = msg_col.child(line);
            }
        }

        let compose_banner = if let Some((_, preview)) = &s.editing {
            compose_mode_banner("Редактирование", preview, t, |s: &mut State| {
                s.editing = None;
                s.composer = TextEdit::new("");
            })
        } else if let Some((_, preview)) = &s.reply_to {
            compose_mode_banner("Ответ", preview, t, |s: &mut State| {
                s.reply_to = None;
            })
        } else {
            el().size(0.0, 0.0)
        };

        let composer_field = text_input(&s.composer, type_::BODY)
            .key("composer-input")
            .label("Сообщение")
            .placeholder("Написать сообщение…", t.text_secondary)
            .color(t.text)
            .w_full()
            .on_edit(|s: &mut State| {
                s.maybe_send_typing();
                &mut s.composer
            })
            .on_submit(|s: &mut State, tx: &mut Tx| s.send_current_message(tx))
            .motion(motion::SNAPPY);
        let composer_box = el()
            .key("composer-box")
            .grow(1.0)
            .shrink()
            .px(14.0)
            .py(9.0)
            .radius(19.0)
            .fill(t.card)
            .motion(motion::SNAPPY)
            .child(auto_grow(composer_field, 1, 6));
        let send_btn = el()
            .key("send-btn")
            .role("button")
            .label("Отправить сообщение")
            .px(16.0)
            .h(38.0)
            .radius(19.0)
            .fill(tg_blue())
            .press_scale(0.93)
            .motion(motion::SNAPPY)
            .center()
            .child(text("Отправить").font(type_::LABEL).color(Color::WHITE))
            .on_press(|s: &mut State, tx: &mut Tx| s.send_current_message(tx));
        let attach_btn = el()
            .key("attach-btn")
            .role("button")
            .label("Прикрепить файл")
            .size(38.0, 38.0)
            .radius(19.0)
            .fill(t.card)
            .hover(t.control_off)
            .press_scale(0.92)
            .motion(motion::SNAPPY)
            .center()
            .child(text("+").font(type_::TITLE).color(t.text_secondary))
            .on_press(|_s: &mut State, tx: &mut Tx| {
                let options = FileDialogOptions {
                    title: "Отправить фото или файл".into(),
                    ..Default::default()
                };
                tx.open_files(options, |s: &mut State, result, tx: &mut Tx| {
                    if let Ok(Some(paths)) = result
                        && !paths.is_empty()
                    {
                        s.send_attached_files(paths, tx);
                    }
                });
            });
        let composer = row()
            .key("composer-row")
            .w_full()
            .px(14.0)
            .py(10.0)
            .gap(8.0)
            .items_end()
            .fill(Color::srgb_u8(0x14, 0x15, 0x19))
            .child(attach_btn)
            .child(composer_box)
            .child(send_btn);

        col()
            .key(format!("pane-{chat_id}"))
            .grow(1.0)
            .h_full()
            .min_h(0.0)
            .fill(Color::srgb_u8(0x0D, 0x0D, 0x11))
            .transition(Transition::opacity())
            .motion(motion::SNAPPY)
            .child(header)
            .child(pinned_banner)
            .child(
                msg_col
                    .scroll(ScrollSpec::stick_bottom())
                    .grow(1.0)
                    .shrink()
                    .min_h(0.0),
            )
            .child(compose_banner)
            .child(composer)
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

    let mut root = row().w_full().h_full().fill(t.bg).child(sidebar).child(pane);
    if s.profile_open
        && let Some(chat_id) = s.selected_chat
        && let Some(chat) = s.chats.get(&chat_id)
    {
        let avatar_el = if let Some(path) = &chat.photo_path
            && let Some(decoded) = s.images.get(path, true)
        {
            el().size(76.0, 76.0)
                .radius(38.0)
                .clip_rounded(38.0)
                .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
        } else {
            let initial = chat
                .title
                .chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .to_string();
            el().size(76.0, 76.0)
                .radius(38.0)
                .fill(tg_blue())
                .center()
                .child(text(initial).font(type_::TITLE).color(Color::WHITE))
        };
        let status = chat
            .user_id
            .and_then(|uid| s.user_statuses.get(&uid))
            .map(String::as_str)
            .unwrap_or("—");
        let bio = chat
            .user_id
            .and_then(|uid| s.user_bios.get(&uid))
            .map(String::as_str)
            .unwrap_or("");
        let mut profile = col()
            .key("profile-panel")
            .w(276.0)
            .h_full()
            .padding(20.0)
            .gap(14.0)
            .fill(Color::srgb_u8(0x14, 0x15, 0x19))
            .transition(Transition::offset(32.0, 0.0).combined(Transition::opacity()))
            .motion(motion::SNAPPY)
            .child(
                row()
                    .w_full()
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
            .child(row().w_full().center().pt(8.0).child(avatar_el))
            .child(
                col()
                    .w_full()
                    .gap(3.0)
                    .center()
                    .child(text(chat.title.clone()).font(type_::TITLE).color(t.text))
                    .child(
                        text(status)
                            .font(type_::LABEL)
                            .color(if status == "в сети" {
                                tg_blue()
                            } else {
                                t.text_secondary
                            }),
                    ),
            );
        if !bio.is_empty() {
            profile = profile.child(
                col()
                    .w_full()
                    .padding(12.0)
                    .gap(4.0)
                    .radius(10.0)
                    .fill(t.card)
                    .child(text("О себе").font(type_::LABEL).color(t.text_secondary))
                    .child(text(bio).font(type_::BODY).color(t.text)),
            );
        }
        root = root.child(profile);
    }
    root
}

fn chat_row_view(s: &State, id: i64) -> El {
    let t = tok::theme(true);
    let Some(chat) = s.chats.get(&id) else {
        return el().h(58.0);
    };
    let selected = s.selected_chat == Some(id);
    let initial = chat
        .title
        .chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string();
    let avatar = if let Some(path) = &chat.photo_path
        && let Some(decoded) = s.images.get(path, true)
    {
        el().size(40.0, 40.0)
            .radius(20.0)
            .clip_rounded(20.0)
            .pixels_fit(&decoded.pixels, SurfaceFit::Fit)
    } else {
        el().size(40.0, 40.0)
            .radius(20.0)
            .fill(if selected { tg_blue() } else { t.control_off })
            .center()
            .child(text(initial).font(type_::LABEL).color(Color::WHITE))
    };
    let title_row = if chat.is_pinned {
        row()
            .w_full()
            .gap(6.0)
            .center_y()
            .child(
                text(chat.title.clone())
                    .font(type_::LABEL)
                    .color(t.text)
                    .truncate(),
            )
            .child(text("•").font(type_::LABEL).color(tg_blue()))
    } else {
        row().w_full().center_y().child(
            text(chat.title.clone())
                .font(type_::LABEL)
                .color(t.text)
                .truncate(),
        )
    };
    let typing = s.chat_actions.get(&chat.id).cloned();
    let preview_text = typing
        .clone()
        .unwrap_or_else(|| chat.last_message.clone());
    let preview_color = if typing.is_some() {
        tg_blue()
    } else {
        t.text_secondary
    };
    let meta = col()
        .grow(1.0)
        .shrink()
        .gap(2.0)
        .child(title_row)
        .child(
            text(preview_text)
                .font(type_::BODY)
                .color(preview_color)
                .truncate(),
        );
    let item = row()
        .w_full()
        .h(58.0)
        .px(10.0)
        .gap(10.0)
        .center_y()
        .radius(radius::SM)
        .fill(if selected {
            tg_blue().alpha(0.22)
        } else {
            Color::TRANSPARENT
        })
        .hover(if selected {
            tg_blue().alpha(0.28)
        } else {
            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A)
        })
        .press_scale(0.98)
        .motion(motion::SNAPPY)
        .on_press(move |s: &mut State| s.select_chat(id))
        .child(avatar)
        .child(meta);
    if chat.unread_count > 0 {
        item.child(
            el().key(format!("unread-{id}"))
                .px(7.0)
                .h(20.0)
                .radius(10.0)
                .fill(tg_blue())
                .transition(Transition::scale(0.6).combined(Transition::opacity()))
                .motion(motion::SNAPPY)
                .center()
                .child(
                    text(chat.unread_count.to_string())
                        .font(type_::LABEL)
                        .color(Color::WHITE),
                ),
        )
    } else {
        item
    }
}

fn filter_pill(active: ChatFilter, kind: ChatFilter, badge: usize, t: Theme) -> El {
    let selected = active == kind;
    let mut pill = el()
        .key(format!("filter-{}", kind.label()))
        .role("button")
        .label(kind.label())
        .grow(1.0)
        .h(26.0)
        .px(6.0)
        .gap(3.0)
        .radius(13.0)
        .fill(if selected { tg_blue() } else { t.card })
        .hover(if selected { tg_blue() } else { t.control_off })
        .press_scale(0.94)
        .motion(motion::SNAPPY)
        .center()
        .child(
            text(kind.label())
                .font(type_::LABEL)
                .color(if selected {
                    Color::WHITE
                } else {
                    t.text_secondary
                }),
        )
        .on_press(move |s: &mut State| s.set_chat_filter(kind));
    if badge > 0 {
        pill = pill.child(
            text(badge.to_string()).font(type_::LABEL).color(if selected {
                Color::WHITE
            } else {
                tg_blue()
            }),
        );
    }
    pill
}

fn action_pill(label: &'static str, t: Theme, on_press: impl Fn(&mut State) + 'static) -> El {
    el().role("button")
        .label(label)
        .px(9.0)
        .h(24.0)
        .radius(12.0)
        .fill(t.card)
        .hover(t.control_off)
        .press_scale(0.93)
        .motion(motion::SNAPPY)
        .center()
        .child(text(label).font(type_::LABEL).color(t.text_secondary))
        .on_press(on_press)
}

fn compose_mode_banner(
    title: &'static str,
    preview: &str,
    t: Theme,
    on_cancel: fn(&mut State),
) -> El {
    row()
        .key("compose-mode-banner")
        .w_full()
        .h(40.0)
        .px(16.0)
        .gap(10.0)
        .center_y()
        .fill(Color::srgb_u8(0x14, 0x16, 0x1C))
        .transition(Transition::offset(0.0, 8.0).combined(Transition::opacity()))
        .motion(motion::SNAPPY)
        .child(el().w(3.0).h(24.0).radius(2.0).fill(tg_blue()))
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(1.0)
                .child(text(title).font(type_::LABEL).color(tg_blue()))
                .child(
                    text(preview.to_string())
                        .font(type_::LABEL)
                        .color(t.text_secondary)
                        .truncate(),
                ),
        )
        .child(
            el().role("button")
                .label("Отмена")
                .size(26.0, 26.0)
                .radius(13.0)
                .hover(t.card)
                .center()
                .child(text("✕").font(type_::LABEL).color(t.text_secondary))
                .on_press(on_cancel),
        )
}

fn demo_chats(s: &mut State) {
    s.screen = Screen::Ready;
    s.chats.insert(
        1,
        ChatSummary {
            id: 1,
            user_id: Some(100),
            kind: ChatKind::Private,
            title: "Pavel Durov".into(),
            last_message: "Rune выглядит очень бодро!".into(),
            unread_count: 2,
            order: 300,
            is_pinned: true,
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
            kind: ChatKind::Group,
            title: "RunaGram Dev".into(),
            last_message: "Собрали первый каркас на commit 080b6271".into(),
            unread_count: 0,
            order: 200,
            is_pinned: false,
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
            kind: ChatKind::Channel,
            title: "Rune Updates".into(),
            last_message: "perf: 40 новых коммитов за ночь".into(),
            unread_count: 5,
            order: 100,
            is_pinned: false,
            last_read_outbox_message_id: 0,
            photo_file_id: None,
            photo_path: None,
        },
    );
    s.selected_chat = Some(2);
    s.user_statuses.insert(101, "в сети".into());
    s.user_bios
        .insert(101, "Нативный Telegram-клиент на Rust и Rune.".into());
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
        ("proxy", |s: &mut State| {
            demo_chats(s);
            s.proxy_open = true;
        }),
        ("multiline", |s: &mut State| {
            demo_chats(s);
            s.composer = TextEdit::new("Первая строка\nВторая строка\nТретья строка\nЧетвёртая строка");
        }),
    ];
    spec.setup = Some(|s: &mut State, waker| {
        s.start_tdlib(waker);
    });
    spec.poll = Some(|s: &mut State, _, _tx: &mut Tx| s.drain_events());
    App::new(spec)
        .titlebar(Titlebar::new(title_bar::TITLEBAR_HEIGHT).controls(false))
        .chrome(Chrome {
            full_size_content: true,
            traffic_lights: None,
            drag_regions: true,
        })
        .run();
}
