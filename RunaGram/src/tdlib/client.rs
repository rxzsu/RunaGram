#![allow(dead_code, clippy::too_many_arguments)]
use super::types::*;
use crate::paths::{find_resource, resource_dirs};
use crate::proxy::{ProxySettings, ProxyType};
use libloading::Library;
use serde_json::{Value, json};
use std::ffi::{CString, c_char, c_int};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

type TdSendFn = unsafe extern "C" fn(c_int, *const c_char);

pub struct TdClient {
    pub(super) _lib: Arc<Library>,
    pub(super) client_id: c_int,
    pub(super) send_fn: TdSendFn,
}

impl TdClient {
    pub fn find_dll() -> Option<PathBuf> {
        find_resource(&["libtdjson.dll"])
    }

    pub fn load_config() -> Option<(TdConfig, PathBuf)> {
        let mut candidates = Vec::new();
        if let Some(env_path) = crate::paths::env_override("RUNAGRAM_CONFIG", "TELEGGO_CONFIG") {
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
        // Fallback: compile-time API credentials injected by release CI (never hardcoded in repo).
        if let (Some(id_str), Some(hash)) = (
            option_env!("RUNAGRAM_API_ID"),
            option_env!("RUNAGRAM_API_HASH"),
        ) && let Ok(api_id) = id_str.trim().parse::<i32>()
            && api_id > 0
            && !hash.trim().is_empty()
        {
            let root = crate::paths::user_data_root();
            let cfg = TdConfig {
                api_id,
                api_hash: hash.trim().to_string(),
                use_test_dc: false,
                database_directory: root.join("tdlib_data").to_string_lossy().to_string(),
                files_directory: root.join("tdlib_files").to_string_lossy().to_string(),
            };
            return Some((cfg, root.join("tdlib.config.json")));
        }
        None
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

    pub fn get_me(&self) {
        self.send_json(json!({
            "@type": "getMe",
            "@extra": "me"
        }));
    }

    pub fn set_name(&self, first_name: &str, last_name: &str) {
        self.send_json(json!({
            "@type": "setName",
            "first_name": first_name,
            "last_name": last_name,
            "@extra": "setName"
        }));
    }

    pub fn set_bio(&self, bio: &str) {
        self.send_json(json!({
            "@type": "setBio",
            "bio": bio,
            "@extra": "setBio"
        }));
    }

    pub fn set_username(&self, username: &str) {
        self.send_json(json!({
            "@type": "setUsername",
            "username": username,
            "@extra": "setUsername"
        }));
    }

    pub fn get_scope_notification_settings(&self, scope: NotifScope) {
        self.send_json(json!({
            "@type": "getScopeNotificationSettings",
            "@extra": format!("notif:{}", scope.key()),
            "scope": { "@type": scope.td_type() }
        }));
    }

    pub fn set_scope_notification_settings(&self, scope: NotifScope, s: &ScopeNotif) {
        self.send_json(json!({
            "@type": "setScopeNotificationSettings",
            "@extra": format!("notif_set:{}", scope.key()),
            "scope": { "@type": scope.td_type() },
            "notification_settings": {
                "@type": "scopeNotificationSettings",
                "mute_for": s.mute_for,
                "sound_id": s.sound_id,
                "show_preview": s.show_preview,
                "use_default_mute_stories": s.use_default_mute_stories,
                "mute_stories": s.mute_stories,
                "story_sound_id": s.story_sound_id,
                "show_story_poster": s.show_story_poster,
                "disable_pinned_message_notifications": s.disable_pinned_message_notifications,
                "disable_mention_notifications": s.disable_mention_notifications
            }
        }));
    }

    pub fn set_birthdate_json(&self, birthdate: serde_json::Value) {
        self.send_json(json!({
            "@type": "setBirthdate",
            "birthdate": birthdate,
            "@extra": "setBirthdate"
        }));
    }

    pub fn get_privacy_rules(&self, kind: PrivacyKind) {
        self.send_json(json!({
            "@type": "getUserPrivacySettingRules",
            "setting": { "@type": kind.td_type() },
            "@extra": format!("privacy:{}", kind.key())
        }));
    }

    pub fn set_privacy_rules(&self, kind: PrivacyKind, mode: PrivacyMode) {
        let rule = match mode {
            PrivacyMode::Everyone => "userPrivacySettingRuleAllowAll",
            PrivacyMode::Contacts => "userPrivacySettingRuleAllowContacts",
            PrivacyMode::Nobody => "userPrivacySettingRuleRestrictAll",
            PrivacyMode::Custom => return,
        };
        self.send_json(json!({
            "@type": "setUserPrivacySettingRules",
            "setting": { "@type": kind.td_type() },
            "rules": {
                "@type": "userPrivacySettingRules",
                "rules": [{ "@type": rule }]
            },
            "@extra": format!("privacy_set:{}", kind.key())
        }));
    }

    pub fn get_read_date_privacy(&self) {
        self.send_json(json!({
            "@type": "getReadDatePrivacySettings",
            "@extra": "read_date"
        }));
    }

    pub fn set_read_date_privacy(&self, show: bool) {
        self.send_json(json!({
            "@type": "setReadDatePrivacySettings",
            "settings": {
                "@type": "readDatePrivacySettings",
                "show_read_date": show
            },
            "@extra": "read_date_set"
        }));
    }

    pub fn get_new_chat_privacy(&self) {
        self.send_json(json!({
            "@type": "getNewChatPrivacySettings",
            "@extra": "new_chat"
        }));
    }

    pub fn set_new_chat_privacy(&self, allow: bool, paid_stars: i64) {
        self.send_json(json!({
            "@type": "setNewChatPrivacySettings",
            "settings": {
                "@type": "newChatPrivacySettings",
                "allow_new_chats_from_unknown_users": allow,
                "incoming_paid_message_star_count": paid_stars
            },
            "@extra": "new_chat_set"
        }));
    }

    pub fn get_account_ttl(&self) {
        self.send_json(json!({
            "@type": "getAccountTtl",
            "@extra": "account_ttl"
        }));
    }

    pub fn set_account_ttl(&self, days: i64) {
        self.send_json(json!({
            "@type": "setAccountTtl",
            "ttl": { "@type": "accountTtl", "days": days },
            "@extra": "account_ttl_set"
        }));
    }

    pub fn get_active_sessions(&self) {
        self.send_json(json!({
            "@type": "getActiveSessions",
            "@extra": "sessions"
        }));
    }

    pub fn terminate_session(&self, session_id: i64) {
        self.send_json(json!({
            "@type": "terminateSession",
            "session_id": session_id,
            "@extra": "term_session"
        }));
    }

    pub fn terminate_all_other_sessions(&self) {
        self.send_json(json!({
            "@type": "terminateAllOtherSessions",
            "@extra": "term_others"
        }));
    }

    pub fn set_inactive_session_ttl(&self, days: i32) {
        self.send_json(json!({
            "@type": "setInactiveSessionTtl",
            "inactive_session_ttl_days": days,
            "@extra": "session_ttl_set"
        }));
    }

    pub fn toggle_session_can_accept_calls(&self, session_id: i64, can_accept_calls: bool) {
        self.send_json(json!({
            "@type": "toggleSessionCanAcceptCalls",
            "session_id": session_id,
            "can_accept_calls": can_accept_calls,
            "@extra": "session_calls_set"
        }));
    }

    pub fn toggle_session_can_accept_secret_chats(
        &self,
        session_id: i64,
        can_accept_secret_chats: bool,
    ) {
        self.send_json(json!({
            "@type": "toggleSessionCanAcceptSecretChats",
            "session_id": session_id,
            "can_accept_secret_chats": can_accept_secret_chats,
            "@extra": "session_secret_set"
        }));
    }

    pub fn toggle_chat_folder_tags(&self, are_tags_enabled: bool) {
        self.send_json(json!({
            "@type": "toggleChatFolderTags",
            "are_tags_enabled": are_tags_enabled,
            "@extra": "folder_tags_set"
        }));
    }

    pub fn reset_all_notification_settings(&self) {
        self.send_json(json!({
            "@type": "resetAllNotificationSettings",
            "@extra": "notif_reset_all"
        }));
    }

    pub fn get_autosave_settings(&self) {
        self.send_json(json!({
            "@type": "getAutosaveSettings",
            "@extra": "autosave"
        }));
    }

    pub fn set_autosave_settings(&self, scope: AutosaveScope, s: &ScopeAutosave) {
        self.send_json(json!({
            "@type": "setAutosaveSettings",
            "scope": { "@type": scope.td_type() },
            "settings": {
                "@type": "scopeAutosaveSettings",
                "autosave_photos": s.autosave_photos,
                "autosave_videos": s.autosave_videos,
                "max_video_file_size": s.max_video_file_size
            },
            "@extra": "autosave_set"
        }));
    }

    pub fn clear_autosave_settings_exceptions(&self) {
        self.send_json(json!({
            "@type": "clearAutosaveSettingsExceptions",
            "@extra": "autosave_clear"
        }));
    }

    pub fn get_network_statistics(&self, only_current: bool) {
        self.send_json(json!({
            "@type": "getNetworkStatistics",
            "only_current": only_current,
            "@extra": "net_stats"
        }));
    }

    pub fn reset_network_statistics(&self) {
        self.send_json(json!({
            "@type": "resetNetworkStatistics",
            "@extra": "net_stats_reset"
        }));
    }

    pub fn get_archive_settings(&self) {
        self.send_json(json!({
            "@type": "getArchiveChatListSettings",
            "@extra": "archive"
        }));
    }

    pub fn set_archive_settings(&self, a: &ArchiveSettings) {
        self.send_json(json!({
            "@type": "setArchiveChatListSettings",
            "settings": {
                "@type": "archiveChatListSettings",
                "archive_and_mute_new_chats_from_unknown_users": a.archive_and_mute_new_chats_from_unknown_users,
                "keep_unmuted_chats_archived": a.keep_unmuted_chats_archived,
                "keep_chats_from_folders_archived": a.keep_chats_from_folders_archived
            },
            "@extra": "archive_set"
        }));
    }

    pub fn get_default_auto_delete(&self) {
        self.send_json(json!({
            "@type": "getDefaultMessageAutoDeleteTime",
            "@extra": "auto_delete"
        }));
    }

    pub fn set_default_auto_delete(&self, secs: i64) {
        self.send_json(json!({
            "@type": "setDefaultMessageAutoDeleteTime",
            "message_auto_delete_time": {
                "@type": "messageAutoDeleteTime",
                "time": secs
            },
            "@extra": "auto_delete_set"
        }));
    }

    pub fn set_default_reaction(&self, emoji: &str) {
        self.send_json(json!({
            "@type": "setDefaultReactionType",
            "reaction_type": {
                "@type": "reactionTypeEmoji",
                "emoji": emoji
            },
            "@extra": "default_reaction_set"
        }));
    }

    pub fn get_auto_download_presets(&self) {
        self.send_json(json!({
            "@type": "getAutoDownloadSettingsPresets",
            "@extra": "autodl"
        }));
    }

    pub fn set_auto_download(&self, preset: NetPreset, s: &AutoDownload) {
        self.send_json(json!({
            "@type": "setAutoDownloadSettings",
            "settings": {
                "@type": "autoDownloadSettings",
                "is_auto_download_enabled": s.is_auto_download_enabled,
                "max_photo_file_size": s.max_photo_file_size,
                "max_video_file_size": s.max_video_file_size,
                "max_other_file_size": s.max_other_file_size,
                "video_upload_bitrate": s.video_upload_bitrate,
                "preload_large_videos": s.preload_large_videos,
                "preload_next_audio": s.preload_next_audio,
                "preload_stories": s.preload_stories,
                "use_less_data_for_calls": s.use_less_data_for_calls
            },
            "type": { "@type": preset.td_type() },
            "@extra": format!("autodl_set:{}", preset.key())
        }));
    }

    pub fn get_option_bool(&self, name: &str) {
        self.send_json(json!({
            "@type": "getOption",
            "name": name,
            "@extra": format!("opt:{name}")
        }));
    }

    pub fn set_option_bool(&self, name: &str, value: bool) {
        self.send_json(json!({
            "@type": "setOption",
            "name": name,
            "value": { "@type": "optionValueBoolean", "value": value },
            "@extra": format!("opt_set:{name}")
        }));
    }

    pub fn get_saved_notification_sounds(&self) {
        self.send_json(json!({
            "@type": "getSavedNotificationSounds",
            "@extra": "sounds"
        }));
    }

    pub fn set_profile_photo(&self, path: &std::path::Path) {
        self.send_json(json!({
            "@type": "setProfilePhoto",
            "photo": {
                "@type": "inputChatPhotoStatic",
                "photo": {
                    "@type": "inputFileLocal",
                    "path": path.to_string_lossy()
                }
            },
            "is_public": true,
            "@extra": "setProfilePhoto"
        }));
    }

    pub fn set_accent_color(&self, accent_color_id: i32) {
        self.send_json(json!({
            "@type": "setAccentColor",
            "accent_color_id": accent_color_id,
            "background_custom_emoji_id": 0,
            "@extra": "accent_set"
        }));
    }

    pub fn log_out(&self) {
        self.send_json(json!({
            "@type": "logOut",
            "@extra": "logout"
        }));
    }

    pub fn delete_account(&self, password: &str) {
        self.send_json(json!({
            "@type": "deleteAccount",
            "reason": "RunaGram settings",
            "password": password,
            "@extra": "delete_account"
        }));
    }

    pub fn get_animated_emoji(&self, emoji: &str) {
        self.send_json(json!({
            "@type": "getAnimatedEmoji",
            "emoji": emoji,
            "@extra": format!("anim_emoji:{emoji}")
        }));
    }

    pub fn forward_messages(&self, chat_id: i64, from_chat_id: i64, message_ids: Vec<i64>) {
        self.send_json(json!({
            "@type": "forwardMessages",
            "chat_id": chat_id,
            "from_chat_id": from_chat_id,
            "message_ids": message_ids,
            "send_copy": false,
            "remove_caption": false
        }));
    }

    pub fn open_web_app(&self, chat_id: i64, bot_user_id: i64, url: &str) {
        self.send_json(json!({
            "@type": "openWebApp",
            "@extra": "webapp",
            "chat_id": chat_id,
            "bot_user_id": bot_user_id,
            "url": url,
            "parameters": {
                "@type": "webAppOpenParameters",
                "theme": {
                    "@type": "themeParameters",
                    "background_color": 0x13151B_i32,
                    "secondary_background_color": 0x1C1E24_i32,
                    "header_background_color": 0x1C1E24_i32,
                    "bottom_bar_background_color": 0x1C1E24_i32,
                    "section_background_color": 0x1C1E24_i32,
                    "section_separator_color": 0x2A2D36_i32,
                    "text_color": 0xFFFFFF_i32,
                    "accent_text_color": 0x2AABEE_i32,
                    "section_header_text_color": 0x2AABEE_i32,
                    "subtitle_text_color": 0x9BA1B0_i32,
                    "destructive_text_color": 0xF07A72_i32,
                    "hint_color": 0x9BA1B0_i32,
                    "link_color": 0x2AABEE_i32,
                    "button_color": 0x2AABEE_i32,
                    "button_text_color": 0xFFFFFF_i32
                },
                "application_name": "RunaGram",
                "mode": { "@type": "webAppOpenModeFullSize" }
            }
        }));
    }

    pub fn close_web_app(&self, launch_id: i64) {
        if launch_id == 0 {
            return;
        }
        self.send_json(json!({
            "@type": "closeWebApp",
            "web_app_launch_id": launch_id
        }));
    }

    pub fn get_saved_animations(&self) {
        self.send_json(json!({
            "@type": "getSavedAnimations",
            "@extra": "saved_gifs"
        }));
    }

    pub fn get_installed_sticker_sets(&self) {
        self.send_json(json!({
            "@type": "getInstalledStickerSets",
            "@extra": "sticker_sets",
            "sticker_type": { "@type": "stickerTypeRegular" }
        }));
    }

    pub fn get_installed_custom_emoji_sets(&self) {
        self.send_json(json!({
            "@type": "getInstalledStickerSets",
            "@extra": "custom_emoji_sets",
            "sticker_type": { "@type": "stickerTypeCustomEmoji" }
        }));
    }

    pub fn get_emoji_categories(&self) {
        self.send_json(json!({
            "@type": "getEmojiCategories",
            "@extra": "emoji_categories",
            "type": { "@type": "emojiCategoryTypeDefault" }
        }));
    }

    pub fn get_sticker_set(&self, set_id: i64) {
        self.send_json(json!({
            "@type": "getStickerSet",
            "@extra": "sticker_set",
            "set_id": set_id.to_string()
        }));
    }

    pub fn change_sticker_set(&self, set_id: i64, is_installed: bool, is_archived: bool) {
        self.send_json(json!({
            "@type": "changeStickerSet",
            "set_id": set_id.to_string(),
            "is_installed": is_installed,
            "is_archived": is_archived
        }));
    }

    pub fn get_custom_emoji_set(&self, set_id: i64) {
        self.send_json(json!({
            "@type": "getStickerSet",
            "@extra": "custom_emoji_set",
            "set_id": set_id.to_string()
        }));
    }

    pub fn send_animation_remote(&self, chat_id: i64, remote_id: &str) {
        self.send_json(json!({
            "@type": "sendMessage",
            "chat_id": chat_id,
            "input_message_content": {
                "@type": "inputMessageAnimation",
                "animation": {
                    "@type": "inputAnimation",
                    "animation": { "@type": "inputFileRemote", "id": remote_id },
                    "added_sticker_file_ids": [],
                    "duration": 0,
                    "width": 0,
                    "height": 0
                },
                "caption": { "@type": "formattedText", "text": "" },
                "show_caption_above_media": false,
                "has_spoiler": false
            }
        }));
    }

    pub fn send_sticker_remote(&self, chat_id: i64, remote_id: &str, emoji: &str) {
        self.send_json(json!({
            "@type": "sendMessage",
            "chat_id": chat_id,
            "input_message_content": {
                "@type": "inputMessageSticker",
                "sticker": {
                    "@type": "inputSticker",
                    "sticker": { "@type": "inputFileRemote", "id": remote_id },
                    "width": 512,
                    "height": 512
                },
                "emoji": emoji
            }
        }));
    }

    pub fn get_custom_emoji_stickers(&self, ids: Vec<i64>) {
        if ids.is_empty() {
            return;
        }
        let str_ids: Vec<String> = ids.into_iter().take(200).map(|id| id.to_string()).collect();
        self.send_json(json!({
            "@type": "getCustomEmojiStickers",
            "custom_emoji_ids": str_ids,
            "@extra": "custom_emoji_stickers"
        }));
    }

    pub fn get_installed_backgrounds(&self, for_dark_theme: bool) {
        self.send_json(json!({
            "@type": "getInstalledBackgrounds",
            "for_dark_theme": for_dark_theme,
            "@extra": "installed_backgrounds"
        }));
    }

    pub fn load_ton_wallet_state(&self) {
        self.send_json(json!({
            "@type": "loadTonWalletState",
            "@extra": "load_ton_wallet"
        }));
    }

    pub fn get_ton_wallet_transactions(&self, limit: i32) {
        self.send_json(json!({
            "@type": "getTonWalletTransactions",
            "offset": "",
            "limit": limit,
            "@extra": "ton_wallet_txs"
        }));
    }

    pub fn get_ton_transactions(&self, limit: i32) {
        self.send_json(json!({
            "@type": "getTonTransactions",
            "offset": "",
            "limit": limit,
            "@extra": "ton_txs"
        }));
    }

    pub fn get_ton_wallet_staking_info(&self) {
        self.send_json(json!({
            "@type": "getTonWalletStakingInfo",
            "@extra": "ton_staking"
        }));
    }

    pub fn get_ton_wallet_nfts(&self, limit: i32) {
        self.send_json(json!({
            "@type": "getTonWalletNfts",
            "offset": "",
            "limit": limit.clamp(1, 20),
            "@extra": "ton_nfts"
        }));
    }

    pub fn get_ton_wallet_secret_phrase(&self, password: &str) {
        self.send_json(json!({
            "@type": "getTonWalletSecretPhrase",
            "@extra": "ton_secret_phrase",
            "password": password
        }));
    }

    pub fn get_user_ton_wallet_addresses(&self, user_ids: Vec<i64>) {
        self.send_json(json!({
            "@type": "getUserTonWalletAddresses",
            "@extra": "ton_user_addrs",
            "user_ids": user_ids
        }));
    }

    pub fn send_ton_wallet_transfer(
        &self,
        user_id: i64,
        address: &str,
        amount_nanograms: i64,
        comment: &str,
        is_comment_encrypted: bool,
        sending_id: i32,
        regular_transfer_data_b64: &str,
        gasless_transfer_data_b64: &str,
    ) {
        self.send_json(json!({
            "@type": "sendTonWalletTransfer",
            "@extra": "ton_send_transfer",
            "user_id": user_id,
            "address": address,
            "amount": amount_nanograms,
            "comment": comment,
            "is_comment_encrypted": is_comment_encrypted,
            "sending_id": sending_id,
            "regular_transfer_data": regular_transfer_data_b64,
            "gasless_transfer_data": gasless_transfer_data_b64
        }));
    }

    pub fn get_chat_event_log(&self, chat_id: i64, limit: i32) {
        self.send_json(json!({
            "@type": "getChatEventLog",
            "chat_id": chat_id,
            "query": "",
            "from_event_id": "0",
            "limit": limit,
            "user_ids": [],
            "@extra": format!("event_log:{chat_id}")
        }));
    }

    pub fn get_chat_statistics(&self, chat_id: i64, is_dark: bool) {
        self.send_json(json!({
            "@type": "getChatStatistics",
            "chat_id": chat_id,
            "is_dark": is_dark,
            "@extra": format!("chat_stats:{chat_id}")
        }));
    }

    pub fn get_message_thread(&self, chat_id: i64, message_id: i64) {
        self.send_json(json!({
            "@type": "getMessageThread",
            "chat_id": chat_id,
            "message_id": message_id,
            "@extra": format!("thread:{chat_id}:{message_id}")
        }));
    }

    pub fn get_message_thread_history(&self, chat_id: i64, message_id: i64, limit: i32) {
        self.send_json(json!({
            "@type": "getMessageThreadHistory",
            "chat_id": chat_id,
            "message_id": message_id,
            "from_message_id": 0,
            "offset": 0,
            "limit": limit,
            "@extra": format!("thread_hist:{chat_id}:{message_id}")
        }));
    }

    pub fn delete_chat(&self, chat_id: i64) {
        self.send_json(json!({
            "@type": "deleteChat",
            "chat_id": chat_id
        }));
    }

    pub fn create_private_chat(&self, user_id: i64) {
        self.send_json(json!({
            "@type": "createPrivateChat",
            "user_id": user_id,
            "force": false
        }));
    }

    /// Opens a private chat with `user_id` and resolves it as a profile (`@extra=openprofile`).
    pub fn open_private_chat_profile(&self, user_id: i64) {
        self.send_json(json!({
            "@type": "createPrivateChat",
            "@extra": "openprofile",
            "user_id": user_id,
            "force": false
        }));
    }

    pub fn create_new_supergroup_chat(&self, title: &str, is_channel: bool) {
        self.send_json(json!({
            "@type": "createNewSupergroupChat",
            "title": title,
            "is_forum": false,
            "is_channel": is_channel,
            "description": "",
            "message_auto_delete_time": 0,
            "for_import": false
        }));
    }

    pub fn send_thread_message(&self, chat_id: i64, thread_id: i64, text: &str) {
        let (plain, entities) = crate::markdown::parse_markdown(text);
        self.send_json(json!({
            "@type": "sendMessage",
            "chat_id": chat_id,
            "topic_id": {
                "@type": "messageTopicThread",
                "message_thread_id": thread_id
            },
            "input_message_content": {
                "@type": "inputMessageText",
                "text": {
                    "@type": "formattedText",
                    "text": plain,
                    "entities": crate::markdown::entities_to_td_json(&entities)
                }
            }
        }));
    }

    pub fn get_proxies(&self) {
        self.send_json(json!({
            "@type": "getProxies",
            "@extra": "proxies"
        }));
    }

    pub fn disable_proxy(&self) {
        self.send_json(json!({
            "@type": "disableProxy",
            "@extra": "proxy:disable"
        }));
    }

    pub fn enable_proxy(&self, proxy_id: i32) {
        self.send_json(json!({
            "@type": "enableProxy",
            "@extra": "proxy:enable",
            "proxy_id": proxy_id
        }));
    }

    /// Nudges TDLib to re-evaluate the network (desktop is always "online"); TDLib keeps
    /// retrying connections on its own, this just forces an immediate fresh attempt.
    pub fn reconnect_network(&self) {
        self.send_json(json!({
            "@type": "setNetworkType",
            "type": { "@type": "networkTypeWiFi" }
        }));
    }

    pub fn load_chats(&self, limit: i32) {        self.send_json(json!({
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

    pub fn get_forum_topics(
        &self,
        chat_id: i64,
        query: &str,
        offset_date: i32,
        offset_message_id: i64,
        offset_topic_id: i32,
        limit: i32,
        more: bool,
    ) {
        let extra = if more {
            format!("topics_more:{chat_id}")
        } else {
            format!("topics:{chat_id}")
        };
        self.send_json(json!({
            "@type": "getForumTopics",
            "@extra": extra,
            "chat_id": chat_id,
            "query": query,
            "icon_custom_emoji_id": 0,
            "exclude_open": false,
            "exclude_closed": false,
            "offset_date": offset_date,
            "offset_message_id": offset_message_id,
            "offset_forum_topic_id": offset_topic_id,
            "limit": limit
        }));
    }

    pub fn get_forum_topic_history(
        &self,
        chat_id: i64,
        topic_id: i32,
        from_message_id: i64,
        limit: i32,
    ) {
        self.send_json(json!({
            "@type": "getForumTopicHistory",
            "@extra": format!("topic_hist:{chat_id}:{topic_id}"),
            "chat_id": chat_id,
            "forum_topic_id": topic_id,
            "from_message_id": from_message_id,
            "offset": 0,
            "limit": limit
        }));
    }

    pub fn create_forum_topic(&self, chat_id: i64, name: &str) {
        self.send_json(json!({
            "@type": "createForumTopic",
            "@extra": format!("new_topic:{chat_id}"),
            "chat_id": chat_id,
            "name": name,
            "is_name_implicit": false,
            "icon": {
                "@type": "forumTopicIcon",
                "color": 0,
                "custom_emoji_id": 0
            }
        }));
    }

    pub fn send_topic_text_message(
        &self,
        chat_id: i64,
        topic_id: i32,
        text: &str,
        reply_to_message_id: Option<i64>,
        disable_notification: bool,
    ) {
        let (plain, entities) = crate::markdown::parse_markdown(text);
        let mut req = json!({
            "@type": "sendMessage",
            "chat_id": chat_id,
            "topic_id": {
                "@type": "messageTopicForum",
                "forum_topic_id": topic_id
            },
            "input_message_content": {
                "@type": "inputMessageText",
                "text": {
                    "@type": "formattedText",
                    "text": plain,
                    "entities": crate::markdown::entities_to_td_json(&entities)
                }
            }
        });
        if disable_notification {
            req["options"] = json!({
                "@type": "messageSendOptions",
                "disable_notification": true
            });
        }
        if let Some(reply_id) = reply_to_message_id {
            req["reply_to"] = json!({
                "@type": "inputMessageReplyToMessage",
                "message_id": reply_id
            });
        }
        self.send_json(req);
    }

    pub fn get_chat_history(&self, chat_id: i64, from_message_id: i64, limit: i32) {
        self.get_chat_history_around(chat_id, from_message_id, 0, limit);
    }

    pub fn get_chat_history_around(
        &self,
        chat_id: i64,
        from_message_id: i64,
        offset: i32,
        limit: i32,
    ) {
        self.send_json(json!({
            "@type": "getChatHistory",
            "@extra": format!("hist:{chat_id}"),
            "chat_id": chat_id,
            "from_message_id": from_message_id,
            "offset": offset,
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

    pub fn get_user_profile_audios(&self, user_id: i64, offset: i32, limit: i32) {
        self.send_json(json!({
            "@type": "getUserProfileAudios",
            "@extra": format!("paudios:{user_id}"),
            "user_id": user_id,
            "offset": offset,
            "limit": limit
        }));
    }

    pub fn get_user_profile_photos(&self, user_id: i64, offset: i32, limit: i32) {
        self.send_json(json!({
            "@type": "getUserProfilePhotos",
            "@extra": format!("user_photos:{user_id}"),
            "user_id": user_id,
            "offset": offset,
            "limit": limit
        }));
    }

    pub fn open_message_content(&self, chat_id: i64, message_id: i64) {
        self.send_json(json!({
            "@type": "openMessageContent",
            "chat_id": chat_id,
            "message_id": message_id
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

    pub fn cancel_download_file(&self, file_id: i32) {
        self.send_json(json!({
            "@type": "cancelDownloadFile",
            "file_id": file_id,
            "only_if_pending": false
        }));
    }

    pub fn cancel_upload_file(&self, file_id: i32) {
        self.send_json(json!({
            "@type": "cancelPreliminaryUploadFile",
            "file_id": file_id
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
        self.send_text_message_with_options(chat_id, text, reply_to_message_id, false);
    }

    pub fn send_text_message_with_options(
        &self,
        chat_id: i64,
        text: &str,
        reply_to_message_id: Option<i64>,
        disable_notification: bool,
    ) {
        let (plain, entities) = crate::markdown::parse_markdown(text);
        let mut req = json!({
            "@type": "sendMessage",
            "chat_id": chat_id,
            "input_message_content": {
                "@type": "inputMessageText",
                "text": {
                    "@type": "formattedText",
                    "text": plain,
                    "entities": crate::markdown::entities_to_td_json(&entities)
                }
            }
        });
        if disable_notification {
            req["options"] = json!({
                "@type": "messageSendOptions",
                "disable_notification": true
            });
        }
        if let Some(reply_id) = reply_to_message_id {
            req["reply_to"] = json!({
                "@type": "inputMessageReplyToMessage",
                "message_id": reply_id
            });
        }
        self.send_json(req);
    }

    pub fn edit_message_text(&self, chat_id: i64, message_id: i64, text: &str) {
        let (plain, entities) = crate::markdown::parse_markdown(text);
        self.send_json(json!({
            "@type": "editMessageText",
            "chat_id": chat_id,
            "message_id": message_id,
            "input_message_content": {
                "@type": "inputMessageText",
                "text": {
                    "@type": "formattedText",
                    "text": plain,
                    "entities": crate::markdown::entities_to_td_json(&entities)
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

    pub fn search_public_chat_open_profile(&self, username: &str) {
        let clean = username.trim_start_matches('@');
        if clean.is_empty() {
            return;
        }
        self.send_json(json!({
            "@type": "searchPublicChat",
            "@extra": "openprofile",
            "username": clean
        }));
    }

    pub fn get_chat(&self, chat_id: i64) {
        self.send_json(json!({
            "@type": "getChat",
            "@extra": format!("chatinfo:{chat_id}"),
            "chat_id": chat_id
        }));
    }

    pub fn get_supergroup(&self, supergroup_id: i64) {
        self.send_json(json!({
            "@type": "getSupergroup",
            "@extra": format!("sg:{supergroup_id}"),
            "supergroup_id": supergroup_id
        }));
    }

    pub fn get_supergroup_members(&self, chat_id: i64, supergroup_id: i64, limit: i32) {
        self.send_json(json!({
            "@type": "getSupergroupMembers",
            "@extra": format!("members:{chat_id}"),
            "supergroup_id": supergroup_id,
            "filter": { "@type": "supergroupMembersFilterRecent" },
            "offset": 0,
            "limit": limit.clamp(1, 200)
        }));
    }

    pub fn get_user_by_id(&self, user_id: i64) {
        self.send_json(json!({
            "@type": "getUser",
            "@extra": format!("mu:{user_id}"),
            "user_id": user_id
        }));
    }

    pub fn set_chat_notification_settings(&self, chat_id: i64, n: &ChatNotif) {
        self.send_json(json!({
            "@type": "setChatNotificationSettings",
            "@extra": format!("notifc:{chat_id}"),
            "chat_id": chat_id,
            "notification_settings": n.to_json()
        }));
    }

    pub fn set_chat_permissions(&self, chat_id: i64, p: &ChatPermissions) {
        self.send_json(json!({
            "@type": "setChatPermissions",
            "@extra": format!("permc:{chat_id}"),
            "chat_id": chat_id,
            "permissions": p.to_json()
        }));
    }

    pub fn set_chat_title(&self, chat_id: i64, title: &str) {
        self.send_json(json!({
            "@type": "setChatTitle",
            "@extra": format!("gset_title:{chat_id}"),
            "chat_id": chat_id,
            "title": title
        }));
    }

    pub fn set_chat_description(&self, chat_id: i64, desc: &str) {
        self.send_json(json!({
            "@type": "setChatDescription",
            "@extra": format!("gset_desc:{chat_id}"),
            "chat_id": chat_id,
            "description": desc
        }));
    }

    pub fn join_chat(&self, chat_id: i64) {
        self.send_json(json!({
            "@type": "joinChat",
            "@extra": format!("join:{chat_id}"),
            "chat_id": chat_id
        }));
    }

    pub fn leave_chat(&self, chat_id: i64) {
        self.send_json(json!({
            "@type": "leaveChat",
            "@extra": format!("leave:{chat_id}"),
            "chat_id": chat_id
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

    /// Loads one media tab of Saved Messages via `searchChatMessages` with a media filter.
    pub fn search_saved_tab(&self, chat_id: i64, tab_key: &str) {
        let filter_type = match tab_key {
            "media" => "searchMessagesFilterPhotoAndVideo",
            "files" => "searchMessagesFilterDocument",
            "links" => "searchMessagesFilterUrl",
            "music" => "searchMessagesFilterAudio",
            "voice" => "searchMessagesFilterVoiceNote",
            "gif" => "searchMessagesFilterAnimation",
            _ => return,
        };
        self.send_json(json!({
            "@type": "searchChatMessages",
            "@extra": format!("saved_tab:{tab_key}"),
            "chat_id": chat_id,
            "topic_id": null,
            "query": "",
            "sender_id": null,
            "from_message_id": 0,
            "offset": 0,
            "limit": 50,
            "filter": { "@type": filter_type }
        }));
    }

    pub fn toggle_bot_is_added_to_attachment_menu(
        &self,
        bot_user_id: i64,
        chat_id: i64,
        is_added: bool,
        allow_write_access: bool,
    ) {
        self.send_json(json!({
            "@type": "toggleBotIsAddedToAttachmentMenu",
            "@extra": format!("attach_add:{bot_user_id}:{chat_id}"),
            "bot_user_id": bot_user_id,
            "is_added": is_added,
            "allow_write_access": allow_write_access
        }));
    }

    pub fn search_profile_tab(&self, chat_id: i64, tab: ProfileTab) {
        let filter_type = match tab {
            ProfileTab::Media => "searchMessagesFilterPhotoAndVideo",
            ProfileTab::Files => "searchMessagesFilterDocument",
            ProfileTab::Voice => "searchMessagesFilterVoiceNote",
            ProfileTab::Links => "searchMessagesFilterUrl",
            ProfileTab::Music => "searchMessagesFilterAudio",
            ProfileTab::Polls => "searchMessagesFilterPoll",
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

    #[allow(clippy::too_many_arguments)]
    pub fn send_photo_with_options(
        &self,
        chat_id: i64,
        topic_id: Option<i32>,
        path: &str,
        caption: &str,
        has_spoiler: bool,
        show_caption_above_media: bool,
        self_destruct_mode: u8,
    ) {
        let mut content = json!({
            "@type": "inputMessagePhoto",
            "photo": {
                "@type": "inputPhoto",
                "photo": { "@type": "inputFileLocal", "path": path },
                "added_sticker_file_ids": [],
                "width": 0,
                "height": 0
            },
            "caption": { "@type": "formattedText", "text": caption },
            "show_caption_above_media": show_caption_above_media,
            "has_spoiler": has_spoiler
        });
        match self_destruct_mode {
            1 => {
                content["self_destruct_type"] =
                    json!({ "@type": "messageSelfDestructTypeImmediately" });
            }
            2 => {
                content["self_destruct_type"] =
                    json!({ "@type": "messageSelfDestructTypeTimer", "self_destruct_time": 5 });
            }
            3 => {
                content["self_destruct_type"] =
                    json!({ "@type": "messageSelfDestructTypeTimer", "self_destruct_time": 10 });
            }
            4 => {
                content["self_destruct_type"] =
                    json!({ "@type": "messageSelfDestructTypeTimer", "self_destruct_time": 30 });
            }
            _ => {}
        }
        let mut req = json!({
            "@type": "sendMessage",
            "chat_id": chat_id,
            "input_message_content": content
        });
        if let Some(tid) = topic_id {
            req["topic_id"] = json!({
                "@type": "messageTopicForum",
                "forum_topic_id": tid
            });
        }
        self.send_json(req);
    }

    pub fn send_file_message(
        &self,
        chat_id: i64,
        topic_id: Option<i32>,
        path: &str,
        caption: &str,
    ) {
        let lower = path.to_lowercase();
        let is_image = lower.ends_with(".png")
            || lower.ends_with(".jpg")
            || lower.ends_with(".jpeg")
            || lower.ends_with(".webp");
        let is_video = lower.ends_with(".mp4")
            || lower.ends_with(".mov")
            || lower.ends_with(".mkv")
            || lower.ends_with(".webm");
        let content = if is_image {
            json!({
                "@type": "inputMessagePhoto",
                "photo": {
                    "@type": "inputPhoto",
                    "photo": { "@type": "inputFileLocal", "path": path },
                    "added_sticker_file_ids": [],
                    "width": 0,
                    "height": 0
                },
                "caption": { "@type": "formattedText", "text": caption },
                "show_caption_above_media": false,
                "has_spoiler": false
            })
        } else if is_video {
            json!({
                "@type": "inputMessageVideo",
                "video": {
                    "@type": "inputVideo",
                    "video": { "@type": "inputFileLocal", "path": path },
                    "start_timestamp": 0,
                    "added_sticker_file_ids": [],
                    "duration": 0,
                    "width": 0,
                    "height": 0,
                    "supports_streaming": true
                },
                "caption": { "@type": "formattedText", "text": caption },
                "show_caption_above_media": false,
                "has_spoiler": false
            })
        } else {
            json!({
                "@type": "inputMessageDocument",
                "document": {
                    "@type": "inputDocument",
                    "document": { "@type": "inputFileLocal", "path": path },
                    "disable_content_type_detection": false
                },
                "caption": { "@type": "formattedText", "text": caption }
            })
        };
        let mut req = json!({
            "@type": "sendMessage",
            "chat_id": chat_id,
            "input_message_content": content
        });
        if let Some(topic_id) = topic_id {
            req["topic_id"] = json!({
                "@type": "messageTopicForum",
                "forum_topic_id": topic_id
            });
        }
        self.send_json(req);
    }

    /// Sends a recorded voice note via `inputMessageVoiceNote` (TL `td_api.tl:7292`,
    /// `inputVoiceNote` at `:7018`). `waveform_b64` is the base64-encoded 5-bit waveform.
    pub fn send_voice_note(
        &self,
        chat_id: i64,
        path: &str,
        duration: i32,
        waveform_b64: &str,
        reply_to_message_id: Option<i64>,
        disable_notification: bool,
        topic_id: Option<i32>,
    ) {
        let mut req = json!({
            "@type": "sendMessage",
            "chat_id": chat_id,
            "input_message_content": {
                "@type": "inputMessageVoiceNote",
                "voice_note": {
                    "@type": "inputVoiceNote",
                    "voice_note": { "@type": "inputFileLocal", "path": path },
                    "duration": duration,
                    "waveform": waveform_b64
                },
                "caption": null,
                "self_destruct_type": null
            }
        });
        if disable_notification {
            req["options"] = json!({
                "@type": "messageSendOptions",
                "disable_notification": true
            });
        }
        if let Some(reply_id) = reply_to_message_id {
            req["reply_to"] = json!({
                "@type": "inputMessageReplyToMessage",
                "message_id": reply_id
            });
        }
        if let Some(topic_id) = topic_id {
            req["topic_id"] = json!({
                "@type": "messageTopicForum",
                "forum_topic_id": topic_id
            });
        }
        self.send_json(req);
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
            "@extra": "proxy:add",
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

    pub fn set_chat_draft_message(&self, chat_id: i64, topic_id: Option<i32>, text: &str) {
        let trimmed = text.trim();
        let mut req = json!({
            "@type": "setChatDraftMessage",
            "chat_id": chat_id,
        });
        if let Some(tid) = topic_id {
            req["topic_id"] = json!({
                "@type": "messageTopicForum",
                "forum_topic_id": tid
            });
        }
        if !trimmed.is_empty() {
            let (plain, entities) = crate::markdown::parse_markdown(trimmed);
            req["draft_message"] = json!({
                "@type": "draftMessage",
                "date": 0,
                "content": {
                    "@type": "draftMessageContentText",
                    "text": {
                        "@type": "formattedText",
                        "text": plain,
                        "entities": crate::markdown::entities_to_td_json(&entities)
                    }
                }
            });
        }
        self.send_json(req);
    }

    pub fn toggle_chat_is_marked_as_unread(&self, chat_id: i64, is_marked_as_unread: bool) {
        self.send_json(json!({
            "@type": "toggleChatIsMarkedAsUnread",
            "chat_id": chat_id,
            "is_marked_as_unread": is_marked_as_unread
        }));
    }

    pub fn toggle_chat_is_pinned(&self, chat_id: i64, is_pinned: bool, archived: bool) {
        let chat_list = if archived {
            json!({ "@type": "chatListArchive" })
        } else {
            json!({ "@type": "chatListMain" })
        };
        self.send_json(json!({
            "@type": "toggleChatIsPinned",
            "chat_list": chat_list,
            "chat_id": chat_id,
            "is_pinned": is_pinned
        }));
    }

    pub fn add_chat_to_list(&self, chat_id: i64, archived: bool) {
        let chat_list = if archived {
            json!({ "@type": "chatListArchive" })
        } else {
            json!({ "@type": "chatListMain" })
        };
        self.send_json(json!({
            "@type": "addChatToList",
            "chat_id": chat_id,
            "chat_list": chat_list
        }));
    }

    pub fn load_archive_chats(&self, limit: i32) {
        self.send_json(json!({
            "@type": "loadChats",
            "@extra": "load_chats_archive",
            "chat_list": { "@type": "chatListArchive" },
            "limit": limit
        }));
    }

    pub fn delete_chat_history(&self, chat_id: i64, remove_from_chat_list: bool, revoke: bool) {
        self.send_json(json!({
            "@type": "deleteChatHistory",
            "chat_id": chat_id,
            "remove_from_chat_list": remove_from_chat_list,
            "revoke": revoke
        }));
    }

    pub fn get_contacts(&self) {
        self.send_json(json!({
            "@type": "getContacts",
            "@extra": "contacts"
        }));
    }

    pub fn add_contact(&self, user_id: i64, phone_number: &str, first_name: &str, last_name: &str) {
        self.send_json(json!({
            "@type": "addContact",
            "@extra": "add_contact",
            "user_id": user_id,
            "contact": {
                "@type": "importedContact",
                "phone_number": phone_number.trim(),
                "first_name": first_name.trim(),
                "last_name": last_name.trim()
            },
            "share_phone_number": false
        }));
    }

    pub fn get_message_link(&self, chat_id: i64, message_id: i64) {
        self.send_json(json!({
            "@type": "getMessageLink",
            "@extra": format!("msglink:{chat_id}:{message_id}"),
            "chat_id": chat_id,
            "message_id": message_id,
            "media_timestamp": 0,
            "checklist_task_id": 0,
            "poll_option_id": "",
            "for_album": false,
            "in_message_thread": false
        }));
    }

    pub fn send_media_album(
        &self,
        chat_id: i64,
        paths: &[std::path::PathBuf],
        caption: &str,
        reply_to_message_id: Option<i64>,
        topic_id: Option<i32>,
    ) {
        if paths.is_empty() {
            return;
        }
        let (plain, entities) = crate::markdown::parse_markdown(caption);
        let td_entities = crate::markdown::entities_to_td_json(&entities);
        let mut contents = Vec::new();
        for (idx, path) in paths.iter().enumerate() {
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase())
                .unwrap_or_default();
            let path_str = path.to_string_lossy().to_string();
            let cap = if idx == 0 && !plain.is_empty() {
                json!({
                    "@type": "formattedText",
                    "text": plain,
                    "entities": td_entities
                })
            } else {
                json!({
                    "@type": "formattedText",
                    "text": "",
                    "entities": []
                })
            };
            let content = if matches!(ext.as_str(), "mp4" | "mov" | "mkv" | "webm" | "avi") {
                json!({
                    "@type": "inputMessageVideo",
                    "video": {
                        "@type": "inputVideo",
                        "video": { "@type": "inputFileLocal", "path": path_str },
                        "start_timestamp": 0,
                        "added_sticker_file_ids": [],
                        "duration": 0,
                        "width": 0,
                        "height": 0,
                        "supports_streaming": true
                    },
                    "caption": cap,
                    "show_caption_above_media": false,
                    "has_spoiler": false
                })
            } else {
                json!({
                    "@type": "inputMessagePhoto",
                    "photo": {
                        "@type": "inputPhoto",
                        "photo": { "@type": "inputFileLocal", "path": path_str },
                        "added_sticker_file_ids": [],
                        "width": 0,
                        "height": 0
                    },
                    "caption": cap,
                    "show_caption_above_media": false,
                    "has_spoiler": false
                })
            };
            contents.push(content);
        }
        let mut req = json!({
            "@type": "sendMessageAlbum",
            "chat_id": chat_id,
            "input_message_contents": contents
        });
        if let Some(reply_id) = reply_to_message_id {
            req["reply_to"] = json!({
                "@type": "inputMessageReplyToMessage",
                "message_id": reply_id
            });
        }
        if let Some(tid) = topic_id {
            req["topic_id"] = json!({
                "@type": "messageTopicForum",
                "forum_topic_id": tid
            });
        }
        self.send_json(req);
    }

    pub fn get_chat_scheduled_messages(&self, chat_id: i64) {
        self.send_json(json!({
            "@type": "getChatScheduledMessages",
            "@extra": format!("scheduled:{chat_id}"),
            "chat_id": chat_id
        }));
    }

    pub fn send_text_message_scheduled(
        &self,
        chat_id: i64,
        text: &str,
        send_date_unix: i32,
        reply_to_message_id: Option<i64>,
        topic_id: Option<i32>,
    ) {
        let (plain, entities) = crate::markdown::parse_markdown(text);
        let mut req = json!({
            "@type": "sendMessage",
            "chat_id": chat_id,
            "options": {
                "@type": "messageSendOptions",
                "scheduling_state": {
                    "@type": "messageSchedulingStateSendAtDate",
                    "send_date": send_date_unix,
                    "repeat_period": 0
                }
            },
            "input_message_content": {
                "@type": "inputMessageText",
                "text": {
                    "@type": "formattedText",
                    "text": plain,
                    "entities": crate::markdown::entities_to_td_json(&entities)
                }
            }
        });
        if let Some(reply_id) = reply_to_message_id {
            req["reply_to"] = json!({
                "@type": "inputMessageReplyToMessage",
                "message_id": reply_id
            });
        }
        if let Some(tid) = topic_id {
            req["topic_id"] = json!({
                "@type": "messageTopicForum",
                "forum_topic_id": tid
            });
        }
        self.send_json(req);
    }

    pub fn set_reaction_notification_settings(&self, s: &ReactionNotifSettings) {
        self.send_json(json!({
            "@type": "setReactionNotificationSettings",
            "notification_settings": {
                "@type": "reactionNotificationSettings",
                "message_reaction_source": { "@type": s.message_reaction_source.to_td_type() },
                "story_reaction_source": { "@type": s.story_reaction_source.to_td_type() },
                "poll_vote_source": { "@type": s.poll_vote_source.to_td_type() },
                "sound_id": s.sound_id,
                "show_preview": s.show_preview
            }
        }));
    }

    pub fn get_localization_target_info(&self, only_local: bool) {
        self.send_json(json!({
            "@type": "getLocalizationTargetInfo",
            "@extra": "lang_packs",
            "only_local": only_local
        }));
    }

    pub fn synchronize_language_pack(&self, language_pack_id: &str) {
        self.send_json(json!({
            "@type": "synchronizeLanguagePack",
            "@extra": format!("sync_lang:{language_pack_id}"),
            "language_pack_id": language_pack_id
        }));
    }

    pub fn get_language_pack_strings(&self, language_pack_id: &str, keys: &[&str]) {
        self.send_json(json!({
            "@type": "getLanguagePackStrings",
            "@extra": "lang_strings",
            "language_pack_id": language_pack_id,
            "keys": keys
        }));
    }

    pub fn set_string_option(&self, name: &str, value: &str) {
        self.send_json(json!({
            "@type": "setOption",
            "name": name,
            "value": {
                "@type": "optionValueString",
                "value": value
            }
        }));
    }

    pub fn set_profile_accent_color(&self, profile_accent_color_id: i32) {
        self.send_json(json!({
            "@type": "setProfileAccentColor",
            "profile_accent_color_id": profile_accent_color_id,
            "profile_background_custom_emoji_id": 0
        }));
    }

    pub fn get_chat_star_transactions(&self, chat_id: i64, direction: u8, offset: &str, limit: i32) {
        let mut req = json!({
            "@type": "getStarTransactions",
            "@extra": format!("chstar_tx:{chat_id}:{direction}"),
            "owner_id": {
                "@type": "messageSenderChat",
                "chat_id": chat_id
            },
            "subscription_id": "",
            "offset": offset,
            "limit": limit
        });
        match direction {
            1 => req["direction"] = json!({ "@type": "transactionDirectionIncoming" }),
            2 => req["direction"] = json!({ "@type": "transactionDirectionOutgoing" }),
            _ => {}
        }
        self.send_json(req);
    }

    pub fn get_star_revenue_statistics(&self, chat_id: i64, is_dark: bool) {
        self.send_json(json!({
            "@type": "getStarRevenueStatistics",
            "@extra": format!("starrev:{chat_id}"),
            "owner_id": {
                "@type": "messageSenderChat",
                "chat_id": chat_id
            },
            "is_dark": is_dark
        }));
    }

    pub fn get_star_withdrawal_url(&self, chat_id: i64, star_count: i64, password: &str) {
        self.send_json(json!({
            "@type": "getStarWithdrawalUrl",
            "@extra": format!("star_withdraw:{chat_id}"),
            "owner_id": {
                "@type": "messageSenderChat",
                "chat_id": chat_id
            },
            "star_count": star_count,
            "password": password
        }));
    }

    pub fn get_chat_revenue_statistics(&self, chat_id: i64, is_dark: bool) {
        self.send_json(json!({
            "@type": "getChatRevenueStatistics",
            "@extra": format!("chatrev:{chat_id}"),
            "chat_id": chat_id,
            "is_dark": is_dark
        }));
    }

    pub fn get_chat_revenue_transactions(&self, chat_id: i64, offset: &str, limit: i32) {
        self.send_json(json!({
            "@type": "getChatRevenueTransactions",
            "@extra": format!("chatrev_tx:{chat_id}"),
            "chat_id": chat_id,
            "offset": offset,
            "limit": limit.clamp(1, 100)
        }));
    }

    pub fn get_connected_affiliate_programs(&self, chat_id: i64, offset: &str, limit: i32) {
        self.send_json(json!({
            "@type": "getConnectedAffiliatePrograms",
            "@extra": format!("affil:{chat_id}"),
            "affiliate": {
                "@type": "affiliateTypeChannel",
                "chat_id": chat_id
            },
            "offset": offset,
            "limit": limit
        }));
    }

    pub fn load_chat_welcome_messages(&self, chat_id: i64) {
        self.send_json(json!({
            "@type": "loadChatWelcomeMessages",
            "chat_id": chat_id
        }));
    }

    pub fn add_chat_welcome_message(&self, chat_id: i64, text: &str) {
        self.send_json(json!({
            "@type": "addChatWelcomeMessage",
            "chat_id": chat_id,
            "input_message_content": {
                "@type": "inputMessageText",
                "text": {
                    "@type": "formattedText",
                    "text": text,
                    "entities": []
                },
                "link_preview_options": null,
                "clear_draft": false
            }
        }));
    }

    pub fn get_supergroup_banned(&self, chat_id: i64, supergroup_id: i64, limit: i32) {
        self.send_json(json!({
            "@type": "getSupergroupMembers",
            "@extra": format!("banned:{chat_id}"),
            "supergroup_id": supergroup_id,
            "filter": { "@type": "supergroupMembersFilterBanned", "query": "" },
            "offset": 0,
            "limit": limit.clamp(1, 200)
        }));
    }

    pub fn toggle_supergroup_automatic_translation(&self, supergroup_id: i64, value: bool) {
        self.send_json(json!({
            "@type": "toggleSupergroupHasAutomaticTranslation",
            "@extra": format!("sg_toggle:{supergroup_id}"),
            "supergroup_id": supergroup_id,
            "has_automatic_translation": value
        }));
    }

    pub fn set_chat_direct_messages_group(
        &self,
        chat_id: i64,
        is_enabled: bool,
        paid_message_star_count: i64,
    ) {
        self.send_json(json!({
            "@type": "setChatDirectMessagesGroup",
            "@extra": format!("dm_toggle:{chat_id}"),
            "chat_id": chat_id,
            "is_enabled": is_enabled,
            "paid_message_star_count": paid_message_star_count
        }));
    }

    pub fn set_chat_accent_color(&self, chat_id: i64, accent_color_id: i32) {
        self.send_json(json!({
            "@type": "setChatAccentColor",
            "@extra": format!("chat_accent:{chat_id}"),
            "chat_id": chat_id,
            "accent_color_id": accent_color_id,
            "background_custom_emoji_id": 0
        }));
    }

    pub fn get_star_transactions(&self, owner_user_id: i64, direction: u8, limit: i32) {
        let mut req = json!({
            "@type": "getStarTransactions",
            "@extra": format!("stars_tx:{direction}"),
            "owner_id": {
                "@type": "messageSenderUser",
                "user_id": owner_user_id
            },
            "subscription_id": "",
            "offset": "",
            "limit": limit
        });
        match direction {
            1 => req["direction"] = json!({ "@type": "transactionDirectionIncoming" }),
            2 => req["direction"] = json!({ "@type": "transactionDirectionOutgoing" }),
            _ => {}
        }
        self.send_json(req);
    }

    pub fn get_star_subscriptions(&self) {
        self.send_json(json!({
            "@type": "getStarSubscriptions",
            "@extra": "stars_subs",
            "only_expiring": false,
            "offset": ""
        }));
    }

    pub fn remove_contacts(&self, user_ids: Vec<i64>) {
        self.send_json(json!({
            "@type": "removeContacts",
            "user_ids": user_ids
        }));
    }

    pub fn set_user_blocked(&self, user_id: i64, blocked: bool) {
        let mut req = json!({
            "@type": "setMessageSenderBlockList",
            "sender_id": {
                "@type": "messageSenderUser",
                "user_id": user_id
            }
        });
        if blocked {
            req["block_list"] = json!({ "@type": "blockListMain" });
        }
        self.send_json(req);
    }

    pub fn create_new_secret_chat(&self, user_id: i64) {
        self.send_json(json!({
            "@type": "createNewSecretChat",
            "@extra": format!("secret:{user_id}"),
            "user_id": user_id
        }));
    }

    pub fn set_chat_auto_delete_time(&self, chat_id: i64, seconds: i32) {
        self.send_json(json!({
            "@type": "setChatMessageAutoDeleteTime",
            "chat_id": chat_id,
            "message_auto_delete_time": seconds
        }));
    }

    pub fn toggle_chat_has_protected_content(&self, chat_id: i64, protected: bool) {
        self.send_json(json!({
            "@type": "toggleChatHasProtectedContent",
            "chat_id": chat_id,
            "has_protected_content": protected
        }));
    }

    pub fn translate_message_text(&self, chat_id: i64, message_id: i64, to_language_code: &str) {
        self.send_json(json!({
            "@type": "translateMessageText",
            "@extra": format!("tr:{chat_id}:{message_id}"),
            "chat_id": chat_id,
            "message_id": message_id,
            "to_language_code": to_language_code,
            "tone": ""
        }));
    }

    pub fn recognize_speech(&self, chat_id: i64, message_id: i64) {
        self.send_json(json!({
            "@type": "recognizeSpeech",
            "@extra": format!("asr:{chat_id}:{message_id}"),
            "chat_id": chat_id,
            "message_id": message_id
        }));
    }

    pub fn set_poll_answer(&self, chat_id: i64, message_id: i64, option_ids: Vec<i32>) {
        self.send_json(json!({
            "@type": "setPollAnswer",
            "chat_id": chat_id,
            "message_id": message_id,
            "option_ids": option_ids
        }));
    }

    pub fn stop_poll(&self, chat_id: i64, message_id: i64) {
        self.send_json(json!({
            "@type": "stopPoll",
            "chat_id": chat_id,
            "message_id": message_id
        }));
    }

    pub fn send_audio_message(
        &self,
        chat_id: i64,
        topic_id: Option<i32>,
        path: &str,
        title: &str,
        performer: &str,
        reply_to_message_id: Option<i64>,
        disable_notification: bool,
    ) {
        let mut req = json!({
            "@type": "sendMessage",
            "chat_id": chat_id,
            "input_message_content": {
                "@type": "inputMessageAudio",
                "audio": {
                    "@type": "inputAudio",
                    "audio": { "@type": "inputFileLocal", "path": path },
                    "album_cover_thumbnail": null,
                    "duration": 0,
                    "title": title,
                    "performer": performer
                },
                "caption": { "@type": "formattedText", "text": "", "entities": [] }
            }
        });
        if disable_notification {
            req["options"] = json!({
                "@type": "messageSendOptions",
                "disable_notification": true
            });
        }
        if let Some(reply_id) = reply_to_message_id {
            req["reply_to"] = json!({
                "@type": "inputMessageReplyToMessage",
                "message_id": reply_id
            });
        }
        if let Some(tid) = topic_id {
            req["topic_id"] = json!({
                "@type": "messageTopicForum",
                "forum_topic_id": tid
            });
        }
        self.send_json(req);
    }

    /// Sends a rich message ("article") built from a heading and plain-text paragraphs.
    pub fn send_rich_message(
        &self,
        chat_id: i64,
        topic_id: Option<i32>,
        title: &str,
        body: &str,
        reply_to_message_id: Option<i64>,
        disable_notification: bool,
    ) {
        let mut blocks: Vec<Value> = Vec::new();
        if !title.trim().is_empty() {
            blocks.push(json!({
                "@type": "inputPageBlockSectionHeading",
                "text": { "@type": "richTextPlain", "text": title.trim() },
                "size": 1
            }));
        }
        for para in body.split("\n\n") {
            let para = para.trim();
            if para.is_empty() {
                continue;
            }
            blocks.push(json!({
                "@type": "inputPageBlockParagraph",
                "text": { "@type": "richTextPlain", "text": para }
            }));
        }
        if blocks.is_empty() {
            return;
        }
        let mut req = json!({
            "@type": "sendMessage",
            "chat_id": chat_id,
            "input_message_content": {
                "@type": "inputMessageRichMessage",
                "message": {
                    "@type": "inputRichMessage",
                    "source": {
                        "@type": "richMessageSourceBlocks",
                        "blocks": blocks
                    },
                    "is_rtl": false,
                    "detect_automatic_blocks": true
                },
                "clear_draft": false
            }
        });
        if disable_notification {
            req["options"] = json!({
                "@type": "messageSendOptions",
                "disable_notification": true
            });
        }
        if let Some(reply_id) = reply_to_message_id {
            req["reply_to"] = json!({
                "@type": "inputMessageReplyToMessage",
                "message_id": reply_id
            });
        }
        if let Some(tid) = topic_id {
            req["topic_id"] = json!({
                "@type": "messageTopicForum",
                "forum_topic_id": tid
            });
        }
        self.send_json(req);
    }

    pub fn send_location_message(&self, chat_id: i64, topic_id: Option<i32>, lat: f64, lon: f64) {
        let mut req = json!({
            "@type": "sendMessage",
            "chat_id": chat_id,
            "input_message_content": {
                "@type": "inputMessageLocation",
                "location": {
                    "@type": "location",
                    "latitude": lat,
                    "longitude": lon,
                    "horizontal_accuracy": 0.0
                }
            }
        });
        if let Some(tid) = topic_id {
            req["topic_id"] = json!({
                "@type": "messageTopicForum",
                "forum_topic_id": tid
            });
        }
        self.send_json(req);
    }

    pub fn send_contact_message(
        &self,
        chat_id: i64,
        topic_id: Option<i32>,
        phone_number: &str,
        first_name: &str,
        last_name: &str,
        user_id: i64,
    ) {
        let mut req = json!({
            "@type": "sendMessage",
            "chat_id": chat_id,
            "input_message_content": {
                "@type": "inputMessageContact",
                "contact": {
                    "@type": "contact",
                    "phone_number": phone_number,
                    "first_name": first_name,
                    "last_name": last_name,
                    "vcard": "",
                    "user_id": user_id
                }
            }
        });
        if let Some(tid) = topic_id {
            req["topic_id"] = json!({
                "@type": "messageTopicForum",
                "forum_topic_id": tid
            });
        }
        self.send_json(req);
    }

    pub fn send_poll_message(
        &self,
        chat_id: i64,
        topic_id: Option<i32>,
        question: &str,
        options: &[String],
        anonymous: bool,
        allows_multiple_answers: bool,
        quiz: bool,
        correct_option: Option<i32>,
        explanation: &str,
        reply_to_message_id: Option<i64>,
        disable_notification: bool,
    ) {
        let poll_type = if quiz {
            json!({
                "@type": "inputPollTypeQuiz",
                "correct_option_ids": [correct_option.unwrap_or(0)],
                "explanation": {
                    "@type": "formattedText",
                    "text": explanation.trim(),
                    "entities": []
                },
                "explanation_media": null
            })
        } else {
            json!({
                "@type": "inputPollTypeRegular",
                "allow_adding_options": false
            })
        };
        let opts: Vec<Value> = options
            .iter()
            .filter(|o| !o.trim().is_empty())
            .map(|o| {
                json!({
                    "@type": "inputPollOption",
                    "text": {
                        "@type": "formattedText",
                        "text": o.trim(),
                        "entities": []
                    },
                    "media": null
                })
            })
            .collect();
        let mut req = json!({
            "@type": "sendMessage",
            "chat_id": chat_id,
            "input_message_content": {
                "@type": "inputMessagePoll",
                "question": {
                    "@type": "formattedText",
                    "text": question.trim(),
                    "entities": []
                },
                "options": opts,
                "description": {
                    "@type": "formattedText",
                    "text": "",
                    "entities": []
                },
                "media": null,
                "is_anonymous": anonymous,
                "allows_multiple_answers": allows_multiple_answers,
                "allows_revoting": false,
                "members_only": false,
                "country_codes": [],
                "shuffle_options": false,
                "hide_results_until_closes": false,
                "type": poll_type,
                "open_period": 0,
                "close_date": 0,
                "is_closed": false
            }
        });
        if disable_notification {
            req["options"] = json!({
                "@type": "messageSendOptions",
                "disable_notification": true
            });
        }
        if let Some(reply_id) = reply_to_message_id {
            req["reply_to"] = json!({
                "@type": "inputMessageReplyToMessage",
                "message_id": reply_id
            });
        }
        if let Some(tid) = topic_id {
            req["topic_id"] = json!({
                "@type": "messageTopicForum",
                "forum_topic_id": tid
            });
        }
        self.send_json(req);
    }

    pub fn send_checklist_message(
        &self,
        chat_id: i64,
        topic_id: Option<i32>,
        title: &str,
        tasks: &[String],
        reply_to_message_id: Option<i64>,
        disable_notification: bool,
    ) {
        let task_objs: Vec<Value> = tasks
            .iter()
            .enumerate()
            .filter(|(_, s)| !s.trim().is_empty())
            .map(|(i, s)| {
                json!({
                    "@type": "inputChecklistTask",
                    "id": (i + 1) as i32,
                    "text": {
                        "@type": "formattedText",
                        "text": s.trim(),
                        "entities": []
                    }
                })
            })
            .collect();
        let mut req = json!({
            "@type": "sendMessage",
            "chat_id": chat_id,
            "input_message_content": {
                "@type": "inputMessageChecklist",
                "checklist": {
                    "@type": "inputChecklist",
                    "title": {
                        "@type": "formattedText",
                        "text": title.trim(),
                        "entities": []
                    },
                    "tasks": task_objs,
                    "others_can_add_tasks": false,
                    "others_can_mark_tasks_as_done": false
                }
            }
        });
        if disable_notification {
            req["options"] = json!({
                "@type": "messageSendOptions",
                "disable_notification": true
            });
        }
        if let Some(reply_id) = reply_to_message_id {
            req["reply_to"] = json!({
                "@type": "inputMessageReplyToMessage",
                "message_id": reply_id
            });
        }
        if let Some(tid) = topic_id {
            req["topic_id"] = json!({
                "@type": "messageTopicForum",
                "forum_topic_id": tid
            });
        }
        self.send_json(req);
    }

    pub fn set_chat_photo(&self, chat_id: i64, path: &str) {
        self.send_json(json!({
            "@type": "setChatPhoto",
            "@extra": format!("chat_photo:{chat_id}"),
            "chat_id": chat_id,
            "photo": {
                "@type": "inputChatPhotoStatic",
                "photo": {
                    "@type": "inputFileLocal",
                    "path": path
                }
            }
        }));
    }

    pub fn delete_chat_photo(&self, chat_id: i64) {
        self.send_json(json!({
            "@type": "deleteChatPhoto",
            "@extra": format!("chat_photo:{chat_id}"),
            "chat_id": chat_id
        }));
    }

    pub fn edit_chat_invite_link(
        &self,
        chat_id: i64,
        invite_link: &str,
        name: &str,
        expiration_date: i32,
        member_limit: i32,
        creates_join_request: bool,
    ) {
        self.send_json(json!({
            "@type": "editChatInviteLink",
            "@extra": format!("inv_list:{chat_id}"),
            "chat_id": chat_id,
            "invite_link": invite_link,
            "name": name,
            "expiration_date": expiration_date,
            "member_limit": member_limit,
            "creates_join_request": creates_join_request
        }));
    }

    pub fn search_saved_messages(&self, tag_emoji: Option<&str>, query: &str, from_message_id: i64) {
        let tag = match tag_emoji {
            Some(emoji) if !emoji.is_empty() => json!({
                "@type": "reactionTypeEmoji",
                "emoji": emoji
            }),
            _ => Value::Null,
        };
        let tag_key = tag_emoji.unwrap_or("");
        self.send_json(json!({
            "@type": "searchSavedMessages",
            "@extra": format!("saved_search:{tag_key}:{from_message_id}"),
            "saved_messages_topic_id": 0,
            "tag": tag,
            "query": query,
            "from_message_id": from_message_id,
            "offset": 0,
            "limit": 50
        }));
    }

    pub fn get_message_read_date(&self, chat_id: i64, message_id: i64) {
        self.send_json(json!({
            "@type": "getMessageReadDate",
            "@extra": format!("readdate:{chat_id}:{message_id}"),
            "chat_id": chat_id,
            "message_id": message_id
        }));
    }

    pub fn get_message_link_info(&self, url: &str) {
        self.send_json(json!({
            "@type": "getMessageLinkInfo",
            "@extra": "linkinfo",
            "url": url
        }));
    }

    pub fn check_chat_username(&self, chat_id: i64, username: &str) {
        self.send_json(json!({
            "@type": "checkChatUsername",
            "@extra": format!("uname_check:{chat_id}:{username}"),
            "chat_id": chat_id,
            "username": username
        }));
    }

    pub fn set_supergroup_username(&self, supergroup_id: i64, username: &str) {
        self.send_json(json!({
            "@type": "setSupergroupUsername",
            "@extra": format!("uname_set:{supergroup_id}:{username}"),
            "supergroup_id": supergroup_id,
            "username": username
        }));
    }

    pub fn toggle_supergroup_sign_messages(
        &self,
        supergroup_id: i64,
        sign_messages: bool,
        show_message_sender: bool,
    ) {
        self.send_json(json!({
            "@type": "toggleSupergroupSignMessages",
            "@extra": format!("sg_toggle:{supergroup_id}"),
            "supergroup_id": supergroup_id,
            "sign_messages": sign_messages,
            "show_message_sender": show_message_sender
        }));
    }

    pub fn toggle_supergroup_is_all_history_available(&self, supergroup_id: i64, value: bool) {
        self.send_json(json!({
            "@type": "toggleSupergroupIsAllHistoryAvailable",
            "@extra": format!("sg_toggle:{supergroup_id}"),
            "supergroup_id": supergroup_id,
            "is_all_history_available": value
        }));
    }

    pub fn toggle_supergroup_join_by_request(&self, supergroup_id: i64, value: bool) {
        self.send_json(json!({
            "@type": "toggleSupergroupJoinByRequest",
            "@extra": format!("sg_toggle:{supergroup_id}"),
            "supergroup_id": supergroup_id,
            "join_by_request": value,
            "guard_bot_user_id": 0,
            "apply_to_invite_links": false
        }));
    }

    pub fn toggle_supergroup_aggressive_anti_spam(&self, supergroup_id: i64, value: bool) {
        self.send_json(json!({
            "@type": "toggleSupergroupHasAggressiveAntiSpamEnabled",
            "@extra": format!("sg_toggle:{supergroup_id}"),
            "supergroup_id": supergroup_id,
            "has_aggressive_anti_spam_enabled": value
        }));
    }

    pub fn toggle_supergroup_has_hidden_members(&self, supergroup_id: i64, value: bool) {
        self.send_json(json!({
            "@type": "toggleSupergroupHasHiddenMembers",
            "@extra": format!("sg_toggle:{supergroup_id}"),
            "supergroup_id": supergroup_id,
            "has_hidden_members": value
        }));
    }

    pub fn toggle_supergroup_is_forum(&self, supergroup_id: i64, value: bool) {
        self.send_json(json!({
            "@type": "toggleSupergroupIsForum",
            "@extra": format!("sg_toggle:{supergroup_id}"),
            "supergroup_id": supergroup_id,
            "is_forum": value,
            "has_forum_tabs": false,
            "has_forum_sidebar": false
        }));
    }

    pub fn set_chat_discussion_group(&self, chat_id: i64, discussion_chat_id: i64) {
        self.send_json(json!({
            "@type": "setChatDiscussionGroup",
            "@extra": format!("discussion:{chat_id}"),
            "chat_id": chat_id,
            "discussion_chat_id": discussion_chat_id
        }));
    }

    pub fn get_suitable_discussion_chats(&self) {
        self.send_json(json!({
            "@type": "getSuitableDiscussionChats",
            "@extra": "suitable_discussion"
        }));
    }

    pub fn get_chat_available_message_senders(&self, chat_id: i64) {
        self.send_json(json!({
            "@type": "getChatAvailableMessageSenders",
            "@extra": format!("senders:{chat_id}"),
            "chat_id": chat_id
        }));
    }

    pub fn set_chat_message_sender(&self, chat_id: i64, kind: &str, id: i64) {
        let sender = if kind == "chat" {
            json!({
                "@type": "messageSenderChat",
                "chat_id": id
            })
        } else {
            json!({
                "@type": "messageSenderUser",
                "user_id": id
            })
        };
        self.send_json(json!({
            "@type": "setChatMessageSender",
            "@extra": format!("sender_set:{chat_id}"),
            "chat_id": chat_id,
            "message_sender_id": sender
        }));
    }

    pub fn get_chat_boosts(&self, chat_id: i64, offset: &str, limit: i32) {
        self.send_json(json!({
            "@type": "getChatBoosts",
            "@extra": format!("boosts:{chat_id}"),
            "chat_id": chat_id,
            "only_gift_codes": false,
            "offset": offset,
            "limit": limit.clamp(1, 100)
        }));
    }

    pub fn delete_chat_messages_by_sender(
        &self,
        chat_id: i64,
        sender_user_id: Option<i64>,
        sender_chat_id: Option<i64>,
    ) {
        let sender = if let Some(uid) = sender_user_id {
            json!({ "@type": "messageSenderUser", "user_id": uid })
        } else {
            json!({ "@type": "messageSenderChat", "chat_id": sender_chat_id.unwrap_or(0) })
        };
        self.send_json(json!({
            "@type": "deleteChatMessagesBySender",
            "@extra": format!("mod_clear:{chat_id}"),
            "chat_id": chat_id,
            "sender_id": sender
        }));
    }

    pub fn delete_chat_messages_by_date(
        &self,
        chat_id: i64,
        min_date: i32,
        max_date: i32,
        revoke: bool,
    ) {
        self.send_json(json!({
            "@type": "deleteChatMessagesByDate",
            "@extra": format!("mod_clear:{chat_id}"),
            "chat_id": chat_id,
            "min_date": min_date,
            "max_date": max_date,
            "revoke": revoke
        }));
    }

    pub fn set_chat_available_reactions(&self, chat_id: i64, mode: u8) {
        let available = match mode {
            0 => json!({
                "@type": "chatAvailableReactionsAll",
                "max_reaction_count": 11
            }),
            1 => {
                const PRESET: [&str; 24] = [
                    "👍", "❤️", "🔥", "🥰", "👏", "😁", "🤔", "🤯", "😱", "😢", "🎉", "🤩",
                    "🙏", "👌", "🤡", "😍", "💯", "🤣", "⚡", "😎", "😘", "🕊", "👾", "🍾",
                ];
                let reactions: Vec<Value> = PRESET
                    .iter()
                    .map(|e| json!({ "@type": "reactionTypeEmoji", "emoji": e }))
                    .collect();
                json!({
                    "@type": "chatAvailableReactionsSome",
                    "reactions": reactions,
                    "max_reaction_count": 11
                })
            }
            _ => json!({
                "@type": "chatAvailableReactionsSome",
                "reactions": [],
                "max_reaction_count": 11
            }),
        };
        self.send_json(json!({
            "@type": "setChatAvailableReactions",
            "@extra": format!("chat_reactions:{chat_id}"),
            "chat_id": chat_id,
            "available_reactions": available
        }));
    }

    pub fn get_full_rich_message(&self, chat_id: i64, message_id: i64) {
        self.send_json(json!({
            "@type": "getFullRichMessage",
            "@extra": format!("fullrich:{chat_id}:{message_id}"),
            "chat_id": chat_id,
            "message_id": message_id
        }));
    }

    pub fn get_saved_messages_tags(&self, saved_messages_topic_id: i64) {
        self.send_json(json!({
            "@type": "getSavedMessagesTags",
            "@extra": "saved_tags",
            "saved_messages_topic_id": saved_messages_topic_id
        }));
    }

    pub fn create_chat_folder(&self, title: &str, include_groups: bool, include_channels: bool) {
        self.send_json(json!({
            "@type": "createChatFolder",
            "@extra": "folder_create",
            "folder": {
                "@type": "chatFolder",
                "name": {
                    "@type": "chatFolderName",
                    "text": {
                        "@type": "formattedText",
                        "text": title.trim(),
                        "entities": []
                    },
                    "animate_custom_emoji": true
                },
                "icon": { "@type": "chatFolderIcon", "name": "" },
                "color_id": -1,
                "is_shareable": false,
                "pinned_chat_ids": [],
                "included_chat_ids": [],
                "excluded_chat_ids": [],
                "exclude_muted": false,
                "exclude_read": false,
                "exclude_archived": true,
                "include_contacts": true,
                "include_non_contacts": true,
                "include_bots": false,
                "include_groups": include_groups,
                "include_channels": include_channels
            }
        }));
    }

    pub fn delete_chat_folder(&self, folder_id: i32) {
        self.send_json(json!({
            "@type": "deleteChatFolder",
            "chat_folder_id": folder_id,
            "leave_chat_ids": []
        }));
    }

    pub fn get_chat_folder(&self, folder_id: i32) {
        self.send_json(json!({
            "@type": "getChatFolder",
            "chat_folder_id": folder_id,
            "@extra": format!("folder_get:{folder_id}")
        }));
    }

    pub fn edit_chat_folder(&self, f: &ChatFolderEdit) {
        self.send_json(json!({
            "@type": "editChatFolder",
            "chat_folder_id": f.id,
            "@extra": "folder_edit",
            "folder": {
                "@type": "chatFolder",
                "name": {
                    "@type": "chatFolderName",
                    "text": {
                        "@type": "formattedText",
                        "text": f.title.trim(),
                        "entities": []
                    },
                    "animate_custom_emoji": true
                },
                "icon": { "@type": "chatFolderIcon", "name": "" },
                "color_id": -1,
                "is_shareable": f.is_shareable,
                "pinned_chat_ids": f.pinned_chat_ids,
                "included_chat_ids": f.included_chat_ids,
                "excluded_chat_ids": f.excluded_chat_ids,
                "exclude_muted": f.exclude_muted,
                "exclude_read": f.exclude_read,
                "exclude_archived": f.exclude_archived,
                "include_contacts": f.include_contacts,
                "include_non_contacts": f.include_non_contacts,
                "include_bots": f.include_bots,
                "include_groups": f.include_groups,
                "include_channels": f.include_channels
            }
        }));
    }

    pub fn reorder_chat_folders(&self, ids: &[i32]) {
        self.send_json(json!({
            "@type": "reorderChatFolders",
            "chat_folder_ids": ids,
            "main_chat_list_position": 0,
            "@extra": "folder_reorder"
        }));
    }

    pub fn get_chat_folder_invite_links(&self, folder_id: i32) {
        self.send_json(json!({
            "@type": "getChatFolderInviteLinks",
            "chat_folder_id": folder_id,
            "@extra": format!("folder_links:{folder_id}")
        }));
    }

    pub fn create_chat_folder_invite_link(&self, folder_id: i32, name: &str, chat_ids: &[i64]) {
        self.send_json(json!({
            "@type": "createChatFolderInviteLink",
            "chat_folder_id": folder_id,
            "name": name,
            "chat_ids": chat_ids,
            "@extra": format!("folder_link_new:{folder_id}")
        }));
    }

    pub fn set_message_sender_blocked(&self, is_user: bool, id: i64, blocked: bool) {
        let sender = if is_user {
            json!({ "@type": "messageSenderUser", "user_id": id })
        } else {
            json!({ "@type": "messageSenderChat", "chat_id": id })
        };
        let block_list = if blocked {
            json!({ "@type": "blockListMain" })
        } else {
            serde_json::Value::Null
        };
        self.send_json(json!({
            "@type": "setMessageSenderBlockList",
            "sender_id": sender,
            "block_list": block_list,
            "@extra": "block_list_set"
        }));
    }

    pub fn set_privacy_rules_with_exceptions(
        &self,
        kind: PrivacyKind,
        mode: PrivacyMode,
        exc: &PrivacyExceptions,
    ) {
        let mut rules: Vec<serde_json::Value> = Vec::new();
        if exc.allow_premium {
            rules.push(json!({ "@type": "userPrivacySettingRuleAllowPremiumUsers" }));
        }
        if exc.allow_bots {
            rules.push(json!({ "@type": "userPrivacySettingRuleAllowBots" }));
        }
        if !exc.allow_users.is_empty() {
            rules.push(json!({
                "@type": "userPrivacySettingRuleAllowUsers",
                "user_ids": exc.allow_users
            }));
        }
        if !exc.restrict_users.is_empty() {
            rules.push(json!({
                "@type": "userPrivacySettingRuleRestrictUsers",
                "user_ids": exc.restrict_users
            }));
        }
        if !exc.allow_chats.is_empty() {
            rules.push(json!({
                "@type": "userPrivacySettingRuleAllowChatMembers",
                "chat_ids": exc.allow_chats
            }));
        }
        if !exc.restrict_chats.is_empty() {
            rules.push(json!({
                "@type": "userPrivacySettingRuleRestrictChatMembers",
                "chat_ids": exc.restrict_chats
            }));
        }
        match mode {
            PrivacyMode::Everyone => {
                rules.push(json!({ "@type": "userPrivacySettingRuleAllowAll" }));
            }
            PrivacyMode::Contacts => {
                rules.push(json!({ "@type": "userPrivacySettingRuleAllowContacts" }));
                rules.push(json!({ "@type": "userPrivacySettingRuleRestrictAll" }));
            }
            PrivacyMode::Nobody => {
                rules.push(json!({ "@type": "userPrivacySettingRuleRestrictAll" }));
            }
            PrivacyMode::Custom => {
                rules.push(json!({ "@type": "userPrivacySettingRuleRestrictAll" }));
            }
        }
        self.send_json(json!({
            "@type": "setUserPrivacySettingRules",
            "setting": { "@type": kind.td_type() },
            "rules": {
                "@type": "userPrivacySettingRules",
                "rules": rules
            },
            "@extra": format!("privacy_set:{}", kind.key())
        }));
    }

    pub fn set_default_background_remote(
        &self,
        background_id: i64,
        fill_rgb: Option<u32>,
        is_dark: bool,
    ) {
        let bg_type = if let Some(rgb) = fill_rgb {
            json!({
                "@type": "backgroundTypeFill",
                "fill": { "@type": "backgroundFillSolid", "color": rgb }
            })
        } else {
            json!({
                "@type": "backgroundTypeWallpaper",
                "is_blurred": false,
                "is_moving": false
            })
        };
        self.send_json(json!({
            "@type": "setDefaultBackground",
            "background": {
                "@type": "inputBackgroundRemote",
                "background_id": background_id
            },
            "type": bg_type,
            "for_dark_theme": is_dark,
            "@extra": "bg_default_set"
        }));
    }

    pub fn toggle_username_is_active(&self, username: &str, is_active: bool) {
        self.send_json(json!({
            "@type": "toggleUsernameIsActive",
            "username": username,
            "is_active": is_active,
            "@extra": "uname_toggle"
        }));
    }

    pub fn reorder_active_usernames(&self, usernames: &[String]) {
        self.send_json(json!({
            "@type": "reorderActiveUsernames",
            "usernames": usernames,
            "@extra": "uname_reorder"
        }));
    }

    pub fn get_business_chat_links(&self) {
        self.send_json(json!({
            "@type": "getBusinessChatLinks",
            "@extra": "biz_links"
        }));
    }

    pub fn get_available_gifts(&self) {
        self.send_json(json!({
            "@type": "getAvailableGifts",
            "@extra": "avail_gifts"
        }));
    }

    pub fn send_gift(&self, gift_id: i64, owner_user_id: i64, text: &str, is_private: bool) {
        self.send_json(json!({
            "@type": "sendGift",
            "@extra": "send_gift",
            "gift_id": gift_id.to_string(),
            "owner_id": {
                "@type": "messageSenderUser",
                "user_id": owner_user_id
            },
            "text": {
                "@type": "formattedText",
                "text": text.trim(),
                "entities": []
            },
            "is_private": is_private,
            "pay_for_upgrade": false
        }));
    }

    pub fn search_gifts_for_resale(
        &self,
        gift_id: i64,
        query: &str,
        order_kind: u8,
        currency_filter: u8,
        offset: &str,
        limit: i32,
    ) {
        let order_type = match order_kind {
            1 => "giftForResaleOrderNumber",
            2 => "giftForResaleOrderPriceChangeDate",
            _ => "giftForResaleOrderPrice",
        };
        let (for_stars, for_grams) = match currency_filter {
            1 => (false, true),
            2 => (false, false),
            _ => (true, false),
        };
        let extra = format!(
            "resale_search:{gift_id}:{}",
            if offset.is_empty() { 0 } else { 1 }
        );
        self.send_json(json!({
            "@type": "searchGiftsForResale",
            "@extra": extra,
            "gift_ids": [gift_id.to_string()],
            "query": query.trim(),
            "order": { "@type": order_type },
            "reverse_order": false,
            "for_crafting": false,
            "for_stars": for_stars,
            "for_grams": for_grams,
            "for_fragment": false,
            "attributes": [],
            "offset": offset,
            "limit": limit
        }));
    }

    pub fn send_resold_gift(
        &self,
        gift_name: &str,
        owner_user_id: i64,
        star_price: i64,
        text: &str,
        is_private: bool,
    ) {
        self.send_json(json!({
            "@type": "sendResoldGift",
            "@extra": "send_resold_gift",
            "gift_name": gift_name,
            "owner_id": {
                "@type": "messageSenderUser",
                "user_id": owner_user_id
            },
            "price": {
                "@type": "giftResalePriceStar",
                "star_count": star_price
            },
            "text": {
                "@type": "formattedText",
                "text": text.trim(),
                "entities": []
            },
            "is_private": is_private
        }));
    }

    pub fn send_resold_gift_gram(
        &self,
        gift_name: &str,
        owner_user_id: i64,
        gram_cent_price: i64,
        text: &str,
        is_private: bool,
    ) {
        self.send_json(json!({
            "@type": "sendResoldGift",
            "@extra": "send_resold_gift",
            "gift_name": gift_name,
            "owner_id": {
                "@type": "messageSenderUser",
                "user_id": owner_user_id
            },
            "price": {
                "@type": "giftResalePriceGram",
                "gram_cent_count": gram_cent_price
            },
            "text": {
                "@type": "formattedText",
                "text": text.trim(),
                "entities": []
            },
            "is_private": is_private
        }));
    }

    pub fn get_gift_on_chain_purchase_transaction(
        &self,
        gift_name: &str,
        owner_user_id: i64,
        gram_amount: i64,
        text: &str,
        is_private: bool,
    ) {
        self.send_json(json!({
            "@type": "getGiftOnChainPurchaseTransaction",
            "@extra": "gift_onchain_tx",
            "gift_name": gift_name,
            "owner_id": {
                "@type": "messageSenderUser",
                "user_id": owner_user_id
            },
            "gram_amount": gram_amount.to_string(),
            "text": {
                "@type": "formattedText",
                "text": text.trim(),
                "entities": []
            },
            "is_private": is_private
        }));
    }

    pub fn send_ton_wallet_transaction(
        &self,
        regular_transaction_data_b64: &str,
        gasless_transaction_data_b64: &str,
    ) {
        self.send_json(json!({
            "@type": "sendTonWalletTransaction",
            "@extra": "ton_send_tx",
            "regular_transaction_data": regular_transaction_data_b64,
            "gasless_transaction_data": gasless_transaction_data_b64
        }));
    }

    pub fn get_premium_gift_payment_options(&self) {
        self.send_json(json!({
            "@type": "getPremiumGiftPaymentOptions",
            "@extra": "premium_gift_opts"
        }));
    }

    pub fn get_premium_state(&self) {
        self.send_json(json!({
            "@type": "getPremiumState",
            "@extra": "premium_state"
        }));
    }

    pub fn get_collectible_item_info(&self, value: &str, is_username: bool) {
        let kind = if is_username { "u" } else { "p" };
        let item_type = if is_username {
            json!({
                "@type": "collectibleItemTypeUsername",
                "username": value.trim_start_matches('@')
            })
        } else {
            json!({
                "@type": "collectibleItemTypePhoneNumber",
                "phone_number": value
            })
        };
        self.send_json(json!({
            "@type": "getCollectibleItemInfo",
            "@extra": format!("collectible:{kind}:{value}"),
            "type": item_type
        }));
    }

    pub fn get_storage_statistics(&self, chat_limit: i32) {
        self.send_json(json!({
            "@type": "getStorageStatistics",
            "@extra": "storage_stats",
            "chat_limit": chat_limit
        }));
    }

    pub fn optimize_storage(&self) {
        self.send_json(json!({
            "@type": "optimizeStorage",
            "@extra": "storage_optimize",
            "size": 0,
            "ttl": 0,
            "count": 0,
            "immunity_delay": 0,
            "file_types": [],
            "chat_ids": [],
            "exclude_chat_ids": [],
            "return_deleted_file_statistics": false,
            "chat_limit": 0
        }));
    }

    pub fn get_chat_sponsored_messages(&self, chat_id: i64) {
        self.send_json(json!({
            "@type": "getChatSponsoredMessages",
            "@extra": format!("sponsored:{chat_id}"),
            "chat_id": chat_id
        }));
    }

    pub fn click_chat_sponsored_message(&self, chat_id: i64, message_id: i64) {
        self.send_json(json!({
            "@type": "clickChatSponsoredMessage",
            "chat_id": chat_id,
            "message_id": message_id,
            "is_media_click": false,
            "from_fullscreen": false
        }));
    }

    pub fn view_sponsored_message(&self, chat_id: i64, message_id: i64) {
        self.send_json(json!({
            "@type": "viewMessages",
            "chat_id": chat_id,
            "message_ids": [message_id],
            "source": { "@type": "messageSourceChatHistory" },
            "force_read": true
        }));
    }

    pub fn get_premium_gift_payment_form(
        &self,
        user_id: i64,
        star_count: i64,
        month_count: i32,
        text: &str,
    ) {
        self.send_json(json!({
            "@type": "getPaymentForm",
            "@extra": format!("premium_gift_form:{user_id}:{star_count}:{month_count}"),
            "input_invoice": {
                "@type": "inputInvoiceTelegram",
                "purpose": {
                    "@type": "telegramPaymentPurposePremiumGift",
                    "currency": "XTR",
                    "amount": star_count,
                    "user_id": user_id,
                    "month_count": month_count,
                    "text": {
                        "@type": "formattedText",
                        "text": text.trim(),
                        "entities": []
                    }
                }
            },
            "theme": {
                "@type": "themeParameters",
                "background_color": 0x15181F,
                "secondary_background_color": 0x1E222A,
                "header_background_color": 0x15181F,
                "bottom_bar_background_color": 0x15181F,
                "section_background_color": 0x1E222A,
                "section_separator_color": 0x2B303A,
                "text_color": 0xFFFFFF,
                "accent_text_color": 0x2D8CEB,
                "section_header_text_color": 0x8E98A8,
                "subtitle_text_color": 0x8E98A8,
                "destructive_text_color": 0xE55353,
                "hint_color": 0x7A8494,
                "link_color": 0x2D8CEB,
                "button_color": 0x2D8CEB,
                "button_text_color": 0xFFFFFF
            }
        }));
    }

    pub fn send_premium_gift_payment_form(
        &self,
        form_id: i64,
        user_id: i64,
        star_count: i64,
        month_count: i32,
        text: &str,
    ) {
        self.send_json(json!({
            "@type": "sendPaymentForm",
            "@extra": "premium_gift_send",
            "input_invoice": {
                "@type": "inputInvoiceTelegram",
                "purpose": {
                    "@type": "telegramPaymentPurposePremiumGift",
                    "currency": "XTR",
                    "amount": star_count,
                    "user_id": user_id,
                    "month_count": month_count,
                    "text": {
                        "@type": "formattedText",
                        "text": text.trim(),
                        "entities": []
                    }
                }
            },
            "payment_form_id": form_id.to_string(),
            "order_info_id": "",
            "shipping_option_id": "",
            "tip_amount": 0
        }));
    }

    pub fn sell_gift(&self, received_gift_id: &str) {
        self.send_json(json!({
            "@type": "sellGift",
            "business_connection_id": "",
            "received_gift_id": received_gift_id
        }));
    }

    pub fn upgrade_gift(&self, received_gift_id: &str, keep_original_details: bool) {
        self.send_json(json!({
            "@type": "upgradeGift",
            "business_connection_id": "",
            "received_gift_id": received_gift_id,
            "keep_original_details": keep_original_details,
            "star_count": 0
        }));
    }

    pub fn mint_gift(&self, received_gift_id: &str, keep_on_profile: bool) {
        self.send_json(json!({
            "@type": "mintGift",
            "received_gift_id": received_gift_id,
            "keep_on_profile": keep_on_profile
        }));
    }

    pub fn load_active_stories(&self, archive: bool) {
        let list_type = if archive {
            "storyListArchive"
        } else {
            "storyListMain"
        };
        self.send_json(json!({
            "@type": "loadActiveStories",
            "@extra": format!("loadActiveStories:{list_type}"),
            "story_list": { "@type": list_type }
        }));
    }

    pub fn get_chat_active_stories(&self, chat_id: i64) {
        self.send_json(json!({
            "@type": "getChatActiveStories",
            "@extra": format!("stories:{chat_id}"),
            "chat_id": chat_id
        }));
    }

    pub fn get_story(&self, poster_chat_id: i64, story_id: i32) {
        self.send_json(json!({
            "@type": "getStory",
            "story_poster_chat_id": poster_chat_id,
            "story_id": story_id,
            "only_local": false
        }));
    }

    pub fn open_story(&self, poster_chat_id: i64, story_id: i32) {
        self.send_json(json!({
            "@type": "openStory",
            "story_poster_chat_id": poster_chat_id,
            "story_id": story_id
        }));
    }

    pub fn close_story(&self, poster_chat_id: i64, story_id: i32) {
        self.send_json(json!({
            "@type": "closeStory",
            "story_poster_chat_id": poster_chat_id,
            "story_id": story_id
        }));
    }

    pub fn get_callback_query_answer(&self, chat_id: i64, message_id: i64, data_base64: &str) {
        self.send_json(json!({
            "@type": "getCallbackQueryAnswer",
            "@extra": format!("cbq:{chat_id}:{message_id}"),
            "chat_id": chat_id,
            "message_id": message_id,
            "payload": {
                "@type": "callbackQueryPayloadData",
                "data": data_base64
            }
        }));
    }

    pub fn can_post_story(&self, chat_id: i64) {
        self.send_json(json!({
            "@type": "canPostStory",
            "chat_id": chat_id
        }));
    }

    pub fn post_story_photo(&self, chat_id: i64, photo_path: &str, caption: &str) {
        self.send_json(json!({
            "@type": "postStory",
            "chat_id": chat_id,
            "content": {
                "@type": "inputStoryContentPhoto",
                "photo": { "@type": "inputFileLocal", "path": photo_path },
                "added_sticker_file_ids": []
            },
            "caption": { "@type": "formattedText", "text": caption },
            "privacy_settings": {
                "@type": "storyPrivacySettingsEveryone",
                "except_user_ids": []
            },
            "album_ids": [],
            "active_period": 86400,
            "is_posted_to_chat_page": true,
            "protect_content": false
        }));
    }

    pub fn search_chat_messages_filtered(
        &self,
        chat_id: i64,
        query: &str,
        filter_type: &str,
        limit: i32,
    ) {
        self.send_json(json!({
            "@type": "searchChatMessages",
            "@extra": format!("searchf:{chat_id}:{filter_type}"),
            "chat_id": chat_id,
            "query": query,
            "from_message_id": 0,
            "offset": 0,
            "limit": limit.clamp(1, 100),
            "filter": { "@type": filter_type }
        }));
    }

    pub fn load_quick_reply_shortcuts(&self) {
        self.send_json(json!({
            "@type": "loadQuickReplyShortcuts"
        }));
    }

    pub fn get_chat_boost_status(&self, chat_id: i64) {
        self.send_json(json!({
            "@type": "getChatBoostStatus",
            "@extra": format!("boosts:{chat_id}"),
            "chat_id": chat_id
        }));
    }

    pub fn boost_chat(&self, chat_id: i64, slot_ids: &[i32]) {
        self.send_json(json!({
            "@type": "boostChat",
            "chat_id": chat_id,
            "slot_ids": slot_ids
        }));
    }

    pub fn get_available_chat_boost_slots(&self) {
        self.send_json(json!({
            "@type": "getAvailableChatBoostSlots"
        }));
    }

    pub fn resolve_inline_bot(&self, username: &str) {
        self.send_json(json!({
            "@type": "searchPublicChat",
            "@extra": format!("inline_bot:{}", username.to_ascii_lowercase()),
            "username": username
        }));
    }

    pub fn get_inline_query_results(
        &self,
        bot_user_id: i64,
        chat_id: i64,
        query: &str,
        offset: &str,
    ) {
        self.send_json(json!({
            "@type": "getInlineQueryResults",
            "@extra": format!("inlineq:{chat_id}"),
            "bot_user_id": bot_user_id,
            "chat_id": chat_id,
            "query": query,
            "offset": offset
        }));
    }

    pub fn send_inline_query_result_message(
        &self,
        chat_id: i64,
        query_id: i64,
        result_id: &str,
    ) {
        self.send_json(json!({
            "@type": "sendInlineQueryResultMessage",
            "chat_id": chat_id,
            "query_id": query_id.to_string(),
            "result_id": result_id,
            "hide_via_bot": false
        }));
    }

    pub fn set_story_reaction(&self, poster_chat_id: i64, story_id: i32, emoji: &str) {
        let reaction = if emoji.is_empty() {
            serde_json::Value::Null
        } else {
            json!({ "@type": "reactionTypeEmoji", "emoji": emoji })
        };
        self.send_json(json!({
            "@type": "setStoryReaction",
            "story_poster_chat_id": poster_chat_id,
            "story_id": story_id,
            "reaction_type": reaction,
            "update_recent_reactions": true
        }));
    }

    pub fn get_story_interactions(&self, story_id: i32, limit: i32) {
        self.send_json(json!({
            "@type": "getStoryInteractions",
            "story_id": story_id,
            "query": "",
            "only_contacts": false,
            "prefer_forwards": false,
            "prefer_with_reaction": true,
            "offset": "",
            "limit": limit.clamp(1, 100)
        }));
    }

    pub fn get_chat_administrators(&self, chat_id: i64) {
        self.send_json(json!({
            "@type": "getChatAdministrators",
            "@extra": format!("admins:{chat_id}"),
            "chat_id": chat_id
        }));
    }

    pub fn ban_chat_member(&self, chat_id: i64, user_id: i64) {
        self.send_json(json!({
            "@type": "setChatMemberStatus",
            "@extra": format!("ban:{chat_id}"),
            "chat_id": chat_id,
            "member_id": { "@type": "messageSenderUser", "user_id": user_id },
            "status": { "@type": "chatMemberStatusBanned", "banned_until_date": 0 }
        }));
    }

    pub fn unban_chat_member(&self, chat_id: i64, user_id: i64) {
        self.send_json(json!({
            "@type": "setChatMemberStatus",
            "@extra": format!("unban:{chat_id}"),
            "chat_id": chat_id,
            "member_id": { "@type": "messageSenderUser", "user_id": user_id },
            "status": { "@type": "chatMemberStatusMember", "member_until_date": 0 }
        }));
    }

    pub fn get_chat_similar_chats(&self, chat_id: i64) {
        self.send_json(json!({
            "@type": "getChatSimilarChats",
            "@extra": format!("similar:{chat_id}"),
            "chat_id": chat_id
        }));
    }

    pub fn get_chat_message_by_date(&self, chat_id: i64, date_unix: i32) {
        self.send_json(json!({
            "@type": "getChatMessageByDate",
            "@extra": format!("bydate:{chat_id}"),
            "chat_id": chat_id,
            "date": date_unix
        }));
    }

    pub fn unpin_all_chat_messages(&self, chat_id: i64) {
        self.send_json(json!({
            "@type": "unpinAllChatMessages",
            "@extra": format!("unpin_all:{chat_id}"),
            "chat_id": chat_id
        }));
    }

    pub fn get_message_viewers(&self, chat_id: i64, message_id: i64) {
        self.send_json(json!({
            "@type": "getMessageViewers",
            "@extra": format!("viewers:{chat_id}:{message_id}"),
            "chat_id": chat_id,
            "message_id": message_id
        }));
    }

    pub fn get_message_added_reactions(&self, chat_id: i64, message_id: i64, limit: i32) {
        self.send_json(json!({
            "@type": "getMessageAddedReactions",
            "@extra": format!("added_rx:{chat_id}:{message_id}"),
            "chat_id": chat_id,
            "message_id": message_id,
            "offset": "",
            "limit": limit.clamp(1, 100)
        }));
    }

    pub fn get_web_page_instant_view(&self, url: &str) {
        self.send_json(json!({
            "@type": "getWebPageInstantView",
            "@extra": format!("iv:{url}"),
            "url": url,
            "only_local": false
        }));
    }

    pub fn set_user_note(&self, user_id: i64, note: &str) {
        self.send_json(json!({
            "@type": "setUserNote",
            "user_id": user_id,
            "note": { "@type": "formattedText", "text": note }
        }));
    }

    pub fn get_secret_chat(&self, secret_chat_id: i32) {
        self.send_json(json!({
            "@type": "getSecretChat",
            "secret_chat_id": secret_chat_id
        }));
    }

    pub fn close_secret_chat(&self, secret_chat_id: i32) {
        self.send_json(json!({
            "@type": "closeSecretChat",
            "secret_chat_id": secret_chat_id
        }));
    }

    pub fn block_user(&self, user_id: i64) {
        self.send_json(json!({
            "@type": "setMessageSenderBlockList",
            "sender_id": { "@type": "messageSenderUser", "user_id": user_id },
            "block_list": { "@type": "blockListMain" }
        }));
    }

    pub fn rate_speech_recognition(&self, chat_id: i64, message_id: i64, is_good: bool) {
        self.send_json(json!({
            "@type": "rateSpeechRecognition",
            "chat_id": chat_id,
            "message_id": message_id,
            "is_good": is_good
        }));
    }

    pub fn toggle_chat_is_translatable(&self, chat_id: i64, is_translatable: bool) {
        self.send_json(json!({
            "@type": "toggleChatIsTranslatable",
            "chat_id": chat_id,
            "is_translatable": is_translatable
        }));
    }

    pub fn create_chat_invite_link(
        &self,
        chat_id: i64,
        name: &str,
        expiration_date: i32,
        member_limit: i32,
        creates_join_request: bool,
    ) {
        self.send_json(json!({
            "@type": "createChatInviteLink",
            "@extra": format!("inv_create:{chat_id}"),
            "chat_id": chat_id,
            "name": name,
            "expiration_date": expiration_date,
            "member_limit": member_limit,
            "creates_join_request": creates_join_request
        }));
    }

    pub fn get_chat_invite_links(&self, chat_id: i64, creator_user_id: i64, limit: i32) {
        self.send_json(json!({
            "@type": "getChatInviteLinks",
            "@extra": format!("inv_list:{chat_id}"),
            "chat_id": chat_id,
            "creator_user_id": creator_user_id,
            "is_revoked": false,
            "offset_date": 0,
            "offset_invite_link": "",
            "limit": limit.clamp(1, 100)
        }));
    }

    pub fn revoke_chat_invite_link(&self, chat_id: i64, invite_link: &str) {
        self.send_json(json!({
            "@type": "revokeChatInviteLink",
            "@extra": format!("inv_list:{chat_id}"),
            "chat_id": chat_id,
            "invite_link": invite_link
        }));
    }

    pub fn get_chat_join_requests(&self, chat_id: i64, limit: i32) {
        self.send_json(json!({
            "@type": "getChatJoinRequests",
            "@extra": format!("jreq:{chat_id}"),
            "chat_id": chat_id,
            "invite_link": "",
            "query": "",
            "limit": limit.clamp(1, 100)
        }));
    }

    pub fn process_chat_join_request(&self, chat_id: i64, user_id: i64, approve: bool) {
        self.send_json(json!({
            "@type": "processChatJoinRequest",
            "chat_id": chat_id,
            "user_id": user_id,
            "approve": approve
        }));
    }

    pub fn search_messages_global(&self, query: &str, limit: i32) {
        self.send_json(json!({
            "@type": "searchMessages",
            "@extra": "global_search_msgs",
            "chat_list": { "@type": "chatListMain" },
            "query": query,
            "offset": "",
            "limit": limit.clamp(1, 50),
            "min_date": 0,
            "max_date": 0
        }));
    }

    pub fn search_chats_on_server(&self, query: &str, limit: i32) {
        self.send_json(json!({
            "@type": "searchChatsOnServer",
            "query": query,
            "limit": limit.clamp(1, 20)
        }));
    }

    pub fn get_groups_in_common(&self, user_id: i64, limit: i32) {
        self.send_json(json!({
            "@type": "getGroupsInCommon",
            "@extra": format!("common:{user_id}"),
            "user_id": user_id,
            "offset_chat_id": 0,
            "limit": limit.clamp(1, 100)
        }));
    }

    pub fn get_password_state(&self) {
        self.send_json(json!({
            "@type": "getPasswordState",
            "@extra": "pw_state"
        }));
    }

    pub fn set_password(
        &self,
        old_password: &str,
        new_password: &str,
        new_hint: &str,
    ) {
        self.send_json(json!({
            "@type": "setPassword",
            "@extra": "pw_state",
            "old_password": old_password,
            "new_password": new_password,
            "new_hint": new_hint,
            "set_recovery_email_address": false,
            "new_recovery_email_address": ""
        }));
    }

    pub fn get_blocked_message_senders(&self) {
        self.send_json(json!({
            "@type": "getBlockedMessageSenders",
            "@extra": "blocked_senders",
            "block_list": { "@type": "blockListMain" },
            "offset": 0,
            "limit": 100
        }));
    }

    pub fn get_connected_websites(&self) {
        self.send_json(json!({
            "@type": "getConnectedWebsites",
            "@extra": "connected_websites"
        }));
    }

    pub fn disconnect_website(&self, website_id: i64) {
        self.send_json(json!({
            "@type": "disconnectWebsite",
            "@extra": "website_disconnect",
            "website_id": website_id
        }));
    }

    pub fn disconnect_all_websites(&self) {
        self.send_json(json!({
            "@type": "disconnectAllWebsites",
            "@extra": "websites_disconnect_all"
        }));
    }

    pub fn set_recovery_email_address(&self, password: &str, email: &str) {
        self.send_json(json!({
            "@type": "setRecoveryEmailAddress",
            "@extra": "pw_state",
            "password": password,
            "new_recovery_email_address": email
        }));
    }

    pub fn request_qr_code_authentication(&self) {
        self.send_json(json!({
            "@type": "requestQrCodeAuthentication",
            "other_user_ids": []
        }));
    }

    pub fn set_chat_slow_mode_delay(&self, chat_id: i64, delay_seconds: i32) {
        self.send_json(json!({
            "@type": "setChatSlowModeDelay",
            "chat_id": chat_id,
            "slow_mode_delay": delay_seconds
        }));
    }

    pub fn remove_proxy(&self, proxy_id: i32) {
        self.send_json(json!({
            "@type": "removeProxy",
            "proxy_id": proxy_id
        }));
    }

    pub fn ping_proxy(&self, proxy_id: i32, server: &str, port: i32, proxy_type: Value) {
        self.send_json(json!({
            "@type": "pingProxy",
            "@extra": format!("ping_proxy:{proxy_id}"),
            "proxy": {
                "@type": "proxy",
                "server": server,
                "port": port,
                "type": proxy_type
            }
        }));
    }

    pub fn delete_story(&self, story_poster_chat_id: i64, story_id: i32) {
        self.send_json(json!({
            "@type": "deleteStory",
            "story_poster_chat_id": story_poster_chat_id,
            "story_id": story_id
        }));
    }

    pub fn toggle_story_is_posted_to_chat_page(
        &self,
        story_poster_chat_id: i64,
        story_id: i32,
        is_posted: bool,
    ) {
        self.send_json(json!({
            "@type": "toggleStoryIsPostedToChatPage",
            "story_poster_chat_id": story_poster_chat_id,
            "story_id": story_id,
            "is_posted_to_chat_page": is_posted
        }));
    }

    pub fn edit_message_caption(&self, chat_id: i64, message_id: i64, caption: &str) {
        self.send_json(json!({
            "@type": "editMessageCaption",
            "chat_id": chat_id,
            "message_id": message_id,
            "caption": { "@type": "formattedText", "text": caption },
            "show_caption_above_media": false
        }));
    }

    pub fn get_poll_voters(&self, chat_id: i64, message_id: i64, option_id: i32, limit: i32) {
        self.send_json(json!({
            "@type": "getPollVoters",
            "@extra": format!("poll_voters:{chat_id}:{message_id}"),
            "chat_id": chat_id,
            "message_id": message_id,
            "option_id": option_id,
            "offset": 0,
            "limit": limit.clamp(1, 50)
        }));
    }

    pub fn set_personal_chat(&self, chat_id: i64) {
        self.send_json(json!({
            "@type": "setPersonalChat",
            "chat_id": chat_id
        }));
    }

    pub fn set_emoji_status(&self, custom_emoji_id: i64, expiration_date: i32) {
        self.send_json(json!({
            "@type": "setEmojiStatus",
            "emoji_status": {
                "@type": "emojiStatus",
                "type": {
                    "@type": "emojiStatusTypeCustomEmoji",
                    "custom_emoji_id": custom_emoji_id.to_string()
                },
                "expiration_date": expiration_date
            }
        }));
    }

    pub fn get_ton_wallet_ownership_proof_challenge(&self) {
        self.send_json(json!({
            "@type": "getTonWalletOwnershipProofChallenge",
            "@extra": "ton_proof_challenge"
        }));
    }

    pub fn get_ton_wallet_stake_transaction(&self, amount_nanograms: i64, stake_all: bool) {
        self.send_json(json!({
            "@type": "getTonWalletStakeTransaction",
            "@extra": "ton_stake_tx",
            "amount": amount_nanograms,
            "stake_all": stake_all
        }));
    }

    pub fn get_ton_wallet_unstake_transaction(&self, amount_nanograms: i64, withdraw_all: bool) {
        self.send_json(json!({
            "@type": "getTonWalletUnstakeTransaction",
            "@extra": "ton_unstake_tx",
            "amount": amount_nanograms,
            "withdraw_all": withdraw_all
        }));
    }
}
