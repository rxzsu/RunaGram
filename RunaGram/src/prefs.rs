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
    // ── Local passcode lock (#2) ────────────────────────────────────────────
    #[serde(default)]
    pub passcode_hash: Option<String>,
    #[serde(default = "default_passcode_timeout")]
    pub passcode_timeout_secs: u32,
    // ── Appearance & wallpaper persistence (#3) ─────────────────────────────
    #[serde(default = "default_font_scale")]
    pub font_scale: f32,
    #[serde(default = "default_trackpad_scroll_multiplier")]
    pub trackpad_scroll_multiplier: f32,
    #[serde(default)]
    pub wallpaper_bg_id: Option<i64>,
    #[serde(default)]
    pub wallpaper_fill_rgb: Option<u32>,
    // ── Power saving (#3) ───────────────────────────────────────────────────
    #[serde(default = "yes")]
    pub power_autoplay_gifs: bool,
    #[serde(default = "yes")]
    pub power_autoplay_videos: bool,
    #[serde(default = "yes")]
    pub power_animate_stickers: bool,
    #[serde(default = "yes")]
    pub power_blur_effects: bool,
}

fn default_sidebar_width() -> f32 {
    300.0
}

fn default_passcode_timeout() -> u32 {
    300
}

fn default_font_scale() -> f32 {
    1.0
}

fn default_trackpad_scroll_multiplier() -> f32 {
    1.0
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
            passcode_hash: None,
            passcode_timeout_secs: default_passcode_timeout(),
            font_scale: default_font_scale(),
            trackpad_scroll_multiplier: default_trackpad_scroll_multiplier(),
            wallpaper_bg_id: None,
            wallpaper_fill_rgb: None,
            power_autoplay_gifs: true,
            power_autoplay_videos: true,
            power_animate_stickers: true,
            power_blur_effects: true,
        }
    }
}

impl AppPrefs {
    pub fn chat_row_height(&self) -> f32 {
        match self.chat_density {
            0 => 50.0,
            1 => 64.0,
            2 => 72.0,
            _ => 82.0,
        }
    }

    pub fn chat_avatar_size(&self) -> f32 {
        match self.chat_density {
            0 => 36.0,
            1 => 46.0,
            2 => 50.0,
            _ => 54.0,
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

    pub fn has_passcode(&self) -> bool {
        self.passcode_hash.as_deref().is_some_and(|h| !h.is_empty())
    }

    pub fn verify_passcode(&self, code: &str) -> bool {
        match &self.passcode_hash {
            Some(expected) if !expected.is_empty() => hash_passcode(code) == *expected,
            _ => true,
        }
    }

    pub fn set_passcode(&mut self, code: &str) {
        if code.is_empty() {
            self.passcode_hash = None;
        } else {
            self.passcode_hash = Some(hash_passcode(code));
        }
    }

    pub fn passcode_timeout_label(&self) -> &'static str {
        match self.passcode_timeout_secs {
            0 => "Выкл",
            60 => "1 мин",
            300 => "5 мин",
            900 => "15 мин",
            3600 => "1 час",
            _ => "5 мин",
        }
    }
}

fn hash_passcode(code: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(b"runagram-passcode-v1:");
    h.update(code.as_bytes());
    let digest = h.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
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
