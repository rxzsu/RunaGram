use super::*;

impl State {
    pub fn request_profile_data(&mut self, chat_id: i64) {
        let Some(chat) = self.sidebar.chats.get(&chat_id).cloned() else {
            return;
        };
        self.load_group_settings(chat_id);
        if let Some(td) = &self.td {
            if let Some(uid) = chat.user_id {
                td.get_user_full_info(uid);
                td.get_received_gifts(chat_id, Some(uid));
                td.get_user_profile_audios(uid, 0, 50);
            } else {
                if let Some(sgid) = chat.supergroup_id {
                    td.get_supergroup_full_info(chat_id, sgid);
                } else if let Some(bgid) = chat.basic_group_id {
                    td.get_basic_group_full_info(chat_id, bgid);
                }
                td.get_received_gifts(chat_id, None);
                if chat.is_channel {
                    td.get_star_revenue_statistics(chat_id, true);
                }
            }
            td.search_profile_tab(chat_id, self.profile.profile_tab);
        }
    }

    pub fn set_profile_tab(&mut self, tab: ProfileTab) {
        self.profile.profile_tab = tab;
        if let Some(chat_id) = self.chat.selected_chat {
            if tab == ProfileTab::Gifts {
                let uid = self.sidebar.chats.get(&chat_id).and_then(|c| c.user_id);
                if let Some(td) = &self.td {
                    td.get_received_gifts(chat_id, uid);
                }
            } else if let Some(td) = &self.td {
                td.search_profile_tab(chat_id, tab);
            }
        }
    }

    pub fn open_my_profile(&mut self) {
        let Some(me_id) = self.settings.me.as_ref().map(|m| m.id) else {
            return;
        };
        if let Some(cid) = self
            .sidebar
            .chats
            .values()
            .find(|c| c.user_id == Some(me_id))
            .map(|c| c.id)
        {
            self.select_chat(cid);
            self.profile.open = true;
            self.profile.selected_gift = None;
            self.profile.rating_modal_open = false;
            self.profile.playlist_open = false;
            self.request_profile_data(cid);
            return;
        }
        if let Some(td) = &self.td {
            td.create_private_chat(me_id);
        }
        self.profile.open = true;
    }

    /// Opens the full profile page for a chat already known to the sidebar.
    pub fn open_profile_by_chat(&mut self, chat_id: i64) {
        self.profile.selected_gift = None;
        self.select_chat(chat_id);
        self.profile.open = true;
        self.request_profile_data(chat_id);
    }

    /// Opens the profile of a user by id: reuses an existing private chat or asks TDLib to
    /// create/open it (`@extra=openprofile` -> `PublicChatResolved`).
    pub fn open_profile_by_user_id(&mut self, user_id: i64) {
        if user_id == 0 {
            return;
        }
        self.profile.selected_gift = None;
        if let Some(cid) = self
            .sidebar
            .chats
            .values()
            .find(|c| c.user_id == Some(user_id))
            .map(|c| c.id)
        {
            self.open_profile_by_chat(cid);
            return;
        }
        if let Some(td) = &self.td {
            td.open_private_chat_profile(user_id);
        }
    }

    pub fn open_profile_by_username(&mut self, username: &str) {
        let clean = username.trim_start_matches('@');
        if clean.is_empty() {
            return;
        }
        eprintln!("[profile] resolve @{clean}");
        self.profile.chat_status = format!("Поиск @{clean}…");
        if let Some(td) = &self.td {
            td.search_public_chat_open_profile(clean);
        }
    }
}
