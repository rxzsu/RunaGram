use super::*;

impl State {
    pub fn is_forum_chat(&self, chat_id: i64) -> bool {
        self.sidebar.chats.get(&chat_id).is_some_and(|c| c.is_forum)
    }

    /// Returns the active topic id only for forum chats.
    pub fn active_topic_for(&self, chat_id: i64) -> Option<i32> {
        if self.is_forum_chat(chat_id) {
            self.forum.active_topic
        } else {
            None
        }
    }

    pub fn load_forum_topics(&mut self, chat_id: i64) {
        if self.forum.loading.contains(&chat_id) {
            return;
        }
        self.forum.loading.insert(chat_id);
        if let Some(td) = &self.td {
            td.get_forum_topics(chat_id, "", 0, 0, 0, 100, false);
        }
    }

    pub fn load_more_forum_topics(&mut self, chat_id: i64) {
        if self.forum.loading.contains(&chat_id) {
            return;
        }
        let Some(&(od, om, ot)) = self.forum.next.get(&chat_id) else {
            return;
        };
        if od == 0 && om == 0 && ot == 0 {
            return;
        }
        self.forum.loading.insert(chat_id);
        if let Some(td) = &self.td {
            td.get_forum_topics(chat_id, "", od, om, ot, 100, true);
        }
    }

    pub fn open_forum_topic(&mut self, chat_id: i64, topic_id: i32, name: &str) {
        self.profile.open = false;
        self.chat.selected_chat = Some(chat_id);
        self.forum.active_topic = Some(topic_id);
        self.forum.active_topic_name = name.to_string();
        self.chat.messages.remove(&chat_id);
        self.chat.loading_more.remove(&chat_id);
        self.chat.history_exhausted.remove(&chat_id);
        self.chat.reply_to = None;
        self.chat.editing = None;
        self.chat.selected_msg = None;
        self.chat.composer = TextEdit::new("");
        if let Some(list) = self.forum.topics.get_mut(&chat_id)
            && let Some(t) = list.iter_mut().find(|t| t.id == topic_id)
        {
            t.unread_count = 0;
            t.unread_mention_count = 0;
        }
        if let Some(td) = &self.td {
            td.get_forum_topic_history(chat_id, topic_id, 0, 40);
        }
    }

    pub fn close_forum_topic(&mut self) {
        self.forum.active_topic = None;
        self.forum.active_topic_name.clear();
        if let Some(chat_id) = self.chat.selected_chat {
            self.chat.messages.remove(&chat_id);
            self.chat.history_exhausted.remove(&chat_id);
            self.chat.loading_more.remove(&chat_id);
        }
    }

    /// Downloads custom emoji images needed by forum topic icons and previews.
    pub fn request_custom_emojis(&mut self, ids: impl IntoIterator<Item = i64>) {
        let mut need = Vec::new();
        for id in ids {
            if id != 0
                && !self.media.custom_emoji_paths.contains_key(&id)
                && self.media.custom_emoji_requested.insert(id)
            {
                need.push(id);
            }
        }
        if !need.is_empty()
            && let Some(td) = &self.td
        {
            td.get_custom_emoji_stickers(need);
        }
    }

    pub fn request_topic_emojis(&mut self, topics: &[crate::tdlib::ForumTopicItem]) {
        let ids: Vec<i64> = topics
            .iter()
            .flat_map(|t| {
                std::iter::once(t.icon_emoji_id).chain(t.last_message_entities.iter().filter_map(|e| {
                    match e.kind {
                        crate::tdlib::EntityKind::CustomEmoji(id) => Some(id),
                        _ => None,
                    }
                }))
            })
            .collect();
        self.request_custom_emojis(ids);
    }

    pub fn create_forum_topic_submit(&mut self) {
        let name = self.forum.new_topic_name.text.trim().to_string();
        let Some(chat_id) = self.chat.selected_chat else {
            return;
        };
        if name.is_empty() {
            self.forum.status = "Введите название темы".into();
            return;
        }
        if let Some(td) = &self.td {
            td.create_forum_topic(chat_id, &name);
        }
        self.forum.status = "Создание темы…".into();
        self.forum.new_topic_open = false;
        self.forum.new_topic_name = TextEdit::new("");
    }
}

/// Short preview line for a forum message (text or media fallback).
pub fn message_preview(msg: &ChatMessage) -> String {
    if !msg.text.is_empty() {
        return msg.text.clone();
    }
    match msg.media_kind.as_deref() {
        Some("photo") => "Фото".into(),
        Some("video") => "Видео".into(),
        Some("video_note") => "Видеосообщение".into(),
        Some("voice") => "Голосовое сообщение".into(),
        Some("sticker") => "Стикер".into(),
        Some("gift") => "Подарок".into(),
        Some("document") => msg
            .file_name
            .clone()
            .unwrap_or_else(|| "Файл".into()),
        _ => String::new(),
    }
}
