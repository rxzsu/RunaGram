use crate::media::{ImageCache, LottieStore};
use crate::proxy::{self, ProxySettings, ProxyType};
use crate::tdlib::{
    AuthStateEvent, ChatFolderInfo, ChatMessage, ChatSummary, GiftItem, GroupFullProfile,
    ProfileTab, ReactionInfo, TdClient, TdEvent, UserFullProfile,
};
use rune::{Color, Live, TextEdit, Tx, Waker, open_path};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, mpsc};

pub fn tg_blue() -> Color {
    Color::srgb_u8(0x2A, 0xAB, 0xEE)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChatFilter {
    #[default]
    All,
    Folder(i32),
}

#[derive(Debug, Clone)]
pub enum Screen {
    Connecting,
    AuthPhone,
    AuthCode,
    AuthPassword,
    AuthQr(String),
    Ready,
    Error(String),
}

pub struct State {
    pub screen: Screen,
    pub status_hint: String,
    pub td: Option<Arc<TdClient>>,
    pub rx: Option<mpsc::Receiver<TdEvent>>,
    pub phone: TextEdit,
    pub code: TextEdit,
    pub password: TextEdit,
    pub composer: TextEdit,
    pub search: TextEdit,
    pub chats: HashMap<i64, ChatSummary>,
    pub chat_order: Vec<i64>,
    pub public_chat_ids: Vec<i64>,
    pub last_search_text: String,
    pub last_public_query: String,
    pub chat_filter: ChatFilter,
    pub folders: Vec<ChatFolderInfo>,
    pub selected_chat: Option<i64>,
    pub messages: HashMap<i64, Vec<ChatMessage>>,
    pub loading_more: HashSet<i64>,
    pub history_exhausted: HashSet<i64>,
    pub preloaded_chats: HashSet<i64>,
    pub user_statuses: HashMap<i64, String>,
    pub user_bios: HashMap<i64, String>,
    pub user_names: HashMap<i64, String>,
    pub user_identities: HashMap<i64, (String, String)>,
    pub user_full_profiles: HashMap<i64, UserFullProfile>,
    pub group_full_profiles: HashMap<i64, GroupFullProfile>,
    pub gifts: HashMap<i64, (i32, Vec<GiftItem>)>,
    pub selected_gift: Option<usize>,
    pub profile_tab: ProfileTab,
    pub profile_tab_items: HashMap<(i64, ProfileTab), Vec<ChatMessage>>,
    pub chat_actions: HashMap<i64, String>,
    pub pinned_messages: HashMap<i64, ChatMessage>,
    pub reply_to: Option<(i64, String)>,
    pub editing: Option<(i64, String)>,
    pub selected_msg: Option<i64>,
    pub reply_highlight_msg: Option<(i64, std::time::Instant)>,
    pub profile_open: bool,
    pub chat_search_open: bool,
    pub chat_search_input: TextEdit,
    pub chat_search_last_query: String,
    pub chat_search_matches: Vec<i64>,
    pub chat_search_index: usize,
    pub next_temp_id: i64,
    pub stable_msg_keys: HashMap<i64, i64>,
    pub images: ImageCache,
    pub lottie: LottieStore,
    pub requested_files: HashSet<i32>,
    pub pending_open_files: HashSet<i32>,
    pub last_typing_sent: Option<(i64, std::time::Instant)>,
    pub scroll_btn_opacity: Live<f32>,
    pub scroll_btn_scale: Live<f32>,
    pub font_applied: bool,
    pub lightbox_path: Option<PathBuf>,
    pub proxy_open: bool,
    pub proxy_type: ProxyType,
    pub proxy_server: TextEdit,
    pub proxy_port: TextEdit,
    pub proxy_user: TextEdit,
    pub proxy_pass: TextEdit,
    pub proxy_secret: TextEdit,
    pub proxy_status: String,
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
            public_chat_ids: Vec::new(),
            last_search_text: String::new(),
            last_public_query: String::new(),
            chat_filter: ChatFilter::All,
            folders: Vec::new(),
            selected_chat: None,
            messages: HashMap::new(),
            loading_more: HashSet::new(),
            history_exhausted: HashSet::new(),
            preloaded_chats: HashSet::new(),
            user_statuses: HashMap::new(),
            user_bios: HashMap::new(),
            user_names: HashMap::new(),
            user_identities: HashMap::new(),
            user_full_profiles: HashMap::new(),
            group_full_profiles: HashMap::new(),
            gifts: HashMap::new(),
            selected_gift: None,
            profile_tab: ProfileTab::Gifts,
            profile_tab_items: HashMap::new(),
            chat_actions: HashMap::new(),
            pinned_messages: HashMap::new(),
            reply_to: None,
            editing: None,
            selected_msg: None,
            reply_highlight_msg: None,
            profile_open: false,
            chat_search_open: false,
            chat_search_input: TextEdit::new(""),
            chat_search_last_query: String::new(),
            chat_search_matches: Vec::new(),
            chat_search_index: 0,
            next_temp_id: -1,
            stable_msg_keys: HashMap::new(),
            images: ImageCache::default(),
            lottie: LottieStore::default(),
            requested_files: HashSet::new(),
            pending_open_files: HashSet::new(),
            last_typing_sent: None,
            scroll_btn_opacity: Live::new(0.0),
            scroll_btn_scale: Live::new(0.75),
            font_applied: false,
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
    pub fn start_tdlib(&mut self, waker: Waker) {
        self.images.set_waker(waker.clone());
        self.lottie.set_waker(waker.clone());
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

    pub fn request_file(&mut self, file_id: i32, priority: i32) {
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
        for (_, list) in self.gifts.values_mut() {
            for g in list.iter_mut() {
                if g.sticker_file_id == Some(file_id) {
                    g.sticker_path = Some(path.clone());
                    if g.is_tgs || path.to_string_lossy().to_lowercase().ends_with(".json") {
                        self.lottie.request(path.clone());
                    }
                }
                if g.thumb_file_id == Some(file_id) {
                    g.thumb_path = Some(path.clone());
                    self.images.request(path.clone(), true);
                }
            }
        }
        for list in self.profile_tab_items.values_mut() {
            for msg in list.iter_mut() {
                if msg.photo_file_id == Some(file_id) {
                    msg.photo_path = Some(path.clone());
                    if msg.media_kind.as_deref() == Some("photo")
                        || msg.media_kind.as_deref() == Some("video")
                        || msg.media_kind.as_deref() == Some("gif")
                    {
                        self.images.request(path.clone(), false);
                    }
                }
            }
        }
        if self.pending_open_files.remove(&file_id) {
            let _ = open_path(path);
        }
    }

    pub fn drain_events(&mut self) -> bool {
        let mut changed = self.images.drain() | self.lottie.drain();
        if let Some((_, at)) = self.reply_highlight_msg
            && at.elapsed().as_secs_f32() >= 1.6
        {
            self.reply_highlight_msg = None;
            changed = true;
        }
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
            let q = self.search.text.trim().to_string();
            if q.chars().count() >= 3 && q != self.last_public_query {
                self.last_public_query = q.clone();
                if let Some(td) = &self.td {
                    td.search_public_chats(&q);
                }
            } else if q.chars().count() < 3 {
                self.last_public_query.clear();
                self.public_chat_ids.clear();
            }
            changed = true;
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
                let chat_id = chat.id;
                let should_preload = self.preloaded_chats.len() < 10
                    && !self.preloaded_chats.contains(&chat_id)
                    && (chat.order != 0 || chat.is_pinned);
                self.chats.insert(chat_id, chat);
                if should_preload && let Some(td) = &self.td {
                    self.preloaded_chats.insert(chat_id);
                    td.get_chat_history(chat_id, 0, 30);
                }
            }
            TdEvent::ChatFoldersUpdated(folders) => {
                if let ChatFilter::Folder(fid) = self.chat_filter
                    && !folders.iter().any(|f| f.id == fid)
                {
                    self.chat_filter = ChatFilter::All;
                }
                if let Some(td) = &self.td {
                    for f in &folders {
                        td.load_folder_chats(f.id, 50);
                    }
                }
                self.folders = folders;
            }
            TdEvent::ChatPosition {
                chat_id,
                folder_id,
                order,
                is_pinned,
            } => {
                if let Some(c) = self.chats.get_mut(&chat_id) {
                    if let Some(fid) = folder_id {
                        if order == 0 && !is_pinned {
                            c.folder_positions.remove(&fid);
                        } else {
                            c.folder_positions.insert(fid, (order, is_pinned));
                        }
                    } else {
                        c.order = order;
                        c.is_pinned = is_pinned;
                    }
                }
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
            TdEvent::UserIdentity {
                user_id,
                name,
                username,
                phone,
            } => {
                if !name.is_empty() {
                    self.user_names.insert(user_id, name);
                }
                let entry = self.user_identities.entry(user_id).or_default();
                if !username.is_empty() {
                    entry.0 = username;
                }
                if !phone.is_empty() {
                    entry.1 = phone;
                }
            }
            TdEvent::UserFullInfo { user_id, info } => {
                if !info.bio.is_empty() {
                    self.user_bios.insert(user_id, info.bio.clone());
                }
                self.user_full_profiles.insert(user_id, info);
            }
            TdEvent::GroupFullInfo { chat_id, info } => {
                self.group_full_profiles.insert(chat_id, info);
            }
            TdEvent::ReceivedGifts {
                owner_chat_id,
                total_count,
                mut gifts,
            } => {
                let mut dl = Vec::new();
                for g in &mut gifts {
                    if let Some(p) = &g.sticker_path {
                        if g.is_tgs || p.to_string_lossy().to_lowercase().ends_with(".json") {
                            self.lottie.request(p.clone());
                        }
                    } else if let Some(fid) = g.sticker_file_id {
                        dl.push((fid, 16));
                    }
                    if let Some(p) = &g.thumb_path {
                        self.images.request(p.clone(), true);
                    } else if let Some(fid) = g.thumb_file_id {
                        dl.push((fid, 12));
                    }
                }
                for (fid, prio) in dl {
                    self.request_file(fid, prio);
                }
                self.gifts.insert(owner_chat_id, (total_count, gifts));
            }
            TdEvent::ProfileTabMessages {
                chat_id,
                tab,
                messages,
            } => {
                let mut dl = Vec::new();
                for m in &messages {
                    if m.media_kind.as_deref() == Some("photo")
                        || m.media_kind.as_deref() == Some("video")
                        || m.media_kind.as_deref() == Some("gif")
                    {
                        if let Some(p) = &m.photo_path {
                            self.images.request(p.clone(), false);
                        } else if let Some(fid) = m.photo_file_id {
                            dl.push(fid);
                        }
                    }
                }
                for fid in dl {
                    self.request_file(fid, 10);
                }
                self.profile_tab_items.insert((chat_id, tab), messages);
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
            TdEvent::MessagesLoaded {
                chat_id,
                messages,
                is_empty,
            } => {
                self.loading_more.remove(&chat_id);
                if is_empty {
                    self.history_exhausted.insert(chat_id);
                }
                self.merge_messages(chat_id, messages);
                if self.selected_chat == Some(chat_id) {
                    self.mark_chat_read(chat_id);
                    let count = self.messages.get(&chat_id).map_or(0, Vec::len);
                    if !is_empty && count < 200 {
                        self.load_older_messages(chat_id);
                    }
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
                    && let Some(pos) = entry.iter().position(|m| m.id < 0 && m.text == msg.text)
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
            TdEvent::MessageReactions {
                chat_id,
                message_id,
                reactions,
            } => {
                if let Some(entry) = self.messages.get_mut(&chat_id)
                    && let Some(m) = entry.iter_mut().find(|m| m.id == message_id)
                {
                    m.reactions = reactions;
                }
            }
            TdEvent::ChatSearchResults {
                chat_id,
                message_ids,
                messages,
            } => {
                self.merge_messages(chat_id, messages);
                if self.selected_chat == Some(chat_id) {
                    self.chat_search_matches = message_ids;
                    self.chat_search_index = 0;
                }
            }
            TdEvent::PublicChatsFound { chat_ids } => {
                self.public_chat_ids = chat_ids;
            }
            TdEvent::Error(err) => {
                self.status_hint = err;
            }
            _ => {}
        }
    }

    fn merge_messages(&mut self, chat_id: i64, messages: Vec<ChatMessage>) {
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
    }

    pub fn rebuild_chat_order(&mut self) {
        let q = self.search.text.trim().to_lowercase();
        let mut list: Vec<(bool, i64, &str, i64)> = self
            .chats
            .values()
            .filter_map(|c| {
                let (is_pinned, order) = match self.chat_filter {
                    ChatFilter::All => (c.is_pinned, c.order),
                    ChatFilter::Folder(fid) => {
                        let &(f_order, f_pinned) = c.folder_positions.get(&fid)?;
                        if f_order == 0 && !f_pinned {
                            return None;
                        }
                        (f_pinned, f_order)
                    }
                };
                if !q.is_empty() {
                    if !c.title.to_lowercase().contains(&q) {
                        return None;
                    }
                } else if self.chat_filter == ChatFilter::All
                    && order == 0
                    && !is_pinned
                    && c.last_message.is_empty()
                {
                    return None;
                }
                Some((is_pinned, order, c.title.as_str(), c.id))
            })
            .collect();
        list.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| b.1.cmp(&a.1))
                .then_with(|| a.2.cmp(b.2))
        });
        self.chat_order = list.into_iter().map(|t| t.3).collect();
    }

    pub fn set_chat_filter(&mut self, filter: ChatFilter) {
        self.chat_filter = filter;
        if let ChatFilter::Folder(fid) = filter
            && let Some(td) = &self.td
        {
            td.load_folder_chats(fid, 50);
        }
        self.rebuild_chat_order();
    }

    pub fn mark_chat_read(&mut self, chat_id: i64) {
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

    pub fn load_older_messages(&mut self, chat_id: i64) {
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

    pub fn maybe_send_typing(&mut self) {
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

    pub fn open_document(&mut self, file_id: Option<i32>, path: Option<PathBuf>) {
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

    pub fn toggle_reaction(&mut self, chat_id: i64, msg_id: i64, emoji: &str) {
        let Some(entry) = self.messages.get_mut(&chat_id) else {
            return;
        };
        let Some(msg) = entry.iter_mut().find(|m| m.id == msg_id) else {
            return;
        };
        let mut removing = false;
        if let Some(r) = msg.reactions.iter_mut().find(|r| r.emoji == emoji) {
            if r.is_chosen {
                r.is_chosen = false;
                r.count -= 1;
                removing = true;
            } else {
                r.is_chosen = true;
                r.count += 1;
            }
        } else {
            msg.reactions.push(ReactionInfo {
                emoji: emoji.to_string(),
                count: 1,
                is_chosen: true,
            });
        }
        msg.reactions.retain(|r| r.count > 0);
        if msg_id > 0
            && let Some(td) = &self.td
        {
            if removing {
                td.remove_reaction(chat_id, msg_id, emoji);
            } else {
                td.add_reaction(chat_id, msg_id, emoji);
            }
        }
    }

    pub fn run_chat_search(&mut self) {
        let Some(chat_id) = self.selected_chat else {
            return;
        };
        let q = self.chat_search_input.text.trim().to_string();
        if q.is_empty() {
            self.chat_search_last_query.clear();
            self.chat_search_matches.clear();
            self.chat_search_index = 0;
            return;
        }
        self.chat_search_last_query = q.clone();
        // Immediate local match while TDLib fetches full server history.
        let ql = q.to_lowercase();
        if let Some(list) = self.messages.get(&chat_id) {
            let mut ids: Vec<i64> = list
                .iter()
                .rev()
                .filter(|m| m.text.to_lowercase().contains(&ql))
                .map(|m| m.id)
                .collect();
            if !ids.is_empty() {
                self.chat_search_matches = std::mem::take(&mut ids);
                self.chat_search_index = 0;
            }
        }
        if let Some(td) = &self.td {
            td.search_chat_messages(chat_id, &q);
        }
    }

    pub fn sender_display_name(&self, msg: &ChatMessage) -> String {
        if msg.is_outgoing {
            return "Вы".into();
        }
        if let Some(uid) = msg.sender_user_id
            && let Some(name) = self.user_names.get(&uid)
            && !name.is_empty()
        {
            return name.clone();
        }
        if let Some(cid) = msg.sender_chat_id
            && let Some(chat) = self.chats.get(&cid)
        {
            return chat.title.clone();
        }
        if let Some(chat) = self.chats.get(&msg.chat_id) {
            return chat.title.clone();
        }
        "Сообщение".into()
    }

    pub fn jump_to_message(&mut self, msg_id: i64, tx: &mut Tx) {
        self.reply_highlight_msg = Some((msg_id, std::time::Instant::now()));
        let render_key = self.stable_msg_keys.get(&msg_id).copied().unwrap_or(msg_id);
        tx.release_stick_bottom("messages");
        tx.scroll_center_in("messages", format!("msg-{render_key}"));
    }

    pub fn step_chat_search(&mut self, delta: isize, tx: &mut Tx) {
        let len = self.chat_search_matches.len();
        if len == 0 {
            return;
        }
        let next = (self.chat_search_index as isize + delta).rem_euclid(len as isize) as usize;
        self.chat_search_index = next;
        let msg_id = self.chat_search_matches[next];
        let render_key = self.stable_msg_keys.get(&msg_id).copied().unwrap_or(msg_id);
        tx.scroll_center_in("messages", format!("msg-{render_key}"));
    }

    pub fn send_attached_files(&mut self, paths: Vec<PathBuf>, tx: &mut Tx) {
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
                sender_user_id: None,
                sender_chat_id: None,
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
                reactions: Vec::new(),
            });
            if let Some(td) = &self.td {
                td.send_file_message(chat_id, &path_str, cap);
            }
        }
        if let Some(tid) = last_temp_id {
            tx.scroll_to_bottom("messages");
            tx.launch_rising("attach-btn", format!("msg-{tid}"), 18.0);
            self.composer = TextEdit::new("");
        }
    }

    pub fn request_profile_data(&mut self, chat_id: i64) {
        let Some(chat) = self.chats.get(&chat_id).cloned() else {
            return;
        };
        if let Some(td) = &self.td {
            if let Some(uid) = chat.user_id {
                td.get_user_full_info(uid);
                td.get_received_gifts(chat_id, Some(uid));
            } else {
                if let Some(sgid) = chat.supergroup_id {
                    td.get_supergroup_full_info(chat_id, sgid);
                } else if let Some(bgid) = chat.basic_group_id {
                    td.get_basic_group_full_info(chat_id, bgid);
                }
                td.get_received_gifts(chat_id, None);
            }
            td.search_profile_tab(chat_id, self.profile_tab);
        }
    }

    pub fn set_profile_tab(&mut self, tab: ProfileTab) {
        self.profile_tab = tab;
        if let Some(chat_id) = self.selected_chat {
            if tab == ProfileTab::Gifts {
                let uid = self.chats.get(&chat_id).and_then(|c| c.user_id);
                if let Some(td) = &self.td {
                    td.get_received_gifts(chat_id, uid);
                }
            } else if let Some(td) = &self.td {
                td.search_profile_tab(chat_id, tab);
            }
        }
    }

    pub fn select_chat(&mut self, chat_id: i64) {
        self.selected_chat = Some(chat_id);
        self.selected_msg = None;
        self.selected_gift = None;
        self.lottie.trim_unused();
        self.reply_to = None;
        self.editing = None;
        self.chat_search_open = false;
        self.chat_search_matches.clear();
        self.chat_search_index = 0;
        self.chat_search_last_query.clear();
        self.chat_search_input = TextEdit::new("");
        self.scroll_btn_opacity.set(0.0);
        self.scroll_btn_scale.set(0.75);
        if let Some(td) = &self.td {
            td.get_chat_history(chat_id, 0, 40);
            td.get_chat_pinned_message(chat_id);
        }
        self.request_profile_data(chat_id);
        self.mark_chat_read(chat_id);
    }

    pub fn send_current_message(&mut self, tx: &mut Tx) {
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

            self.messages.entry(chat_id).or_default().push(ChatMessage {
                id: temp_id,
                chat_id,
                sender_user_id: None,
                sender_chat_id: None,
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
                reactions: Vec::new(),
            });
            if let Some(chat) = self.chats.get_mut(&chat_id) {
                chat.last_message = body.clone();
            }
            tx.scroll_to_bottom("messages");
            tx.launch_rising("composer-input", format!("msg-{temp_id}"), 18.0);

            if let Some(td) = &self.td {
                td.send_text_message_reply(chat_id, &body, reply_id);
            }
        }
        self.composer = TextEdit::new("");
    }

    pub fn save_and_apply_proxy(&mut self) {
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
