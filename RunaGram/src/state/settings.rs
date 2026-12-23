use super::*;

impl State {
    pub fn open_settings(&mut self, tab: SettingsTab) {
        self.settings.open = true;
        self.settings.tab = tab;
        self.settings.nav_back = false;
        self.settings.status.clear();
        match tab {
            SettingsTab::Account => self.load_account(),
            SettingsTab::Notifications => self.load_notifs(),
            SettingsTab::Proxy => self.load_proxies(),
            SettingsTab::Root | SettingsTab::Appearance | SettingsTab::About => {}
        }
    }

    /// iOS-style push navigation from the root list to a subpage.
    pub fn settings_nav(&mut self, tab: SettingsTab) {
        self.settings.tab = tab;
        self.settings.nav_back = false;
        self.settings.status.clear();
        match tab {
            SettingsTab::Account => self.load_account(),
            SettingsTab::Notifications => self.load_notifs(),
            SettingsTab::Proxy => self.load_proxies(),
            SettingsTab::Root | SettingsTab::Appearance | SettingsTab::About => {}
        }
    }

    /// iOS-style back navigation from a subpage to the root list.
    pub fn settings_back(&mut self) {
        self.settings.tab = SettingsTab::Root;
        self.settings.nav_back = true;
        self.settings.status.clear();
    }

    pub fn close_settings(&mut self) {
        self.settings.open = false;
        self.settings.status.clear();
    }

    pub fn load_account(&mut self) {
        self.settings.name_loaded = false;
        self.settings.username_loaded = false;
        self.settings.bio_loaded = false;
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

    pub fn toggle_notif_mute(&mut self, scope: NotifScope) {
        let Some(cur) = self.settings.notifs.get(scope.key()).cloned() else {
            return;
        };
        let mut next = cur.clone();
        next.mute_for = if cur.muted() { 0 } else { 2_147_483_647 };
        self.settings
            .notifs
            .insert(scope.key().to_string(), next.clone());
        if let Some(td) = &self.td {
            td.set_scope_notification_settings(scope, &next);
        }
    }

    pub fn toggle_notif_preview(&mut self, scope: NotifScope) {
        let Some(cur) = self.settings.notifs.get(scope.key()).cloned() else {
            return;
        };
        let mut next = cur.clone();
        next.show_preview = !cur.show_preview;
        self.settings
            .notifs
            .insert(scope.key().to_string(), next.clone());
        if let Some(td) = &self.td {
            td.set_scope_notification_settings(scope, &next);
        }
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
        let current_bio = self
            .profile
            .user_full_profiles
            .get(&me.id)
            .map(|p| p.bio.clone())
            .unwrap_or_default();
        let name_changed = first != me.first_name || last != me.last_name;
        let username_changed = username != me.username;
        let bio_changed = bio != current_bio;
        if !name_changed && !username_changed && !bio_changed {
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
