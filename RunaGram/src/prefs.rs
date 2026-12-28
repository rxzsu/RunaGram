use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

fn yes() -> bool {
    true
}

fn default_accent() -> i32 {
    5
}

/// Local app preferences persisted to `prefs.json` in the user data directory.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppPrefs {
    #[serde(default = "yes")]
    pub show_chat_time: bool,
    #[serde(default = "yes")]
    pub show_read_ticks: bool,
    #[serde(default = "yes")]
    pub gift_animations: bool,
    #[serde(default)]
    pub compact_chats: bool,
    #[serde(default = "yes")]
    pub show_unread_badges: bool,
    #[serde(default = "yes")]
    pub show_folders: bool,
    #[serde(default = "yes")]
    pub online_dot: bool,
    #[serde(default = "default_accent")]
    pub accent_color_id: i32,
    #[serde(default = "yes")]
    pub notify_private: bool,
    #[serde(default)]
    pub notify_groups: bool,
    #[serde(default)]
    pub notify_channels: bool,
    #[serde(default = "yes")]
    pub notify_sound: bool,
}

impl Default for AppPrefs {
    fn default() -> Self {
        Self {
            show_chat_time: true,
            show_read_ticks: true,
            gift_animations: true,
            compact_chats: false,
            show_unread_badges: true,
            show_folders: true,
            online_dot: true,
            accent_color_id: default_accent(),
            notify_private: true,
            notify_groups: false,
            notify_channels: false,
            notify_sound: true,
        }
    }
}

pub fn prefs_path() -> PathBuf {
    crate::paths::user_data_root().join("prefs.json")
}

pub fn load_prefs() -> AppPrefs {
    let Ok(data) = fs::read_to_string(prefs_path()) else {
        return AppPrefs::default();
    };
    serde_json::from_str(&data).unwrap_or_default()
}

pub fn save_prefs(prefs: &AppPrefs) -> Result<(), String> {
    let dir = crate::paths::user_data_root();
    fs::create_dir_all(&dir)
        .map_err(|e| format!("Не удалось создать папку настроек {}: {e}", dir.display()))?;
    let data =
        serde_json::to_string_pretty(prefs).map_err(|e| format!("Ошибка сериализации: {e}"))?;
    fs::write(prefs_path(), data).map_err(|e| {
        format!(
            "Не удалось сохранить настройки в {}: {e}",
            prefs_path().display()
        )
    })
}
