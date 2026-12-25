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
            if let Some(c) = self.sidebar.chats.get(&chat_id) {
                if let Some(sgid) = c.supergroup_id {
                    td.get_supergroup(sgid);
                    if !self.profile.group_members.contains_key(&chat_id) {
                        td.get_supergroup_members(chat_id, sgid, 50);
                    }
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
}
