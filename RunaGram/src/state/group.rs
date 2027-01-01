use super::*;

impl State {
    pub(super) fn load_group_settings(&mut self, chat_id: i64) {
        self.profile.chat_status.clear();
        self.profile.group_members_open = false;
        self.profile.group_edit_open = false;
        self.profile.group_title_dirty = false;
        self.profile.group_desc_dirty = false;
        self.profile.group_title_input = TextEdit::new(
            self.sidebar
                .chats
                .get(&chat_id)
                .map(|c| c.title.clone())
                .unwrap_or_default(),
        );
        self.profile.group_desc_input = TextEdit::new(
            self.profile
                .group_full_profiles
                .get(&chat_id)
                .map(|g| g.description.clone())
                .unwrap_or_default(),
        );
        let is_group = self
            .sidebar
            .chats
            .get(&chat_id)
            .is_some_and(|c| c.user_id.is_none());
        if is_group && self.profile.profile_tab == ProfileTab::Gifts {
            self.profile.profile_tab = ProfileTab::Media;
        }
        if let Some(td) = &self.td {
            td.get_chat(chat_id);
            if let Some(c) = self.sidebar.chats.get(&chat_id)
                && let Some(sgid) = c.supergroup_id {
                    td.get_supergroup(sgid);
                    if !self.profile.group_members.contains_key(&chat_id) {
                        td.get_supergroup_members(chat_id, sgid, 50);
                    }
                }
        }
    }

    pub fn toggle_group_members_section(&mut self) {
        self.profile.group_members_open = !self.profile.group_members_open;
        let open = self.profile.group_members_open;
        if !open {
            return;
        }
        let Some(chat_id) = self.chat.selected_chat else {
            return;
        };
        if self.profile.group_members.contains_key(&chat_id) {
            return;
        }
        let sgid = self
            .sidebar
            .chats
            .get(&chat_id)
            .and_then(|c| c.supergroup_id);
        if let (Some(td), Some(sgid)) = (&self.td, sgid) {
            td.get_supergroup_members(chat_id, sgid, 50);
        }
    }

    fn mutate_chat_notif<F: Fn(&mut ChatNotif)>(&mut self, chat_id: i64, f: F) {
        let next = {
            let Some(c) = self.sidebar.chats.get_mut(&chat_id) else {
                return;
            };
            f(&mut c.notif);
            c.notif.clone()
        };
        if let Some(td) = &self.td {
            td.set_chat_notification_settings(chat_id, &next);
        }
        self.profile.chat_status = "Сохранение уведомлений…".into();
    }

    pub fn toggle_chat_notif_mute(&mut self, chat_id: i64) {
        self.mutate_chat_notif(chat_id, |n| {
            n.mute_for = if n.muted() { 0 } else { 2_147_483_647 };
            n.use_default_mute_for = false;
        });
    }

    pub fn toggle_chat_notif_preview(&mut self, chat_id: i64) {
        self.mutate_chat_notif(chat_id, |n| {
            n.show_preview = !n.show_preview;
            n.use_default_show_preview = false;
        });
    }

    pub fn toggle_chat_notif_mentions(&mut self, chat_id: i64) {
        self.mutate_chat_notif(chat_id, |n| {
            n.disable_mention_notifications = !n.disable_mention_notifications;
            n.use_default_disable_mention_notifications = false;
        });
    }

    pub fn toggle_chat_notif_pinned(&mut self, chat_id: i64) {
        self.mutate_chat_notif(chat_id, |n| {
            n.disable_pinned_message_notifications = !n.disable_pinned_message_notifications;
            n.use_default_disable_pinned_message_notifications = false;
        });
    }

    pub fn toggle_chat_perm(&mut self, chat_id: i64, key: &'static str) {
        let next = {
            let Some(c) = self.sidebar.chats.get_mut(&chat_id) else {
                return;
            };
            let next_val = !c.permissions.get(key);
            c.permissions.set(key, next_val);
            c.permissions
        };
        if let Some(td) = &self.td {
            td.set_chat_permissions(chat_id, &next);
        }
        self.profile.chat_status = "Сохранение прав…".into();
    }

    pub fn save_group_info(&mut self, chat_id: i64) {
        let title = self.profile.group_title_input.text.trim().to_string();
        let desc = self.profile.group_desc_input.text.trim().to_string();
        if title.is_empty() {
            self.profile.chat_status = "Название не может быть пустым".into();
            return;
        }
        let current_title = self
            .sidebar
            .chats
            .get(&chat_id)
            .map(|c| c.title.clone())
            .unwrap_or_default();
        let current_desc = self
            .profile
            .group_full_profiles
            .get(&chat_id)
            .map(|g| g.description.clone())
            .unwrap_or_default();
        let title_changed = title != current_title;
        let desc_changed = desc != current_desc;
        if !title_changed && !desc_changed {
            self.profile.chat_status = "Изменений нет".into();
            return;
        }
        if let Some(td) = &self.td {
            if title_changed {
                td.set_chat_title(chat_id, &title);
            }
            if desc_changed {
                td.set_chat_description(chat_id, &desc);
            }
        }
        if title_changed
            && let Some(c) = self.sidebar.chats.get_mut(&chat_id)
        {
            c.title = title;
        }
        self.profile.group_title_dirty = false;
        self.profile.group_desc_dirty = false;
        self.profile.chat_status = "Сохранение…".into();
    }

    pub fn toggle_chat_membership(&mut self, chat_id: i64) {
        let is_member = self
            .profile
            .group_meta
            .get(&chat_id)
            .map(GroupMeta::is_member)
            .unwrap_or(true);
        if let Some(td) = &self.td {
            if is_member {
                td.leave_chat(chat_id);
                self.profile.chat_status = "Выход из чата…".into();
            } else {
                td.join_chat(chat_id);
                self.profile.chat_status = "Вступление…".into();
            }
        }
    }

    pub fn open_discussion_chat(&mut self, chat_id: i64) {
        self.select_chat(chat_id);
        self.profile.open = false;
    }

    pub(super) fn refresh_chat_membership_data(&mut self, chat_id: i64) {
        let info = self
            .sidebar
            .chats
            .get(&chat_id)
            .map(|c| (c.supergroup_id, c.basic_group_id));
        if let Some(td) = &self.td {
            td.get_chat(chat_id);
            if let Some((Some(sgid), _)) = info {
                td.get_supergroup(sgid);
                td.get_supergroup_full_info(chat_id, sgid);
                if self.profile.group_members.contains_key(&chat_id) {
                    td.get_supergroup_members(chat_id, sgid, 50);
                }
            } else if let Some((_, Some(bgid))) = info {
                td.get_basic_group_full_info(chat_id, bgid);
            }
        }
    }

    // ---- Channel / supergroup settings, discussion group, comment sender, boosts ----

    pub fn save_group_username(&mut self, chat_id: i64) {
        let username = self
            .profile
            .group_username_input
            .text
            .trim()
            .trim_start_matches('@')
            .to_string();
        if username.is_empty() {
            self.profile.group_username_status = "Удаление имени…".into();
            if let Some(sgid) = self
                .sidebar
                .chats
                .get(&chat_id)
                .and_then(|c| c.supergroup_id)
                && let Some(td) = &self.td
            {
                td.set_supergroup_username(sgid, "");
            }
            return;
        }
        self.profile.group_username_status = "Проверка имени…".into();
        if let Some(td) = &self.td {
            td.check_chat_username(chat_id, &username);
        }
    }

    /// kind: 0 = sign messages, 1 = all history available, 2 = join by request,
    /// 3 = aggressive anti-spam, 4 = forum mode.
    pub fn toggle_group_setting(&mut self, chat_id: i64, kind: u8) {
        let Some(sgid) = self
            .sidebar
            .chats
            .get(&chat_id)
            .and_then(|c| c.supergroup_id)
        else {
            self.toast("Настройка доступна только для супергрупп и каналов".into());
            return;
        };
        let Some(td) = &self.td else {
            return;
        };
        let meta = self.profile.group_meta.get(&chat_id).cloned();
        let gi = self.profile.group_full_profiles.get(&chat_id).cloned();
        match kind {
            0 => {
                let new = !meta.as_ref().is_some_and(|m| m.sign_messages);
                td.toggle_supergroup_sign_messages(sgid, new, true);
                if let Some(m) = self.profile.group_meta.get_mut(&chat_id) {
                    m.sign_messages = new;
                    m.show_message_sender = true;
                }
                self.toast(
                    if new {
                        "Подпись сообщений включена"
                    } else {
                        "Подпись сообщений выключена"
                    }
                    .into(),
                );
            }
            1 => {
                let new = !gi.as_ref().is_some_and(|g| g.is_all_history_available);
                td.toggle_supergroup_is_all_history_available(sgid, new);
                if let Some(g) = self.profile.group_full_profiles.get_mut(&chat_id) {
                    g.is_all_history_available = new;
                }
                self.toast(
                    if new {
                        "Вся история доступна новым участникам"
                    } else {
                        "История скрыта от новых участников"
                    }
                    .into(),
                );
            }
            2 => {
                let new = !meta.as_ref().is_some_and(|m| m.join_by_request);
                td.toggle_supergroup_join_by_request(sgid, new);
                if let Some(m) = self.profile.group_meta.get_mut(&chat_id) {
                    m.join_by_request = new;
                }
                self.toast(
                    if new {
                        "Вступление по заявке включено"
                    } else {
                        "Вступление по заявке выключено"
                    }
                    .into(),
                );
            }
            3 => {
                let new = !gi
                    .as_ref()
                    .is_some_and(|g| g.has_aggressive_anti_spam_enabled);
                td.toggle_supergroup_aggressive_anti_spam(sgid, new);
                if let Some(g) = self.profile.group_full_profiles.get_mut(&chat_id) {
                    g.has_aggressive_anti_spam_enabled = new;
                }
                self.toast(
                    if new {
                        "Антиспам включён"
                    } else {
                        "Антиспам выключен"
                    }
                    .into(),
                );
            }
            4 => {
                let new = !meta.as_ref().is_some_and(|m| m.is_forum);
                td.toggle_supergroup_is_forum(sgid, new);
                if let Some(m) = self.profile.group_meta.get_mut(&chat_id) {
                    m.is_forum = new;
                }
                if let Some(c) = self.sidebar.chats.get_mut(&chat_id) {
                    c.is_forum = new;
                    self.sidebar.cache_dirty = true;
                }
                self.toast(
                    if new {
                        "Режим форума включён"
                    } else {
                        "Режим форума выключен"
                    }
                    .into(),
                );
            }
            _ => {
                let new = !gi.as_ref().is_some_and(|g| g.has_hidden_members);
                td.toggle_supergroup_has_hidden_members(sgid, new);
                if let Some(g) = self.profile.group_full_profiles.get_mut(&chat_id) {
                    g.has_hidden_members = new;
                }
                self.toast(
                    if new {
                        "Список участников скрыт"
                    } else {
                        "Список участников открыт"
                    }
                    .into(),
                );
            }
        }
    }

    pub fn load_discussion_candidates(&mut self) {
        if let Some(td) = &self.td {
            td.get_suitable_discussion_chats();
        }
    }

    pub fn bind_discussion_chat(&mut self, chat_id: i64, group_chat_id: i64) {
        if let Some(td) = &self.td {
            td.set_chat_discussion_group(chat_id, group_chat_id);
        }
        if let Some(g) = self.profile.group_full_profiles.get_mut(&chat_id) {
            g.linked_chat_id = Some(group_chat_id);
        }
        self.profile.discussion_picker = None;
        self.toast("Группа обсуждения привязана".into());
    }

    pub fn unbind_discussion_chat(&mut self, chat_id: i64) {
        if let Some(td) = &self.td {
            td.set_chat_discussion_group(chat_id, 0);
        }
        if let Some(g) = self.profile.group_full_profiles.get_mut(&chat_id) {
            g.linked_chat_id = None;
        }
        self.profile.discussion_picker = None;
        self.toast("Обсуждение отвязано".into());
    }

    pub fn load_comment_senders(&mut self, chat_id: i64) {
        if self.profile.comment_sender_chat == chat_id && !self.profile.comment_senders.is_empty() {
            return;
        }
        self.profile.comment_sender_chat = chat_id;
        if let Some(td) = &self.td {
            td.get_chat_available_message_senders(chat_id);
        }
    }

    pub fn choose_comment_sender(&mut self, chat_id: i64, kind: &str, id: i64) {
        if let Some(td) = &self.td {
            td.set_chat_message_sender(chat_id, kind, id);
        }
        self.profile.comment_sender_current = Some((kind.to_string(), id));
        self.toast("Отправитель комментариев изменён".into());
    }

    pub fn load_chat_boosts(&mut self, chat_id: i64) {
        if let Some(td) = &self.td {
            td.get_chat_boosts(chat_id, "", 50);
        }
    }

    pub fn delete_user_messages(&mut self, chat_id: i64, sender_user_id: i64, sender_chat_id: i64) {
        if let Some(td) = &self.td {
            if sender_user_id != 0 {
                td.delete_chat_messages_by_sender(chat_id, Some(sender_user_id), None);
            } else if sender_chat_id != 0 {
                td.delete_chat_messages_by_sender(chat_id, None, Some(sender_chat_id));
            }
            self.toast("Удаление сообщений автора…".into());
        }
    }

    pub fn delete_messages_by_date(&mut self, chat_id: i64, min_date: i32, max_date: i32) {
        if let Some(td) = &self.td {
            td.delete_chat_messages_by_date(chat_id, min_date, max_date, true);
            self.toast("Удаление сообщений за период…".into());
        }
    }

    pub fn set_chat_reactions_mode(&mut self, chat_id: i64, mode: u8) {
        if let Some(td) = &self.td {
            td.set_chat_available_reactions(chat_id, mode);
            if let Some(c) = self.sidebar.chats.get_mut(&chat_id) {
                c.reactions_mode = mode;
                self.sidebar.cache_dirty = true;
            }
            self.toast(
                match mode {
                    0 => "Разрешены все реакции",
                    1 => "Стандартный набор реакций",
                    _ => "Реакции отключены",
                }
                .into(),
            );
        }
    }

    // ---- Channel editor, monetization and moderation helpers ----

    pub fn open_channel_edit(&mut self, chat_id: i64) {
        self.profile.channel_edit_open = true;
        self.profile.channel_username_edit_open = false;
        self.profile.channel_discussion_edit_open = false;
        self.profile.accent_picker_open = false;
        self.profile.discussion_picker = None;
        if let Some(td) = &self.td {
            td.get_chat(chat_id);
        }
    }

    /// Opens the channel statistics window on the "Монетизация" tab and loads its data.
    pub fn open_monetization(&mut self, chat_id: i64) {
        self.profile.stats_open = true;
        if !self.profile.group_full_profiles.contains_key(&chat_id)
            && let Some(sgid) = self
                .sidebar
                .chats
                .get(&chat_id)
                .and_then(|c| c.supergroup_id)
            && let Some(td) = &self.td
        {
            td.get_supergroup_full_info(chat_id, sgid);
        }
        self.set_stats_tab(2);
    }

    /// Switches a tab of the channel statistics window and requests its data.
    pub fn set_stats_tab(&mut self, tab: u8) {
        self.profile.stats_tab = tab;
        let Some(chat_id) = self.chat.selected_chat else {
            return;
        };
        match tab {
            0 => {
                if let Some(td) = &self.td {
                    td.get_chat_statistics(chat_id, true);
                }
            }
            1 => {
                if let Some(td) = &self.td {
                    td.get_chat_boosts(chat_id, "", 50);
                }
            }
            _ => self.load_monetization_data(chat_id),
        }
    }

    /// Requests Stars/ad revenue data only when the channel actually allows it
    /// (`supergroupFullInfo.can_get_star_revenue_statistics` / `can_get_revenue_statistics`).
    pub fn load_monetization_data(&mut self, chat_id: i64) {
        let Some(td) = &self.td else {
            return;
        };
        let Some(gi) = self.profile.group_full_profiles.get(&chat_id) else {
            if let Some(sgid) = self
                .sidebar
                .chats
                .get(&chat_id)
                .and_then(|c| c.supergroup_id)
            {
                td.get_supergroup_full_info(chat_id, sgid);
            }
            return;
        };
        if gi.can_get_star_revenue_statistics {
            td.get_star_revenue_statistics(chat_id, true);
            td.get_chat_star_transactions(chat_id, 1, "", 50);
        }
        if gi.can_get_revenue_statistics {
            td.get_chat_revenue_statistics(chat_id, true);
            td.get_chat_revenue_transactions(chat_id, "", 50);
        }
    }

    pub fn toggle_channel_auto_translation(&mut self, chat_id: i64) {
        let Some(sgid) = self
            .sidebar
            .chats
            .get(&chat_id)
            .and_then(|c| c.supergroup_id)
        else {
            return;
        };
        let cur = self
            .profile
            .group_meta
            .get(&chat_id)
            .is_some_and(|m| m.has_automatic_translation);
        let new = !cur;
        if let Some(td) = &self.td {
            td.toggle_supergroup_automatic_translation(sgid, new);
        }
        if let Some(m) = self.profile.group_meta.get_mut(&chat_id) {
            m.has_automatic_translation = new;
        }
        self.toast(
            if new {
                "Автоперевод сообщений включён"
            } else {
                "Автоперевод сообщений выключен"
            }
            .into(),
        );
    }

    pub fn toggle_channel_direct_messages(&mut self, chat_id: i64) {
        let cur = self
            .profile
            .group_meta
            .get(&chat_id)
            .is_some_and(|m| m.has_direct_messages_group);
        let new = !cur;
        if let Some(td) = &self.td {
            td.set_chat_direct_messages_group(chat_id, new, 0);
        }
        if let Some(m) = self.profile.group_meta.get_mut(&chat_id) {
            m.has_direct_messages_group = new;
        }
        self.toast(
            if new {
                "Сообщения каналу включены"
            } else {
                "Сообщения каналу выключены"
            }
            .into(),
        );
    }

    pub fn set_chat_accent(&mut self, chat_id: i64, accent_color_id: i32) {
        if let Some(td) = &self.td {
            td.set_chat_accent_color(chat_id, accent_color_id);
        }
        if let Some(c) = self.sidebar.chats.get_mut(&chat_id) {
            c.accent_color_id = accent_color_id;
            self.sidebar.cache_dirty = true;
        }
        self.profile.accent_picker_open = false;
        self.toast("Оформление чата обновлено".into());
    }

    pub fn cycle_chat_reactions(&mut self, chat_id: i64) {
        let cur = self
            .sidebar
            .chats
            .get(&chat_id)
            .map(|c| c.reactions_mode)
            .unwrap_or(0);
        let next = (cur + 1) % 3;
        self.set_chat_reactions_mode(chat_id, next);
    }

    pub fn load_banned_members(&mut self, chat_id: i64) {
        self.profile.banned_open = true;
        if let Some(sgid) = self
            .sidebar
            .chats
            .get(&chat_id)
            .and_then(|c| c.supergroup_id)
            && let Some(td) = &self.td
        {
            td.get_supergroup_banned(chat_id, sgid, 100);
        }
    }

    pub fn load_welcome_messages(&mut self, chat_id: i64) {
        self.profile.welcome_open = true;
        if let Some(td) = &self.td {
            td.load_chat_welcome_messages(chat_id);
        }
    }

    pub fn add_welcome_message(&mut self, chat_id: i64) {
        let text = self.profile.welcome_input.text.trim().to_string();
        if text.is_empty() {
            return;
        }
        if let Some(td) = &self.td {
            td.add_chat_welcome_message(chat_id, &text);
            self.profile.welcome_input = TextEdit::new("");
            self.toast("Приветствие добавлено".into());
        }
    }

    pub fn load_affiliate_programs(&mut self, chat_id: i64) {
        self.profile.affiliate_open = true;
        if let Some(td) = &self.td {
            td.get_connected_affiliate_programs(chat_id, "", 50);
        }
    }

    pub fn request_star_withdrawal(&mut self, chat_id: i64) {
        let Some(info) = self.profile.star_revenue.get(&chat_id) else {
            return;
        };
        let count = info.status.available_stars;
        if count <= 0 {
            self.toast("Нет доступных для вывода звёзд".into());
            return;
        }
        if let Some(td) = &self.td {
            td.get_star_withdrawal_url(chat_id, count, "");
            self.toast("Запрос ссылки на вывод…".into());
        }
    }

    /// Opens the members list (loads it on first open) without toggling it closed.
    pub fn open_group_members_list(&mut self) {
        if !self.profile.group_members_open {
            self.toggle_group_members_section();
        }
    }
}
