use super::*;

impl State {
    pub fn open_settings(&mut self, tab: SettingsTab) {
        self.settings.open = true;
        self.settings.tab = tab;
        self.settings.status.clear();
        match tab {
            SettingsTab::Root => {
                self.load_account();
                self.load_proxies();
            }
            SettingsTab::Account => self.load_account(),
            SettingsTab::Notifications => self.load_notifs(),
            SettingsTab::Proxy => self.load_proxies(),
            SettingsTab::Chats | SettingsTab::Appearance | SettingsTab::About => {}
        }
    }

    pub fn select_settings_tab(&mut self, tab: SettingsTab) {
        if self.settings.tab != tab {
            self.settings.status.clear();
        }
        self.settings.tab = tab;
        match tab {
            SettingsTab::Account => self.load_account(),
            SettingsTab::Notifications => self.load_notifs(),
            SettingsTab::Proxy => self.load_proxies(),
            SettingsTab::Root | SettingsTab::Chats | SettingsTab::Appearance | SettingsTab::About => {}
        }
    }

    pub fn close_settings(&mut self) {
        self.settings.open = false;
        self.settings.status.clear();
        self.settings.query = TextEdit::new("");
    }

    pub fn load_account(&mut self) {
        self.settings.name_loaded = false;
        self.settings.username_loaded = false;
        self.settings.bio_loaded = false;
        self.settings.birth_loaded = false;
        if let Some(td) = &self.td {
            td.get_me();
        }
    }

    pub fn load_proxies(&mut self) {
        if let Some(td) = &self.td {
            td.get_proxies();
        }
    }

    pub fn load_notifs(&mut self) {
        if let Some(td) = &self.td {
            for scope in NotifScope::ALL {
                td.get_scope_notification_settings(scope);
            }
        }
    }

    fn mutate_notif<F: Fn(&mut ScopeNotif)>(&mut self, scope: NotifScope, f: F) {
        let Some(cur) = self.settings.notifs.get(scope.key()).cloned() else {
            return;
        };
        let mut next = cur;
        f(&mut next);
        self.settings
            .notifs
            .insert(scope.key().to_string(), next.clone());
        if let Some(td) = &self.td {
            td.set_scope_notification_settings(scope, &next);
        }
    }

    pub fn toggle_notif_mute(&mut self, scope: NotifScope) {
        self.mutate_notif(scope, |n| {
            n.mute_for = if n.muted() { 0 } else { 2_147_483_647 };
        });
    }

    pub fn toggle_notif_preview(&mut self, scope: NotifScope) {
        self.mutate_notif(scope, |n| n.show_preview = !n.show_preview);
    }

    pub fn toggle_notif_mentions(&mut self, scope: NotifScope) {
        self.mutate_notif(scope, |n| {
            n.disable_mention_notifications = !n.disable_mention_notifications
        });
    }

    pub fn toggle_notif_pinned(&mut self, scope: NotifScope) {
        self.mutate_notif(scope, |n| {
            n.disable_pinned_message_notifications = !n.disable_pinned_message_notifications
        });
    }

    pub fn toggle_notif_stories(&mut self, scope: NotifScope) {
        self.mutate_notif(scope, |n| {
            n.mute_stories = !n.mute_stories;
            n.use_default_mute_stories = false;
        });
    }

    pub fn toggle_show_chat_time(&mut self) {
        self.prefs.show_chat_time = !self.prefs.show_chat_time;
        let _ = crate::prefs::save_prefs(&self.prefs);
    }

    pub fn toggle_show_read_ticks(&mut self) {
        self.prefs.show_read_ticks = !self.prefs.show_read_ticks;
        let _ = crate::prefs::save_prefs(&self.prefs);
    }

    pub fn toggle_gift_animations(&mut self) {
        self.prefs.gift_animations = !self.prefs.gift_animations;
        let _ = crate::prefs::save_prefs(&self.prefs);
    }

    pub fn toggle_compact_chats(&mut self) {
        self.prefs.compact_chats = !self.prefs.compact_chats;
        let _ = crate::prefs::save_prefs(&self.prefs);
    }

    pub fn toggle_show_unread_badges(&mut self) {
        self.prefs.show_unread_badges = !self.prefs.show_unread_badges;
        let _ = crate::prefs::save_prefs(&self.prefs);
    }

    pub fn toggle_show_folders(&mut self) {
        self.prefs.show_folders = !self.prefs.show_folders;
        let _ = crate::prefs::save_prefs(&self.prefs);
    }

    pub fn toggle_online_dot(&mut self) {
        self.prefs.online_dot = !self.prefs.online_dot;
        let _ = crate::prefs::save_prefs(&self.prefs);
    }

    pub fn save_account(&mut self) {
        let Some(me) = self.settings.me.clone() else {
            return;
        };
        let first = self.settings.first_input.text.trim().to_string();
        let last = self.settings.last_input.text.trim().to_string();
        let username = self
            .settings
            .username_input
            .text
            .trim()
            .trim_start_matches('@')
            .to_string();
        let bio = self.settings.bio_input.text.trim().to_string();
        let current_birth = self
            .profile
            .user_full_profiles
            .get(&me.id)
            .map(|p| p.birthdate.clone())
            .unwrap_or_default();
        let birth_text = self.settings.birth_input.text.trim().to_string();
        let birth_date = match parse_birthdate(&birth_text) {
            Ok(d) => d,
            Err(msg) => {
                self.settings.status = msg;
                return;
            }
        };
        let birth_changed = birth_text != current_birth;
        let current_bio = self
            .profile
            .user_full_profiles
            .get(&me.id)
            .map(|p| p.bio.clone())
            .unwrap_or_default();
        let name_changed = first != me.first_name || last != me.last_name;
        let username_changed = username != me.username;
        let bio_changed = bio != current_bio;
        if !name_changed && !username_changed && !bio_changed && !birth_changed {
            self.settings.status = "Изменений нет".into();
            return;
        }
        if first.is_empty() && last.is_empty() {
            self.settings.status = "Имя не может быть пустым".into();
            return;
        }
        if let Some(td) = &self.td {
            if name_changed {
                td.set_name(&first, &last);
            }
            if username_changed {
                td.set_username(&username);
            }
            if bio_changed {
                td.set_bio(&bio);
            }
            if birth_changed {
                td.set_birthdate_json(birth_json(birth_date));
            }
        }
        if let Some(me) = self.settings.me.as_mut() {
            if name_changed {
                me.first_name = first;
                me.last_name = last;
            }
            if username_changed {
                me.username = username;
            }
        }
        if bio_changed && let Some(info) = self.profile.user_full_profiles.get_mut(&me.id) {
            info.bio = bio;
        }
        if birth_changed && let Some(info) = self.profile.user_full_profiles.get_mut(&me.id) {
            info.birthdate = match birth_date {
                Some((d, m, 0)) => format!("{d:02}.{m:02}"),
                Some((d, m, y)) => format!("{d:02}.{m:02}.{y}"),
                None => String::new(),
            };
            self.settings.birth_input = TextEdit::new(info.birthdate.clone());
        }
        self.settings.status = "Сохранение…".into();
    }

    pub fn disable_proxy(&mut self) {
        if let Some(td) = &self.td {
            td.disable_proxy();
            td.get_proxies();
        }
        self.proxy.status = "Прокси отключён".into();
    }
}


fn parse_birthdate(text: &str) -> Result<Option<(i64, i64, i64)>, String> {
    let t = text.trim();
    if t.is_empty() {
        return Ok(None);
    }
    let parts: Vec<&str> = t.split('.').map(str::trim).collect();
    if parts.len() != 2 && parts.len() != 3 {
        return Err("Дата рождения: формат ДД.ММ.ГГГГ или ДД.ММ".into());
    }
    let day: i64 = parts[0]
        .parse()
        .map_err(|_| "Дата рождения: день должен быть числом".to_string())?;
    let month: i64 = parts[1]
        .parse()
        .map_err(|_| "Дата рождения: месяц должен быть числом".to_string())?;
    let year: i64 = if parts.len() == 3 {
        parts[2]
            .parse()
            .map_err(|_| "Дата рождения: год должен быть числом".to_string())?
    } else {
        0
    };
    let leap = year > 0 && (year % 4 == 0 && (year % 100 != 0 || year % 400 == 0));
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap || year == 0 => 29,
        2 => 28,
        _ => 0,
    };
    if day < 1 || day > max_day || (year != 0 && !(1900..=2100).contains(&year)) {
        return Err("Дата рождения: проверьте день (1–31), месяц (1–12) и год".into());
    }
    Ok(Some((day, month, year)))
}

fn birth_json(date: Option<(i64, i64, i64)>) -> serde_json::Value {
    match date {
        Some((day, month, year)) => serde_json::json!({
            "@type": "birthdate",
            "day": day,
            "month": month,
            "year": year
        }),
        None => serde_json::Value::Null,
    }
}

#[cfg(test)]
mod tests {
    use super::parse_birthdate;

    #[test]
    fn birthdate_formats_and_ranges() {
        assert_eq!(parse_birthdate(""), Ok(None));
        assert_eq!(parse_birthdate(" 09.02.1984 "), Ok(Some((9, 2, 1984))));
        assert_eq!(parse_birthdate("9.2"), Ok(Some((9, 2, 0))));
        assert_eq!(parse_birthdate("29.02.2024"), Ok(Some((29, 2, 2024))));
        assert!(parse_birthdate("29.02.2023").is_err());
        assert!(parse_birthdate("31.04.2000").is_err());
        assert!(parse_birthdate("00.01.2000").is_err());
        assert!(parse_birthdate("1899.01.01").is_err());
        assert!(parse_birthdate("abc").is_err());
    }
}
