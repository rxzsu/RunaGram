use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

fn yes() -> bool {
    true
}

fn default_accent() -> i32 {
    5
}

fn default_density() -> u8 {
    1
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
    /// 0 = плотно, 1 = обычно, 2 = просторно, 3 = свободно.
    #[serde(default = "default_density")]
    pub chat_density: u8,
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
    #[serde(default = "default_sidebar_width")]
    pub sidebar_width: f32,
}

fn default_sidebar_width() -> f32 {
    300.0
}

impl Default for AppPrefs {
    fn default() -> Self {
        Self {
            show_chat_time: true,
            show_read_ticks: true,
            gift_animations: true,
            chat_density: default_density(),
            show_unread_badges: true,
            show_folders: true,
            online_dot: true,
            accent_color_id: default_accent(),
            notify_private: true,
            notify_groups: false,
            notify_channels: false,
            notify_sound: true,
            sidebar_width: default_sidebar_width(),
        }
    }
}

impl AppPrefs {
    pub fn chat_row_height(&self) -> f32 {
        match self.chat_density {
            0 => 46.0,
            1 => 58.0,
            2 => 68.0,
            _ => 78.0,
        }
    }

    pub fn chat_avatar_size(&self) -> f32 {
        match self.chat_density {
            0 => 32.0,
            1 => 40.0,
            2 => 44.0,
            _ => 48.0,
        }
    }

    pub fn chat_row_gap(&self) -> f32 {
        match self.chat_density {
            0 => 0.0,
            1 => 2.0,
            2 => 5.0,
            _ => 9.0,
        }
    }

    pub fn chat_density_label(&self) -> &'static str {
        match self.chat_density {
            0 => "Плотно",
            1 => "Обычно",
            2 => "Просторно",
            _ => "Свободно",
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
    let mut prefs: AppPrefs = serde_json::from_str(&data).unwrap_or_default();
    prefs.chat_density = prefs.chat_density.min(3);
    // Migrate the old boolean `compact_chats` preference once.
    if let Ok(raw) = serde_json::from_str::<serde_json::Value>(&data)
        && raw.get("chat_density").is_none()
        && raw.get("compact_chats").and_then(|v| v.as_bool()) == Some(true)
    {
        prefs.chat_density = 0;
    }
    prefs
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
