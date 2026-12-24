use serde::Deserialize;
use std::collections::HashMap;
use std::path::PathBuf;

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
    pub title: String,
    pub emoji: String,
    pub star_count: i64,
    pub number: i32,
    pub is_upgraded: bool,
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
}

#[derive(Debug, Clone, Default)]
pub struct GroupFullProfile {
    pub description: String,
    pub member_count: i32,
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
    pub title: String,
    pub last_message: String,
    pub last_message_id: i64,
    pub last_message_date: i64,
    pub last_message_outgoing: bool,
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
    pub reply_to_message_id: Option<i64>,
    pub reactions: Vec<ReactionInfo>,
}

#[derive(Debug, Clone)]
pub enum TdEvent {
    AuthState(AuthStateEvent),
    ConnectionState(ConnectionStatus),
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
        message_id: i64,
        date: i64,
        is_outgoing: bool,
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
    Me(MeProfile),
    AccountStatus(String),
    ScopeNotif {
        scope: String,
        settings: ScopeNotif,
    },
    ScopeNotifSaved(String),
    ProxyActive(Option<String>),
    Error(String),
}

#[derive(Debug, Clone, Default)]
pub struct MeProfile {
    pub id: i64,
    pub first_name: String,
    pub last_name: String,
    pub username: String,
    pub phone: String,
    pub photo_file_id: Option<i32>,
    pub photo_path: Option<PathBuf>,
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


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NotifScope {
    Private,
    Groups,
    Channels,
}

impl NotifScope {
    pub const ALL: [NotifScope; 3] = [
        NotifScope::Private,
        NotifScope::Groups,
        NotifScope::Channels,
    ];

    pub fn key(self) -> &'static str {
        match self {
            NotifScope::Private => "private",
            NotifScope::Groups => "groups",
            NotifScope::Channels => "channels",
        }
    }

    pub fn from_key(s: &str) -> Option<Self> {
        match s {
            "private" => Some(NotifScope::Private),
            "groups" => Some(NotifScope::Groups),
            "channels" => Some(NotifScope::Channels),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            NotifScope::Private => "Личные чаты",
            NotifScope::Groups => "Группы",
            NotifScope::Channels => "Каналы",
        }
    }

    pub fn from_td_type(t: &str) -> Option<Self> {
        match t {
            "notificationSettingsScopePrivateChats" => Some(Self::Private),
            "notificationSettingsScopeGroupChats" => Some(Self::Groups),
            "notificationSettingsScopeChannelChats" => Some(Self::Channels),
            _ => None,
        }
    }

    pub fn td_type(self) -> &'static str {
        match self {
            NotifScope::Private => "notificationSettingsScopePrivateChats",
            NotifScope::Groups => "notificationSettingsScopeGroupChats",
            NotifScope::Channels => "notificationSettingsScopeChannelChats",
        }
    }
}

/// Subset of TDLib `scopeNotificationSettings` exposed in the Notifications page.
#[derive(Debug, Clone)]
pub struct ScopeNotif {
    pub mute_for: i64,
    pub sound_id: i64,
    pub show_preview: bool,
    pub use_default_mute_stories: bool,
    pub mute_stories: bool,
    pub story_sound_id: i64,
    pub show_story_poster: bool,
    pub disable_pinned_message_notifications: bool,
    pub disable_mention_notifications: bool,
}

impl ScopeNotif {
    pub fn muted(&self) -> bool {
        self.mute_for > 0
    }
}


/// Human-readable Telegram connection status for the sidebar header (TL `ConnectionState`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnectionStatus {
    #[default]
    Ready,
    Updating,
    Connecting,
    ConnectingToProxy,
    WaitingForNetwork,
}

impl ConnectionStatus {
    pub fn from_td_type(t: &str) -> Option<Self> {
        match t {
            "connectionStateReady" => Some(Self::Ready),
            "connectionStateUpdating" => Some(Self::Updating),
            "connectionStateConnecting" => Some(Self::Connecting),
            "connectionStateConnectingToProxy" => Some(Self::ConnectingToProxy),
            "connectionStateWaitingForNetwork" => Some(Self::WaitingForNetwork),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Ready => "RunaGram",
            Self::Updating => "Обновление…",
            Self::Connecting | Self::WaitingForNetwork => "Нет сети",
            Self::ConnectingToProxy => "Прокси не работает",
        }
    }
}
