use crate::paths::{find_resource, resource_dirs, user_data_root};
use crate::proxy::{ProxySettings, ProxyType};
use std::sync::mpsc;
use libloading::{Library, Symbol};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::ffi::{CStr, CString, c_char, c_double, c_int};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;

type TdCreateClientIdFn = unsafe extern "C" fn() -> c_int;
type TdSendFn = unsafe extern "C" fn(c_int, *const c_char);
type TdReceiveFn = unsafe extern "C" fn(c_double) -> *const c_char;

#[derive(Debug, Clone, Deserialize)]
pub struct TdConfig {
    pub api_id: i32,
    pub api_hash: String,
    #[serde(default)]
    pub use_test_dc: bool,
    #[serde(default = "default_db_dir")]
    pub database_directory: String,
    #[serde(default = "default_files_dir")]
    pub files_directory: String,
}

fn default_db_dir() -> String {
    "tdlib_data".to_string()
}

fn default_files_dir() -> String {
    "tdlib_files".to_string()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChatKind {
    #[default]
    Private,
    Group,
    Channel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ProfileTab {
    #[default]
    Gifts,
    Media,
    Files,
    Voice,
    Links,
}

impl ProfileTab {
    pub fn key(self) -> &'static str {
        match self {
            ProfileTab::Gifts => "gifts",
            ProfileTab::Media => "media",
            ProfileTab::Files => "files",
            ProfileTab::Voice => "voice",
            ProfileTab::Links => "links",
        }
    }

    pub fn from_key(s: &str) -> Option<Self> {
        match s {
            "gifts" => Some(ProfileTab::Gifts),
            "media" => Some(ProfileTab::Media),
            "files" => Some(ProfileTab::Files),
            "voice" => Some(ProfileTab::Voice),
            "links" => Some(ProfileTab::Links),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ProfileTab::Gifts => "Подарки",
            ProfileTab::Media => "Медиа",
            ProfileTab::Files => "Файлы",
            ProfileTab::Voice => "ГС",
            ProfileTab::Links => "Ссылки",
        }
    }
}

#[derive(Debug, Clone)]
pub struct GiftItem {
    pub id: String,
    pub title: String,
    pub emoji: String,
    pub star_count: i64,
    pub number: i32,
    pub is_upgraded: bool,
    pub is_tgs: bool,
    pub is_private: bool,
    pub date: i64,
    pub text: String,
    pub sender_user_id: Option<i64>,
    pub sender_chat_id: Option<i64>,
    pub sticker_file_id: Option<i32>,
    pub sticker_path: Option<PathBuf>,
    pub thumb_file_id: Option<i32>,
    pub thumb_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Default)]
pub struct UserFullProfile {
    pub bio: String,
    pub birthdate: String,
    pub gift_count: i32,
}

#[derive(Debug, Clone, Default)]
pub struct GroupFullProfile {
    pub description: String,
    pub member_count: i32,
    pub gift_count: i32,
}

#[derive(Debug, Clone)]
pub struct ChatFolderInfo {
    pub id: i32,
    pub title: String,
}

#[derive(Debug, Clone)]
pub struct ChatSummary {
    pub id: i64,
    pub user_id: Option<i64>,
    pub supergroup_id: Option<i64>,
    pub basic_group_id: Option<i64>,
    pub kind: ChatKind,
    pub title: String,
    pub last_message: String,
    pub unread_count: i32,
    pub order: i64,
    pub is_pinned: bool,
    pub folder_positions: HashMap<i32, (i64, bool)>,
    pub last_read_outbox_message_id: i64,
    pub photo_file_id: Option<i32>,
    pub photo_path: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct ReactionInfo {
    pub emoji: String,
    pub count: i32,
    pub is_chosen: bool,
}

#[derive(Debug, Clone)]
pub struct ChatMessage {
    pub id: i64,
    pub chat_id: i64,
    pub sender_user_id: Option<i64>,
    pub sender_chat_id: Option<i64>,
    pub text: String,
    pub date: i64,
    pub is_outgoing: bool,
    pub photo_file_id: Option<i32>,
    pub photo_path: Option<PathBuf>,
    pub media_kind: Option<String>,
    pub file_name: Option<String>,
    pub file_size: Option<i64>,
    pub duration: Option<i32>,
    pub video_file_id: Option<i32>,
    pub video_path: Option<PathBuf>,
    pub reply_to_message_id: Option<i64>,
    pub reactions: Vec<ReactionInfo>,
}

#[derive(Debug, Clone)]
pub enum TdEvent {
    AuthState(AuthStateEvent),
    ChatUpdate(ChatSummary),
    MessagesLoaded {
        chat_id: i64,
        messages: Vec<ChatMessage>,
        is_empty: bool,
    },
    NewMessage(ChatMessage),
    MessageSendSucceeded {
        old_message_id: i64,
        message: ChatMessage,
    },
    FileDownloaded {
        file_id: i32,
        path: PathBuf,
    },
    FileProgress {
        file_id: i32,
        downloaded: i64,
        total: i64,
    },
    UserStatus {
        user_id: i64,
        status: String,
    },
    UserBio {
        user_id: i64,
        bio: String,
    },
    UserIdentity {
        user_id: i64,
        name: String,
        username: String,
        phone: String,
    },
    UserFullInfo {
        user_id: i64,
        info: UserFullProfile,
    },
    GroupFullInfo {
        chat_id: i64,
        info: GroupFullProfile,
    },
    ReceivedGifts {
        owner_chat_id: i64,
        total_count: i32,
        gifts: Vec<GiftItem>,
    },
    ProfileTabMessages {
        chat_id: i64,
        tab: ProfileTab,
        messages: Vec<ChatMessage>,
    },
    ChatPosition {
        chat_id: i64,
        folder_id: Option<i32>,
        order: i64,
        is_pinned: bool,
    },
    ChatFoldersUpdated(Vec<ChatFolderInfo>),
    ChatLastMessage {
        chat_id: i64,
        text: String,
        order: Option<i64>,
        is_pinned: Option<bool>,
    },
    ChatUnreadCount {
        chat_id: i64,
        unread_count: i32,
    },
    ChatReadOutbox {
        chat_id: i64,
        last_read_outbox_message_id: i64,
    },
    PinnedMessage {
        chat_id: i64,
        message: ChatMessage,
    },
    ChatAction {
        chat_id: i64,
        action: Option<String>,
    },
    MessagesDeleted {
        chat_id: i64,
        message_ids: Vec<i64>,
    },
    MessageReactions {
        chat_id: i64,
        message_id: i64,
        reactions: Vec<ReactionInfo>,
    },
    ChatSearchResults {
        chat_id: i64,
        message_ids: Vec<i64>,
        messages: Vec<ChatMessage>,
    },
    PublicChatsFound {
        chat_ids: Vec<i64>,
    },
    Error(String),
}

#[derive(Debug, Clone)]
pub enum AuthStateEvent {
    WaitPhoneNumber,
    WaitCode,
    WaitPassword,
    WaitOtherDeviceConfirmation(String),
    Ready,
    Closed,
}

pub struct TdClient {
    _lib: Arc<Library>,
    client_id: c_int,
    send_fn: TdSendFn,
}

fn extract_message_preview(msg: &Value) -> String {
    let text = extract_message_text(msg);
    if !text.trim().is_empty() {
        return text;
    }
    match msg
        .get("content")
        .and_then(|c| c.get("@type"))
        .and_then(|v| v.as_str())
    {
        Some("messagePhoto") => "Фото".to_string(),
        Some("messageVideo") => "Видео".to_string(),
        Some("messageAnimation") => "GIF".to_string(),
        Some("messageDocument") => "Документ".to_string(),
        Some("messageVoiceNote") => "Голосовое сообщение".to_string(),
        Some("messageVideoNote") => "Видеосообщение".to_string(),
        Some("messageAudio") => "Аудио".to_string(),
        Some("messageSticker") => "Стикер".to_string(),
        _ => String::new(),
    }
}

fn extract_message_text(msg: &Value) -> String {
    let content = match msg.get("content") {
        Some(c) => c,
        None => return String::new(),
    };
    match content.get("@type").and_then(|v| v.as_str()) {
        Some("messageText") => content
            .get("text")
            .and_then(|t| t.get("text"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        Some("messagePhoto") => {
            let cap = content
                .get("caption")
                .and_then(|t| t.get("text"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            cap.to_string()
        }
        Some("messageVideo") => content
            .get("caption")
            .and_then(|t| t.get("text"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        Some("messageVoiceNote") => "Голосовое сообщение".to_string(),
        Some("messageSticker") => {
            let emoji = content
                .get("sticker")
                .and_then(|s| s.get("emoji"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if emoji.is_empty() {
                "Стикер".to_string()
            } else {
                emoji.to_string()
            }
        }
        Some("messageDocument") => content
            .get("caption")
            .and_then(|t| t.get("text"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        Some("messageAnimation") => content
            .get("caption")
            .and_then(|t| t.get("text"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        Some(_) => "Сообщение".to_string(),
        None => String::new(),
    }
}

fn format_user_status(status: &Value) -> String {
    match status.get("@type").and_then(|v| v.as_str()) {
        Some("userStatusOnline") => "онлайн".to_string(),
        Some("userStatusRecently") => "был(а) недавно".to_string(),
        Some("userStatusLastWeek") => "был(а) на этой неделе".to_string(),
        Some("userStatusLastMonth") => "был(а) в этом месяце".to_string(),
        Some("userStatusOffline") => {
            let was = status.get("was_online").and_then(|v| v.as_i64()).unwrap_or(0);
            if was <= 0 {
                "был(а) давно".to_string()
            } else {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);
                let diff = (now - was).max(0);
                if diff < 60 {
                    "только что".to_string()
                } else if diff < 3600 {
                    format!("был(а) {} мин назад", diff / 60)
                } else if diff < 86400 {
                    format!("был(а) {} ч назад", diff / 3600)
                } else {
                    "был(а) давно".to_string()
                }
            }
        }
        _ => "был(а) давно".to_string(),
    }
}

fn extract_message_photo(msg: &Value) -> (Option<i32>, Option<PathBuf>) {
    let Some(content) = msg.get("content") else {
        return (None, None);
    };
    if content.get("@type").and_then(|v| v.as_str()) != Some("messagePhoto") {
        return (None, None);
    }
    let Some(sizes) = content
        .get("photo")
        .and_then(|p| p.get("sizes"))
        .and_then(|s| s.as_array())
    else {
        return (None, None);
    };
    // Prefer "m" (~320px) or "x" (~800px), fallback to largest available
    let chosen = sizes
        .iter()
        .find(|s| s.get("type").and_then(|t| t.as_str()) == Some("x"))
        .or_else(|| {
            sizes
                .iter()
                .find(|s| s.get("type").and_then(|t| t.as_str()) == Some("m"))
        })
        .or_else(|| sizes.last());

    let Some(photo_file) = chosen.and_then(|s| s.get("photo")) else {
        return (None, None);
    };
    let file_id = photo_file
        .get("id")
        .and_then(|v| v.as_i64())
        .map(|n| n as i32);
    let mut path = None;
    if let Some(local) = photo_file.get("local") {
        let done = local
            .get("is_downloading_completed")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if done
            && let Some(p) = local.get("path").and_then(|v| v.as_str())
                && !p.is_empty() {
                    path = Some(PathBuf::from(p));
                }
    }
    (file_id, path)
}

fn extract_td_file(file: &Value) -> (Option<i32>, Option<PathBuf>, Option<i64>) {
    let file_id = file.get("id").and_then(|v| v.as_i64()).map(|n| n as i32);
    let size = file
        .get("size")
        .or_else(|| file.get("expected_size"))
        .and_then(|v| v.as_i64());
    let mut path = None;
    if let Some(local) = file.get("local")
        && local
            .get("is_downloading_completed")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        && let Some(p) = local.get("path").and_then(|v| v.as_str())
        && !p.is_empty()
    {
        path = Some(PathBuf::from(p));
    }
    (file_id, path, size)
}

fn extract_message_media(
    msg: &Value,
) -> (
    Option<i32>,
    Option<PathBuf>,
    Option<String>,
    Option<String>,
    Option<i64>,
    Option<i32>,
) {
    let Some(content) = msg.get("content") else {
        return (None, None, None, None, None, None);
    };
    match content.get("@type").and_then(|v| v.as_str()) {
        Some("messagePhoto") => {
            let (fid, path) = extract_message_photo(msg);
            (fid, path, Some("photo".to_string()), None, None, None)
        }
        Some("messageSticker") => {
            let Some(sticker) = content.get("sticker") else {
                return (None, None, Some("sticker".to_string()), None, None, None);
            };
            let is_static_webp = sticker
                .get("format")
                .and_then(|f| f.get("@type"))
                .and_then(|t| t.as_str())
                == Some("stickerFormatWebp");
            let file = if is_static_webp {
                sticker.get("sticker")
            } else {
                sticker
                    .get("thumbnail")
                    .and_then(|t| t.get("file"))
                    .or_else(|| sticker.get("sticker"))
            };
            let (fid, path, size) = file.map(extract_td_file).unwrap_or((None, None, None));
            (fid, path, Some("sticker".to_string()), None, size, None)
        }
        Some("messageVideo") => {
            let Some(video) = content.get("video") else {
                return (None, None, Some("video".to_string()), None, None, None);
            };
            let file_name = video
                .get("file_name")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());
            let duration = video
                .get("duration")
                .and_then(|v| v.as_i64())
                .map(|d| d as i32);
            let thumb = video.get("thumbnail").and_then(|t| t.get("file"));
            let (fid, path, size) = thumb
                .or_else(|| video.get("video"))
                .map(extract_td_file)
                .unwrap_or((None, None, None));
            (
                fid,
                path,
                Some("video".to_string()),
                file_name,
                size,
                duration,
            )
        }
        Some("messageAnimation") => {
            let Some(anim) = content.get("animation") else {
                return (None, None, Some("gif".to_string()), None, None, None);
            };
            let file_name = anim
                .get("file_name")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());
            let duration = anim
                .get("duration")
                .and_then(|v| v.as_i64())
                .map(|d| d as i32);
            let thumb = anim.get("thumbnail").and_then(|t| t.get("file"));
            let (fid, path, size) = thumb
                .or_else(|| anim.get("animation"))
                .map(extract_td_file)
                .unwrap_or((None, None, None));
            (fid, path, Some("gif".to_string()), file_name, size, duration)
        }
        Some("messageDocument") => {
            let Some(doc) = content.get("document") else {
                return (None, None, Some("document".to_string()), None, None, None);
            };
            let file_name = doc
                .get("file_name")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());
            let (fid, path, size) = doc
                .get("document")
                .map(extract_td_file)
                .unwrap_or((None, None, None));
            (
                fid,
                path,
                Some("document".to_string()),
                file_name,
                size,
                None,
            )
        }
        Some("messageVoiceNote") => {
            let duration = content
                .get("voice_note")
                .and_then(|v| v.get("duration"))
                .and_then(|v| v.as_i64())
                .map(|d| d as i32);
            let (fid, path, size) = content
                .get("voice_note")
                .and_then(|v| v.get("voice"))
                .map(extract_td_file)
                .unwrap_or((None, None, None));
            (fid, path, Some("voice".to_string()), None, size, duration)
        }
        _ => (None, None, None, None, None, None),
    }
}

fn extract_reactions(interaction_info: &Value) -> Vec<ReactionInfo> {
    let Some(arr) = interaction_info
        .get("reactions")
        .and_then(|r| r.get("reactions"))
        .and_then(|v| v.as_array())
    else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in arr {
        let emoji = item
            .get("type")
            .filter(|t| t.get("@type").and_then(|v| v.as_str()) == Some("reactionTypeEmoji"))
            .and_then(|t| t.get("emoji"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if emoji.is_empty() {
            continue;
        }
        let count = item
            .get("total_count")
            .and_then(|v| v.as_i64())
            .unwrap_or(0) as i32;
        if count <= 0 {
            continue;
        }
        let is_chosen = item
            .get("is_chosen")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        out.push(ReactionInfo {
            emoji: emoji.to_string(),
            count,
            is_chosen,
        });
    }
    out
}

fn parse_message(msg: &Value) -> Option<ChatMessage> {
    let id = msg.get("id")?.as_i64()?;
    let chat_id = msg.get("chat_id")?.as_i64()?;
    let date = msg.get("date").and_then(|v| v.as_i64()).unwrap_or(0);
    let is_outgoing = msg
        .get("is_outgoing")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let text = extract_message_text(msg);
    let (photo_file_id, photo_path, media_kind, file_name, file_size, duration) =
        extract_message_media(msg);
    let (video_file_id, video_path) = msg
        .get("content")
        .filter(|c| c.get("@type").and_then(|t| t.as_str()) == Some("messageVideo"))
        .and_then(|c| c.get("video"))
        .and_then(|v| v.get("video"))
        .map(|vf| {
            let (fid, path, _) = extract_td_file(vf);
            (fid, path)
        })
        .unwrap_or((None, None));
    let reply_to_message_id = msg
        .get("reply_to")
        .filter(|r| r.get("@type").and_then(|v| v.as_str()) == Some("messageReplyToMessage"))
        .and_then(|r| r.get("message_id"))
        .and_then(|v| v.as_i64())
        .filter(|&n| n != 0);
    let sender = msg.get("sender_id");
    let sender_user_id = sender
        .filter(|s| s.get("@type").and_then(|v| v.as_str()) == Some("messageSenderUser"))
        .and_then(|s| s.get("user_id"))
        .and_then(|v| v.as_i64());
    let sender_chat_id = sender
        .filter(|s| s.get("@type").and_then(|v| v.as_str()) == Some("messageSenderChat"))
        .and_then(|s| s.get("chat_id"))
        .and_then(|v| v.as_i64());
    let reactions = msg
        .get("interaction_info")
        .map(extract_reactions)
        .unwrap_or_default();
    Some(ChatMessage {
        id,
        chat_id,
        sender_user_id,
        sender_chat_id,
        text,
        date,
        is_outgoing,
        photo_file_id,
        photo_path,
        media_kind,
        file_name,
        file_size,
        duration,
        video_file_id,
        video_path,
        reply_to_message_id,
        reactions,
    })
}

impl TdClient {
    pub fn find_dll() -> Option<PathBuf> {
        find_resource(&["libtdjson.dll"])
    }

    pub fn load_config() -> Option<(TdConfig, PathBuf)> {
        let mut candidates = Vec::new();
        if let Ok(env_path) = std::env::var("TELEGGO_CONFIG") {
            candidates.push(PathBuf::from(env_path));
        }
        for dir in resource_dirs() {
            candidates.push(dir.join("tdlib.config.json"));
        }
        candidates.dedup();
        for path in candidates {
            if let Ok(raw) = fs::read_to_string(&path)
                && let Ok(cfg) = serde_json::from_str::<TdConfig>(&raw)
            {
                return Some((cfg, path));
            }
        }
        None
    }

    pub fn start(tx: mpsc::Sender<TdEvent>, waker: Option<rune::Waker>) -> Result<Arc<Self>, String> {
        let dll_path = Self::find_dll().ok_or_else(|| {
            format!(
                "Не найден libtdjson.dll (положи рядом с exe, в {} или задай TELEGGO_RESOURCE_DIR)",
                user_data_root().display()
            )
        })?;

        let lib = unsafe { Library::new(&dll_path) }
            .map_err(|e| format!("Ошибка загрузки {}: {e}", dll_path.display()))?;
        let lib = Arc::new(lib);

        let create_client_id: TdCreateClientIdFn = unsafe {
            let sym: Symbol<TdCreateClientIdFn> = lib
                .get(b"td_create_client_id\0")
                .map_err(|e| format!("Нет td_create_client_id: {e}"))?;
            *sym
        };
        let send_fn: TdSendFn = unsafe {
            let sym: Symbol<TdSendFn> = lib
                .get(b"td_send\0")
                .map_err(|e| format!("Нет td_send: {e}"))?;
            *sym
        };
        let receive_fn: TdReceiveFn = unsafe {
            let sym: Symbol<TdReceiveFn> = lib
                .get(b"td_receive\0")
                .map_err(|e| format!("Нет td_receive: {e}"))?;
            *sym
        };

        let client_id = unsafe { create_client_id() };
        let client = Arc::new(Self {
            _lib: lib.clone(),
            client_id,
            send_fn,
        });

        client.send_json(json!({
            "@type": "setLogVerbosityLevel",
            "new_verbosity_level": 1
        }));

        let rx_lib = lib;
        let rx_send = send_fn;
        let rx_client_id = client_id;
        let cfg_for_loop = Self::load_config();
        thread::spawn(move || {
            let _keep_lib = rx_lib;
            let emit = |ev: TdEvent| { let _ = tx.send(ev); if let Some(w) = &waker { w(); } };
            loop {
                let raw = unsafe { receive_fn(0.5) };
                if raw.is_null() {
                    continue;
                }
                let text = unsafe { CStr::from_ptr(raw) }.to_string_lossy();
                let Ok(val) = serde_json::from_str::<Value>(&text) else {
                    continue;
                };
                match val.get("@type").and_then(|v| v.as_str()) {
                    Some("updateAuthorizationState") => {
                        if let Some(state) = val.get("authorization_state") {
                            let state_type =
                                state.get("@type").and_then(|v| v.as_str()).unwrap_or("");
                            eprintln!("[TDLib] auth state: {state_type}");
                            match state_type {
                                "authorizationStateWaitTdlibParameters" => {
                                    if let Some((cfg, cfg_path)) = &cfg_for_loop {
                                        let base = cfg_path
                                            .parent()
                                            .unwrap_or_else(|| std::path::Path::new("."));
                                        let db_dir = base
                                            .join(&cfg.database_directory)
                                            .to_string_lossy()
                                            .replace('/', "\\");
                                        let files_dir = base
                                            .join(&cfg.files_directory)
                                            .to_string_lossy()
                                            .replace('/', "\\");
                                        let params = json!({
                                            "@type": "setTdlibParameters",
                                            "use_test_dc": cfg.use_test_dc,
                                            "database_directory": db_dir,
                                            "files_directory": files_dir,
                                            "use_file_database": true,
                                            "use_chat_info_database": true,
                                            "use_message_database": true,
                                            "use_secret_chats": false,
                                            "api_id": cfg.api_id,
                                            "api_hash": cfg.api_hash,
                                            "system_language_code": "ru",
                                            "device_model": "RunaGram",
                                            "system_version": "Windows",
                                            "application_version": "0.1.0"
                                        });
                                        if let Ok(s) = CString::new(params.to_string()) {
                                            unsafe { rx_send(rx_client_id, s.as_ptr()) };
                                        }
                                    } else {
                                        let _ = emit(TdEvent::Error(
                                            "Не найден tdlib.config.json".to_string(),
                                        ));
                                    }
                                }
                                "authorizationStateWaitPhoneNumber" => {
                                    let _ = emit(TdEvent::AuthState(AuthStateEvent::WaitPhoneNumber));
                                }
                                "authorizationStateWaitCode" => {
                                    let _ = emit(TdEvent::AuthState(AuthStateEvent::WaitCode));
                                }
                                "authorizationStateWaitPassword" => {
                                    let _ =
                                        emit(TdEvent::AuthState(AuthStateEvent::WaitPassword));
                                }
                                "authorizationStateWaitOtherDeviceConfirmation" => {
                                    let link = state
                                        .get("link")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("")
                                        .to_string();
                                    let _ = emit(TdEvent::AuthState(
                                        AuthStateEvent::WaitOtherDeviceConfirmation(link),
                                    ));
                                }
                                "authorizationStateReady" => {
                                    let _ = emit(TdEvent::AuthState(AuthStateEvent::Ready));
                                }
                                "authorizationStateClosed" => {
                                    let _ = emit(TdEvent::AuthState(AuthStateEvent::Closed));
                                    break;
                                }
                                _ => {}
                            }
                        }
                    }
                    Some("updateNewChat") => {
                        if let Some(chat) = val.get("chat") {
                            let id = chat.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
                            let title = chat
                                .get("title")
                                .and_then(|v| v.as_str())
                                .unwrap_or("Без названия")
                                .to_string();
                            let last_message = chat
                                .get("last_message")
                                .map(extract_message_preview)
                                .unwrap_or_default();
                            let unread_count = chat
                                .get("unread_count")
                                .and_then(|v| v.as_i64())
                                .unwrap_or(0) as i32;
                            let last_read_outbox_message_id = chat
                                .get("last_read_outbox_message_id")
                                .and_then(|v| v.as_i64())
                                .unwrap_or(0);
                            let positions_arr = chat.get("positions").and_then(|p| p.as_array());
                            let main_pos = positions_arr.and_then(|arr| {
                                arr.iter()
                                    .find(|pos| {
                                        pos.get("list")
                                            .and_then(|l| l.get("@type"))
                                            .and_then(|t| t.as_str())
                                            == Some("chatListMain")
                                    })
                                    .or_else(|| arr.first())
                            });
                            let order = main_pos
                                .and_then(|pos| pos.get("order"))
                                .and_then(|o| o.as_str())
                                .and_then(|s| s.parse::<i64>().ok())
                                .unwrap_or(0);
                            let is_pinned = main_pos
                                .and_then(|pos| pos.get("is_pinned"))
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false);
                            let mut folder_positions = HashMap::new();
                            if let Some(arr) = positions_arr {
                                for pos in arr {
                                    let list = pos.get("list");
                                    if list
                                        .and_then(|l| l.get("@type"))
                                        .and_then(|t| t.as_str())
                                        == Some("chatListFolder")
                                        && let Some(fid) = list
                                            .and_then(|l| l.get("chat_folder_id"))
                                            .and_then(|v| v.as_i64())
                                            .map(|n| n as i32)
                                    {
                                        let f_order = pos
                                            .get("order")
                                            .and_then(|o| o.as_str())
                                            .and_then(|s| s.parse::<i64>().ok())
                                            .unwrap_or(0);
                                        let f_pinned = pos
                                            .get("is_pinned")
                                            .and_then(|v| v.as_bool())
                                            .unwrap_or(false);
                                        folder_positions.insert(fid, (f_order, f_pinned));
                                    }
                                }
                            }

                            let mut photo_file_id = None;
                            let mut photo_path = None;
                            if let Some(small) = chat
                                .get("photo")
                                .and_then(|p| p.get("small"))
                            {
                                photo_file_id =
                                    small.get("id").and_then(|v| v.as_i64()).map(|n| n as i32);
                                if let Some(local) = small.get("local") {
                                    let done = local
                                        .get("is_downloading_completed")
                                        .and_then(|v| v.as_bool())
                                        .unwrap_or(false);
                                    if done
                                        && let Some(p) = local.get("path").and_then(|v| v.as_str())
                                            && !p.is_empty() {
                                                photo_path = Some(PathBuf::from(p));
                                            }
                                }
                            }

                            let chat_type = chat.get("type");
                            let kind = match chat_type
                                .and_then(|t| t.get("@type"))
                                .and_then(|v| v.as_str())
                            {
                                Some("chatTypeBasicGroup") => ChatKind::Group,
                                Some("chatTypeSupergroup") => {
                                    let is_channel = chat_type
                                        .and_then(|t| t.get("is_channel"))
                                        .and_then(|v| v.as_bool())
                                        .unwrap_or(false);
                                    if is_channel {
                                        ChatKind::Channel
                                    } else {
                                        ChatKind::Group
                                    }
                                }
                                _ => ChatKind::Private,
                            };
                            let user_id = chat_type
                                .filter(|t| t.get("@type").and_then(|v| v.as_str()) == Some("chatTypePrivate"))
                                .and_then(|t| t.get("user_id"))
                                .and_then(|v| v.as_i64());
                            let supergroup_id = chat_type
                                .filter(|t| t.get("@type").and_then(|v| v.as_str()) == Some("chatTypeSupergroup"))
                                .and_then(|t| t.get("supergroup_id"))
                                .and_then(|v| v.as_i64());
                            let basic_group_id = chat_type
                                .filter(|t| t.get("@type").and_then(|v| v.as_str()) == Some("chatTypeBasicGroup"))
                                .and_then(|t| t.get("basic_group_id"))
                                .and_then(|v| v.as_i64());

                            if id != 0 {
                                let _ = emit(TdEvent::ChatUpdate(ChatSummary {
                                    id,
                                    user_id,
                                    supergroup_id,
                                    basic_group_id,
                                    kind,
                                    title,
                                    last_message,
                                    unread_count,
                                    order,
                                    is_pinned,
                                    folder_positions,
                                    last_read_outbox_message_id,
                                    photo_file_id,
                                    photo_path,
                                }));
                            }
                        }
                    }
                    Some("updateFile") => {
                        if let Some(file) = val.get("file") {
                            let file_id = file.get("id").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                            let total = file
                                .get("size")
                                .or_else(|| file.get("expected_size"))
                                .and_then(|v| v.as_i64())
                                .unwrap_or(0);
                            if let Some(local) = file.get("local") {
                                let done = local
                                    .get("is_downloading_completed")
                                    .and_then(|v| v.as_bool())
                                    .unwrap_or(false);
                                if done {
                                    if let Some(p) = local.get("path").and_then(|v| v.as_str())
                                        && !p.is_empty()
                                    {
                                        let _ = emit(TdEvent::FileDownloaded {
                                            file_id,
                                            path: PathBuf::from(p),
                                        });
                                    }
                                } else {
                                    let downloaded = local
                                        .get("downloaded_size")
                                        .and_then(|v| v.as_i64())
                                        .unwrap_or(0);
                                    if downloaded > 0 && total > 0 {
                                        let _ = emit(TdEvent::FileProgress {
                                            file_id,
                                            downloaded,
                                            total,
                                        });
                                    }
                                }
                            }
                        }
                    }
                    Some("updateUser") => {
                        if let Some(user) = val.get("user") {
                            let user_id = user.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
                            if user_id != 0 {
                                if let Some(st) = user.get("status") {
                                    let _ = emit(TdEvent::UserStatus {
                                        user_id,
                                        status: format_user_status(st),
                                    });
                                }
                                let first = user
                                    .get("first_name")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("");
                                let last = user
                                    .get("last_name")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("");
                                let name = format!("{first} {last}").trim().to_string();
                                let username = user
                                    .get("usernames")
                                    .and_then(|u| u.get("active_usernames"))
                                    .and_then(|a| a.as_array())
                                    .and_then(|arr| arr.first())
                                    .and_then(|v| v.as_str())
                                    .or_else(|| {
                                        user.get("usernames")
                                            .and_then(|u| u.get("editable_username"))
                                            .and_then(|v| v.as_str())
                                    })
                                    .unwrap_or("")
                                    .to_string();
                                let phone = user
                                    .get("phone_number")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                if !name.is_empty() || !username.is_empty() || !phone.is_empty() {
                                    emit(TdEvent::UserIdentity {
                                        user_id,
                                        name,
                                        username,
                                        phone,
                                    });
                                }
                            }
                        }
                    }
                    Some("updateUserStatus") => {
                        let user_id = val.get("user_id").and_then(|v| v.as_i64()).unwrap_or(0);
                        if user_id != 0
                            && let Some(st) = val.get("status") {
                                let _ = emit(TdEvent::UserStatus {
                                    user_id,
                                    status: format_user_status(st),
                                });
                            }
                    }
                    Some("updateChatFolders") => {
                        let mut folders = Vec::new();
                        if let Some(arr) = val.get("chat_folders").and_then(|v| v.as_array()) {
                            for f in arr {
                                let id = f.get("id").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                                let title = f
                                    .get("name")
                                    .and_then(|n| n.get("text"))
                                    .and_then(|t| t.get("text"))
                                    .and_then(|s| s.as_str())
                                    .unwrap_or("")
                                    .trim()
                                    .to_string();
                                if id != 0 && !title.is_empty() {
                                    folders.push(ChatFolderInfo { id, title });
                                }
                            }
                        }
                        emit(TdEvent::ChatFoldersUpdated(folders));
                    }
                    Some("updateChatPosition") => {
                        let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
                        if chat_id != 0
                            && let Some(pos) = val.get("position")
                        {
                            let list = pos.get("list");
                            let list_type = list
                                .and_then(|l| l.get("@type"))
                                .and_then(|t| t.as_str());
                            let folder_id = match list_type {
                                Some("chatListMain") => Some(None),
                                Some("chatListFolder") => list
                                    .and_then(|l| l.get("chat_folder_id"))
                                    .and_then(|v| v.as_i64())
                                    .map(|n| Some(n as i32)),
                                _ => None,
                            };
                            if let Some(folder_id) = folder_id {
                                let order = pos
                                    .get("order")
                                    .and_then(|o| o.as_str())
                                    .and_then(|s| s.parse::<i64>().ok())
                                    .unwrap_or(0);
                                let is_pinned = pos
                                    .get("is_pinned")
                                    .and_then(|v| v.as_bool())
                                    .unwrap_or(false);
                                emit(TdEvent::ChatPosition {
                                    chat_id,
                                    folder_id,
                                    order,
                                    is_pinned,
                                });
                            }
                        }
                    }
                    Some("updateChatLastMessage") => {
                        let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
                        if chat_id != 0 {
                            let positions_arr = val.get("positions").and_then(|p| p.as_array());
                            let main_pos = positions_arr.and_then(|arr| {
                                arr.iter().find(|pos| {
                                    pos.get("list")
                                        .and_then(|l| l.get("@type"))
                                        .and_then(|t| t.as_str())
                                        == Some("chatListMain")
                                })
                            });
                            let order = main_pos
                                .and_then(|pos| pos.get("order"))
                                .and_then(|o| o.as_str())
                                .and_then(|s| s.parse::<i64>().ok());
                            let is_pinned = main_pos
                                .and_then(|pos| pos.get("is_pinned"))
                                .and_then(|v| v.as_bool());
                            let preview = val
                                .get("last_message")
                                .map(extract_message_preview)
                                .unwrap_or_default();
                            emit(TdEvent::ChatLastMessage {
                                chat_id,
                                text: preview,
                                order,
                                is_pinned,
                            });
                            if let Some(arr) = positions_arr {
                                for pos in arr {
                                    let list = pos.get("list");
                                    if list
                                        .and_then(|l| l.get("@type"))
                                        .and_then(|t| t.as_str())
                                        == Some("chatListFolder")
                                        && let Some(fid) = list
                                            .and_then(|l| l.get("chat_folder_id"))
                                            .and_then(|v| v.as_i64())
                                            .map(|n| n as i32)
                                    {
                                        let f_order = pos
                                            .get("order")
                                            .and_then(|o| o.as_str())
                                            .and_then(|s| s.parse::<i64>().ok())
                                            .unwrap_or(0);
                                        let f_pinned = pos
                                            .get("is_pinned")
                                            .and_then(|v| v.as_bool())
                                            .unwrap_or(false);
                                        emit(TdEvent::ChatPosition {
                                            chat_id,
                                            folder_id: Some(fid),
                                            order: f_order,
                                            is_pinned: f_pinned,
                                        });
                                    }
                                }
                            }
                            if let Some(lm) = val.get("last_message")
                                && let Some(msg) = parse_message(lm)
                            {
                                emit(TdEvent::NewMessage(msg));
                            }
                        }
                    }
                    Some("updateChatReadInbox") => {
                        let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
                        if chat_id != 0 {
                            let unread_count = val
                                .get("unread_count")
                                .and_then(|v| v.as_i64())
                                .unwrap_or(0) as i32;
                            emit(TdEvent::ChatUnreadCount {
                                chat_id,
                                unread_count,
                            });
                        }
                    }
                    Some("updateChatReadOutbox") => {
                        let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
                        let last_read_outbox_message_id = val
                            .get("last_read_outbox_message_id")
                            .and_then(|v| v.as_i64())
                            .unwrap_or(0);
                        if chat_id != 0 && last_read_outbox_message_id != 0 {
                            emit(TdEvent::ChatReadOutbox {
                                chat_id,
                                last_read_outbox_message_id,
                            });
                        }
                    }
                    Some("updateChatAction") => {
                        let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
                        if chat_id != 0 {
                            let action = val
                                .get("action")
                                .and_then(|a| a.get("@type"))
                                .and_then(|t| t.as_str())
                                .and_then(|t| match t {
                                    "chatActionTyping" => Some("печатает…".to_string()),
                                    "chatActionRecordingVoiceNote" => {
                                        Some("записывает голосовое…".to_string())
                                    }
                                    "chatActionRecordingVideo" => {
                                        Some("записывает видео…".to_string())
                                    }
                                    "chatActionUploadingPhoto" => {
                                        Some("отправляет фото…".to_string())
                                    }
                                    "chatActionUploadingDocument" => {
                                        Some("отправляет файл…".to_string())
                                    }
                                    _ => None,
                                });
                            let _ = emit(TdEvent::ChatAction { chat_id, action });
                        }
                    }
                    Some("updateDeleteMessages") => {
                        let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
                        let is_permanent = val
                            .get("is_permanent")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false);
                        if chat_id != 0 && is_permanent {
                            let message_ids: Vec<i64> = val
                                .get("message_ids")
                                .and_then(|a| a.as_array())
                                .map(|arr| arr.iter().filter_map(|v| v.as_i64()).collect())
                                .unwrap_or_default();
                            if !message_ids.is_empty() {
                                let _ = emit(TdEvent::MessagesDeleted {
                                    chat_id,
                                    message_ids,
                                });
                            }
                        }
                    }
                    Some("updateMessageSendSucceeded") => {
                        let old_id = val
                            .get("old_message_id")
                            .and_then(|v| v.as_i64())
                            .unwrap_or(0);
                        if old_id != 0
                            && let Some(msg) = val.get("message").and_then(parse_message)
                        {
                            let _ = emit(TdEvent::MessageSendSucceeded {
                                old_message_id: old_id,
                                message: msg,
                            });
                        }
                    }
                    Some("updateNewMessage") => {
                        if let Some(msg) = val.get("message").and_then(parse_message) {
                            let _ = emit(TdEvent::NewMessage(msg));
                        }
                    }
                    Some("userFullInfo") => {
                        if let Some(user_id) = val
                            .get("@extra")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.strip_prefix("bio:"))
                            .and_then(|s| s.parse::<i64>().ok())
                        {
                            let bio = val
                                .get("bio")
                                .and_then(|b| b.get("text"))
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string();
                            let birthdate = val
                                .get("birthdate")
                                .map(|b| {
                                    let d = b.get("day").and_then(|v| v.as_i64()).unwrap_or(0);
                                    let m = b.get("month").and_then(|v| v.as_i64()).unwrap_or(0);
                                    let y = b.get("year").and_then(|v| v.as_i64()).unwrap_or(0);
                                    if d > 0 && m > 0 {
                                        if y > 0 {
                                            format!("{d:02}.{m:02}.{y}")
                                        } else {
                                            format!("{d:02}.{m:02}")
                                        }
                                    } else {
                                        String::new()
                                    }
                                })
                                .unwrap_or_default();
                            let gift_count = val
                                .get("gift_count")
                                .and_then(|v| v.as_i64())
                                .unwrap_or(0) as i32;
                            emit(TdEvent::UserBio {
                                user_id,
                                bio: bio.clone(),
                            });
                            emit(TdEvent::UserFullInfo {
                                user_id,
                                info: UserFullProfile {
                                    bio,
                                    birthdate,
                                    gift_count,
                                },
                            });
                        }
                    }
                    Some("supergroupFullInfo") => {
                        if let Some(chat_id) = val
                            .get("@extra")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.strip_prefix("sginfo:"))
                            .and_then(|s| s.parse::<i64>().ok())
                        {
                            let description = val
                                .get("description")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string();
                            let member_count = val
                                .get("member_count")
                                .and_then(|v| v.as_i64())
                                .unwrap_or(0) as i32;
                            let gift_count = val
                                .get("gift_count")
                                .and_then(|v| v.as_i64())
                                .unwrap_or(0) as i32;
                            emit(TdEvent::GroupFullInfo {
                                chat_id,
                                info: GroupFullProfile {
                                    description,
                                    member_count,
                                    gift_count,
                                },
                            });
                        }
                    }
                    Some("basicGroupFullInfo") => {
                        if let Some(chat_id) = val
                            .get("@extra")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.strip_prefix("bginfo:"))
                            .and_then(|s| s.parse::<i64>().ok())
                        {
                            let description = val
                                .get("description")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string();
                            let member_count = val
                                .get("members")
                                .and_then(|v| v.as_array())
                                .map_or(0, |a| a.len() as i32);
                            emit(TdEvent::GroupFullInfo {
                                chat_id,
                                info: GroupFullProfile {
                                    description,
                                    member_count,
                                    gift_count: 0,
                                },
                            });
                        }
                    }
                    Some("receivedGifts") => {
                        if let Some(owner_chat_id) = val
                            .get("@extra")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.strip_prefix("gifts:"))
                            .and_then(|s| s.parse::<i64>().ok())
                        {
                            let total_count = val
                                .get("total_count")
                                .and_then(|v| v.as_i64())
                                .unwrap_or(0) as i32;
                            let mut gifts = Vec::new();
                            if let Some(arr) = val.get("gifts").and_then(|v| v.as_array()) {
                                for item in arr {
                                    let id = item
                                        .get("received_gift_id")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("")
                                        .to_string();
                                    let Some(sent) = item.get("gift") else {
                                        continue;
                                    };
                                    let sent_type = sent.get("@type").and_then(|v| v.as_str());
                                    let (title, star_count, number, is_upgraded, sticker) =
                                        if sent_type == Some("sentGiftUpgraded") {
                                            let g = sent.get("gift");
                                            let title = g
                                                .and_then(|x| x.get("title"))
                                                .and_then(|v| v.as_str())
                                                .unwrap_or("Подарок")
                                                .to_string();
                                            let num = g
                                                .and_then(|x| x.get("number"))
                                                .and_then(|v| v.as_i64())
                                                .unwrap_or(0) as i32;
                                            let st = g
                                                .and_then(|x| x.get("model"))
                                                .and_then(|m| m.get("sticker"));
                                            (title, 0i64, num, true, st)
                                        } else {
                                            let g = sent.get("gift");
                                            let stars = g
                                                .and_then(|x| x.get("star_count"))
                                                .and_then(|v| v.as_i64())
                                                .unwrap_or(0);
                                            let st = g.and_then(|x| x.get("sticker"));
                                            ("Подарок".to_string(), stars, 0i32, false, st)
                                        };
                                    let emoji = sticker
                                        .and_then(|s| s.get("emoji"))
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("🎁")
                                        .to_string();
                                    let is_tgs = sticker
                                        .and_then(|s| s.get("format"))
                                        .and_then(|f| f.get("@type"))
                                        .and_then(|t| t.as_str())
                                        == Some("stickerFormatTgs");
                                    let (sticker_file_id, sticker_path, _) = sticker
                                        .and_then(|s| s.get("sticker"))
                                        .map(extract_td_file)
                                        .unwrap_or((None, None, None));
                                    let thumb_obj = sticker
                                        .and_then(|s| s.get("thumbnail"))
                                        .filter(|t| {
                                            matches!(
                                                t.get("format")
                                                    .and_then(|f| f.get("@type"))
                                                    .and_then(|v| v.as_str()),
                                                Some(
                                                    "thumbnailFormatWebp"
                                                        | "thumbnailFormatPng"
                                                        | "thumbnailFormatJpeg"
                                                )
                                            )
                                        });
                                    let (thumb_file_id, thumb_path, _) = thumb_obj
                                        .and_then(|t| t.get("file"))
                                        .map(extract_td_file)
                                        .unwrap_or((None, None, None));
                                    let is_private = item
                                        .get("is_private")
                                        .and_then(|v| v.as_bool())
                                        .unwrap_or(false);
                                    let date = item
                                        .get("date")
                                        .and_then(|v| v.as_i64())
                                        .unwrap_or(0);
                                    let text = item
                                        .get("text")
                                        .and_then(|t| t.get("text"))
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("")
                                        .to_string();
                                    let sender = item.get("sender_id");
                                    let sender_user_id = sender
                                        .filter(|s| {
                                            s.get("@type").and_then(|v| v.as_str())
                                                == Some("messageSenderUser")
                                        })
                                        .and_then(|s| s.get("user_id"))
                                        .and_then(|v| v.as_i64());
                                    let sender_chat_id = sender
                                        .filter(|s| {
                                            s.get("@type").and_then(|v| v.as_str())
                                                == Some("messageSenderChat")
                                        })
                                        .and_then(|s| s.get("chat_id"))
                                        .and_then(|v| v.as_i64());
                                    gifts.push(GiftItem {
                                        id,
                                        title,
                                        emoji,
                                        star_count,
                                        number,
                                        is_upgraded,
                                        is_tgs,
                                        is_private,
                                        date,
                                        text,
                                        sender_user_id,
                                        sender_chat_id,
                                        sticker_file_id,
                                        sticker_path,
                                        thumb_file_id,
                                        thumb_path,
                                    });
                                }
                            }
                            emit(TdEvent::ReceivedGifts {
                                owner_chat_id,
                                total_count,
                                gifts,
                            });
                        }
                    }
                    Some("message") => {
                        if let Some(chat_id) = val
                            .get("@extra")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.strip_prefix("pin:"))
                            .and_then(|s| s.parse::<i64>().ok())
                            && let Some(msg) = parse_message(&val) {
                                let _ = emit(TdEvent::PinnedMessage {
                                    chat_id,
                                    message: msg,
                                });
                            }
                    }
                    Some("messages") => {
                        let extra_chat_id = val
                            .get("@extra")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.strip_prefix("hist:"))
                            .and_then(|s| s.parse::<i64>().ok());

                        let list: Vec<ChatMessage> = val
                            .get("messages")
                            .and_then(|m| m.as_array())
                            .map(|arr| {
                                let mut out: Vec<ChatMessage> =
                                    arr.iter().filter_map(parse_message).collect();
                                out.reverse();
                                out
                            })
                            .unwrap_or_default();

                        let chat_id = extra_chat_id
                            .or_else(|| list.first().map(|m| m.chat_id))
                            .unwrap_or(0);
                        if chat_id != 0 {
                            let _ = emit(TdEvent::MessagesLoaded {
                                chat_id,
                                is_empty: list.is_empty(),
                                messages: list,
                            });
                        }
                    }
                    Some("updateMessageInteractionInfo") => {
                        let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
                        let message_id =
                            val.get("message_id").and_then(|v| v.as_i64()).unwrap_or(0);
                        if chat_id != 0 && message_id != 0 {
                            let reactions = val
                                .get("interaction_info")
                                .map(extract_reactions)
                                .unwrap_or_default();
                            emit(TdEvent::MessageReactions {
                                chat_id,
                                message_id,
                                reactions,
                            });
                        }
                    }
                    Some("foundChatMessages") => {
                        let extra = val.get("@extra").and_then(|v| v.as_str()).unwrap_or("");
                        if let Some(chat_id) = extra
                            .strip_prefix("search_chat:")
                            .and_then(|s| s.parse::<i64>().ok())
                        {
                            let mut messages = Vec::new();
                            let mut message_ids = Vec::new();
                            if let Some(arr) = val.get("messages").and_then(|v| v.as_array()) {
                                for m in arr {
                                    if let Some(parsed) = parse_message(m) {
                                        message_ids.push(parsed.id);
                                        messages.push(parsed);
                                    }
                                }
                            }
                            emit(TdEvent::ChatSearchResults {
                                chat_id,
                                message_ids,
                                messages,
                            });
                        } else if let Some(rest) = extra.strip_prefix("ptab:") {
                            let mut parts = rest.splitn(2, ':');
                            if let (Some(cid_s), Some(tab_s)) = (parts.next(), parts.next())
                                && let Ok(chat_id) = cid_s.parse::<i64>()
                                && let Some(tab) = ProfileTab::from_key(tab_s)
                            {
                                let messages: Vec<ChatMessage> = val
                                    .get("messages")
                                    .and_then(|v| v.as_array())
                                    .map(|arr| arr.iter().filter_map(parse_message).collect())
                                    .unwrap_or_default();
                                emit(TdEvent::ProfileTabMessages {
                                    chat_id,
                                    tab,
                                    messages,
                                });
                            }
                        }
                    }
                    Some("chats") => {
                        if val.get("@extra").and_then(|v| v.as_str()) == Some("search_public") {
                            let chat_ids = val
                                .get("chat_ids")
                                .and_then(|v| v.as_array())
                                .map(|arr| arr.iter().filter_map(|v| v.as_i64()).collect())
                                .unwrap_or_default();
                            emit(TdEvent::PublicChatsFound { chat_ids });
                        }
                    }
                    Some("ok") => {
                        if val.get("@extra").and_then(|v| v.as_str()) == Some("loadChats") {
                            let req = json!({
                                "@type": "loadChats",
                                "@extra": "loadChats",
                                "chat_list": { "@type": "chatListMain" },
                                "limit": 100
                            });
                            if let Ok(c_req) = CString::new(req.to_string()) {
                                unsafe { rx_send(rx_client_id, c_req.as_ptr()) };
                            }
                        }
                    }
                    Some("error") => {
                        let code = val.get("code").and_then(|v| v.as_i64()).unwrap_or(0);
                        let is_load_chats_end = code == 404
                            && val.get("@extra").and_then(|v| v.as_str()) == Some("loadChats");
                        if !is_load_chats_end {
                            let msg = val
                                .get("message")
                                .and_then(|v| v.as_str())
                                .unwrap_or("TDLib error")
                                .to_string();
                            eprintln!("[TDLib] error: {msg}");
                            emit(TdEvent::Error(msg));
                        }
                    }
                    _ => {}
                }
            }
        });

        client.send_json(json!({
            "@type": "getAuthorizationState"
        }));

        Ok(client)
    }

    pub fn send_json(&self, value: Value) {
        if let Ok(s) = CString::new(value.to_string()) {
            unsafe { (self.send_fn)(self.client_id, s.as_ptr()) };
        }
    }

    pub fn set_phone_number(&self, phone: &str) {
        self.send_json(json!({
            "@type": "setAuthenticationPhoneNumber",
            "phone_number": phone
        }));
    }

    pub fn check_code(&self, code: &str) {
        self.send_json(json!({
            "@type": "checkAuthenticationCode",
            "code": code
        }));
    }

    pub fn check_password(&self, password: &str) {
        self.send_json(json!({
            "@type": "checkAuthenticationPassword",
            "password": password
        }));
    }

    pub fn request_qr(&self) {
        self.send_json(json!({
            "@type": "requestQrCodeAuthentication",
            "other_user_ids": []
        }));
    }

    pub fn load_chats(&self, limit: i32) {
        self.send_json(json!({
            "@type": "loadChats",
            "@extra": "loadChats",
            "chat_list": { "@type": "chatListMain" },
            "limit": limit
        }));
    }

    pub fn load_folder_chats(&self, folder_id: i32, limit: i32) {
        self.send_json(json!({
            "@type": "loadChats",
            "@extra": format!("loadFolder:{folder_id}"),
            "chat_list": {
                "@type": "chatListFolder",
                "chat_folder_id": folder_id
            },
            "limit": limit
        }));
    }

    pub fn get_chat_history(&self, chat_id: i64, from_message_id: i64, limit: i32) {
        self.send_json(json!({
            "@type": "getChatHistory",
            "@extra": format!("hist:{chat_id}"),
            "chat_id": chat_id,
            "from_message_id": from_message_id,
            "offset": 0,
            "limit": limit,
            "only_local": false
        }));
    }

    pub fn get_user_full_info(&self, user_id: i64) {
        self.send_json(json!({
            "@type": "getUserFullInfo",
            "@extra": format!("bio:{user_id}"),
            "user_id": user_id
        }));
    }

    pub fn get_chat_pinned_message(&self, chat_id: i64) {
        self.send_json(json!({
            "@type": "getChatPinnedMessage",
            "@extra": format!("pin:{chat_id}"),
            "chat_id": chat_id
        }));
    }

    pub fn download_file(&self, file_id: i32, priority: i32) {
        self.send_json(json!({
            "@type": "downloadFile",
            "file_id": file_id,
            "priority": priority,
            "offset": 0,
            "limit": 0,
            "synchronous": false
        }));
    }

    pub fn view_messages(&self, chat_id: i64, message_ids: Vec<i64>) {
        if message_ids.is_empty() {
            return;
        }
        self.send_json(json!({
            "@type": "viewMessages",
            "chat_id": chat_id,
            "message_ids": message_ids,
            "source": { "@type": "messageSourceChatHistory" },
            "force_read": true
        }));
    }

    pub fn send_chat_action(&self, chat_id: i64, action_type: &str) {
        self.send_json(json!({
            "@type": "sendChatAction",
            "chat_id": chat_id,
            "topic_id": null,
            "business_connection_id": "",
            "action": { "@type": action_type }
        }));
    }

    pub fn send_text_message_reply(&self, chat_id: i64, text: &str, reply_to_message_id: Option<i64>) {
        let mut req = json!({
            "@type": "sendMessage",
            "chat_id": chat_id,
            "input_message_content": {
                "@type": "inputMessageText",
                "text": {
                    "@type": "formattedText",
                    "text": text
                }
            }
        });
        if let Some(reply_id) = reply_to_message_id {
            req["reply_to"] = json!({
                "@type": "inputMessageReplyToMessage",
                "message_id": reply_id
            });
        }
        self.send_json(req);
    }

    pub fn edit_message_text(&self, chat_id: i64, message_id: i64, text: &str) {
        self.send_json(json!({
            "@type": "editMessageText",
            "chat_id": chat_id,
            "message_id": message_id,
            "input_message_content": {
                "@type": "inputMessageText",
                "text": {
                    "@type": "formattedText",
                    "text": text
                }
            }
        }));
    }

    pub fn delete_messages(&self, chat_id: i64, message_ids: Vec<i64>, revoke: bool) {
        self.send_json(json!({
            "@type": "deleteMessages",
            "chat_id": chat_id,
            "message_ids": message_ids,
            "revoke": revoke
        }));
    }

    pub fn pin_chat_message(&self, chat_id: i64, message_id: i64) {
        self.send_json(json!({
            "@type": "pinChatMessage",
            "chat_id": chat_id,
            "message_id": message_id,
            "disable_notification": false,
            "only_for_self": false
        }));
    }

    pub fn unpin_chat_message(&self, chat_id: i64, message_id: i64) {
        self.send_json(json!({
            "@type": "unpinChatMessage",
            "chat_id": chat_id,
            "message_id": message_id
        }));
    }

    pub fn add_reaction(&self, chat_id: i64, message_id: i64, emoji: &str) {
        self.send_json(json!({
            "@type": "addMessageReaction",
            "chat_id": chat_id,
            "message_id": message_id,
            "reaction_type": {
                "@type": "reactionTypeEmoji",
                "emoji": emoji
            },
            "is_big": false,
            "update_recent_reactions": true
        }));
    }

    pub fn remove_reaction(&self, chat_id: i64, message_id: i64, emoji: &str) {
        self.send_json(json!({
            "@type": "removeMessageReaction",
            "chat_id": chat_id,
            "message_id": message_id,
            "reaction_type": {
                "@type": "reactionTypeEmoji",
                "emoji": emoji
            }
        }));
    }

    pub fn search_chat_messages(&self, chat_id: i64, query: &str) {
        self.send_json(json!({
            "@type": "searchChatMessages",
            "@extra": format!("search_chat:{chat_id}"),
            "chat_id": chat_id,
            "topic_id": null,
            "query": query,
            "sender_id": null,
            "from_message_id": 0,
            "offset": 0,
            "limit": 30,
            "filter": null
        }));
    }

    pub fn search_public_chats(&self, query: &str) {
        self.send_json(json!({
            "@type": "searchPublicChats",
            "@extra": "search_public",
            "query": query,
            "type_filter": null
        }));
    }

    pub fn get_supergroup_full_info(&self, chat_id: i64, supergroup_id: i64) {
        self.send_json(json!({
            "@type": "getSupergroupFullInfo",
            "@extra": format!("sginfo:{chat_id}"),
            "supergroup_id": supergroup_id
        }));
    }

    pub fn get_basic_group_full_info(&self, chat_id: i64, basic_group_id: i64) {
        self.send_json(json!({
            "@type": "getBasicGroupFullInfo",
            "@extra": format!("bginfo:{chat_id}"),
            "basic_group_id": basic_group_id
        }));
    }

    pub fn get_received_gifts(&self, owner_chat_id: i64, user_id: Option<i64>) {
        let owner_id = if let Some(uid) = user_id {
            json!({ "@type": "messageSenderUser", "user_id": uid })
        } else {
            json!({ "@type": "messageSenderChat", "chat_id": owner_chat_id })
        };
        self.send_json(json!({
            "@type": "getReceivedGifts",
            "@extra": format!("gifts:{owner_chat_id}"),
            "business_connection_id": "",
            "owner_id": owner_id,
            "collection_id": 0,
            "exclude_unsaved": false,
            "exclude_saved": false,
            "exclude_unlimited": false,
            "exclude_upgradable": false,
            "exclude_non_upgradable": false,
            "exclude_upgraded": false,
            "exclude_without_colors": false,
            "exclude_hosted": false,
            "sort_by_price": false,
            "offset": "",
            "limit": 30
        }));
    }

    pub fn search_profile_tab(&self, chat_id: i64, tab: ProfileTab) {
        let filter_type = match tab {
            ProfileTab::Media => "searchMessagesFilterPhotoAndVideo",
            ProfileTab::Files => "searchMessagesFilterDocument",
            ProfileTab::Voice => "searchMessagesFilterVoiceNote",
            ProfileTab::Links => "searchMessagesFilterUrl",
            ProfileTab::Gifts => return,
        };
        self.send_json(json!({
            "@type": "searchChatMessages",
            "@extra": format!("ptab:{chat_id}:{}", tab.key()),
            "chat_id": chat_id,
            "topic_id": null,
            "query": "",
            "sender_id": null,
            "from_message_id": 0,
            "offset": 0,
            "limit": 40,
            "filter": { "@type": filter_type }
        }));
    }

    pub fn send_file_message(&self, chat_id: i64, path: &str, caption: &str) {
        let lower = path.to_lowercase();
        let is_image = lower.ends_with(".png")
            || lower.ends_with(".jpg")
            || lower.ends_with(".jpeg")
            || lower.ends_with(".webp");
        let content = if is_image {
            json!({
                "@type": "inputMessagePhoto",
                "photo": { "@type": "inputFileLocal", "path": path },
                "caption": { "@type": "formattedText", "text": caption },
                "show_caption_above_media": false,
                "has_spoiler": false
            })
        } else {
            json!({
                "@type": "inputMessageDocument",
                "document": { "@type": "inputFileLocal", "path": path },
                "caption": { "@type": "formattedText", "text": caption }
            })
        };
        self.send_json(json!({
            "@type": "sendMessage",
            "chat_id": chat_id,
            "input_message_content": content
        }));
    }

    pub fn add_proxy(&self, proxy: &ProxySettings) {
        if proxy.server.trim().is_empty() || proxy.port == 0 {
            return;
        }
        let type_obj = match proxy.proxy_type {
            ProxyType::Http => json!({
                "@type": "proxyTypeHttp",
                "username": proxy.username,
                "password": proxy.password,
                "http_only": false
            }),
            ProxyType::Mtproto => json!({
                "@type": "proxyTypeMtproto",
                "secret": proxy.secret
            }),
            ProxyType::Socks5 => json!({
                "@type": "proxyTypeSocks5",
                "username": proxy.username,
                "password": proxy.password
            }),
        };
        self.send_json(json!({
            "@type": "addProxy",
            "proxy": {
                "@type": "proxy",
                "server": proxy.server.trim(),
                "port": proxy.port,
                "type": type_obj
            },
            "enable": true,
            "comment": ""
        }));
    }
}
