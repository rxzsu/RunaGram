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

    pub fn get_proxies(&self) {
        self.send_json(json!({
            "@type": "getProxies",
            "@extra": "proxies"
        }));
    }

    pub fn disable_proxy(&self) {
        self.send_json(json!({
            "@type": "disableProxy",
            "@extra": "disableProxy"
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
