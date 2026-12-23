use super::*;

impl State {
    pub fn open_settings(&mut self, tab: SettingsTab) {
        self.settings.open = true;
        self.settings.tab = tab;
        self.settings.status.clear();
        if tab == SettingsTab::Account {
            self.load_account();
        }
    }

    pub fn close_settings(&mut self) {
        self.settings.open = false;
        self.settings.status.clear();
    }

    pub fn load_account(&mut self) {
        self.settings.name_loaded = false;
        self.settings.bio_loaded = false;
        if let Some(td) = &self.td {
            td.get_me();
        }
    }

    pub fn save_account(&mut self) {
        let Some(me) = self.settings.me.clone() else {
            return;
        };
        let full = self.settings.name_input.text.trim().to_string();
        let (first, last) = match full.split_once(' ') {
            Some((f, l)) => (f.trim().to_string(), l.trim().to_string()),
            None => (full.clone(), String::new()),
        };
        let bio = self.settings.bio_input.text.trim().to_string();
        let current_bio = self
            .profile
            .user_full_profiles
            .get(&me.id)
            .map(|p| p.bio.clone())
            .unwrap_or_default();
        let name_changed = first != me.first_name || last != me.last_name;
        let bio_changed = bio != current_bio;
        if !name_changed && !bio_changed {
            self.settings.status = "Изменений нет".into();
            return;
        }
        if let Some(td) = &self.td {
            if name_changed {
                td.set_name(&first, &last);
            }
            if bio_changed {
                td.set_bio(&bio);
            }
        }
        if name_changed && let Some(me) = self.settings.me.as_mut() {
            me.first_name = first;
            me.last_name = last;
        }
        if bio_changed && let Some(info) = self.profile.user_full_profiles.get_mut(&me.id) {
            info.bio = bio;
        }
        self.settings.status = "Сохранение…".into();
    }

    pub fn disable_proxy(&mut self) {
        if let Some(td) = &self.td {
            td.disable_proxy();
        }
        self.proxy.status = "Прокси отключён".into();
    }
}
