use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Persisted metadata for one Telegram account (no secrets, no session data).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AccountRecord {
    pub id: u64,
    pub slot: u32,
    #[serde(default)]
    pub first_name: String,
    #[serde(default)]
    pub last_name: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub phone: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountsFile {
    #[serde(default)]
    pub accounts: Vec<AccountRecord>,
    #[serde(default)]
    pub active_id: u64,
    #[serde(default = "default_next_slot")]
    pub next_slot: u32,
}

fn default_next_slot() -> u32 {
    1
}

impl Default for AccountsFile {
    fn default() -> Self {
        Self {
            accounts: Vec::new(),
            active_id: 0,
            next_slot: default_next_slot(),
        }
    }
}

pub fn accounts_path() -> PathBuf {
    crate::paths::user_data_root().join("runa_accounts.json")
}

pub fn load_accounts() -> AccountsFile {
    let Ok(data) = fs::read_to_string(accounts_path()) else {
        return AccountsFile::default();
    };
    let mut file: AccountsFile = serde_json::from_str(&data).unwrap_or_default();
    if file.next_slot == 0 {
        file.next_slot = file
            .accounts
            .iter()
            .map(|a| a.slot)
            .max()
            .map(|m| m + 1)
            .unwrap_or(1);
    }
    file
}

pub fn save_accounts(file: &AccountsFile) -> Result<(), String> {
    let dir = crate::paths::user_data_root();
    fs::create_dir_all(&dir)
        .map_err(|e| format!("Не удалось создать папку данных {}: {e}", dir.display()))?;
    let data = serde_json::to_string_pretty(file)
        .map_err(|e| format!("Ошибка сериализации accounts.json: {e}"))?;
    fs::write(accounts_path(), data).map_err(|e| {
        format!(
            "Не удалось сохранить список аккаунтов в {}: {e}",
            accounts_path().display()
        )
    })
}
