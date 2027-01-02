mod accounts;
mod chat;
mod connection;
mod events;
mod forum;
mod group;
mod media;
mod profile;
mod proxy;
mod settings;
mod sidebar;
mod voice;

use crate::accounts::{AccountRecord, AccountsFile, load_accounts};
use crate::media::{EmojiAnimStore, ImageCache, LottieStore};
use crate::proxy::{self as proxy_settings, ProxyType};
use crate::prefs::AppPrefs;
use crate::tdlib::{
    AccentSwatch, ArchiveSettings, AuthStateEvent, AutoDownloadPresets, AutoDlField, AutoDlSize,
    AutosaveScope, AutosaveSettings, BusinessChatLinkItem, ChatFolderEdit,
    ChatFolderInviteLinkItem, NetworkStats, PrivacyExceptions,
    ChatFolderInfo,
    ChatMessage, ChatNotif, ChatSummary, ConnectionStatus, ForumTopicItem, GiftItem, GroupFullProfile,
    GroupMemberItem, GroupMeta, MeProfile, NetPreset,
    NotifScope, PrivacyKind, PrivacyMode, ProfileAudioItem, ProfileTab, SavedSound, ScopeNotif, SessionInfo,
    TdClient, TdEvent, UserFullProfile,
};
use rune::{Color, Live, TextEdit, Waker};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, mpsc};

/// Built-in Telegram accent color identifiers (0..=6 are always supported by TDLib).
pub const ACCENT_IDS: [i32; 7] = [0, 1, 2, 3, 4, 5, 6];

static ACCENT_RGB: AtomicU32 = AtomicU32::new(0x2A_AB_EE);

pub fn accent_rgb(id: i32) -> u32 {
    match id {
        0 => 0xE0_52_4A, // red
        1 => 0xE5_8A_2A, // orange
        2 => 0x8B_5C_F6, // violet
        3 => 0x3B_A5_5D, // green
        4 => 0x2A_A8_C4, // cyan
        5 => 0x2A_AB_EE, // blue
        6 => 0xD6_4D_8A, // pink
        _ => 0x2A_AB_EE,
    }
}

pub fn set_accent_rgb(rgb: u32) {
    ACCENT_RGB.store(rgb & 0x00FF_FFFF, Ordering::Relaxed);
}

pub fn set_accent_id(id: i32) {
    set_accent_rgb(accent_rgb(id));
}

pub fn tg_blue() -> Color {
    let v = ACCENT_RGB.load(Ordering::Relaxed);
    Color::srgb_u8(((v >> 16) & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, (v & 0xFF) as u8)
}

/// Rounded accent-tinted selection highlight for all text fields.
/// Active selection uses the app accent with white ink; inactive falls back to a
/// neutral slate so unfocused windows still show what is selected.
pub fn selection_style() -> rune::SelectionStyle {
    rune::SelectionStyle::new(tg_blue())
        .ink(Color::WHITE)
        .inactive(Color::srgb_u8(0x4B, 0x55, 0x63), Some(Color::WHITE))
        .radius(4.0)
}

/// Returns true for public/private t.me message links (`t.me/user/123`, `t.me/c/123/456`),
/// which are resolved through TDLib (`getMessageLinkInfo`) and opened inside the app.
pub fn is_message_link(url: &str) -> bool {
    let u = url.trim();
    let rest = u
        .strip_prefix("https://")
        .or_else(|| u.strip_prefix("http://"))
        .unwrap_or(u);
    let rest = rest.strip_prefix("www.").unwrap_or(rest);
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    if !matches!(host, "t.me" | "telegram.me" | "telegram.dog") {
        return false;
    }
    let path = path.split(['?', '#']).next().unwrap_or("");
    let segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    match segs.as_slice() {
        [user, id]
            if !user.starts_with('+')
                && !matches!(*user, "joinchat" | "s" | "addstickers" | "addemoji" | "proxy") =>
        {
            id.parse::<i64>().is_ok()
        }
        ["c", _chat, id] => id.parse::<i64>().is_ok(),
        _ => false,
    }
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

/// Поля ввода экранов входа: телефон, код, 2FA-пароль.
pub struct AuthState {
    pub phone: TextEdit,
    pub code: TextEdit,
    pub password: TextEdit,
    /// `false` = главное меню выбора (Номер / QR), `true` = ввод номера телефона.
    pub phone_mode: bool,
    /// `0` = нейтрально, `1` = код верный (зелёный), `2` = ошибка (красный + тряска).
    pub code_feedback: u8,
    pub code_length: usize,
    pub code_digit_at: [Option<std::time::Instant>; 8],
    pub code_success_at: Option<std::time::Instant>,
    pub code_success_target: Option<u8>, // 1 = AuthPassword, 2 = Ready
    pub code_error_at: Option<std::time::Instant>,
    pub code_last_submitted: String,
}

impl Default for AuthState {
    fn default() -> Self {
        Self {
            phone: TextEdit::new("+7"),
            code: TextEdit::new(""),
            password: TextEdit::new(""),
            phone_mode: false,
            code_feedback: 0,
            code_length: 5,
            code_digit_at: [None; 8],
            code_success_at: None,
            code_success_target: None,
            code_error_at: None,
            code_last_submitted: String::new(),
        }
    }
}

/// Список чатов: кэш чатов, порядок, папки, поиск.
#[derive(Default)]
pub struct SidebarState {
    pub connection: ConnectionStatus,
    pub chats: HashMap<i64, ChatSummary>,
    pub chat_order: Vec<i64>,
    pub cache_dirty: bool,
    pub cached_ids: HashSet<i64>,
    pub cache_loaded_at: Option<std::time::Instant>,
    pub cache_saved_at: Option<std::time::Instant>,
    pub public_chat_ids: Vec<i64>,
    pub last_search_text: String,
    pub last_public_query: String,
    pub chat_filter: ChatFilter,
    pub folders: Vec<ChatFolderInfo>,
    pub search: TextEdit,
    /// User-defined chat ordering applied on top of TDLib order (persisted per account).
    pub manual_order: Vec<i64>,
    /// Active drag-and-drop reorder gesture.
    pub chat_drag: Option<ChatDrag>,
    pub peek_chat_id: Option<i64>,
    pub peek_video_player: Option<(i64, rune::Player)>,
    pub peek_video_rx: Option<(i64, mpsc::Receiver<rune::Player>)>,
    pub show_archive: bool,
    pub archive_loaded: bool,
    pub chat_context_menu: Option<(i64, f32, f32)>,
    pub active_stories: HashMap<i64, crate::tdlib::ActiveStoryInfo>,
    pub stories_expanded: bool,
}

#[derive(Debug, Clone)]
pub struct ChatDrag {
    pub id: i64,
    pub start_idx: usize,
    pub dy: f32,
    pub did_drag: bool,
}

/// Открытый чат: сообщения, composer, поиск по чату, выделение.
pub struct ChatState {
    pub selected_chat: Option<i64>,
    pub messages: HashMap<i64, Vec<ChatMessage>>,
    pub loading_more: HashSet<i64>,
    pub history_exhausted: HashSet<i64>,
    pub preloaded_chats: HashSet<i64>,
    pub composer: TextEdit,
    pub pending_attachments: Vec<PathBuf>,
    pub forward_draft: Option<(i64, Vec<i64>)>,
    pub emoji_picker_open: bool,
    pub emoji_picker_tab: u8,
    pub emoji_search: TextEdit,
    pub saved_gifs: Vec<crate::tdlib::SavedGifItem>,
    pub sticker_packs: Vec<crate::tdlib::StickerPackItem>,
    pub custom_emoji_packs: Vec<crate::tdlib::StickerPackItem>,
    pub emoji_categories: Vec<crate::tdlib::EmojiCategoryItem>,
    pub silent_send: bool,
    pub comments_thread: Option<(i64, i64, i64, Vec<ChatMessage>)>, // (thread_chat_id, post_id, thread_id, messages)
    pub comment_input: TextEdit,
    pub reply_to: Option<(i64, String)>,
    pub editing: Option<(i64, String)>,
    pub selected_msg: Option<i64>,
    pub context_menu: Option<(i64, i64, f32, f32)>, // (chat_id, msg_id, win_x, win_y)
    pub revealed_spoilers: HashSet<(i64, usize)>,
    pub revealed_media_spoilers: HashSet<i64>,
    pub expanded_quotes: HashSet<(i64, usize)>,
    pub inline_results: Option<(i64, i64, Vec<crate::tdlib::InlineQueryItem>)>,
    pub inline_bot_cache: HashMap<String, i64>,
    pub inline_pending: Option<(String, i64, String)>,
    pub inline_last_sent: String,
    pub instant_view: Option<crate::tdlib::InstantViewData>,
    pub album_carousel_index: HashMap<i64, usize>,
    pub album_carousel_mode: HashMap<i64, bool>,
    pub reactions_modal: Option<crate::tdlib::ReactionsModalData>,
    pub invite_links: HashMap<i64, Vec<crate::tdlib::InviteLinkItem>>,
    pub join_requests: HashMap<i64, Vec<crate::tdlib::JoinRequestItem>>,
    pub global_search_messages: Vec<ChatMessage>,
    pub groups_in_common: HashMap<i64, Vec<i64>>,
    pub password_state: Option<crate::tdlib::PasswordStateInfo>,
    pub proxy_pings: HashMap<i32, i32>,
    pub action_bars: HashMap<i64, crate::tdlib::ChatActionBarInfo>,
    pub spoiler_frame: u8,
    pub spoiler_tick_at: std::time::Instant,
    pub typing_frame: u8,
    #[allow(dead_code)]
    pub typing_tick_at: std::time::Instant,
    pub reply_highlight_msg: Option<(i64, std::time::Instant)>,
    pub chat_search_open: bool,
    pub chat_search_input: TextEdit,
    pub chat_search_last_query: String,
    pub chat_search_matches: Vec<i64>,
    pub chat_search_index: usize,
    pub next_temp_id: i64,
    pub stable_msg_keys: HashMap<i64, i64>,
    pub chat_actions: HashMap<i64, String>,
    pub pinned_messages: HashMap<i64, ChatMessage>,
    pub sponsored_messages: HashMap<i64, crate::tdlib::SponsoredMsg>,
    pub hidden_bot_keyboards: HashSet<i64>,
    pub unread_divider: Option<(i64, usize)>,
    pub sticker_set_modal_id: Option<i64>,
    pub sticker_set_modal_pack: Option<crate::tdlib::StickerPackItem>,
    pub sticker_preview: Option<(Option<PathBuf>, String, String)>,
    pub last_typing_sent: Option<(i64, std::time::Instant)>,
    pub scroll_btn_opacity: Live<f32>,
    pub scroll_btn_scale: Live<f32>,
    pub voice_rec: Option<VoiceRecording>,
    pub pending_voice_send: Option<PendingVoiceSend>,
    pub voice_error: String,
    pub scheduled_messages: HashMap<i64, Vec<ChatMessage>>,
    pub scheduled_open: bool,
    pub status_toast: Option<(String, std::time::Instant)>,
    pub last_draft_sent: HashMap<i64, String>,
    pub pending_load_older: Arc<std::sync::atomic::AtomicI64>,
    pub saved_tags: Vec<crate::tdlib::SavedTagItem>,
    pub saved_tag_filter: Option<String>,
    /// Active media tab in Saved Messages: 0 = all, 1 = media, 2 = files, 3 = links,
    /// 4 = music, 5 = voice, 6 = GIF.
    pub saved_tab: u8,
    /// Text that must be copied to the OS clipboard on the next poll (e.g. message link).
    pub pending_copy: Option<String>,
    /// External URL that must be opened on the next poll (e.g. withdrawal URL).
    pub pending_open_url: Option<String>,
    /// Bots shown in the attachment menu (`updateAttachmentMenuBots`).
    pub attach_bots: Vec<crate::tdlib::AttachBotItem>,
    /// `(chat_id, message_id)` of partial rich messages whose full version is being fetched.
    pub rich_pending: HashSet<(i64, i64)>,
    pub attach_menu_open: bool,
    pub location_draft: Option<LocationDraft>,
    pub contact_draft: Option<ContactDraft>,
    pub poll_draft: Option<PollDraft>,
    pub checklist_draft: Option<ChecklistDraft>,
    pub article_draft: Option<ArticleDraft>,
    pub read_date_text: Option<String>,
    pub invite_edit: Option<InviteEditDraft>,
    /// Jump target requested by a t.me link: (chat_id, message_id), executed from poll once loaded.
    pub pending_jump: Option<(i64, i64)>,
}

/// Active microphone recording for a voice note.
/// Composer attachment drafts (location / contact / poll / checklist) and invite-link editing.
pub struct LocationDraft {
    pub lat: TextEdit,
    pub lon: TextEdit,
}

pub struct ContactDraft {
    pub phone: TextEdit,
    pub first: TextEdit,
    pub last: TextEdit,
}

pub struct PollDraft {
    pub question: TextEdit,
    pub options: Vec<TextEdit>,
    pub anonymous: bool,
    pub multiple: bool,
    pub quiz: bool,
    pub correct: Option<usize>,
    pub explanation: TextEdit,
}

impl PollDraft {
    pub fn new() -> Self {
        Self {
            question: TextEdit::new(""),
            options: vec![TextEdit::new(""), TextEdit::new("")],
            anonymous: true,
            multiple: false,
            quiz: false,
            correct: None,
            explanation: TextEdit::new(""),
        }
    }
}

/// Draft of a rich message ("Статья"): heading + paragraphs separated by blank lines.
pub struct ArticleDraft {
    pub title: TextEdit,
    pub body: TextEdit,
}

impl ArticleDraft {
    pub fn new() -> Self {
        Self {
            title: TextEdit::new(""),
            body: TextEdit::new(""),
        }
    }
}

pub struct ChecklistDraft {
    pub title: TextEdit,
    pub tasks: Vec<TextEdit>,
}

impl ChecklistDraft {
    pub fn new() -> Self {
        Self {
            title: TextEdit::new(""),
            tasks: vec![TextEdit::new(""), TextEdit::new(""), TextEdit::new("")],
        }
    }
}

pub struct InviteEditDraft {
    pub chat_id: i64,
    pub link: String,
    pub name: TextEdit,
    pub limit: TextEdit,
    pub creates_join_request: bool,
}

/// Voice note whose waveform is being built on a worker thread after recording stopped.
pub struct PendingVoiceSend {
    pub rx: mpsc::Receiver<(Vec<u8>, String)>,
    pub chat_id: i64,
    pub path: PathBuf,
    pub secs: i32,
    pub reply_id: Option<i64>,
    pub topic_id: Option<i32>,
    pub temp_id: i64,
    pub now: i64,
    pub file_size: Option<i64>,
}

pub struct VoiceRecording {
    pub recorder: rune::Recorder,
    pub chat_id: i64,
    pub path: PathBuf,
    pub level: rune::Live<f32>,
    pub last_secs: u64,
    pub last_action_at: std::time::Instant,
}

impl Default for ChatState {
    fn default() -> Self {
        Self {
            selected_chat: None,
            messages: HashMap::new(),
            loading_more: HashSet::new(),
            history_exhausted: HashSet::new(),
            preloaded_chats: HashSet::new(),
            composer: TextEdit::new(""),
            pending_attachments: Vec::new(),
            forward_draft: None,
            emoji_picker_open: false,
            emoji_picker_tab: 0,
            emoji_search: TextEdit::new(""),
            saved_gifs: Vec::new(),
            sticker_packs: Vec::new(),
            custom_emoji_packs: Vec::new(),
            emoji_categories: Vec::new(),
            silent_send: false,
            comments_thread: None,
            comment_input: TextEdit::new(""),
            reply_to: None,
            editing: None,
            selected_msg: None,
            context_menu: None,
            revealed_spoilers: HashSet::new(),
            revealed_media_spoilers: HashSet::new(),
            expanded_quotes: HashSet::new(),
            inline_results: None,
            inline_bot_cache: HashMap::new(),
            inline_pending: None,
            inline_last_sent: String::new(),
            instant_view: None,
            album_carousel_index: HashMap::new(),
            album_carousel_mode: HashMap::new(),
            reactions_modal: None,
            invite_links: HashMap::new(),
            join_requests: HashMap::new(),
            global_search_messages: Vec::new(),
            groups_in_common: HashMap::new(),
            password_state: None,
            proxy_pings: HashMap::new(),
            action_bars: HashMap::new(),
            spoiler_frame: 0,
            spoiler_tick_at: std::time::Instant::now(),
            typing_frame: 0,
            typing_tick_at: std::time::Instant::now(),
            reply_highlight_msg: None,
            chat_search_open: false,
            chat_search_input: TextEdit::new(""),
            chat_search_last_query: String::new(),
            chat_search_matches: Vec::new(),
            chat_search_index: 0,
            next_temp_id: -1,
            stable_msg_keys: HashMap::new(),
            chat_actions: HashMap::new(),
            pinned_messages: HashMap::new(),
            sponsored_messages: HashMap::new(),
            hidden_bot_keyboards: HashSet::new(),
            unread_divider: None,
            sticker_set_modal_id: None,
            sticker_set_modal_pack: None,
            sticker_preview: None,
            last_typing_sent: None,
            scroll_btn_opacity: Live::new(0.0),
            scroll_btn_scale: Live::new(0.75),
            voice_rec: None,
            pending_voice_send: None,
            voice_error: String::new(),
            scheduled_messages: HashMap::new(),
            scheduled_open: false,
            status_toast: None,
            last_draft_sent: HashMap::new(),
            pending_load_older: Arc::new(std::sync::atomic::AtomicI64::new(0)),
            saved_tags: Vec::new(),
            saved_tag_filter: None,
            saved_tab: 0,
            pending_copy: None,
            pending_open_url: None,
            attach_bots: Vec::new(),
            rich_pending: HashSet::new(),
            attach_menu_open: false,
            location_draft: None,
            contact_draft: None,
            poll_draft: None,
            checklist_draft: None,
            article_draft: None,
            read_date_text: None,
            invite_edit: None,
            pending_jump: None,
        }
    }
}

/// Состояние форум-чата: список тем и открытая тема.
pub struct ForumState {
    pub topics: HashMap<i64, Vec<ForumTopicItem>>,
    pub total: HashMap<i64, i32>,
    pub loading: HashSet<i64>,
    pub loaded: HashSet<i64>,
    pub active_topic: Option<i32>,
    pub active_topic_name: String,
    pub search: TextEdit,
    pub next: HashMap<i64, (i32, i64, i32)>,
    pub new_topic_open: bool,
    pub new_topic_name: TextEdit,
    pub status: String,
}

impl Default for ForumState {
    fn default() -> Self {
        Self {
            topics: HashMap::new(),
            total: HashMap::new(),
            loading: HashSet::new(),
            loaded: HashSet::new(),
            active_topic: None,
            active_topic_name: String::new(),
            search: TextEdit::new(""),
            next: HashMap::new(),
            new_topic_open: false,
            new_topic_name: TextEdit::new(""),
            status: String::new(),
        }
    }
}

/// Профиль: статусы/био/имена пользователей, full-инфо, подарки, вкладки.
pub struct AvatarViewerState {
    pub chat_id: i64,
    pub user_id: Option<i64>,
    pub index: usize,
    pub video_player: Option<(PathBuf, rune::Player)>,
    /// Avatar video player being created off the UI thread (path, rx).
    pub video_rx: Option<(PathBuf, mpsc::Receiver<rune::Player>)>,
}

#[derive(Default)]
pub struct ProfileState {
    pub open: bool,
    pub selected_gift: Option<usize>,
    pub gift_filter: Option<String>,
    pub playlist_open: bool,
    pub gram_card_open: bool,
    pub more_menu_open: bool,
    pub auto_delete_days: HashMap<i64, i32>,
    pub blocked_users: HashSet<i64>,
    pub protected_chats: HashSet<i64>,
    pub available_gifts: Vec<crate::tdlib::AvailableGiftItem>,
    pub premium_gift_options: Vec<crate::tdlib::PremiumGiftOption>,
    pub premium_promos: Vec<crate::tdlib::PremiumPromoItem>,
    pub premium_state_text: String,
    pub premium_monthly_price: String,
    pub premium_showcase_open: bool,
    pub premium_showcase_idx: usize,
    pub premium_showcase_player: Option<(i32, rune::Player)>,
    pub premium_video_rx: Option<(i32, mpsc::Receiver<rune::Player>)>,
    pub can_post_story_err: Option<(bool, String)>,
    pub collectible_modal: Option<crate::tdlib::CollectibleModalData>,
    pub collectible_spin_start: Option<std::time::Instant>,
    pub gift_shop_user: Option<i64>,
    pub gift_shop_note: TextEdit,
    pub gift_shop_anon: bool,
    pub gift_shop_tab: u8,
    pub gift_shop_selected: Option<i64>,
    pub gift_shop_premium_selected: Option<i32>,
    pub gift_shop_resale_gift_id: Option<i64>,
    pub gift_shop_resale_items: Vec<crate::tdlib::ResoldGiftItem>,
    pub gift_shop_resale_total: i32,
    pub gift_shop_resale_offset: String,
    pub gift_shop_resale_loading: bool,
    pub gift_shop_resale_order: u8,
    pub gift_shop_resale_currency: u8,
    pub gift_shop_resale_query: TextEdit,
    pub gift_shop_resale_selected: Option<String>,
    pub story_viewer: Option<(i64, usize)>,
    pub loaded_stories: HashMap<(i64, i32), crate::tdlib::StoryViewItem>,
    pub rating_modal_open: bool,
    pub rating_show_pending: bool,
    pub profile_audios: HashMap<i64, Vec<ProfileAudioItem>>,
    pub user_emoji_status_bg: HashMap<i64, (u32, u32)>,
    pub user_emoji_status: HashMap<i64, i64>,
    pub user_is_premium: HashSet<i64>,
    pub group_emoji_status: HashMap<i64, i64>,
    pub profile_tab: ProfileTab,
    pub user_statuses: HashMap<i64, String>,
    pub user_bios: HashMap<i64, String>,
    pub user_names: HashMap<i64, String>,
    pub user_identities: HashMap<i64, (String, String)>,
    pub user_collectibles: HashMap<i64, Vec<String>>,
    pub group_collectibles: HashMap<i64, Vec<String>>,
    pub user_full_profiles: HashMap<i64, UserFullProfile>,
    pub group_full_profiles: HashMap<i64, GroupFullProfile>,
    pub group_meta: HashMap<i64, GroupMeta>,
    pub group_members: HashMap<i64, Vec<GroupMemberItem>>,
    pub group_members_open: bool,
    pub group_edit_open: bool,
    pub group_title_input: TextEdit,
    pub group_desc_input: TextEdit,
    pub group_title_dirty: bool,
    pub group_desc_dirty: bool,
    pub group_username_input: TextEdit,
    pub group_username_status: String,
    pub discussion_picker: Option<Vec<i64>>,
    pub comment_senders: Vec<crate::tdlib::CommentSenderItem>,
    pub comment_sender_chat: i64,
    pub comment_sender_current: Option<(String, i64)>,
    pub chat_boosts: HashMap<i64, Vec<crate::tdlib::ChatBoostItem>>,
    pub chat_boost_total: HashMap<i64, i32>,
    pub chat_status: String,
    pub profile_photos: HashMap<i64, Vec<crate::tdlib::ProfilePhotoItem>>,
    pub avatar_viewer: Option<AvatarViewerState>,
    pub gifts: HashMap<i64, (i32, Vec<GiftItem>)>,
    pub profile_tab_items: HashMap<(i64, ProfileTab), Vec<ChatMessage>>,
    pub event_log_open: bool,
    pub event_log: HashMap<i64, Vec<crate::tdlib::ChatEventItem>>,
    pub stats_open: bool,
    pub stats_tab: u8,
    pub channel_stats: HashMap<i64, crate::tdlib::ChannelStats>,
    pub similar_chats: HashMap<i64, Vec<i64>>,
    /// Full-screen channel editor ("Изменить").
    pub channel_edit_open: bool,
    /// Inline sub-sections inside the channel editor.
    pub channel_username_edit_open: bool,
    pub channel_discussion_edit_open: bool,
    pub accent_picker_open: bool,
    pub star_revenue: HashMap<i64, crate::tdlib::StarRevenueInfo>,
    pub chat_revenue: HashMap<i64, crate::tdlib::ChatRevenueInfo>,
    pub chat_revenue_txs: HashMap<i64, Vec<crate::tdlib::ChatRevenueTxItem>>,
    pub channel_star_txs: HashMap<i64, Vec<crate::tdlib::StarTransactionItem>>,
    pub affiliate_programs: Vec<crate::tdlib::ConnectedAffiliateItem>,
    pub affiliate_open: bool,
    pub welcome_messages: HashMap<i64, Vec<crate::tdlib::WelcomeMessageItem>>,
    pub welcome_open: bool,
    pub welcome_input: TextEdit,
    pub banned_members: HashMap<i64, Vec<crate::tdlib::GroupMemberItem>>,
    pub banned_open: bool,
}

/// Кэши медиа и файлов, лайтбокс.
#[derive(Default)]
pub struct MediaState {
    pub images: ImageCache,
    pub lottie: LottieStore,
    pub emoji_anims: EmojiAnimStore,
    pub emoji_atlas: crate::emoji_atlas::EmojiAtlas,
    pub photo_editor: Option<crate::overlays::PhotoEditorState>,
    /// Photo-editor bake (decode/transform/PNG encode) running on a worker thread.
    pub photo_editor_bake: Option<mpsc::Receiver<Result<PathBuf, String>>>,
    /// Clipboard image (DIB -> PNG) being encoded on a worker thread.
    pub clipboard_rx: Option<mpsc::Receiver<Option<Vec<PathBuf>>>>,
    /// Windows Geolocation lookup running on a worker thread.
    pub geo_rx: Option<mpsc::Receiver<Result<(f64, f64), String>>>,
    pub animated_emoji_files: HashMap<String, i32>,
    pub animated_emoji_paths: HashMap<String, PathBuf>,
    pub animated_emoji_requested: HashSet<String>,
    pub requested_files: HashSet<i32>,
    pub file_paths: HashMap<i32, PathBuf>,
    pub pending_open_files: HashSet<i32>,
    pub lightbox_path: Option<PathBuf>,
    pub default_wallpaper_file_id: Option<i32>,
    pub default_wallpaper_path: Option<PathBuf>,
    pub chat_wallpaper_files: HashMap<i64, i32>,
    pub chat_wallpaper_paths: HashMap<i64, PathBuf>,
    pub default_wallpaper_rgb: Option<u32>,
    pub installed_backgrounds: Vec<crate::tdlib::InstalledBackground>,
    pub upload_progress: HashMap<i32, f32>,
    pub file_transfers: HashMap<i32, (bool, i64, i64)>,
    pub inline_videos: HashMap<i64, rune::Player>,
    pub expanded_video_note: Option<i64>,
    pub active_voice: Option<(i64, i64, rune::AudioClipPlayer)>,
    pub pending_voice_play: Option<(i64, i64, i32)>,
    #[allow(clippy::type_complexity)]
    pub voice_decode: Option<(
        i64,
        i64,
        mpsc::Receiver<(i64, i64, Result<rune::AudioClipPlayer, String>)>,
    )>,
    /// Background decode of a profile music track (read + AAC/MP3 decode off the UI thread).
    #[allow(clippy::type_complexity)]
    pub audio_decode: Option<(
        i64,
        usize,
        mpsc::Receiver<(i64, usize, Result<rune::AudioClipPlayer, String>)>,
    )>,
    /// Inline videos whose `rune::Player` is still being created on a worker thread.
    pub inline_video_pending: HashSet<i64>,
    /// Completed inline-video players, installed on the next poll.
    pub inline_video_rx: Vec<(i64, mpsc::Receiver<rune::Player>)>,
    /// Video overlay player being created off the UI thread: (chat_id, message_id, rx).
    pub video_player_rx: Option<(i64, i64, mpsc::Receiver<rune::Player>)>,
    pub inline_tick_at: Option<std::time::Instant>,
    pub voice_ui_dirty: bool,
    pub voice_rates: HashMap<i64, f32>,
    pub active_audio: Option<(i64, usize, rune::AudioClipPlayer)>,
    pub pending_audio_play: Option<(i64, usize, i32)>,
    pub audio_repeat: bool,
    pub audio_shuffle: bool,
    pub custom_emoji_files: HashMap<i64, i32>,
    pub custom_emoji_paths: HashMap<i64, PathBuf>,
    pub custom_emoji_requested: HashSet<i64>,
}

/// Returns `true` if `s` (trimmed) looks like a single emoji or flag sequence (no ASCII/letters/digits).
pub fn is_single_emoji(s: &str) -> bool {
    let t = s.trim();
    if t.is_empty() || t.chars().count() > 8 {
        return false;
    }
    let mut non_modifier = 0usize;
    let mut regional = 0usize;
    for ch in t.chars() {
        let cp = ch as u32;
        if cp == 0xFE0F || cp == 0xFE0E || cp == 0x200D || (0x1F3FB..=0x1F3FF).contains(&cp) {
            continue;
        }
        if (0x1F1E6..=0x1F1FF).contains(&cp) {
            regional += 1;
            continue;
        }
        let is_emoji_range = (0x1F000..=0x1FAFF).contains(&cp)
            || (0x2600..=0x27BF).contains(&cp)
            || (0x2300..=0x23FF).contains(&cp)
            || (0x2B00..=0x2BFF).contains(&cp);
        if !is_emoji_range {
            return false;
        }
        non_modifier += 1;
    }
    (regional == 2 && non_modifier == 0) || (non_modifier == 1 && regional == 0)
}

/// Окно настроек: вкладки и данные аккаунта.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsTab {
    #[default]
    Root,
    Account,
    Privacy,
    Devices,
    Appearance,
    Chats,
    Notifications,
    Data,
    Stars,
    Proxy,
    About,
}

impl SettingsTab {
    pub fn label(self) -> &'static str {
        match self {
            SettingsTab::Root => "Настройки",
            SettingsTab::Account => "Аккаунт",
            SettingsTab::Privacy => "Приватность",
            SettingsTab::Devices => "Устройства",
            SettingsTab::Appearance => "Внешний вид",
            SettingsTab::Chats => "Чаты",
            SettingsTab::Notifications => "Уведомления",
            SettingsTab::Data => "Данные",
            SettingsTab::Stars => "Звёзды Telegram",
            SettingsTab::Proxy => "Прокси",
            SettingsTab::About => "О приложении",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            SettingsTab::Root => "root",
            SettingsTab::Account => "account",
            SettingsTab::Privacy => "privacy",
            SettingsTab::Devices => "devices",
            SettingsTab::Appearance => "appearance",
            SettingsTab::Chats => "chats",
            SettingsTab::Notifications => "notifications",
            SettingsTab::Data => "data",
            SettingsTab::Stars => "stars",
            SettingsTab::Proxy => "proxy",
            SettingsTab::About => "about",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsConfirm {
    Logout,
    DeleteAccount,
}

pub struct SettingsState {
    pub open: bool,
    pub tab: SettingsTab,
    pub me: Option<MeProfile>,
    pub first_input: TextEdit,
    pub last_input: TextEdit,
    pub username_input: TextEdit,
    pub bio_input: TextEdit,
    pub birth_input: TextEdit,
    pub name_loaded: bool,
    pub username_loaded: bool,
    pub bio_loaded: bool,
    pub birth_loaded: bool,
    pub status: String,
    pub notifs: HashMap<String, ScopeNotif>,
    pub query: TextEdit,
    pub privacy: HashMap<String, PrivacyMode>,
    pub privacy_exceptions: HashMap<String, PrivacyExceptions>,
    pub expanded_privacy: Option<PrivacyKind>,
    pub passcode_editor_open: bool,
    pub passcode_old_input: TextEdit,
    pub passcode_new_input: TextEdit,
    pub passcode_locked: bool,
    pub passcode_unlock_input: TextEdit,
    pub passcode_unlock_error: String,
    pub folder_edit: Option<ChatFolderEdit>,
    pub folder_edit_name: TextEdit,
    pub folder_links: HashMap<i32, Vec<ChatFolderInviteLinkItem>>,
    pub biz_links: Vec<BusinessChatLinkItem>,
    pub biz_links_loaded: bool,
    pub highlighted_setting: Option<String>,
    pub read_date: bool,
    pub read_date_loaded: bool,
    pub allow_new_chats: bool,
    pub new_chats_loaded: bool,
    pub paid_stars: i64,
    pub account_ttl_days: i64,
    pub account_ttl_loaded: bool,
    pub blocked_senders: Vec<crate::tdlib::BlockedSenderInfo>,
    pub blocked_senders_loaded: bool,
    pub connected_websites: Vec<crate::tdlib::ConnectedWebsiteInfo>,
    pub connected_websites_loaded: bool,
    pub pw_editor_open: bool,
    pub pw_old_input: TextEdit,
    pub pw_new_input: TextEdit,
    pub pw_hint_input: TextEdit,
    pub email_editor_open: bool,
    pub email_password_input: TextEdit,
    pub email_address_input: TextEdit,
    pub sessions: Vec<SessionInfo>,
    pub sessions_loaded: bool,
    pub inactive_ttl_days: i32,
    pub archive: ArchiveSettings,
    pub archive_loaded: bool,
    pub default_auto_delete: i64,
    pub auto_delete_loaded: bool,
    pub default_reaction: String,
    pub auto_download: AutoDownloadPresets,
    pub auto_download_loaded: bool,
    pub autodl_preset: NetPreset,
    pub autosave: AutosaveSettings,
    pub autosave_loaded: bool,
    pub autosave_scope: AutosaveScope,
    pub notif_scope: NotifScope,
    pub network_stats: Option<NetworkStats>,
    pub folder_tags_enabled: bool,
    pub bool_options: HashMap<String, bool>,
    pub string_options: HashMap<String, String>,
    pub sounds: Vec<SavedSound>,
    pub sounds_loaded: bool,
    pub custom_accents: Vec<AccentSwatch>,
    pub profile_accents: Vec<AccentSwatch>,
    pub profile_accent_id: i32,
    pub reaction_notif: crate::tdlib::ReactionNotifSettings,
    pub language_packs: Vec<crate::tdlib::LanguagePackItem>,
    pub star_count: i64,
    pub nanostar_count: i32,
    pub star_count_loaded: bool,
    pub star_filter: u8, // 0 = all, 1 = incoming, 2 = outgoing
    pub star_txs: Vec<crate::tdlib::StarTransactionItem>,
    pub star_txs_loaded: bool,
    pub star_subs: Vec<crate::tdlib::StarSubscriptionItem>,
    pub new_folder_name: TextEdit,
    pub confirm: Option<SettingsConfirm>,
    pub delete_password: TextEdit,
    pub wallet_open: bool,
    pub wallet_mode: u8, // 0 = overview, 1 = deposit, 2 = send
    pub wallet_tab: u8,  // 0 = transactions, 1 = collections
    pub wallet_send_to: TextEdit,
    pub wallet_send_amount: TextEdit,
    pub wallet_send_comment: TextEdit,
    pub wallet_seqno: TextEdit,
    pub updater: crate::updater::UpdaterUiState,
    pub updater_rx: Option<std::sync::mpsc::Receiver<crate::updater::UpdaterEvent>>,
    pub startup_update_checked: bool,
    pub storage_stats: Option<(i64, i32)>,
    pub wallet_send_status: String,
    /// TON transfer being signed off the UI thread: (to, amount, comment, sending_id, rx).
    #[allow(clippy::type_complexity)]
    pub wallet_send_rx: Option<(
        String,
        i64,
        String,
        i32,
        mpsc::Receiver<Result<String, String>>,
    )>,
    pub wallet_password_input: TextEdit,
    /// Unlocked 24-word seed phrase kept strictly in memory (never persisted or logged).
    pub wallet_seed_phrase: String,
    pub wallet_state: Option<crate::tdlib::WalletStateInfo>,
    pub wallet_txs: Vec<crate::tdlib::WalletTxItem>,
    pub wallet_staking: Option<crate::tdlib::WalletStakingInfo>,
    pub wallet_nfts: Vec<crate::tdlib::WalletNftItem>,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            open: false,
            tab: SettingsTab::Root,
            me: None,
            first_input: TextEdit::new(""),
            last_input: TextEdit::new(""),
            username_input: TextEdit::new(""),
            bio_input: TextEdit::new(""),
            birth_input: TextEdit::new(""),
            name_loaded: false,
            username_loaded: false,
            bio_loaded: false,
            birth_loaded: false,
            status: String::new(),
            notifs: HashMap::new(),
            query: TextEdit::new(""),
            privacy: HashMap::new(),
            privacy_exceptions: HashMap::new(),
            expanded_privacy: None,
            passcode_editor_open: false,
            passcode_old_input: TextEdit::new(""),
            passcode_new_input: TextEdit::new(""),
            passcode_locked: false,
            passcode_unlock_input: TextEdit::new(""),
            passcode_unlock_error: String::new(),
            folder_edit: None,
            folder_edit_name: TextEdit::new(""),
            folder_links: HashMap::new(),
            biz_links: Vec::new(),
            biz_links_loaded: false,
            highlighted_setting: None,
            read_date: true,
            read_date_loaded: false,
            allow_new_chats: true,
            new_chats_loaded: false,
            paid_stars: 0,
            account_ttl_days: 180,
            account_ttl_loaded: false,
            blocked_senders: Vec::new(),
            blocked_senders_loaded: false,
            connected_websites: Vec::new(),
            connected_websites_loaded: false,
            pw_editor_open: false,
            pw_old_input: TextEdit::new(""),
            pw_new_input: TextEdit::new(""),
            pw_hint_input: TextEdit::new(""),
            email_editor_open: false,
            email_password_input: TextEdit::new(""),
            email_address_input: TextEdit::new(""),
            sessions: Vec::new(),
            sessions_loaded: false,
            inactive_ttl_days: 180,
            archive: ArchiveSettings::default(),
            archive_loaded: false,
            default_auto_delete: 0,
            auto_delete_loaded: false,
            default_reaction: "👍".into(),
            auto_download: AutoDownloadPresets::default(),
            auto_download_loaded: false,
            autodl_preset: NetPreset::Wifi,
            autosave: AutosaveSettings::default(),
            autosave_loaded: false,
            autosave_scope: AutosaveScope::PrivateChats,
            notif_scope: NotifScope::Private,
            network_stats: None,
            folder_tags_enabled: false,
            bool_options: HashMap::new(),
            string_options: HashMap::new(),
            sounds: Vec::new(),
            sounds_loaded: false,
            custom_accents: Vec::new(),
            profile_accents: Vec::new(),
            profile_accent_id: 0,
            reaction_notif: crate::tdlib::ReactionNotifSettings::default(),
            language_packs: Vec::new(),
            star_count: 0,
            nanostar_count: 0,
            star_count_loaded: false,
            star_filter: 0,
            star_txs: Vec::new(),
            star_txs_loaded: false,
            star_subs: Vec::new(),
            new_folder_name: TextEdit::new(""),
            confirm: None,
            delete_password: TextEdit::new(""),
            wallet_open: false,
            wallet_mode: 0,
            wallet_tab: 0,
            wallet_send_to: TextEdit::new(""),
            wallet_send_amount: TextEdit::new(""),
            wallet_send_comment: TextEdit::new(""),
            wallet_seqno: TextEdit::new("0"),
            updater: crate::updater::UpdaterUiState::default(),
            updater_rx: None,
            startup_update_checked: false,
            storage_stats: None,
            wallet_send_status: String::new(),
            wallet_send_rx: None,
            wallet_password_input: TextEdit::new(""),
            wallet_seed_phrase: String::new(),
            wallet_state: None,
            wallet_txs: Vec::new(),
            wallet_staking: None,
            wallet_nfts: Vec::new(),
        }
    }
}

/// Форма прокси на вкладке настроек.
pub struct ProxyState {
    pub active: Option<String>,
    pub active_id: Option<i32>,
    pub loaded: bool,
    pub status_is_error: bool,
    pub proxy_type: ProxyType,
    pub server: TextEdit,
    pub port: TextEdit,
    pub user: TextEdit,
    pub pass: TextEdit,
    pub secret: TextEdit,
    pub status: String,
}

impl Default for ProxyState {
    fn default() -> Self {
        let p = proxy_settings::load_proxy_settings();
        Self {
            active: None,
            active_id: None,
            loaded: false,
            status_is_error: false,
            proxy_type: p.proxy_type,
            server: TextEdit::new(p.server),
            port: TextEdit::new(p.port.to_string()),
            user: TextEdit::new(p.username),
            pass: TextEdit::new(p.password),
            secret: TextEdit::new(p.secret),
            status: String::new(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct AccountMeta {
    pub first_name: String,
    pub last_name: String,
    pub username: String,
    pub phone: String,
    pub photo_file_id: Option<i32>,
    pub photo_path: Option<PathBuf>,
}

impl AccountMeta {
    pub fn from_record(r: &AccountRecord) -> Self {
        Self {
            first_name: r.first_name.clone(),
            last_name: r.last_name.clone(),
            username: r.username.clone(),
            phone: r.phone.clone(),
            photo_file_id: None,
            photo_path: None,
        }
    }

    pub fn display_name(&self) -> String {
        let n = format!("{} {}", self.first_name, self.last_name)
            .trim()
            .to_string();
        if n.is_empty() {
            "Аккаунт".into()
        } else {
            n
        }
    }

    pub fn initial(&self) -> String {
        self.first_name
            .chars()
            .next()
            .or_else(|| self.username.chars().next())
            .or_else(|| self.phone.chars().next())
            .unwrap_or('R')
            .to_uppercase()
            .to_string()
    }
}

/// Per-account UI state. Only the active account lives in `State` fields;
/// inactive accounts keep their snapshot here.
pub struct AccountUi {
    pub screen: Screen,
    pub status_hint: String,
    pub auth: AuthState,
    pub sidebar: SidebarState,
    pub chat: ChatState,
    pub profile: ProfileState,
    pub settings: SettingsState,
}

impl Default for AccountUi {
    fn default() -> Self {
        Self {
            screen: Screen::Connecting,
            status_hint: String::new(),
            auth: AuthState::default(),
            sidebar: SidebarState::default(),
            chat: ChatState::default(),
            profile: ProfileState::default(),
            settings: SettingsState::default(),
        }
    }
}

pub struct AccountSlot {
    pub id: u64,
    pub slot: u32,
    pub td: Option<Arc<TdClient>>,
    pub ui: AccountUi,
    pub pending: VecDeque<TdEvent>,
    pub meta: AccountMeta,
    pub connection: ConnectionStatus,
    pub ready: bool,
    pub pending_remove: bool,
}

pub struct AccountDrag {
    pub id: u64,
    pub start_idx: usize,
    pub dy: f32,
    pub vy: f32,
    pub did_drag: bool,
}

pub struct VideoOverlay {
    pub chat_id: i64,
    pub message_id: i64,
    pub file_id: i32,
    pub file_path: Option<PathBuf>,
    pub player: Option<rune::Player>,
    pub waiting: bool,
    pub scrub_target: Option<f64>,
    pub scrub_origin: Option<f64>,
    pub last_time: f64,
    pub last_duration: f64,
    pub last_playing: bool,
    pub last_muted: bool,
    pub last_status: String,
    pub last_activity: std::time::Instant,
}

impl VideoOverlay {
    pub fn status_text(&self) -> String {
        let Some(p) = &self.player else {
            return if self.waiting {
                "Загрузка файла из Telegram…".into()
            } else {
                "Подготовка…".into()
            };
        };
        match p.state() {
            rune::PlayerState::Loading => "Загрузка плеера…".into(),
            rune::PlayerState::Playing => "Играет".into(),
            rune::PlayerState::Ready => "Пауза".into(),
            rune::PlayerState::Ended => "Закончено".into(),
            rune::PlayerState::Failed(e) => format!("Ошибка: {e}"),
            _ => "Загрузка…".into(),
        }
    }
}

pub struct ContactsState {
    pub open: bool,
    pub loaded: bool,
    pub user_ids: Vec<i64>,
    pub phone_input: TextEdit,
    pub first_input: TextEdit,
    pub last_input: TextEdit,
    pub status: String,
}

impl Default for ContactsState {
    fn default() -> Self {
        Self {
            open: false,
            loaded: false,
            user_ids: Vec::new(),
            phone_input: TextEdit::new("+7"),
            first_input: TextEdit::new(""),
            last_input: TextEdit::new(""),
            status: String::new(),
        }
    }
}

pub struct State {
    pub screen: Screen,
    pub status_hint: String,
    pub td: Option<Arc<TdClient>>,
    pub rx: Option<mpsc::Receiver<(u64, TdEvent)>>,
    pub td_tx: Option<mpsc::Sender<(u64, TdEvent)>>,
    pub td_waker: Option<Waker>,
    pub font_applied: bool,
    pub auth: AuthState,
    pub sidebar: SidebarState,
    pub chat: ChatState,
    pub profile: ProfileState,
    pub media: MediaState,
    pub settings: SettingsState,
    pub proxy: ProxyState,
    pub forum: ForumState,
    pub contacts: ContactsState,
    pub prefs: AppPrefs,
    pub i18n: crate::i18n::I18n,
    pub accounts: Vec<AccountSlot>,
    pub active: usize,
    pub accounts_file: AccountsFile,
    pub accounts_open: bool,
    pub account_drag: Option<AccountDrag>,
    pub video_overlay: Option<VideoOverlay>,
    /// Display-sleep inhibitor held while media is playing or a voice note is recording.
    pub keep_awake: Option<rune::KeepAwakeGuard>,
    pub connection_since: std::time::Instant,
    pub connection_retry_at: std::time::Instant,
    pub connection_attempts: u32,
}

impl Default for State {
    fn default() -> Self {
        let prefs = crate::prefs::load_prefs();
        set_accent_id(prefs.accent_color_id);
        Self {
            screen: Screen::Connecting,
            status_hint: String::new(),
            td: None,
            rx: None,
            td_tx: None,
            td_waker: None,
            font_applied: false,
            auth: AuthState::default(),
            sidebar: SidebarState::default(),
            chat: ChatState::default(),
            profile: ProfileState::default(),
            media: MediaState::default(),
            settings: SettingsState::default(),
            proxy: ProxyState::default(),
            forum: ForumState::default(),
            contacts: ContactsState::default(),
            prefs,
            i18n: crate::i18n::I18n::default(),
            accounts: Vec::new(),
            active: 0,
            accounts_file: load_accounts(),
            accounts_open: false,
            account_drag: None,
            video_overlay: None,
            keep_awake: None,
            connection_since: std::time::Instant::now(),
            connection_retry_at: std::time::Instant::now(),
            connection_attempts: 0,
        }
    }
}

impl State {
    pub fn start_tdlib(&mut self, waker: Waker) {
        self.media.images.set_waker(waker.clone());
        self.media.lottie.set_waker(waker.clone());
        self.media.emoji_anims.set_waker(waker.clone());
        self.media.emoji_atlas.start_load(waker.clone());
        if self.rx.is_some() || !self.accounts.is_empty() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.td_tx = Some(tx.clone());
        self.td_waker = Some(waker.clone());
        self.rx = Some(rx);

        if self.accounts_file.accounts.is_empty() {
            if self.accounts_file.next_slot == 0 {
                self.accounts_file.next_slot = 1;
            }
            let rec = AccountRecord {
                id: 1,
                slot: 0,
                ..Default::default()
            };
            self.accounts_file.active_id = rec.id;
            self.accounts_file.accounts.push(rec);
            self.persist_accounts();
        }

        let records = self.accounts_file.accounts.clone();
        self.accounts = records
            .iter()
            .map(|r| AccountSlot {
                id: r.id,
                slot: r.slot,
                td: None,
                ui: AccountUi::default(),
                pending: VecDeque::new(),
                meta: AccountMeta::from_record(r),
                connection: ConnectionStatus::Connecting,
                ready: false,
                pending_remove: false,
            })
            .collect();
        // Always open the 1st (main) account on app startup.
        self.active = 0;
        self.note_connection(ConnectionStatus::Connecting);
        self.load_chat_cache_for_active();

        for idx in 0..self.accounts.len() {
            self.start_client_for_slot(idx);
        }
    }

    pub fn sync_phone_format(&mut self) -> bool {
        if !matches!(self.screen, Screen::AuthPhone) {
            return false;
        }
        let (formatted, cursor) =
            crate::format::format_phone_with_cursor(&self.auth.phone.text, self.auth.phone.focus);
        if formatted == self.auth.phone.text {
            return false;
        }
        self.auth.phone.text = formatted;
        self.auth.phone.focus = cursor;
        self.auth.phone.anchor = cursor;
        true
    }

    pub fn request_file(&mut self, file_id: i32, priority: i32) {
        if file_id == 0 || !self.media.requested_files.insert(file_id) {
            return;
        }
        if let Some(td) = &self.td {
            td.download_file(file_id, priority);
        }
    }

    pub fn request_animated_emoji(&mut self, emoji: &str) {
        let key = emoji.trim();
        if key.is_empty() || !self.media.animated_emoji_requested.insert(key.to_string()) {
            return;
        }
        if let Some(td) = &self.td {
            td.get_animated_emoji(key);
        }
    }

    pub fn prefetch_animated_emojis_for_message(&mut self, msg: &ChatMessage) {
        if is_single_emoji(&msg.text) {
            let em = msg.text.trim().to_string();
            self.request_animated_emoji(&em);
        }
        for r in &msg.reactions {
            if !r.emoji.is_empty() {
                self.request_animated_emoji(&r.emoji);
            }
        }
        if let Some(lp) = &msg.link_preview {
            if let Some(p) = &lp.photo_path {
                self.media.images.request(p.clone(), false);
            } else if let Some(fid) = lp.photo_file_id {
                self.request_file(fid, 8);
            }
        }
        if let Some(p) = &msg.sticker_path
            && p.exists()
        {
            if msg.sticker_is_tgs {
                self.media.emoji_anims.ensure_playing(p);
            } else {
                self.media.images.request(p.clone(), false);
            }
        } else if let Some(fid) = msg.sticker_file_id {
            self.request_file(fid, 8);
        }
        let custom_ids: Vec<i64> = msg
            .entities
            .iter()
            .filter_map(|e| match e.kind {
                crate::tdlib::EntityKind::CustomEmoji(id)
                    if self.media.custom_emoji_requested.insert(id) =>
                {
                    Some(id)
                }
                _ => None,
            })
            .collect();
        if !custom_ids.is_empty()
            && let Some(td) = &self.td
        {
            td.get_custom_emoji_stickers(custom_ids);
        }
    }

    pub fn drain_events(&mut self) -> bool {
        let mut changed = self.media.images.drain()
            | self.media.lottie.drain()
            | self.media.emoji_anims.drain()
            | self.media.emoji_atlas.poll();
        if let Some((_, at)) = self.chat.reply_highlight_msg
            && at.elapsed().as_secs_f32() >= 1.6
        {
            self.chat.reply_highlight_msg = None;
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
            // Queue `getFullRichMessage` for partial rich messages before applying events.
            self.collect_rich_requests(&drained);
            for (account_id, ev) in drained {
                self.route_event(account_id, ev);
            }
            self.rebuild_chat_order();
        }
        if self.sidebar.search.text != self.sidebar.last_search_text {
            self.sidebar.last_search_text = self.sidebar.search.text.clone();
            self.rebuild_chat_order();
            let q = self.sidebar.search.text.trim().to_string();
            if q.chars().count() >= 3 && q != self.sidebar.last_public_query {
                self.sidebar.last_public_query = q.clone();
                if let Some(td) = &self.td {
                    td.search_public_chats(&q);
                }
            } else if q.chars().count() < 3 {
                self.sidebar.last_public_query.clear();
                self.sidebar.public_chat_ids.clear();
            }
            changed = true;
        }
        changed
    }
}
