use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ProxyType {
    #[default]
    Socks5,
    Http,
    Mtproto,
}

impl ProxyType {
    pub fn label(self) -> &'static str {
        match self {
            ProxyType::Socks5 => "SOCKS5",
            ProxyType::Http => "HTTP",
            ProxyType::Mtproto => "MTProto",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxySettings {
    #[serde(rename = "type", default)]
    pub proxy_type: ProxyType,
    #[serde(default)]
    pub server: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    #[serde(default)]
    pub secret: String,
}

fn default_port() -> u16 {
    1080
}

impl Default for ProxySettings {
    fn default() -> Self {
        Self {
            proxy_type: ProxyType::Socks5,
            server: String::new(),
            port: default_port(),
            username: String::new(),
            password: String::new(),
            secret: String::new(),
        }
    }
}

pub fn user_data_root() -> PathBuf {
    crate::paths::user_data_root()
}

pub fn proxy_settings_path() -> PathBuf {
    user_data_root().join("proxy.json")
}

pub fn load_proxy_settings() -> ProxySettings {
    let path = proxy_settings_path();
    let Ok(data) = fs::read_to_string(path) else {
        return ProxySettings::default();
    };
    serde_json::from_str(&data).unwrap_or_default()
}

pub fn save_proxy_settings(settings: &ProxySettings) -> Result<(), String> {
    let dir = user_data_root();
    fs::create_dir_all(&dir)
        .map_err(|e| format!("Не удалось создать папку данных {}: {e}", dir.display()))?;
    let data =
        serde_json::to_string_pretty(settings).map_err(|e| format!("Ошибка сериализации: {e}"))?;
    fs::write(proxy_settings_path(), data).map_err(|e| {
        format!(
            "Не удалось сохранить настройки прокси в {}: {e}",
            proxy_settings_path().display()
        )
    })
}
