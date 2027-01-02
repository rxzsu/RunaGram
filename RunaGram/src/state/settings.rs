use super::*;

impl State {
    pub fn open_settings(&mut self, tab: SettingsTab) {
        self.settings.open = true;
        // `Root` is navigation-only in the split view; land on Account.
        self.settings.tab = if tab == SettingsTab::Root {
            SettingsTab::Account
        } else {
            tab
        };
        self.settings.status.clear();
        self.settings.confirm = None;
        match tab {
            SettingsTab::Root => {
                self.load_account();
                self.load_proxies();
                self.load_stars();
            }
            SettingsTab::Account => self.load_account(),
            SettingsTab::Privacy => self.load_privacy(),
            SettingsTab::Devices => self.load_devices(),
            SettingsTab::Notifications => self.load_notifs(),
            SettingsTab::Chats => self.load_chats_settings(),
            SettingsTab::Appearance => self.load_appearance_settings(),
            SettingsTab::Data => self.load_data(),
            SettingsTab::Stars => self.load_stars(),
            SettingsTab::Proxy => self.load_proxies(),
            SettingsTab::About => {}
        }
    }

    pub fn select_settings_tab(&mut self, tab: SettingsTab) {
        if self.settings.tab != tab {
            self.settings.status.clear();
            self.settings.confirm = None;
            self.settings.delete_password = TextEdit::new("");
        }
        self.settings.tab = tab;
        match tab {
            SettingsTab::Account => self.load_account(),
            SettingsTab::Privacy => self.load_privacy(),
            SettingsTab::Devices => self.load_devices(),
            SettingsTab::Notifications => self.load_notifs(),
            SettingsTab::Chats => self.load_chats_settings(),
            SettingsTab::Appearance => self.load_appearance_settings(),
            SettingsTab::Data => self.load_data(),
            SettingsTab::Stars => self.load_stars(),
            SettingsTab::Proxy => self.load_proxies(),
            SettingsTab::Root | SettingsTab::About => {}
        }
    }

    pub fn close_settings(&mut self) {
        self.settings.open = false;
        self.settings.status.clear();
        self.settings.query = TextEdit::new("");
        self.settings.confirm = None;
        self.settings.delete_password = TextEdit::new("");
    }

    pub fn persist_prefs(&mut self) {
        if let Err(err) = crate::prefs::save_prefs(&self.prefs) {
            self.settings.status = err;
        }
    }

    pub fn load_account(&mut self) {
        self.settings.name_loaded = false;
        self.settings.username_loaded = false;
        self.settings.bio_loaded = false;
        self.settings.birth_loaded = false;
        if let Some(td) = &self.td {
            td.get_me();
            td.get_business_chat_links();
        }
    }

    pub fn load_proxies(&mut self) {
        if let Some(td) = &self.td {
            td.get_proxies();
        }
        self.load_option("prefer_ipv6");
        self.load_option("use_pfs");
        self.load_option("use_quick_ack");
    }

    pub fn load_notifs(&mut self) {
        if let Some(td) = &self.td {
            for scope in NotifScope::ALL {
                td.get_scope_notification_settings(scope);
            }
        }
        if let Some(td) = &self.td {
            td.get_saved_notification_sounds();
        }
        self.load_option("disable_contact_registered_notifications");
        self.load_option("disable_sent_scheduled_message_notifications");
        self.load_option("ignore_default_disable_notification");
    }

    pub fn set_profile_photo(&mut self, path: &std::path::Path) {
        if let Some(td) = &self.td {
            td.set_profile_photo(path);
        }
        self.settings.status = "Загрузка фото…".into();
    }

    pub fn set_accent(&mut self, id: i32) {
        let rgb = if (0..=6).contains(&id) {
            accent_rgb(id)
        } else {
            self.settings
                .custom_accents
                .iter()
                .find(|c| c.id == id)
                .map(|c| c.rgb)
                .unwrap_or_else(|| accent_rgb(5))
        };
        self.prefs.accent_color_id = id;
        self.persist_prefs();
        set_accent_rgb(rgb);
        if let Some(td) = &self.td {
            td.set_accent_color(id);
        }
        self.settings.status = "Сохранение…".into();
    }

    pub fn request_confirm(&mut self, c: SettingsConfirm) {
        self.settings.confirm = Some(c);
        self.settings.status = match c {
            SettingsConfirm::Logout => "Подтвердите выход из аккаунта".into(),
            SettingsConfirm::DeleteAccount => "Подтвердите удаление аккаунта".into(),
        };
    }

    pub fn cancel_confirm(&mut self) {
        self.settings.confirm = None;
        self.settings.status.clear();
        self.settings.delete_password = TextEdit::new("");
    }

    pub fn logout(&mut self) {
        if let Some(a) = self.accounts.get_mut(self.active) {
            a.pending_remove = true;
        }
        if let Some(td) = &self.td {
            td.log_out();
        }
        self.settings.confirm = None;
        self.settings.status = "Выход…".into();
    }

    pub fn delete_account(&mut self) {
        let password = self.settings.delete_password.text.clone();
        if let Some(a) = self.accounts.get_mut(self.active) {
            a.pending_remove = true;
        }
        if let Some(td) = &self.td {
            td.delete_account(&password);
        }
        self.settings.confirm = None;
        self.settings.status = "Удаление аккаунта…".into();
    }

    pub fn cycle_notif_sound(&mut self, scope: NotifScope, story: bool) {
        let Some(cur) = self.settings.notifs.get(scope.key()).cloned() else {
            return;
        };
        let mut options: Vec<i64> = vec![-1, 0];
        for snd in &self.settings.sounds {
            options.push(snd.id);
        }
        let cur_id = if story {
            cur.story_sound_id
        } else {
            cur.sound_id
        };
        let idx = options.iter().position(|&x| x == cur_id).unwrap_or(0);
        let next = options[(idx + 1) % options.len()];
        self.mutate_notif(scope, |n| {
            if story {
                n.story_sound_id = next;
            } else {
                n.sound_id = next;
            }
        });
        self.settings.status = "Сохранение…".into();
    }

    pub fn load_privacy(&mut self) {
        self.settings.read_date_loaded = false;
        self.settings.new_chats_loaded = false;
        self.settings.account_ttl_loaded = false;
        self.settings.blocked_senders_loaded = false;
        self.settings.connected_websites_loaded = false;
        if let Some(td) = &self.td {
            for kind in PrivacyKind::ALL {
                td.get_privacy_rules(kind);
            }
            td.get_read_date_privacy();
            td.get_new_chat_privacy();
            td.get_account_ttl();
            td.get_password_state();
            td.get_blocked_message_senders();
            td.get_connected_websites();
        }
    }

    pub fn disconnect_website(&mut self, website_id: i64) {
        if let Some(td) = &self.td {
            td.disconnect_website(website_id);
        }
        self.settings.status = "Отключение сайта…".into();
    }

    pub fn disconnect_all_websites(&mut self) {
        if let Some(td) = &self.td {
            td.disconnect_all_websites();
        }
        self.settings.status = "Отключение сайтов…".into();
    }

    pub fn set_recovery_email(&mut self) {
        let password = self.settings.email_password_input.text.trim().to_string();
        let email = self.settings.email_address_input.text.trim().to_string();
        if !email.contains('@') {
            self.settings.status = "Укажите корректный адрес почты".into();
            return;
        }
        if let Some(td) = &self.td {
            td.set_recovery_email_address(&password, &email);
        }
        self.settings.email_editor_open = false;
        self.settings.email_password_input = TextEdit::new("");
        self.settings.email_address_input = TextEdit::new("");
        self.settings.status = "Сохранение почты…".into();
    }

    pub fn apply_2fa_password(&mut self) {
        let old = self.settings.pw_old_input.text.trim().to_string();
        let new = self.settings.pw_new_input.text.trim().to_string();
        let hint = self.settings.pw_hint_input.text.trim().to_string();
        if !new.is_empty() && new.len() < 6 {
            self.settings.status = "Пароль должен быть не короче 6 символов".into();
            return;
        }
        if let Some(td) = &self.td {
            td.set_password(&old, &new, &hint);
        }
        self.settings.pw_editor_open = false;
        self.settings.pw_old_input = TextEdit::new("");
        self.settings.pw_new_input = TextEdit::new("");
        self.settings.pw_hint_input = TextEdit::new("");
        self.settings.status = if new.is_empty() {
            "Отключение пароля…".into()
        } else {
            "Установка пароля…".into()
        };
    }

    pub fn load_devices(&mut self) {
        if let Some(td) = &self.td {
            td.get_active_sessions();
        }
    }

    pub fn load_chats_settings(&mut self) {
        self.settings.archive_loaded = false;
        self.settings.auto_delete_loaded = false;
        if let Some(td) = &self.td {
            td.get_archive_settings();
            td.get_default_auto_delete();
        }
        self.load_option("disable_top_chats");
    }

    pub fn load_appearance_settings(&mut self) {
        self.load_option("disable_animated_emoji");
        if self.settings.language_packs.is_empty()
            && let Some(td) = &self.td
        {
            td.get_localization_target_info(false);
        }
    }

    pub fn load_stars(&mut self) {
        let dir = self.settings.star_filter;
        if let Some(me_id) = self.settings.me.as_ref().map(|m| m.id)
            && let Some(td) = &self.td
        {
            td.get_star_transactions(me_id, dir, 50);
            td.get_star_subscriptions();
        }
    }

    pub fn set_star_filter(&mut self, dir: u8) {
        self.settings.star_filter = dir;
        self.settings.star_txs_loaded = false;
        if let Some(me_id) = self.settings.me.as_ref().map(|m| m.id)
            && let Some(td) = &self.td
        {
            td.get_star_transactions(me_id, dir, 50);
        }
    }

    pub fn load_data(&mut self) {
        self.settings.auto_download_loaded = false;
        self.settings.autosave_loaded = false;
        if let Some(td) = &self.td {
            td.get_auto_download_presets();
            td.get_autosave_settings();
            td.get_network_statistics(false);
        }
        self.load_option("use_storage_optimizer");
        self.load_option("disable_persistent_network_statistics");
    }

    fn load_option(&mut self, name: &str) {
        if let Some(td) = &self.td {
            td.get_option_bool(name);
        }
    }

    pub fn set_privacy(&mut self, kind: PrivacyKind, mode: PrivacyMode) {
        if mode == PrivacyMode::Custom {
            return;
        }
        self.settings
            .privacy
            .insert(kind.key().to_string(), mode);
        if let Some(td) = &self.td {
            td.set_privacy_rules(kind, mode);
        }
        self.settings.status = "Сохранение…".into();
    }

    pub fn toggle_read_date(&mut self) {
        let next = !self.settings.read_date;
        self.settings.read_date = next;
        if let Some(td) = &self.td {
            td.set_read_date_privacy(next);
        }
        self.settings.status = "Сохранение…".into();
    }

    pub fn toggle_new_chats(&mut self) {
        let next = !self.settings.allow_new_chats;
        self.settings.allow_new_chats = next;
        let paid = if next { self.settings.paid_stars } else { 0 };
        if let Some(td) = &self.td {
            td.set_new_chat_privacy(next, paid);
        }
        self.settings.status = "Сохранение…".into();
    }

    pub fn cycle_account_ttl(&mut self) {
        const PRESETS: [i64; 5] = [30, 90, 180, 365, 730];
        let cur = self.settings.account_ttl_days;
        let idx = PRESETS.iter().position(|&d| d == cur).unwrap_or(2);
        let next = PRESETS[(idx + 1) % PRESETS.len()];
        self.settings.account_ttl_days = next;
        if let Some(td) = &self.td {
            td.set_account_ttl(next);
        }
        self.settings.status = "Сохранение…".into();
    }

    pub fn cycle_inactive_ttl(&mut self) {
        const PRESETS: [i32; 4] = [30, 90, 180, 365];
        let cur = self.settings.inactive_ttl_days;
        let idx = PRESETS.iter().position(|&d| d == cur).unwrap_or(2);
        let next = PRESETS[(idx + 1) % PRESETS.len()];
        self.settings.inactive_ttl_days = next;
        if let Some(td) = &self.td {
            td.set_inactive_session_ttl(next);
        }
        self.settings.status = "Сохранение…".into();
    }

    pub fn terminate_session(&mut self, session_id: i64) {
        if let Some(td) = &self.td {
            td.terminate_session(session_id);
        }
        self.settings.status = "Завершение сеанса…".into();
    }

    pub fn terminate_other_sessions(&mut self) {
        if let Some(td) = &self.td {
            td.terminate_all_other_sessions();
        }
        self.settings.status = "Завершение сеансов…".into();
    }

    pub fn toggle_session_calls(&mut self, session_id: i64) {
        let Some(sess) = self.settings.sessions.iter_mut().find(|x| x.id == session_id) else {
            return;
        };
        let next = !sess.can_accept_calls;
        sess.can_accept_calls = next;
        if let Some(td) = &self.td {
            td.toggle_session_can_accept_calls(session_id, next);
        }
        self.settings.status = "Сохранение…".into();
    }

    pub fn toggle_session_secret_chats(&mut self, session_id: i64) {
        let Some(sess) = self.settings.sessions.iter_mut().find(|x| x.id == session_id) else {
            return;
        };
        let next = !sess.can_accept_secret_chats;
        sess.can_accept_secret_chats = next;
        if let Some(td) = &self.td {
            td.toggle_session_can_accept_secret_chats(session_id, next);
        }
        self.settings.status = "Сохранение…".into();
    }

    pub fn toggle_folder_tags(&mut self) {
        let next = !self.settings.folder_tags_enabled;
        self.settings.folder_tags_enabled = next;
        if let Some(td) = &self.td {
            td.toggle_chat_folder_tags(next);
        }
        self.settings.status = "Сохранение…".into();
    }

    pub fn reset_all_notifs(&mut self) {
        if let Some(td) = &self.td {
            td.reset_all_notification_settings();
            for scope in NotifScope::ALL {
                td.get_scope_notification_settings(scope);
            }
        }
        self.settings.status = "Сброс уведомлений…".into();
    }

    pub fn toggle_autosave_photos(&mut self, scope: AutosaveScope) {
        let snap = {
            let s = self.settings.autosave.get_mut(scope);
            s.autosave_photos = !s.autosave_photos;
            s.clone()
        };
        if let Some(td) = &self.td {
            td.set_autosave_settings(scope, &snap);
        }
        self.settings.status = "Сохранение…".into();
    }

    pub fn toggle_autosave_videos(&mut self, scope: AutosaveScope) {
        let snap = {
            let s = self.settings.autosave.get_mut(scope);
            s.autosave_videos = !s.autosave_videos;
            s.clone()
        };
        if let Some(td) = &self.td {
            td.set_autosave_settings(scope, &snap);
        }
        self.settings.status = "Сохранение…".into();
    }

    pub fn cycle_autosave_video_size(&mut self, scope: AutosaveScope) {
        const P: [i64; 5] = [5, 10, 20, 50, 100];
        let snap = {
            let s = self.settings.autosave.get_mut(scope);
            let cur_mb = s.max_video_file_size / (1024 * 1024);
            let idx = P.iter().position(|&x| x == cur_mb).unwrap_or(1);
            s.max_video_file_size = P[(idx + 1) % P.len()] * 1024 * 1024;
            s.clone()
        };
        if let Some(td) = &self.td {
            td.set_autosave_settings(scope, &snap);
        }
        self.settings.status = "Сохранение…".into();
    }

    pub fn clear_autosave_exceptions(&mut self) {
        self.settings.autosave.exceptions_count = 0;
        if let Some(td) = &self.td {
            td.clear_autosave_settings_exceptions();
        }
        self.settings.status = "Очистка исключений…".into();
    }

    pub fn cycle_autodl_bitrate(&mut self, preset: NetPreset) {
        const P: [i32; 4] = [0, 750_000, 1_500_000, 3_000_000];
        let snap = {
            let dl = self.settings.auto_download.get_mut(preset);
            let idx = P
                .iter()
                .position(|&x| x == dl.video_upload_bitrate)
                .unwrap_or(0);
            dl.video_upload_bitrate = P[(idx + 1) % P.len()];
            dl.clone()
        };
        if let Some(td) = &self.td {
            td.set_auto_download(preset, &snap);
        }
        self.settings.status = "Сохранение…".into();
    }

    pub fn refresh_network_stats(&mut self) {
        if let Some(td) = &self.td {
            td.get_network_statistics(false);
        }
    }

    pub fn reset_network_stats(&mut self) {
        if let Some(td) = &self.td {
            td.reset_network_statistics();
            td.get_network_statistics(false);
        }
        self.settings.network_stats = None;
        self.settings.status = "Статистика сети сброшена".into();
    }

    // ── Privacy exceptions & blacklist unblock (#1) ─────────────────────────
    pub fn unblock_sender(&mut self, is_user: bool, id: i64) {
        self.settings
            .blocked_senders
            .retain(|b| !(b.is_user == is_user && b.id == id));
        if let Some(td) = &self.td {
            td.set_message_sender_blocked(is_user, id, false);
        }
        self.settings.status = "Пользователь разблокирован".into();
    }

    pub fn cycle_paid_message_stars(&mut self) {
        const P: [i64; 6] = [0, 5, 10, 25, 50, 100];
        let cur = self.settings.paid_stars;
        let idx = P.iter().position(|&x| x == cur).unwrap_or(0);
        let next = P[(idx + 1) % P.len()];
        self.settings.paid_stars = next;
        if let Some(td) = &self.td {
            td.set_new_chat_privacy(self.settings.allow_new_chats, next);
        }
        self.settings.status = "Сохранение…".into();
    }

    pub fn toggle_privacy_exception_flag(&mut self, kind: PrivacyKind, is_premium: bool) {
        let key = kind.key().to_string();
        let mode = self
            .settings
            .privacy
            .get(&key)
            .copied()
            .unwrap_or(PrivacyMode::Contacts);
        let exc = {
            let e = self
                .settings
                .privacy_exceptions
                .entry(key)
                .or_default();
            if is_premium {
                e.allow_premium = !e.allow_premium;
            } else {
                e.allow_bots = !e.allow_bots;
            }
            e.clone()
        };
        if let Some(td) = &self.td {
            td.set_privacy_rules_with_exceptions(kind, mode, &exc);
        }
        self.settings.status = "Сохранение…".into();
    }

    // ── Local passcode lock (#2) ────────────────────────────────────────────
    pub fn apply_local_passcode(&mut self) {
        let old = self.settings.passcode_old_input.text.trim().to_string();
        let new = self.settings.passcode_new_input.text.trim().to_string();
        if self.prefs.has_passcode() && !self.prefs.verify_passcode(&old) {
            self.settings.status = "Неверный текущий код-пароль".into();
            return;
        }
        if !new.is_empty() && new.len() < 4 {
            self.settings.status = "Код-пароль должен быть не короче 4 символов".into();
            return;
        }
        self.prefs.set_passcode(&new);
        self.persist_prefs();
        self.settings.passcode_editor_open = false;
        self.settings.passcode_old_input = TextEdit::new("");
        self.settings.passcode_new_input = TextEdit::new("");
        self.settings.status = if new.is_empty() {
            "Локальный код-пароль отключён".into()
        } else {
            "Локальный код-пароль сохранён".into()
        };
    }

    pub fn cycle_passcode_timeout(&mut self) {
        const P: [u32; 5] = [0, 60, 300, 900, 3600];
        let idx = P
            .iter()
            .position(|&x| x == self.prefs.passcode_timeout_secs)
            .unwrap_or(2);
        self.prefs.passcode_timeout_secs = P[(idx + 1) % P.len()];
        self.persist_prefs();
    }

    pub fn lock_app_now(&mut self) {
        if self.prefs.has_passcode() {
            self.settings.passcode_locked = true;
            self.settings.passcode_unlock_input = TextEdit::new("");
            self.settings.passcode_unlock_error.clear();
        }
    }

    pub fn try_unlock_passcode(&mut self) {
        let code = self.settings.passcode_unlock_input.text.trim().to_string();
        if self.prefs.verify_passcode(&code) {
            self.settings.passcode_locked = false;
            self.settings.passcode_unlock_input = TextEdit::new("");
            self.settings.passcode_unlock_error.clear();
        } else {
            self.settings.passcode_unlock_error = "Неверный код-пароль".into();
        }
    }

    // ── Appearance & power saving (#3) ──────────────────────────────────────
    pub fn cycle_font_scale(&mut self) {
        const P: [f32; 4] = [0.9, 1.0, 1.1, 1.25];
        let idx = P
            .iter()
            .position(|&x| (x - self.prefs.font_scale).abs() < 0.02)
            .unwrap_or(1);
        self.prefs.font_scale = P[(idx + 1) % P.len()];
        self.persist_prefs();
    }

    pub fn select_wallpaper(&mut self, bg_id: i64, path: Option<PathBuf>, fill_rgb: Option<u32>) {
        self.media.default_wallpaper_path = path;
        self.media.default_wallpaper_rgb = fill_rgb;
        self.prefs.wallpaper_bg_id = Some(bg_id);
        self.prefs.wallpaper_fill_rgb = fill_rgb;
        self.persist_prefs();
        if let Some(td) = &self.td {
            td.set_default_background_remote(bg_id, fill_rgb, true);
        }
        self.settings.status = "Обои обновлены".into();
    }

    // ── Folders management (#4) ─────────────────────────────────────────────
    pub fn open_folder_editor(&mut self, folder_id: i32) {
        if let Some(td) = &self.td {
            td.get_chat_folder(folder_id);
            td.get_chat_folder_invite_links(folder_id);
        } else if let Some(f) = self.sidebar.folders.iter().find(|x| x.id == folder_id) {
            self.settings.folder_edit_name = TextEdit::new(f.title.clone());
            self.settings.folder_edit = Some(crate::tdlib::ChatFolderEdit {
                id: f.id,
                title: f.title.clone(),
                include_contacts: true,
                include_non_contacts: true,
                include_groups: true,
                include_channels: true,
                exclude_archived: true,
                ..Default::default()
            });
        }
    }

    pub fn save_folder_edit(&mut self) {
        let Some(mut f) = self.settings.folder_edit.clone() else {
            return;
        };
        let title = self.settings.folder_edit_name.text.trim().to_string();
        if title.is_empty() {
            self.settings.status = "Название папки не может быть пустым".into();
            return;
        }
        f.title = title.clone();
        if let Some(item) = self.sidebar.folders.iter_mut().find(|x| x.id == f.id) {
            item.title = title;
        }
        if let Some(td) = &self.td {
            td.edit_chat_folder(&f);
        }
        self.settings.folder_edit = None;
        self.settings.status = "Папка сохранена".into();
    }

    pub fn move_folder(&mut self, folder_id: i32, dir: i32) {
        let Some(idx) = self.sidebar.folders.iter().position(|f| f.id == folder_id) else {
            return;
        };
        let next = (idx as i32 + dir).clamp(0, (self.sidebar.folders.len() as i32) - 1) as usize;
        if next == idx {
            return;
        }
        self.sidebar.folders.swap(idx, next);
        let ids: Vec<i32> = self.sidebar.folders.iter().map(|f| f.id).collect();
        if let Some(td) = &self.td {
            td.reorder_chat_folders(&ids);
        }
    }

    pub fn create_folder_invite_link(&mut self, folder_id: i32, name: String) {
        let chat_ids = self
            .settings
            .folder_edit
            .as_ref()
            .filter(|f| f.id == folder_id)
            .map(|f| f.included_chat_ids.clone())
            .unwrap_or_default();
        if let Some(td) = &self.td {
            td.create_chat_folder_invite_link(folder_id, &name, &chat_ids);
        }
        self.settings.status = "Создание ссылки…".into();
    }

    // ── Collectible usernames (#6) ──────────────────────────────────────────
    pub fn toggle_username_active(&mut self, username: String, make_active: bool) {
        if let Some(me) = self.settings.me.as_mut() {
            if make_active {
                me.disabled_usernames.retain(|u| u != &username);
                if !me.active_usernames.contains(&username) {
                    me.active_usernames.push(username.clone());
                }
            } else {
                me.active_usernames.retain(|u| u != &username);
                if !me.disabled_usernames.contains(&username) {
                    me.disabled_usernames.push(username.clone());
                }
            }
        }
        if let Some(td) = &self.td {
            td.toggle_username_is_active(&username, make_active);
        }
        self.settings.status = "Обновление юзернейма…".into();
    }

    pub fn move_active_username(&mut self, username: String, dir: i32) {
        let Some(me) = self.settings.me.as_mut() else {
            return;
        };
        let Some(idx) = me.active_usernames.iter().position(|u| u == &username) else {
            return;
        };
        let next = (idx as i32 + dir).clamp(0, (me.active_usernames.len() as i32) - 1) as usize;
        if next == idx {
            return;
        }
        me.active_usernames.swap(idx, next);
        let list = me.active_usernames.clone();
        if let Some(td) = &self.td {
            td.reorder_active_usernames(&list);
        }
    }

    fn send_archive(&mut self) {
        if let Some(td) = &self.td {
            td.set_archive_settings(&self.settings.archive);
        }
        self.settings.status = "Сохранение…".into();
    }

    pub fn toggle_archive_unknown(&mut self) {
        self.settings.archive.archive_and_mute_new_chats_from_unknown_users ^= true;
        self.send_archive();
    }

    pub fn toggle_archive_unmuted(&mut self) {
        self.settings.archive.keep_unmuted_chats_archived ^= true;
        self.send_archive();
    }

    pub fn toggle_archive_folders(&mut self) {
        self.settings.archive.keep_chats_from_folders_archived ^= true;
        self.send_archive();
    }

    pub fn cycle_default_auto_delete(&mut self) {
        const PRESETS: [i64; 6] = [0, 86_400, 7 * 86_400, 30 * 86_400, 90 * 86_400, 365 * 86_400];
        let cur = self.settings.default_auto_delete;
        let idx = PRESETS.iter().position(|&d| d == cur).unwrap_or(0);
        let next = PRESETS[(idx + 1) % PRESETS.len()];
        self.settings.default_auto_delete = next;
        if let Some(td) = &self.td {
            td.set_default_auto_delete(next);
        }
        self.settings.status = "Сохранение…".into();
    }

    pub fn cycle_default_reaction(&mut self) {
        const PRESETS: [&str; 8] = ["👍", "❤️", "🔥", "😂", "🎉", "🤔", "😢", "👏"];
        let cur = self.settings.default_reaction.as_str();
        let idx = PRESETS.iter().position(|&e| e == cur).unwrap_or(0);
        let next = PRESETS[(idx + 1) % PRESETS.len()];
        self.settings.default_reaction = next.to_string();
        if let Some(td) = &self.td {
            td.set_default_reaction(next);
        }
        self.settings.status = "Сохранение…".into();
    }

    pub fn toggle_autodl(&mut self, preset: NetPreset, field: AutoDlField) {
        {
            let dl = self.settings.auto_download.get_mut(preset);
            let next = !dl.get(field);
            dl.set(field, next);
        }
        let snapshot = self.settings.auto_download.get(preset).clone();
        if let Some(td) = &self.td {
            td.set_auto_download(preset, &snapshot);
        }
        self.settings.status = "Сохранение…".into();
    }

    pub fn cycle_autodl_size(&mut self, preset: NetPreset, kind: AutoDlSize) {
        {
            let dl = self.settings.auto_download.get_mut(preset);
            match kind {
                AutoDlSize::Photo => {
                    const P: [i32; 5] = [1, 2, 5, 10, 20];
                    let cur_mb = dl.max_photo_file_size / (1024 * 1024);
                    let idx = P.iter().position(|&x| x == cur_mb).unwrap_or(2);
                    let next = P[(idx + 1) % P.len()];
                    dl.max_photo_file_size = next * 1024 * 1024;
                }
                AutoDlSize::Video => {
                    const P: [i64; 6] = [5, 10, 20, 50, 100, 200];
                    let cur_mb = dl.max_video_file_size / (1024 * 1024);
                    let idx = P.iter().position(|&x| x == cur_mb).unwrap_or(3);
                    let next = P[(idx + 1) % P.len()];
                    dl.max_video_file_size = next * 1024 * 1024;
                }
                AutoDlSize::Other => {
                    const P: [i64; 5] = [1, 5, 10, 50, 100];
                    let cur_mb = dl.max_other_file_size / (1024 * 1024);
                    let idx = P.iter().position(|&x| x == cur_mb).unwrap_or(2);
                    let next = P[(idx + 1) % P.len()];
                    dl.max_other_file_size = next * 1024 * 1024;
                }
            }
        }
        let snapshot = self.settings.auto_download.get(preset).clone();
        if let Some(td) = &self.td {
            td.set_auto_download(preset, &snapshot);
        }
        self.settings.status = "Сохранение…".into();
    }

    pub fn toggle_option(&mut self, name: &'static str) {
        let cur = self
            .settings
            .bool_options
            .get(name)
            .copied()
            .unwrap_or(false);
        let next = !cur;
        self.settings.bool_options.insert(name.to_string(), next);
        if let Some(td) = &self.td {
            td.set_option_bool(name, next);
        }
        self.settings.status = "Сохранение…".into();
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
        self.persist_prefs();
    }

    pub fn toggle_show_read_ticks(&mut self) {
        self.prefs.show_read_ticks = !self.prefs.show_read_ticks;
        self.persist_prefs();
    }

    pub fn toggle_gift_animations(&mut self) {
        self.prefs.gift_animations = !self.prefs.gift_animations;
        self.persist_prefs();
    }

    pub fn cycle_chat_density(&mut self) {
        self.prefs.chat_density = (self.prefs.chat_density + 1) % 4;
        self.persist_prefs();
    }

    pub fn toggle_show_unread_badges(&mut self) {
        self.prefs.show_unread_badges = !self.prefs.show_unread_badges;
        self.persist_prefs();
    }

    pub fn toggle_show_folders(&mut self) {
        self.prefs.show_folders = !self.prefs.show_folders;
        self.persist_prefs();
    }

    pub fn toggle_online_dot(&mut self) {
        self.prefs.online_dot = !self.prefs.online_dot;
        self.persist_prefs();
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
            self.proxy.status = "Отключение прокси…".into();
        } else {
            self.proxy.status = "Прокси отключён".into();
        }
        self.proxy.status_is_error = false;
    }
    /// Validates the wallet send form and signs the TON transfer (PBKDF2 seed derivation,
    /// Ed25519 signature, BOC serialization) on a worker thread; `poll_wallet_transfer`
    /// hands the signed BOC to TDLib once ready.
    pub fn start_wallet_transfer(&mut self) {
        if self.settings.wallet_send_rx.is_some() {
            return;
        }
        let to = self.settings.wallet_send_to.text.trim().to_string();
        let amt_s = self.settings.wallet_send_amount.text.trim().to_string();
        let comment = self.settings.wallet_send_comment.text.trim().to_string();
        let seqno_s = self.settings.wallet_seqno.text.trim().to_string();
        let amount = match crate::wallet_sign::parse_gram_to_nanograms(&amt_s) {
            Ok(a) => a,
            Err(e) => {
                self.settings.wallet_send_status = e.into();
                return;
            }
        };
        if let Err(e) = crate::wallet_sign::validate_address(&to) {
            self.settings.wallet_send_status = e.into();
            return;
        }
        if self.settings.wallet_seed_phrase.is_empty() {
            self.settings.wallet_send_status =
                "Сначала разблокируйте ключ (пароль 2FA выше).".into();
            return;
        }
        let seqno: u32 = match seqno_s.parse() {
            Ok(n) => n,
            Err(_) => {
                self.settings.wallet_send_status =
                    "seqno должен быть целым неотрицательным числом".into();
                return;
            }
        };
        let valid_until = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as u32 + 300)
            .unwrap_or(0);
        let from_addr = self
            .settings
            .wallet_state
            .as_ref()
            .map(|w| w.address.clone())
            .unwrap_or_default();
        let pk_b64 = self
            .settings
            .wallet_state
            .as_ref()
            .map(|w| w.public_key_b64.clone())
            .unwrap_or_default();
        let seed = self.settings.wallet_seed_phrase.clone();
        let sending_id = (valid_until & 0x7FFF_FFFF) as i32;
        self.settings.wallet_send_status = "Подпись перевода…".into();
        let (tx, rx) = std::sync::mpsc::channel();
        let waker = self.td_waker.clone();
        let thread_to = to.clone();
        let thread_comment = comment.clone();
        std::thread::spawn(move || {
            let pk_match =
                crate::wallet_sign::verify_signing_key_matches_b64(&seed, &pk_b64);
            crate::log::td(format!(
                "ton wallet send: seqno={seqno} amount={amount} pubkey_match={pk_match:?}"
            ));
            let res = crate::wallet_sign::build_wallet_tg_transfer_boc(
                &seed,
                &from_addr,
                &thread_to,
                amount,
                &thread_comment,
                seqno,
                crate::wallet_sign::WALLET_TG_MAINNET_SUBWALLET_ID,
                valid_until,
            )
            .map_err(str::to_string);
            let _ = tx.send(res);
            if let Some(w) = waker {
                w();
            }
        });
        self.settings.wallet_send_rx = Some((to, amount, comment, sending_id, rx));
    }

    pub fn poll_wallet_transfer(&mut self) -> (bool, bool) {
        let Some((_, _, _, _, rx)) = self.settings.wallet_send_rx.as_ref() else {
            return (false, false);
        };
        match rx.try_recv() {
            Ok(Ok(boc_b64)) => {
                let Some((to, amount, comment, sending_id, _)) =
                    self.settings.wallet_send_rx.take()
                else {
                    return (false, false);
                };
                if let Some(td) = &self.td {
                    td.send_ton_wallet_transfer(
                        0,
                        &to,
                        amount,
                        &comment,
                        false,
                        sending_id,
                        &boc_b64,
                        "",
                    );
                    self.settings.wallet_send_status =
                        "Подписанный перевод отправлен в TDLib…".into();
                } else {
                    self.settings.wallet_send_status = "Нет подключения к TDLib".into();
                }
                (true, false)
            }
            Ok(Err(e)) => {
                self.settings.wallet_send_rx = None;
                self.settings.wallet_send_status = e;
                (true, false)
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => (false, false),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.settings.wallet_send_rx = None;
                self.settings.wallet_send_status = "Не удалось подписать перевод".into();
                (true, false)
            }
        }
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
