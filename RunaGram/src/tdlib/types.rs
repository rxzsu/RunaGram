#![allow(dead_code)]
use serde::{Deserialize, Serialize};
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
    Music,
    Polls,
}

impl ProfileTab {
    pub fn key(self) -> &'static str {
        match self {
            ProfileTab::Gifts => "gifts",
            ProfileTab::Media => "media",
            ProfileTab::Files => "files",
            ProfileTab::Voice => "voice",
            ProfileTab::Links => "links",
            ProfileTab::Music => "music",
            ProfileTab::Polls => "polls",
        }
    }

    pub fn from_key(s: &str) -> Option<Self> {
        match s {
            "gifts" => Some(ProfileTab::Gifts),
            "media" => Some(ProfileTab::Media),
            "files" => Some(ProfileTab::Files),
            "voice" => Some(ProfileTab::Voice),
            "links" => Some(ProfileTab::Links),
            "music" => Some(ProfileTab::Music),
            "polls" => Some(ProfileTab::Polls),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ProfileTab::Gifts => "Подарки",
            ProfileTab::Media => "Медиа",
            ProfileTab::Files => "Файлы",
            ProfileTab::Voice => "Голосовые",
            ProfileTab::Links => "Ссылки",
            ProfileTab::Music => "Музыка",
            ProfileTab::Polls => "Опросы",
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
    pub is_pinned: bool,
    pub is_private: bool,
    pub date: i64,
    pub text: String,
    pub sender_user_id: Option<i64>,
    pub sender_chat_id: Option<i64>,
    pub sticker_file_id: Option<i32>,
    pub sticker_path: Option<PathBuf>,
    pub thumb_file_id: Option<i32>,
    pub thumb_path: Option<PathBuf>,
    // Upgraded NFT gift attributes (td_api.tl:1819)
    pub model_name: String,
    pub model_rarity_pm: i32,
    pub backdrop_name: String,
    pub backdrop_rarity_pm: i32,
    pub backdrop_center_rgb: Option<u32>,
    pub backdrop_edge_rgb: Option<u32>,
    pub symbol_name: String,
    pub symbol_rarity_pm: i32,
    pub symbol_thumb_file_id: Option<i32>,
    pub symbol_thumb_path: Option<PathBuf>,
    pub owner_address: String,
    pub owner_name: String,
    pub total_upgraded_count: i32,
    pub max_upgraded_count: i32,
    pub value_currency: String,
    pub value_amount: i64,
    pub slug_name: String,
    pub gift_address: String,
    pub uses_on_chain_resale: bool,
    pub resale_star_price: i64,
    pub resale_gram_cent_price: i64,
    pub resale_gram_amount: i64,
    pub resale_gram_only: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ProfileAudioItem {
    pub title: String,
    pub performer: String,
    pub file_name: String,
    pub duration: i32,
    pub file_id: Option<i32>,
    pub file_size: Option<i64>,
    pub local_path: Option<PathBuf>,
    pub cover_file_id: Option<i32>,
    pub cover_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Default)]
pub struct UserRatingInfo {
    pub level: i32,
    pub is_maximum_level_reached: bool,
    pub rating: i64,
    pub current_level_rating: i64,
    pub next_level_rating: i64,
}

#[derive(Debug, Clone, Default)]
pub struct UserFullProfile {
    pub bio: String,
    pub birthdate: String,
    pub personal_chat_id: Option<i64>,
    pub rating: Option<UserRatingInfo>,
    pub pending_rating: Option<UserRatingInfo>,
    pub pending_rating_date: i64,
    pub ton_wallet_gram_amount: Option<i64>,
    pub ton_wallet_address: Option<String>,
    pub first_audio: Option<ProfileAudioItem>,
    pub bot_menu_button: Option<(String, String)>,
    pub note: String,
}

#[derive(Debug, Clone, Default)]
pub struct GroupFullProfile {
    pub description: String,
    pub member_count: i32,
    pub invite_link: String,
    pub linked_chat_id: Option<i64>,
    pub slow_mode_delay: i32,
    pub admin_count: i32,
    pub banned_count: i32,
    pub can_get_members: bool,
    pub can_get_statistics: bool,
    pub can_get_revenue_statistics: bool,
    pub is_all_history_available: bool,
    pub has_aggressive_anti_spam_enabled: bool,
    pub can_toggle_aggressive_anti_spam: bool,
    pub has_hidden_members: bool,
    pub can_hide_members: bool,
    pub can_get_star_revenue_statistics: bool,
    pub direct_messages_chat_id: i64,
}

/// One booster of a channel/supergroup (`chatBoost`).
#[derive(Debug, Clone)]
pub struct ChatBoostItem {
    pub user_id: i64,
    pub count: i32,
    /// "premium" | "gift" | "giveaway"
    pub source: String,
    pub expiration_date: i64,
}

/// A sender available in a chat (`chatMessageSender`), e.g. yourself or the channel itself.
#[derive(Debug, Clone)]
pub struct CommentSenderItem {
    /// "user" or "chat"
    pub kind: String,
    pub id: i64,
}

#[derive(Debug, Clone)]
pub struct ChatEventItem {
    pub id: i64,
    pub date: i64,
    pub actor_user_id: Option<i64>,
    pub actor_chat_id: Option<i64>,
    pub summary: String,
    pub detail: String,
    pub is_system: bool,
}

#[derive(Debug, Clone, Default)]
pub struct StatMetric {
    pub value: f64,
    pub prev: f64,
    pub growth_pct: f64,
}

#[derive(Debug, Clone)]
pub struct StatGraphSeries {
    pub label: String,
    pub color_hex: String,
    pub values: Vec<f64>,
}

#[derive(Debug, Clone, Default)]
pub struct StatGraph {
    pub labels: Vec<String>,
    pub series: Vec<StatGraphSeries>,
    pub is_stacked_bar: bool,
    pub is_step: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ChannelStats {
    pub period_start: i64,
    pub period_end: i64,
    pub member_count: StatMetric,
    pub mean_view_count: StatMetric,
    pub mean_share_count: StatMetric,
    pub mean_reaction_count: StatMetric,
    pub enabled_notifications_pct: f64,
    pub member_graph: Option<StatGraph>,
    pub join_graph: Option<StatGraph>,
    pub view_by_hour_graph: Option<StatGraph>,
    pub view_by_source_graph: Option<StatGraph>,
}

#[derive(Debug, Clone)]
pub struct ChatFolderInfo {
    pub id: i32,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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
    pub is_channel: bool,
    pub is_forum: bool,
    pub permissions: ChatPermissions,
    pub notif: ChatNotif,
    pub unread_mention_count: i32,
    #[serde(default)]
    pub is_marked_as_unread: bool,
    #[serde(default)]
    pub is_archived: bool,
    #[serde(default)]
    pub draft_text: String,
    #[serde(default)]
    pub has_scheduled_messages: bool,
    #[serde(default = "default_accent_color_id")]
    pub accent_color_id: i32,
    /// Reactions available in the chat: 0 = all, 1 = specific set, 2 = disabled.
    #[serde(default)]
    pub reactions_mode: u8,
}

fn default_accent_color_id() -> i32 {
    -1
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct ChatPermissions {
    pub can_send_basic_messages: bool,
    pub can_send_audios: bool,
    pub can_send_documents: bool,
    pub can_send_photos: bool,
    pub can_send_videos: bool,
    pub can_send_video_notes: bool,
    pub can_send_voice_notes: bool,
    pub can_send_polls: bool,
    pub can_send_other_messages: bool,
    pub can_add_link_previews: bool,
    pub can_react_to_messages: bool,
    pub can_edit_tag: bool,
    pub can_change_info: bool,
    pub can_invite_users: bool,
    pub can_pin_messages: bool,
    pub can_create_topics: bool,
}

impl Default for ChatPermissions {
    fn default() -> Self {
        Self {
            can_send_basic_messages: true,
            can_send_audios: true,
            can_send_documents: true,
            can_send_photos: true,
            can_send_videos: true,
            can_send_video_notes: true,
            can_send_voice_notes: true,
            can_send_polls: true,
            can_send_other_messages: true,
            can_add_link_previews: true,
            can_react_to_messages: true,
            can_edit_tag: false,
            can_change_info: false,
            can_invite_users: true,
            can_pin_messages: false,
            can_create_topics: false,
        }
    }
}

impl ChatPermissions {
    pub fn from_json(v: &serde_json::Value) -> Self {
        let mut d = Self::default();
        if let Some(obj) = v.as_object() {
            for (k, dst) in [
                ("can_send_basic_messages", &mut d.can_send_basic_messages),
                ("can_send_audios", &mut d.can_send_audios),
                ("can_send_documents", &mut d.can_send_documents),
                ("can_send_photos", &mut d.can_send_photos),
                ("can_send_videos", &mut d.can_send_videos),
                ("can_send_video_notes", &mut d.can_send_video_notes),
                ("can_send_voice_notes", &mut d.can_send_voice_notes),
                ("can_send_polls", &mut d.can_send_polls),
                ("can_send_other_messages", &mut d.can_send_other_messages),
                ("can_add_link_previews", &mut d.can_add_link_previews),
                ("can_react_to_messages", &mut d.can_react_to_messages),
                ("can_edit_tag", &mut d.can_edit_tag),
                ("can_change_info", &mut d.can_change_info),
                ("can_invite_users", &mut d.can_invite_users),
                ("can_pin_messages", &mut d.can_pin_messages),
                ("can_create_topics", &mut d.can_create_topics),
            ] {
                if let Some(b) = obj.get(k).and_then(|x| x.as_bool()) {
                    *dst = b;
                }
            }
        }
        d
    }

    pub fn to_json(self) -> serde_json::Value {
        serde_json::json!({
            "@type": "chatPermissions",
            "can_send_basic_messages": self.can_send_basic_messages,
            "can_send_audios": self.can_send_audios,
            "can_send_documents": self.can_send_documents,
            "can_send_photos": self.can_send_photos,
            "can_send_videos": self.can_send_videos,
            "can_send_video_notes": self.can_send_video_notes,
            "can_send_voice_notes": self.can_send_voice_notes,
            "can_send_polls": self.can_send_polls,
            "can_send_other_messages": self.can_send_other_messages,
            "can_add_link_previews": self.can_add_link_previews,
            "can_react_to_messages": self.can_react_to_messages,
            "can_edit_tag": self.can_edit_tag,
            "can_change_info": self.can_change_info,
            "can_invite_users": self.can_invite_users,
            "can_pin_messages": self.can_pin_messages,
            "can_create_topics": self.can_create_topics
        })
    }

    pub fn get(&self, key: &str) -> bool {
        match key {
            "can_send_basic_messages" => self.can_send_basic_messages,
            "can_send_photos" => self.can_send_photos,
            "can_send_videos" => self.can_send_videos,
            "can_send_documents" => self.can_send_documents,
            "can_send_voice_notes" => self.can_send_voice_notes,
            "can_add_link_previews" => self.can_add_link_previews,
            "can_invite_users" => self.can_invite_users,
            "can_pin_messages" => self.can_pin_messages,
            "can_change_info" => self.can_change_info,
            _ => false,
        }
    }

    pub fn set(&mut self, key: &str, val: bool) {
        match key {
            "can_send_basic_messages" => self.can_send_basic_messages = val,
            "can_send_photos" => self.can_send_photos = val,
            "can_send_videos" => self.can_send_videos = val,
            "can_send_documents" => self.can_send_documents = val,
            "can_send_voice_notes" => self.can_send_voice_notes = val,
            "can_add_link_previews" => self.can_add_link_previews = val,
            "can_invite_users" => self.can_invite_users = val,
            "can_pin_messages" => self.can_pin_messages = val,
            "can_change_info" => self.can_change_info = val,
            _ => {}
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatNotif {
    pub use_default_mute_for: bool,
    pub mute_for: i64,
    pub use_default_sound: bool,
    pub sound_id: i64,
    pub use_default_show_preview: bool,
    pub show_preview: bool,
    pub use_default_mute_stories: bool,
    pub mute_stories: bool,
    pub use_default_story_sound: bool,
    pub story_sound_id: i64,
    pub use_default_show_story_poster: bool,
    pub show_story_poster: bool,
    pub use_default_disable_pinned_message_notifications: bool,
    pub disable_pinned_message_notifications: bool,
    pub use_default_disable_mention_notifications: bool,
    pub disable_mention_notifications: bool,
}

impl Default for ChatNotif {
    fn default() -> Self {
        Self {
            use_default_mute_for: true,
            mute_for: 0,
            use_default_sound: true,
            sound_id: -1,
            use_default_show_preview: true,
            show_preview: true,
            use_default_mute_stories: true,
            mute_stories: false,
            use_default_story_sound: true,
            story_sound_id: -1,
            use_default_show_story_poster: true,
            show_story_poster: true,
            use_default_disable_pinned_message_notifications: true,
            disable_pinned_message_notifications: false,
            use_default_disable_mention_notifications: true,
            disable_mention_notifications: false,
        }
    }
}

impl ChatNotif {
    pub fn from_json(v: &serde_json::Value) -> Self {
        let Some(obj) = v.as_object() else {
            return Self::default();
        };
        let mut d = Self::default();
        macro_rules! b {
            ($field:ident, $key:literal) => {
                if let Some(x) = obj.get($key).and_then(|v| v.as_bool()) {
                    d.$field = x;
                }
            };
        }
        macro_rules! i {
            ($field:ident, $key:literal) => {
                if let Some(x) = obj.get($key).and_then(|v| v.as_i64()) {
                    d.$field = x;
                }
            };
        }
        b!(use_default_mute_for, "use_default_mute_for");
        i!(mute_for, "mute_for");
        b!(use_default_sound, "use_default_sound");
        i!(sound_id, "sound_id");
        b!(use_default_show_preview, "use_default_show_preview");
        b!(show_preview, "show_preview");
        b!(use_default_mute_stories, "use_default_mute_stories");
        b!(mute_stories, "mute_stories");
        b!(use_default_story_sound, "use_default_story_sound");
        i!(story_sound_id, "story_sound_id");
        b!(use_default_show_story_poster, "use_default_show_story_poster");
        b!(show_story_poster, "show_story_poster");
        b!(
            use_default_disable_pinned_message_notifications,
            "use_default_disable_pinned_message_notifications"
        );
        b!(
            disable_pinned_message_notifications,
            "disable_pinned_message_notifications"
        );
        b!(
            use_default_disable_mention_notifications,
            "use_default_disable_mention_notifications"
        );
        b!(
            disable_mention_notifications,
            "disable_mention_notifications"
        );
        d
    }

    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "@type": "chatNotificationSettings",
            "use_default_mute_for": self.use_default_mute_for,
            "mute_for": self.mute_for,
            "use_default_sound": self.use_default_sound,
            "sound_id": self.sound_id,
            "use_default_show_preview": self.show_preview_flag(),
            "show_preview": self.show_preview,
            "use_default_mute_stories": self.use_default_mute_stories,
            "mute_stories": self.mute_stories,
            "use_default_story_sound": self.use_default_story_sound,
            "story_sound_id": self.story_sound_id,
            "use_default_show_story_poster": self.use_default_show_story_poster,
            "show_story_poster": self.show_story_poster,
            "use_default_disable_pinned_message_notifications": self.use_default_disable_pinned_message_notifications,
            "disable_pinned_message_notifications": self.disable_pinned_message_notifications,
            "use_default_disable_mention_notifications": self.use_default_disable_mention_notifications,
            "disable_mention_notifications": self.disable_mention_notifications
        })
    }

    fn show_preview_flag(&self) -> bool {
        self.use_default_show_preview
    }

    pub fn muted(&self) -> bool {
        self.mute_for > 0
    }
}

#[derive(Debug, Clone)]
pub struct GroupMeta {
    pub is_channel: bool,
    pub is_forum: bool,
    pub status: String,
    pub can_change_info: bool,
    pub username: String,
    pub sign_messages: bool,
    pub show_message_sender: bool,
    pub join_by_request: bool,
    pub join_to_send_messages: bool,
    pub has_automatic_translation: bool,
    pub has_direct_messages_group: bool,
}

impl GroupMeta {
    pub fn is_member(&self) -> bool {
        matches!(self.status.as_str(), "creator" | "admin" | "member")
    }
}

#[derive(Debug, Clone)]
pub struct GroupMemberItem {
    pub user_id: i64,
    pub role: String,
}


#[derive(Debug, Clone)]
pub struct ReactionInfo {
    pub emoji: String,
    pub count: i32,
    pub is_chosen: bool,
    pub is_paid: bool,
    pub custom_emoji_id: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InlineButtonStyle {
    Default,
    Primary,
    Success,
    Danger,
    Link,
}

#[derive(Debug, Clone)]
pub enum InlineButtonAction {
    Url(String),
    WebApp(String),
    Callback(String),
    CopyText(String),
    None,
}

#[derive(Debug, Clone)]
pub struct ReactionUserItem {
    pub user_id: i64,
    pub emoji: String,
    pub date: i64,
}

#[derive(Debug, Clone)]
pub struct ReactionsModalData {
    pub title: String,
    pub items: Vec<ReactionUserItem>,
}

#[derive(Debug, Clone)]
pub struct InviteLinkItem {
    pub invite_link: String,
    pub name: String,
    pub member_count: i32,
    pub is_revoked: bool,
    pub creates_join_request: bool,
}

#[derive(Debug, Clone)]
pub struct JoinRequestItem {
    pub user_id: i64,
    pub bio: String,
    pub date: i64,
}

#[derive(Debug, Clone)]
pub struct PasswordStateInfo {
    pub has_password: bool,
    pub password_hint: String,
    pub has_recovery_email: bool,
    pub login_email_pattern: String,
}

#[derive(Debug, Clone)]
pub struct BlockedSenderInfo {
    pub is_user: bool,
    pub id: i64,
}

#[derive(Debug, Clone)]
pub struct ConnectedWebsiteInfo {
    pub id: i64,
    pub domain: String,
    pub browser: String,
    pub platform: String,
    pub ip_address: String,
    pub location: String,
    pub log_in_date: i32,
    pub last_active_date: i32,
}

#[derive(Debug, Clone)]
pub struct ChatActionBarInfo {
    pub can_block: bool,
    pub can_add_contact: bool,
    pub registration_month: i32,
    pub registration_year: i32,
    pub country_code: String,
}

#[derive(Debug, Clone)]
pub enum InstantViewBlock {
    Title(String),
    Subtitle(String),
    Header(String),
    AuthorDate(String),
    Paragraph(String),
    Quote(String),
    Code { text: String, language: String },
    Table(Vec<Vec<String>>),
    Photo {
        file_id: i32,
        path: Option<PathBuf>,
        caption: String,
    },
}

#[derive(Debug, Clone)]
pub struct InstantViewData {
    pub url: String,
    pub blocks: Vec<InstantViewBlock>,
}

#[derive(Debug, Clone)]
pub struct InlineQueryItem {
    pub id: String,
    pub title: String,
    pub description: String,
    pub kind: String,
    pub thumb_file_id: Option<i32>,
    pub thumb_path: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct InlineKeyboardButtonData {
    pub text: String,
    pub style: InlineButtonStyle,
    pub action: InlineButtonAction,
    pub icon_custom_emoji_id: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntityKind {
    Bold,
    Italic,
    Underline,
    Strikethrough,
    Spoiler,
    Code,
    Pre,
    Url,
    TextUrl(String),
    Mention,
    MentionName(i64),
    Hashtag,
    BlockQuote,
    ExpandableBlockQuote,
    CustomEmoji(i64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextEntity {
    pub offset: usize,
    pub length: usize,
    pub kind: EntityKind,
}

#[derive(Debug, Clone, Default)]
pub struct WalletStateInfo {
    pub address: String,
    pub public_key_b64: String,
    pub gram_amount: i64,
    pub is_being_created: bool,
    pub is_backup_enabled: bool,
    pub can_enable_backup: bool,
    pub can_export_phrase: bool,
}

#[derive(Debug, Clone)]
pub struct WalletTxItem {
    pub id: String,
    pub date: i64,
    pub peer: String,
    pub amount: i64,
    pub fee_amount: i64,
    pub is_failed: bool,
    pub is_spam: bool,
    pub kind: String,
    pub comment: String,
}

#[derive(Debug, Clone, Default)]
pub struct WalletStakingInfo {
    pub annual_rate: f64,
    pub staked_amount: i64,
    pub expected_monthly: i64,
    pub total_profit: i64,
}

#[derive(Debug, Clone)]
pub struct WalletNftItem {
    pub address: String,
    pub name: String,
    pub description: String,
    pub thumb_file_id: Option<i32>,
    pub thumb_path: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct InstalledBackground {
    pub id: i64,
    pub name: String,
    pub file_id: Option<i32>,
    pub path: Option<PathBuf>,
    pub fill_rgb: Option<u32>,
    pub is_pattern: bool,
}

#[derive(Debug, Clone)]
pub struct LinkPreviewInfo {
    pub url: String,
    pub site_name: String,
    pub title: String,
    pub description: String,
    pub photo_file_id: Option<i32>,
    pub photo_path: Option<PathBuf>,
    pub is_upgraded_gift: bool,
    pub instant_view_version: i32,
}

#[derive(Debug, Clone)]
pub enum ForwardOrigin {
    User(i64),
    Chat(i64),
    Channel(i64),
    Hidden(String),
}

#[derive(Debug, Clone)]
pub struct SavedGifItem {
    pub file_id: i32,
    pub path: Option<PathBuf>,
    pub thumb_file_id: Option<i32>,
    pub thumb_path: Option<PathBuf>,
    pub remote_id: String,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone)]
pub struct StickerItem {
    pub file_id: i32,
    pub path: Option<PathBuf>,
    pub thumb_file_id: Option<i32>,
    pub thumb_path: Option<PathBuf>,
    pub remote_id: String,
    pub emoji: String,
}

#[derive(Debug, Clone)]
pub struct EmojiCategoryItem {
    pub name: String,
    pub emojis: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct StickerPackItem {
    pub id: i64,
    pub title: String,
    pub stickers: Vec<StickerItem>,
}

#[derive(Debug, Clone)]
pub struct ChatMessage {
    pub id: i64,
    pub chat_id: i64,
    /// Forum topic id for messages in forum chats (0 for non-forum chats).
    pub topic_id: i32,
    /// Comment thread id (`messageTopicThread.message_thread_id` or `message_thread_id`).
    pub thread_id: i64,
    pub sender_user_id: Option<i64>,
    pub sender_chat_id: Option<i64>,
    pub text: String,
    pub date: i64,
    pub edit_date: i64,
    pub is_outgoing: bool,
    pub photo_file_id: Option<i32>,
    pub photo_path: Option<PathBuf>,
    pub video_file_id: Option<i32>,
    pub video_path: Option<PathBuf>,
    pub media_kind: Option<String>,
    pub file_name: Option<String>,
    pub file_size: Option<i64>,
    pub duration: Option<i32>,
    pub reply_to_message_id: Option<i64>,
    pub reactions: Vec<ReactionInfo>,
    pub entities: Vec<TextEntity>,
    pub link_preview: Option<LinkPreviewInfo>,
    pub voice_file_id: Option<i32>,
    pub voice_path: Option<PathBuf>,
    pub waveform: Vec<u8>,
    pub sticker_file_id: Option<i32>,
    pub sticker_path: Option<PathBuf>,
    pub sticker_is_tgs: bool,
    pub sticker_set_id: Option<i64>,
    pub view_count: i32,
    pub forward_count: i32,
    pub reply_count: i32,
    pub recent_replier_ids: Vec<i64>,
    pub author_signature: String,
    pub media_album_id: i64,
    pub gift_info: Option<GiftMessageInfo>,
    pub ton_transfer: Option<TonTransferInfo>,
    pub poll: Option<PollInfo>,
    /// Structured content for location / contact / dice / checklist messages.
    pub extra: Option<MessageExtra>,
    pub forward_origin: Option<ForwardOrigin>,
    pub reply_markup: Vec<Vec<InlineKeyboardButtonData>>,
    pub reply_keyboard: Vec<Vec<String>>,
    pub rich_tables: Vec<Vec<Vec<String>>>,
    /// True when the message is a rich message whose `is_full` is false and the full version
    /// must be fetched via `getFullRichMessage`.
    pub rich_partial: bool,
    pub has_spoiler: bool,
    pub self_destruct_seconds: i32,
    pub via_bot_user_id: i64,
    pub is_content_opened: bool,
}

/// Fields of a message that change on `updateMessageContent` (edits, partial→full rich
/// messages, media replacement).
#[derive(Debug, Clone)]
pub struct ContentPatch {
    pub text: String,
    pub entities: Vec<TextEntity>,
    pub link_preview: Option<LinkPreviewInfo>,
    pub media_kind: Option<String>,
    pub file_name: Option<String>,
    pub file_size: Option<i64>,
    pub duration: Option<i32>,
    pub photo_file_id: Option<i32>,
    pub photo_path: Option<PathBuf>,
    pub extra: Option<MessageExtra>,
    pub rich_tables: Vec<Vec<Vec<String>>>,
    pub rich_partial: bool,
}

/// One bot from the attachment menu (`attachmentMenuBot`).
#[derive(Debug, Clone)]
pub struct AttachBotItem {
    pub bot_user_id: i64,
    pub name: String,
    pub is_added: bool,
    pub request_write_access: bool,
    pub show_in_attachment_menu: bool,
    pub icon_file_id: Option<i32>,
    pub icon_path: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct ChecklistTaskItem {
    pub text: String,
    pub done: bool,
}

/// Structured payload for message kinds that are rendered as cards instead of plain text.
#[derive(Debug, Clone)]
pub enum MessageExtra {
    Location {
        latitude: f64,
        longitude: f64,
        title: String,
        address: String,
    },
    Contact {
        phone_number: String,
        first_name: String,
        last_name: String,
        user_id: i64,
    },
    Dice {
        emoji: String,
        value: i32,
    },
    Checklist {
        title: String,
        tasks: Vec<ChecklistTaskItem>,
    },
}

#[derive(Debug, Clone)]
pub struct PollOptionInfo {
    pub text: String,
    pub voter_count: i32,
    pub vote_percentage: i32,
    pub is_chosen: bool,
}

#[derive(Debug, Clone)]
pub struct PollInfo {
    pub question: String,
    pub options: Vec<PollOptionInfo>,
    pub total_voter_count: i32,
    pub is_closed: bool,
    pub is_anonymous: bool,
    pub allows_multiple_answers: bool,
    pub is_quiz: bool,
}

#[derive(Debug, Clone)]
pub struct SavedTagItem {
    pub emoji: String,
    pub label: String,
    pub count: i32,
}

#[derive(Debug, Clone)]
pub struct AvailableGiftItem {
    pub id: i64,
    pub title: String,
    pub emoji: String,
    pub star_count: i64,
    pub default_sell_star_count: i64,
    pub resale_count: i32,
    pub min_resale_star_count: i64,
    pub is_new: bool,
    pub is_premium: bool,
    pub remaining_count: Option<i32>,
    pub total_count: Option<i32>,
    pub sticker_file_id: Option<i32>,
    pub sticker_path: Option<PathBuf>,
    pub thumb_file_id: Option<i32>,
    pub thumb_path: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct PremiumGiftOption {
    pub currency: String,
    pub amount: i64,
    pub star_count: i64,
    pub discount_percentage: i32,
    pub month_count: i32,
    pub sticker_file_id: Option<i32>,
    pub sticker_path: Option<PathBuf>,
    pub thumb_file_id: Option<i32>,
    pub thumb_path: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct PremiumPromoItem {
    pub feature_type: String,
    pub title: String,
    pub description: String,
    pub video_file_id: Option<i32>,
    pub video_path: Option<PathBuf>,
    pub thumb_file_id: Option<i32>,
    pub thumb_path: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct CollectibleModalData {
    pub chat_id: i64,
    pub value: String,
    pub is_username: bool,
    pub purchase_date: i64,
    pub currency: String,
    pub amount: i64,
    pub cryptocurrency: String,
    pub cryptocurrency_amount: i64,
    pub url: String,
    pub loaded: bool,
}

#[derive(Debug, Clone)]
pub struct SponsoredMsg {
    pub message_id: i64,
    pub title: String,
    pub text: String,
    pub button_text: String,
    pub url: String,
    pub is_recommended: bool,
    pub photo_file_id: Option<i32>,
    pub photo_path: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct ResoldGiftItem {
    pub id: i64,
    pub regular_gift_id: i64,
    pub title: String,
    pub name: String,
    pub number: i32,
    pub model_name: String,
    pub model_rarity_pm: i32,
    pub backdrop_name: String,
    pub backdrop_rarity_pm: i32,
    pub backdrop_center_rgb: Option<u32>,
    pub symbol_name: String,
    pub symbol_rarity_pm: i32,
    pub star_price: i64,
    pub gram_cent_price: i64,
    pub gram_amount: i64,
    pub gram_only: bool,
    pub is_fixed_on_chain: bool,
    pub uses_on_chain_resale: bool,
    pub emoji: String,
    pub sticker_file_id: Option<i32>,
    pub sticker_path: Option<PathBuf>,
    pub thumb_file_id: Option<i32>,
    pub thumb_path: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct ActiveStoryInfo {
    pub chat_id: i64,
    pub max_read_story_id: i32,
    pub story_count: usize,
    pub has_unread: bool,
    pub story_ids: Vec<i32>,
}

#[derive(Debug, Clone)]
pub struct StoryViewItem {
    pub id: i32,
    pub poster_chat_id: i64,
    pub date: i64,
    pub caption: String,
    pub photo_file_id: Option<i32>,
    pub photo_path: Option<PathBuf>,
    pub video_file_id: Option<i32>,
    pub video_path: Option<PathBuf>,
    pub is_video: bool,
}

#[derive(Debug, Clone)]
pub struct TonTransferInfo {
    pub sender_user_id: i64,
    pub transaction_id: String,
    pub peer_address: String,
    pub amount: i64,
    pub comment: String,
}

#[derive(Debug, Clone)]
pub struct StarTransactionItem {
    pub id: String,
    pub star_count: i64,
    pub nanostar_count: i32,
    pub date: i64,
    pub label: String,
    pub is_refund: bool,
    /// User who paid/received (for "who donated" in channel monetization).
    pub peer_user_id: i64,
    /// Chat/channel involved in the transaction, if any.
    pub peer_chat_id: i64,
    /// True when the label is the headline ("Покупка медиаконтента") and the peer is the subtitle.
    pub title_is_action: bool,
}

/// Telegram Star revenue status of a user or chat (`starRevenueStatus`).
#[derive(Debug, Clone, Default)]
pub struct StarRevenueStatusInfo {
    pub total_stars: i64,
    pub total_nano: i32,
    pub current_stars: i64,
    pub current_nano: i32,
    pub available_stars: i64,
    pub available_nano: i32,
    pub withdrawal_enabled: bool,
    pub next_withdrawal_in: i32,
}

/// Star revenue statistics of a chat/user (`starRevenueStatistics`).
#[derive(Debug, Clone, Default)]
pub struct StarRevenueInfo {
    pub graph: Option<StatGraph>,
    pub status: StarRevenueStatusInfo,
    pub usd_rate: f64,
}

/// Ad revenue amount of a chat (`chatRevenueAmount`).
#[derive(Debug, Clone, Default)]
pub struct ChatRevenueAmountInfo {
    pub cryptocurrency: String,
    pub total_amount: i64,
    pub balance_amount: i64,
    pub available_amount: i64,
    pub withdrawal_enabled: bool,
}

/// Ad revenue statistics of a chat (`chatRevenueStatistics`).
#[derive(Debug, Clone, Default)]
pub struct ChatRevenueInfo {
    pub graph: Option<StatGraph>,
    pub by_hour_graph: Option<StatGraph>,
    pub amount: ChatRevenueAmountInfo,
    pub usd_rate: f64,
}

/// One ad revenue transaction (`chatRevenueTransaction`).
#[derive(Debug, Clone)]
pub struct ChatRevenueTxItem {
    pub cryptocurrency: String,
    pub amount: i64,
    pub label: String,
}

/// Affiliate program connected to a channel (`connectedAffiliateProgram`).
#[derive(Debug, Clone)]
pub struct ConnectedAffiliateItem {
    pub bot_user_id: i64,
    pub url: String,
    pub commission_per_mille: i32,
    pub month_count: i32,
    pub connection_date: i64,
    pub is_disconnected: bool,
    pub user_count: i64,
    pub revenue_stars: i64,
}

/// Welcome message of a chat (`welcomeMessage`).
#[derive(Debug, Clone)]
pub struct WelcomeMessageItem {
    pub id: i32,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct StarSubscriptionItem {
    pub id: String,
    pub chat_id: i64,
    pub expiration_date: i64,
    pub is_canceled: bool,
    pub star_count: i64,
}

#[derive(Debug, Clone)]
pub struct GiftMessageInfo {
    pub title: String,
    pub star_count: i64,
    pub sell_star_count: i64,
    pub note: String,
    pub is_upgraded: bool,
    pub number: i32,
}

#[derive(Debug, Clone)]
pub struct ForumTopicItem {
    pub chat_id: i64,
    pub id: i32,
    pub name: String,
    pub icon_color: i32,
    pub icon_emoji_id: i64,
    pub is_general: bool,
    pub is_closed: bool,
    pub is_pinned: bool,
    pub order: i64,
    pub unread_count: i32,
    pub unread_mention_count: i32,
    pub is_muted: bool,
    pub last_message: String,
    pub last_message_date: i64,
    pub last_message_outgoing: bool,
    /// Sender user id of the last message when known (for "Name: text" topic previews).
    pub last_message_sender_id: Option<i64>,
    /// Entities of the last message text (used to render inline custom emoji in previews).
    pub last_message_entities: Vec<TextEntity>,
}

#[derive(Debug, Clone)]
pub struct ProfilePhotoItem {
    pub id: i64,
    pub added_date: i32,
    pub photo_file_id: Option<i32>,
    pub photo_path: Option<PathBuf>,
    pub video_file_id: Option<i32>,
    pub video_path: Option<PathBuf>,
    pub is_emoji_sticker: bool,
}

#[derive(Debug, Clone)]
pub enum TdEvent {
    AuthState(AuthStateEvent),
    ConnectionState(ConnectionStatus),
    ChatUpdate(ChatSummary),
    MessagesLoaded {
        chat_id: i64,
        topic_id: Option<i32>,
        messages: Vec<ChatMessage>,
        is_empty: bool,
    },
    ForumTopics {
        chat_id: i64,
        topics: Vec<ForumTopicItem>,
        total_count: i32,
        next_offset_date: i32,
        next_offset_message_id: i64,
        next_offset_forum_topic_id: i32,
        append: bool,
    },
    ForumTopicInfoUpdated {
        chat_id: i64,
        topic_id: i32,
        name: String,
        icon_color: i32,
        icon_emoji_id: i64,
    },
    ForumTopicChanged {
        chat_id: i64,
        topic_id: i32,
        is_pinned: Option<bool>,
        is_closed: Option<bool>,
        unread_mention_count: Option<i32>,
    },
    ForumTopicCreated {
        topic: ForumTopicItem,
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
    UserProfileAudios {
        user_id: i64,
        audios: Vec<ProfileAudioItem>,
    },
    UserEmojiStatusBg {
        user_id: i64,
        center_rgb: u32,
        edge_rgb: u32,
    },
    UserEmojiStatus {
        user_id: i64,
        custom_emoji_id: i64,
    },
    UserIsPremium {
        user_id: i64,
        is_premium: bool,
    },
    GroupEmojiStatus {
        supergroup_id: i64,
        custom_emoji_id: i64,
    },
    WebAppOpened {
        url: String,
    },
    SavedAnimations(Vec<SavedGifItem>),
    StickerSets(Vec<(i64, String)>),
    StickerSetLoaded(StickerPackItem),
    CustomEmojiSets(Vec<(i64, String)>),
    CustomEmojiSetLoaded(StickerPackItem),
    EmojiCategories(Vec<EmojiCategoryItem>),
    PublicChatResolved {
        chat_id: i64,
    },
    ProfileResolveFailed {
        message: String,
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
    UserProfilePhotos {
        user_id: i64,
        photos: Vec<ProfilePhotoItem>,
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
    ProxyActive {
        label: Option<String>,
        id: Option<i32>,
    },
    ProxyActionResult {
        ok: bool,
        message: String,
    },
    Privacy {
        setting: String,
        mode: PrivacyMode,
    },
    PrivacyExceptionsLoaded {
        setting: String,
        exceptions: PrivacyExceptions,
    },
    ChatFolderLoaded(ChatFolderEdit),
    ChatFolderInviteLinksLoaded {
        folder_id: i32,
        links: Vec<ChatFolderInviteLinkItem>,
    },
    ChatFolderInviteLinkCreated {
        folder_id: i32,
        link: ChatFolderInviteLinkItem,
    },
    BusinessChatLinksLoaded(Vec<BusinessChatLinkItem>),
    ReadDatePrivacy(bool),
    NewChatPrivacy {
        allow_new_chats: bool,
        paid_stars: i64,
    },
    AccountTtl(i64),
    Sessions {
        sessions: Vec<SessionInfo>,
        inactive_ttl_days: i32,
    },
    SessionsRefresh,
    ChatNotifChanged {
        chat_id: i64,
        notif: ChatNotif,
    },
    ChatPermissionsChanged {
        chat_id: i64,
        permissions: ChatPermissions,
    },
    ChatMetaChanged {
        chat_id: i64,
        title: String,
    },
    SupergroupMeta {
        supergroup_id: i64,
        meta: GroupMeta,
    },
    GroupMembers {
        chat_id: i64,
        members: Vec<GroupMemberItem>,
    },
    ChatSettingsStatus(String),
    ChatMembershipRefresh(i64),
    ArchiveSettings(ArchiveSettings),
    DefaultAutoDelete(i64),
    DefaultReaction(String),
    AutoDownloadPresets(AutoDownloadPresets),
    AutosaveSettings(AutosaveSettings),
    NetworkStats(NetworkStats),
    SavedSounds(Vec<SavedSound>),
    AccentColors(Vec<AccentSwatch>),
    MeRefresh,
    AuthActionFailed,
    AnimatedEmoji {
        emoji: String,
        file_id: i32,
        path: Option<PathBuf>,
    },
    AnimatedEmojiMissing(String),
    DefaultBackground {
        file_id: i32,
        path: Option<PathBuf>,
    },
    ChatBackground {
        chat_id: i64,
        file_id: i32,
        path: Option<PathBuf>,
    },
    FileUploadProgress {
        file_id: i32,
        progress: f32,
    },
    FileTransferProgress {
        file_id: i32,
        is_upload: bool,
        current: i64,
        total: i64,
        active: bool,
    },
    DefaultBackgroundFill(u32),
    InstalledBackgrounds(Vec<InstalledBackground>),
    CustomEmojiStickers(Vec<(i64, i32, Option<PathBuf>)>),
    ChatEventLogLoaded {
        chat_id: i64,
        events: Vec<ChatEventItem>,
    },
    ChatDraftChanged {
        chat_id: i64,
        draft_text: String,
        order: Option<i64>,
    },
    ChatMarkedUnread {
        chat_id: i64,
        is_marked_as_unread: bool,
    },
    ChatArchiveChanged {
        chat_id: i64,
        is_archived: bool,
    },
    ChatScheduledLoaded {
        chat_id: i64,
        messages: Vec<ChatMessage>,
    },
    MessageLinkReady {
        chat_id: i64,
        message_id: i64,
        link: String,
    },
    ContactsLoaded(Vec<i64>),
    ReactionNotifSettings(ReactionNotifSettings),
    LanguagePacksLoaded(Vec<LanguagePackItem>),
    LanguagePackStringsLoaded(Vec<(String, String)>),
    ProfileAccentColors(Vec<AccentSwatch>),
    StringOption {
        name: String,
        value: String,
    },
    OwnedStarCount {
        star_count: i64,
        nanostar_count: i32,
    },
    OwnedGramCount(i64),
    StarTransactionsLoaded {
        direction: u8,
        star_count: i64,
        nanostar_count: i32,
        items: Vec<StarTransactionItem>,
    },
    StarSubscriptionsLoaded(Vec<StarSubscriptionItem>),
    MessageTranslated {
        chat_id: i64,
        message_id: i64,
        text: String,
    },
    SavedTagsLoaded(Vec<SavedTagItem>),
    /// Result of `searchSavedMessages` filtered by a Saved Messages tag emoji ("" = all).
    SavedSearchResults {
        tag: String,
        from_message_id: i64,
        messages: Vec<ChatMessage>,
    },
    /// `searchSavedMessages` failed (e.g. tags require Telegram Premium).
    SavedSearchError(String),
    /// Full version of a partial rich message (`getFullRichMessage` response).
    RichMessageFull {
        chat_id: i64,
        message_id: i64,
        patch: ContentPatch,
    },
    /// `getFullRichMessage` failed; stop waiting for the full version.
    RichMessageFailed {
        chat_id: i64,
        message_id: i64,
    },
    /// Message content changed (`updateMessageContent`): edit or partial→full rich message.
    MessageContentUpdated {
        chat_id: i64,
        message_id: i64,
        patch: ContentPatch,
    },
    /// Results of a Saved Messages media tab (`searchChatMessages` with a media filter).
    SavedTabResults {
        tab: String,
        messages: Vec<ChatMessage>,
    },
    /// Bot entries of the attachment menu (`updateAttachmentMenuBots`).
    AttachMenuBots(Vec<AttachBotItem>),
    /// Bot was just added to the attachment menu (`toggleBotIsAddedToAttachmentMenu` ok).
    AttachBotAdded {
        bot_user_id: i64,
        chat_id: i64,
    },
    /// `getStarRevenueStatistics` result for a chat.
    StarRevenueStatsLoaded {
        chat_id: i64,
        info: StarRevenueInfo,
    },
    /// `getChatRevenueStatistics` result (ad revenue in TON).
    ChatRevenueStatsLoaded {
        chat_id: i64,
        info: ChatRevenueInfo,
    },
    /// `getChatRevenueTransactions` result.
    ChatRevenueTransactionsLoaded {
        chat_id: i64,
        items: Vec<ChatRevenueTxItem>,
        next_offset: String,
    },
    /// `getStarTransactions` result for a channel/supergroup owner.
    ChannelStarTransactionsLoaded {
        chat_id: i64,
        items: Vec<StarTransactionItem>,
    },
    /// `getConnectedAffiliatePrograms` result.
    ConnectedAffiliatesLoaded(Vec<ConnectedAffiliateItem>),
    /// Welcome messages of a chat (`updateChatWelcomeMessages`).
    WelcomeMessagesLoaded {
        chat_id: i64,
        items: Vec<WelcomeMessageItem>,
    },
    /// Banned members of a supergroup/channel (`getSupergroupMembers` banned filter).
    BannedMembersLoaded {
        chat_id: i64,
        members: Vec<GroupMemberItem>,
    },
    /// URL for revenue/star withdrawal (`httpUrl` response).
    WithdrawalUrlReady(String),
    UsernameChecked {
        chat_id: i64,
        username: String,
        ok: bool,
        message: String,
    },
    UsernameSet {
        supergroup_id: i64,
        username: String,
        ok: bool,
        message: String,
    },
    SuitableDiscussionChats(Vec<i64>),
    ChatMessageSenders {
        chat_id: i64,
        senders: Vec<CommentSenderItem>,
    },
    ChatBoostsLoaded {
        chat_id: i64,
        total_count: i32,
        items: Vec<ChatBoostItem>,
    },
    ChatReactionsMode {
        chat_id: i64,
        mode: u8,
    },
    /// Result of `getMessageReadDate` for an outgoing message (human-readable status).
    MessageReadDate {
        chat_id: i64,
        message_id: i64,
        text: String,
    },
    /// Result of `getMessageLinkInfo` for a t.me link: jump target inside the app.
    MessageLinkInfo {
        chat_id: i64,
        message_id: i64,
    },
    AvailableGiftsLoaded(Vec<AvailableGiftItem>),
    PremiumGiftOptionsLoaded(Vec<PremiumGiftOption>),
    PremiumStateLoaded {
        state_text: String,
        promos: Vec<PremiumPromoItem>,
        monthly_price_label: String,
    },
    CanPostStoryChecked {
        ok: bool,
        premium_needed: bool,
        reason: String,
    },
    SponsoredMessagesLoaded {
        chat_id: i64,
        first: Option<SponsoredMsg>,
    },
    StorageStatisticsLoaded {
        size: i64,
        count: i32,
    },
    CollectibleItemInfoLoaded {
        value: String,
        is_username: bool,
        purchase_date: i64,
        currency: String,
        amount: i64,
        cryptocurrency: String,
        cryptocurrency_amount: i64,
        url: String,
    },
    PremiumGiftPaymentFormReady {
        form_id: i64,
        user_id: i64,
        star_count: i64,
        month_count: i32,
        text: String,
    },
    OnChainGiftTxReady {
        is_fragment: bool,
        address: String,
        gram_amount: i64,
        payload_b64: String,
        messages: Vec<(String, i64, u8, String)>,
    },
    ResaleGiftsLoaded {
        gift_id: i64,
        total_count: i32,
        gifts: Vec<ResoldGiftItem>,
        next_offset: String,
        append: bool,
    },
    ResoldGiftResult {
        ok: bool,
        new_star_price: Option<i64>,
        new_gram_cent_price: Option<i64>,
    },
    ChatActiveStoriesUpdated(ActiveStoryInfo),
    CallbackQueryAnswer {
        text: String,
        show_alert: bool,
        url: String,
    },
    InlineQueryResultsLoaded {
        chat_id: i64,
        query_id: i64,
        results: Vec<InlineQueryItem>,
    },
    InlineBotResolved {
        username: String,
        bot_user_id: i64,
    },
    SimilarChatsLoaded {
        chat_id: i64,
        chat_ids: Vec<i64>,
    },
    InstantViewLoaded(InstantViewData),
    ReactionsModalLoaded(ReactionsModalData),
    InviteLinksLoaded {
        chat_id: i64,
        links: Vec<InviteLinkItem>,
    },
    JoinRequestsLoaded {
        chat_id: i64,
        requests: Vec<JoinRequestItem>,
    },
    GlobalSearchMessagesLoaded(Vec<ChatMessage>),
    GroupsInCommonLoaded {
        user_id: i64,
        chat_ids: Vec<i64>,
    },
    PasswordStateLoaded(PasswordStateInfo),
    BlockedSendersLoaded(Vec<BlockedSenderInfo>),
    ConnectedWebsitesLoaded(Vec<ConnectedWebsiteInfo>),
    PrivacyRefresh,
    ProxyPingResult {
        proxy_id: i32,
        ms: i32,
    },
    ChatActionBarUpdated {
        chat_id: i64,
        bar: Option<ChatActionBarInfo>,
    },
    StoryLoaded(StoryViewItem),
    ChannelStatsLoaded {
        chat_id: i64,
        stats: ChannelStats,
    },
    MessageThreadLoaded {
        chat_id: i64,
        message_id: i64,
        thread_id: i64,
        messages: Vec<ChatMessage>,
    },
    TonWalletState(WalletStateInfo),
    TonWalletSeqno(u32),
    TonWalletSecretPhrase(String),
    TonWalletTransactions {
        gram_amount: i64,
        txs: Vec<WalletTxItem>,
    },
    TonWalletStaking(WalletStakingInfo),
    TonWalletNfts(Vec<WalletNftItem>),
    CollectibleUsernames {
        is_user: bool,
        id: i64,
        names: Vec<String>,
    },
    BoolOption {
        name: String,
        value: bool,
    },
    Error(String),
}

#[derive(Debug, Clone, Default)]
pub struct MeProfile {
    pub id: i64,
    pub first_name: String,
    pub last_name: String,
    pub username: String,
    pub active_usernames: Vec<String>,
    pub disabled_usernames: Vec<String>,
    pub collectible_usernames: Vec<String>,
    pub phone: String,
    pub photo_file_id: Option<i32>,
    pub photo_path: Option<PathBuf>,
}

/// Editable snapshot of TDLib `chatFolder`.
#[derive(Debug, Clone, Default)]
pub struct ChatFolderEdit {
    pub id: i32,
    pub title: String,
    pub include_contacts: bool,
    pub include_non_contacts: bool,
    pub include_groups: bool,
    pub include_channels: bool,
    pub include_bots: bool,
    pub exclude_muted: bool,
    pub exclude_read: bool,
    pub exclude_archived: bool,
    pub is_shareable: bool,
    pub pinned_chat_ids: Vec<i64>,
    pub included_chat_ids: Vec<i64>,
    pub excluded_chat_ids: Vec<i64>,
}

/// TDLib `chatFolderInviteLink`.
#[derive(Debug, Clone, Default)]
pub struct ChatFolderInviteLinkItem {
    pub name: String,
    pub invite_link: String,
    pub chat_count: usize,
}

/// TDLib `businessChatLink`.
#[derive(Debug, Clone, Default)]
pub struct BusinessChatLinkItem {
    pub link: String,
    pub text: String,
    pub title: String,
    pub view_count: i32,
}

/// Parsed allow/restrict exceptions from TDLib `userPrivacySettingRules`.
#[derive(Debug, Clone, Default)]
pub struct PrivacyExceptions {
    pub allow_premium: bool,
    pub allow_bots: bool,
    pub allow_users: Vec<i64>,
    pub restrict_users: Vec<i64>,
    pub allow_chats: Vec<i64>,
    pub restrict_chats: Vec<i64>,
}

impl PrivacyExceptions {
    pub fn from_rules(rules: &serde_json::Value) -> Self {
        let mut out = Self::default();
        let Some(arr) = rules.get("rules").and_then(|v| v.as_array()) else {
            return out;
        };
        for r in arr {
            match r.get("@type").and_then(|v| v.as_str()) {
                Some("userPrivacySettingRuleAllowPremiumUsers") => out.allow_premium = true,
                Some("userPrivacySettingRuleAllowBots") => out.allow_bots = true,
                Some("userPrivacySettingRuleAllowUsers") => {
                    if let Some(ids) = r.get("user_ids").and_then(|v| v.as_array()) {
                        out.allow_users.extend(ids.iter().filter_map(|x| x.as_i64()));
                    }
                }
                Some("userPrivacySettingRuleRestrictUsers") => {
                    if let Some(ids) = r.get("user_ids").and_then(|v| v.as_array()) {
                        out.restrict_users
                            .extend(ids.iter().filter_map(|x| x.as_i64()));
                    }
                }
                Some("userPrivacySettingRuleAllowChatMembers") => {
                    if let Some(ids) = r.get("chat_ids").and_then(|v| v.as_array()) {
                        out.allow_chats.extend(ids.iter().filter_map(|x| x.as_i64()));
                    }
                }
                Some("userPrivacySettingRuleRestrictChatMembers") => {
                    if let Some(ids) = r.get("chat_ids").and_then(|v| v.as_array()) {
                        out.restrict_chats
                            .extend(ids.iter().filter_map(|x| x.as_i64()));
                    }
                }
                _ => {}
            }
        }
        out
    }

    pub fn count(&self) -> usize {
        usize::from(self.allow_premium)
            + usize::from(self.allow_bots)
            + self.allow_users.len()
            + self.restrict_users.len()
            + self.allow_chats.len()
            + self.restrict_chats.len()
    }
}

#[derive(Debug, Clone)]
pub enum AuthStateEvent {
    WaitPhoneNumber,
    WaitCode(usize),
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

/// TDLib `UserPrivacySetting` values exposed in the Privacy settings page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PrivacyKind {
    ShowStatus,
    ShowProfilePhoto,
    ShowLinkInForwarded,
    ShowPhoneNumber,
    ShowBio,
    ShowBirthdate,
    AllowChatInvites,
    AllowCalls,
    AllowPeerToPeerCalls,
    AllowFindingByPhoneNumber,
    ShowProfileAudio,
    AllowPrivateVoiceAndVideoNoteMessages,
    AutosaveGifts,
    AllowUnpaidMessages,
}

impl PrivacyKind {
    pub const ALL: [PrivacyKind; 14] = [
        PrivacyKind::ShowStatus,
        PrivacyKind::ShowProfilePhoto,
        PrivacyKind::ShowLinkInForwarded,
        PrivacyKind::ShowPhoneNumber,
        PrivacyKind::ShowBio,
        PrivacyKind::ShowBirthdate,
        PrivacyKind::AllowChatInvites,
        PrivacyKind::AllowCalls,
        PrivacyKind::AllowPeerToPeerCalls,
        PrivacyKind::AllowFindingByPhoneNumber,
        PrivacyKind::ShowProfileAudio,
        PrivacyKind::AllowPrivateVoiceAndVideoNoteMessages,
        PrivacyKind::AutosaveGifts,
        PrivacyKind::AllowUnpaidMessages,
    ];

    pub fn key(self) -> &'static str {
        match self {
            PrivacyKind::ShowStatus => "show_status",
            PrivacyKind::ShowProfilePhoto => "show_photo",
            PrivacyKind::ShowLinkInForwarded => "show_link",
            PrivacyKind::ShowPhoneNumber => "show_phone",
            PrivacyKind::ShowBio => "show_bio",
            PrivacyKind::ShowBirthdate => "show_birthdate",
            PrivacyKind::AllowChatInvites => "allow_invites",
            PrivacyKind::AllowCalls => "allow_calls",
            PrivacyKind::AllowPeerToPeerCalls => "allow_p2p",
            PrivacyKind::AllowFindingByPhoneNumber => "finding_by_phone",
            PrivacyKind::ShowProfileAudio => "show_audio",
            PrivacyKind::AllowPrivateVoiceAndVideoNoteMessages => "allow_voice_messages",
            PrivacyKind::AutosaveGifts => "autosave_gifts",
            PrivacyKind::AllowUnpaidMessages => "allow_unpaid_messages",
        }
    }

    pub fn from_key(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.key() == s)
    }

    pub fn td_type(self) -> &'static str {
        match self {
            PrivacyKind::ShowStatus => "userPrivacySettingShowStatus",
            PrivacyKind::ShowProfilePhoto => "userPrivacySettingShowProfilePhoto",
            PrivacyKind::ShowLinkInForwarded => "userPrivacySettingShowLinkInForwardedMessages",
            PrivacyKind::ShowPhoneNumber => "userPrivacySettingShowPhoneNumber",
            PrivacyKind::ShowBio => "userPrivacySettingShowBio",
            PrivacyKind::ShowBirthdate => "userPrivacySettingShowBirthdate",
            PrivacyKind::AllowChatInvites => "userPrivacySettingAllowChatInvites",
            PrivacyKind::AllowCalls => "userPrivacySettingAllowCalls",
            PrivacyKind::AllowPeerToPeerCalls => "userPrivacySettingAllowPeerToPeerCalls",
            PrivacyKind::AllowFindingByPhoneNumber => "userPrivacySettingAllowFindingByPhoneNumber",
            PrivacyKind::ShowProfileAudio => "userPrivacySettingShowProfileAudio",
            PrivacyKind::AllowPrivateVoiceAndVideoNoteMessages => "userPrivacySettingAllowPrivateVoiceAndVideoNoteMessages",
            PrivacyKind::AutosaveGifts => "userPrivacySettingAutosaveGifts",
            PrivacyKind::AllowUnpaidMessages => "userPrivacySettingAllowUnpaidMessages",
        }
    }

    pub fn from_td_type(t: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.td_type() == t)
    }

    pub fn label(self) -> &'static str {
        match self {
            PrivacyKind::ShowStatus => "Статус «в сети»",
            PrivacyKind::ShowProfilePhoto => "Фото профиля",
            PrivacyKind::ShowLinkInForwarded => "Ссылка в пересланных",
            PrivacyKind::ShowPhoneNumber => "Номер телефона",
            PrivacyKind::ShowBio => "О себе",
            PrivacyKind::ShowBirthdate => "Дата рождения",
            PrivacyKind::AllowChatInvites => "Приглашения в чаты",
            PrivacyKind::AllowCalls => "Звонки",
            PrivacyKind::AllowPeerToPeerCalls => "P2P-звонки",
            PrivacyKind::AllowFindingByPhoneNumber => "Поиск по номеру",
            PrivacyKind::ShowProfileAudio => "Аудио профиля",
            PrivacyKind::AllowPrivateVoiceAndVideoNoteMessages => "Голосовые и видеосообщения",
            PrivacyKind::AutosaveGifts => "Автосохранение подарков",
            PrivacyKind::AllowUnpaidMessages => "Сообщения без оплаты",
        }
    }

    /// TDLib only allows "Contacts" or "Everybody" for finding by phone number.
    pub fn allow_only(self) -> bool {
        matches!(self, PrivacyKind::AllowFindingByPhoneNumber)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PrivacyMode {
    #[default]
    Everyone,
    Contacts,
    Nobody,
    Custom,
}

impl PrivacyMode {
    pub fn label(self) -> &'static str {
        match self {
            PrivacyMode::Everyone => "Все",
            PrivacyMode::Contacts => "Контакты",
            PrivacyMode::Nobody => "Никто",
            PrivacyMode::Custom => "Другое",
        }
    }

    pub fn from_rules(rules: &serde_json::Value) -> Self {
        let Some(arr) = rules.get("rules").and_then(|v| v.as_array()) else {
            return PrivacyMode::Custom;
        };
        let mut allow_all = false;
        let mut allow_contacts = false;
        let mut restrict_all = false;
        let mut other = false;
        for rule in arr {
            match rule.get("@type").and_then(|v| v.as_str()) {
                Some("userPrivacySettingRuleAllowAll") => allow_all = true,
                Some("userPrivacySettingRuleAllowContacts") => allow_contacts = true,
                Some("userPrivacySettingRuleRestrictAll") => restrict_all = true,
                Some(_) => other = true,
                None => {}
            }
        }
        if other {
            return PrivacyMode::Custom;
        }
        if allow_all {
            PrivacyMode::Everyone
        } else if allow_contacts {
            PrivacyMode::Contacts
        } else if restrict_all {
            PrivacyMode::Nobody
        } else {
            PrivacyMode::Custom
        }
    }
}

/// TDLib `session` exposed in the Devices settings page.
#[derive(Debug, Clone, Default)]
pub struct AccentSwatch {
    pub id: i32,
    pub rgb: u32,
}

#[derive(Debug, Clone, Default)]
pub struct SavedSound {
    pub id: i64,
    pub title: String,
}

#[derive(Debug, Clone, Default)]
pub struct SessionInfo {
    pub id: i64,
    pub is_current: bool,
    pub is_unconfirmed: bool,
    pub can_accept_calls: bool,
    pub can_accept_secret_chats: bool,
    pub is_official_application: bool,
    pub app_name: String,
    pub app_version: String,
    pub device_model: String,
    pub platform: String,
    pub system_version: String,
    pub ip_address: String,
    pub location: String,
    pub log_in_date: i64,
    pub last_active_date: i64,
}

/// TDLib `autosaveSettingsScope`.
#[allow(clippy::enum_variant_names)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutosaveScope {
    PrivateChats,
    GroupChats,
    ChannelChats,
}

impl AutosaveScope {
    pub const ALL: [AutosaveScope; 3] = [
        AutosaveScope::PrivateChats,
        AutosaveScope::GroupChats,
        AutosaveScope::ChannelChats,
    ];

    pub fn key(self) -> &'static str {
        match self {
            AutosaveScope::PrivateChats => "private",
            AutosaveScope::GroupChats => "group",
            AutosaveScope::ChannelChats => "channel",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            AutosaveScope::PrivateChats => "ЛС",
            AutosaveScope::GroupChats => "Группы",
            AutosaveScope::ChannelChats => "Каналы",
        }
    }

    pub fn td_type(self) -> &'static str {
        match self {
            AutosaveScope::PrivateChats => "autosaveSettingsScopePrivateChats",
            AutosaveScope::GroupChats => "autosaveSettingsScopeGroupChats",
            AutosaveScope::ChannelChats => "autosaveSettingsScopeChannelChats",
        }
    }
}

/// TDLib `scopeAutosaveSettings`.
#[derive(Debug, Clone, Default)]
pub struct ScopeAutosave {
    pub autosave_photos: bool,
    pub autosave_videos: bool,
    pub max_video_file_size: i64,
}

/// TDLib `autosaveSettings`.
#[derive(Debug, Clone, Default)]
pub struct AutosaveSettings {
    pub private_chat_settings: ScopeAutosave,
    pub group_settings: ScopeAutosave,
    pub channel_settings: ScopeAutosave,
    pub exceptions_count: usize,
}

impl AutosaveSettings {
    pub fn get(&self, scope: AutosaveScope) -> &ScopeAutosave {
        match scope {
            AutosaveScope::PrivateChats => &self.private_chat_settings,
            AutosaveScope::GroupChats => &self.group_settings,
            AutosaveScope::ChannelChats => &self.channel_settings,
        }
    }

    pub fn get_mut(&mut self, scope: AutosaveScope) -> &mut ScopeAutosave {
        match scope {
            AutosaveScope::PrivateChats => &mut self.private_chat_settings,
            AutosaveScope::GroupChats => &mut self.group_settings,
            AutosaveScope::ChannelChats => &mut self.channel_settings,
        }
    }
}

/// Summary of TDLib `networkStatistics`.
#[derive(Debug, Clone, Default)]
pub struct NetworkStats {
    pub since_date: i64,
    pub sent_bytes: i64,
    pub received_bytes: i64,
    pub call_duration_secs: f64,
}

/// TDLib `archiveChatListSettings`.
#[derive(Debug, Clone, Default)]
pub struct ArchiveSettings {
    pub archive_and_mute_new_chats_from_unknown_users: bool,
    pub keep_unmuted_chats_archived: bool,
    pub keep_chats_from_folders_archived: bool,
}

/// TDLib `autoDownloadSettings`.
#[derive(Debug, Clone, Default)]
pub struct AutoDownload {
    pub is_auto_download_enabled: bool,
    pub max_photo_file_size: i32,
    pub max_video_file_size: i64,
    pub max_other_file_size: i64,
    pub video_upload_bitrate: i32,
    pub preload_large_videos: bool,
    pub preload_next_audio: bool,
    pub preload_stories: bool,
    pub use_less_data_for_calls: bool,
}

#[derive(Debug, Clone, Default)]
pub struct AutoDownloadPresets {
    pub low: AutoDownload,
    pub medium: AutoDownload,
    pub high: AutoDownload,
}

impl AutoDownloadPresets {
    pub fn get(&self, preset: NetPreset) -> &AutoDownload {
        match preset {
            NetPreset::Wifi => &self.high,
            NetPreset::Mobile => &self.medium,
            NetPreset::Roaming => &self.low,
        }
    }

    pub fn get_mut(&mut self, preset: NetPreset) -> &mut AutoDownload {
        match preset {
            NetPreset::Wifi => &mut self.high,
            NetPreset::Mobile => &mut self.medium,
            NetPreset::Roaming => &mut self.low,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NetPreset {
    Wifi,
    Mobile,
    Roaming,
}

impl NetPreset {
    pub const ALL: [NetPreset; 3] = [NetPreset::Wifi, NetPreset::Mobile, NetPreset::Roaming];

    pub fn key(self) -> &'static str {
        match self {
            NetPreset::Wifi => "wifi",
            NetPreset::Mobile => "mobile",
            NetPreset::Roaming => "roaming",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            NetPreset::Wifi => "Wi-Fi",
            NetPreset::Mobile => "Мобильная сеть",
            NetPreset::Roaming => "Роуминг",
        }
    }

    pub fn td_type(self) -> &'static str {
        match self {
            NetPreset::Wifi => "networkTypeWiFi",
            NetPreset::Mobile => "networkTypeMobile",
            NetPreset::Roaming => "networkTypeMobileRoaming",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoDlSize {
    Photo,
    Video,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoDlField {
    Enabled,
    PreloadVideos,
    PreloadAudio,
    PreloadStories,
    LessDataForCalls,
}

impl AutoDownload {
    pub fn get(&self, field: AutoDlField) -> bool {
        match field {
            AutoDlField::Enabled => self.is_auto_download_enabled,
            AutoDlField::PreloadVideos => self.preload_large_videos,
            AutoDlField::PreloadAudio => self.preload_next_audio,
            AutoDlField::PreloadStories => self.preload_stories,
            AutoDlField::LessDataForCalls => self.use_less_data_for_calls,
        }
    }

    pub fn set(&mut self, field: AutoDlField, value: bool) {
        match field {
            AutoDlField::Enabled => self.is_auto_download_enabled = value,
            AutoDlField::PreloadVideos => self.preload_large_videos = value,
            AutoDlField::PreloadAudio => self.preload_next_audio = value,
            AutoDlField::PreloadStories => self.preload_stories = value,
            AutoDlField::LessDataForCalls => self.use_less_data_for_calls = value,
        }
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

/// TDLib `ReactionNotificationSource`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReactionNotifSource {
    None,
    Contacts,
    #[default]
    All,
}

impl ReactionNotifSource {
    pub fn from_td_type(t: &str) -> Self {
        match t {
            "reactionNotificationSourceNone" => Self::None,
            "reactionNotificationSourceContacts" => Self::Contacts,
            _ => Self::All,
        }
    }

    pub fn to_td_type(self) -> &'static str {
        match self {
            Self::None => "reactionNotificationSourceNone",
            Self::Contacts => "reactionNotificationSourceContacts",
            Self::All => "reactionNotificationSourceAll",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Выкл",
            Self::Contacts => "Контакты",
            Self::All => "Все",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::All => Self::Contacts,
            Self::Contacts => Self::None,
            Self::None => Self::All,
        }
    }
}

/// TDLib `reactionNotificationSettings`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReactionNotifSettings {
    pub message_reaction_source: ReactionNotifSource,
    pub story_reaction_source: ReactionNotifSource,
    pub poll_vote_source: ReactionNotifSource,
    pub sound_id: i64,
    pub show_preview: bool,
}

impl Default for ReactionNotifSettings {
    fn default() -> Self {
        Self {
            message_reaction_source: ReactionNotifSource::All,
            story_reaction_source: ReactionNotifSource::Contacts,
            poll_vote_source: ReactionNotifSource::Contacts,
            sound_id: -1,
            show_preview: true,
        }
    }
}

/// Subset of TDLib `languagePackInfo`.
#[derive(Debug, Clone)]
pub struct LanguagePackItem {
    pub id: String,
    pub name: String,
    pub native_name: String,
    pub is_official: bool,
    pub is_installed: bool,
}
