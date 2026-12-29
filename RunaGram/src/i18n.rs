//! Lightweight TDLib-backed localization store.
//!
//! Fetches strings from TDLib's `tdesktop` localization target via
//! `synchronizeLanguagePack` + `getLanguagePackStrings` and listens to live
//! `updateLanguagePackStrings` updates. When a key hasn't arrived yet, the
//! Russian fallback string is returned immediately.

use std::collections::HashMap;

#[derive(Debug, Default, Clone)]
pub struct I18n {
    pub lang_id: String,
    strings: HashMap<String, String>,
}

impl I18n {
    pub fn apply(&mut self, entries: Vec<(String, String)>) {
        for (k, v) in entries {
            if v.is_empty() {
                self.strings.remove(&k);
            } else {
                self.strings.insert(k, v);
            }
        }
    }

    pub fn set_lang(&mut self, lang_id: String) {
        if self.lang_id != lang_id {
            self.lang_id = lang_id;
            self.strings.clear();
        }
    }

    /// Returns the localized TDLib string for `key`, or `fallback` if missing.
    pub fn tr(&self, key: &str, fallback: &str) -> String {
        self.strings
            .get(key)
            .filter(|v| !v.is_empty())
            .cloned()
            .unwrap_or_else(|| fallback.to_string())
    }
}

/// Core `tdesktop` language pack keys used across RunaGram UI.
pub const CORE_KEYS: &[&str] = &[
    "lng_menu_settings",
    "lng_dlg_filter",
    "lng_filters_all",
    "lng_settings_section_privacy",
    "lng_settings_section_devices",
    "lng_settings_section_chat_settings",
    "lng_settings_section_notify",
    "lng_settings_section_advanced",
    "lng_settings_my_account",
    "lng_settings_appearance",
    "lng_settings_proxy",
    "lng_settings_about",
    "lng_context_reply_msg",
    "lng_context_copy_text",
    "lng_context_copy_link",
    "lng_context_forward_msg",
    "lng_context_edit_msg",
    "lng_context_pin_msg",
    "lng_context_delete_msg",
    "lng_context_pin_to_top",
    "lng_context_unpin_from_top",
    "lng_context_mute",
    "lng_context_unmute",
    "lng_context_mark_unread",
    "lng_context_mark_read",
    "lng_archived_add",
    "lng_archived_remove",
    "lng_profile_clear_history",
    "lng_profile_delete_conversation",
    "lng_send_button",
];
