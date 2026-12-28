use super::*;
use crate::tdlib::ReactionInfo;
use rune::Tx;

impl State {
    pub fn select_chat(&mut self, chat_id: i64) {
        if self.chat.voice_rec.is_some() {
            self.cancel_voice_recording();
        }
        self.chat.voice_error.clear();
        self.chat.selected_chat = Some(chat_id);
        self.chat.selected_msg = None;
        self.profile.open = false;
        self.profile.selected_gift = None;
        self.profile.rating_modal_open = false;
        self.profile.playlist_open = false;
        self.profile.gram_card_open = false;
        for (_, p) in self.media.inline_videos.drain() {
            p.pause();
        }
        self.sync_inline_videos_for_chat(chat_id);
        self.media.lottie.trim_unused();
        self.chat.reply_to = None;
        self.chat.editing = None;
        self.chat.chat_search_open = false;
        self.chat.chat_search_matches.clear();
        self.chat.chat_search_index = 0;
        self.chat.chat_search_last_query.clear();
        self.chat.chat_search_input = TextEdit::new("");
        self.chat.scroll_btn_opacity.set(0.0);
        self.chat.scroll_btn_scale.set(0.75);
        self.forum.active_topic = None;
        self.forum.active_topic_name.clear();
        self.forum.status.clear();
        if self.is_forum_chat(chat_id) {
            // Forum chats open on the topic list first; messages load per selected topic.
            self.chat.messages.remove(&chat_id);
            self.chat.loading_more.remove(&chat_id);
            self.chat.history_exhausted.remove(&chat_id);
            self.load_forum_topics(chat_id);
        } else {
            if let Some(td) = &self.td {
                td.get_chat_history(chat_id, 0, 40);
                td.get_chat_pinned_message(chat_id);
            }
            self.request_profile_data(chat_id);
            self.mark_chat_read(chat_id);
        }
    }

    pub fn mark_chat_read(&mut self, chat_id: i64) {
        let ids: Vec<i64> = self
            .chat
            .messages
            .get(&chat_id)
            .map(|list| {
                list.iter()
                    .rev()
                    .take(25)
                    .filter(|m| m.id > 0 && !m.is_outgoing)
                    .map(|m| m.id)
                    .collect()
            })
            .unwrap_or_default();
        if let Some(td) = &self.td
            && !ids.is_empty()
        {
            td.view_messages(chat_id, ids);
        }
        if let Some(c) = self.sidebar.chats.get_mut(&chat_id)
            && c.unread_count > 0
        {
            c.unread_count = 0;
        }
        if self.is_forum_chat(chat_id)
            && let Some(tid) = self.forum.active_topic
            && let Some(list) = self.forum.topics.get_mut(&chat_id)
            && let Some(t) = list.iter_mut().find(|t| t.id == tid)
        {
            t.unread_count = 0;
            t.unread_mention_count = 0;
        }
    }

    pub fn load_older_messages(&mut self, chat_id: i64) {
        if self.chat.loading_more.contains(&chat_id)
            || self.chat.history_exhausted.contains(&chat_id)
        {
            return;
        }
        let Some(oldest_id) = self
            .chat
            .messages
            .get(&chat_id)
            .and_then(|list| list.iter().find(|m| m.id > 0))
            .map(|m| m.id)
        else {
            return;
        };
        if let Some(td) = &self.td {
            self.chat.loading_more.insert(chat_id);
            if let Some(tid) = self.active_topic_for(chat_id) {
                td.get_forum_topic_history(chat_id, tid, oldest_id, 40);
            } else {
                td.get_chat_history(chat_id, oldest_id, 40);
            }
        }
    }

    pub fn maybe_send_typing(&mut self) {
        let Some(chat_id) = self.chat.selected_chat else {
            return;
        };
        if self.chat.composer.text.trim().is_empty() {
            return;
        }
        let now = std::time::Instant::now();
        let should_send = match self.chat.last_typing_sent {
            Some((prev_chat, at)) if prev_chat == chat_id => {
                now.duration_since(at).as_secs_f32() >= 4.0
            }
            _ => true,
        };
        if should_send {
            self.chat.last_typing_sent = Some((chat_id, now));
            if let Some(td) = &self.td {
                td.send_chat_action(chat_id, "chatActionTyping");
            }
        }
    }

    pub fn toggle_reaction(&mut self, chat_id: i64, msg_id: i64, emoji: &str) {
        let Some(entry) = self.chat.messages.get_mut(&chat_id) else {
            return;
        };
        let Some(msg) = entry.iter_mut().find(|m| m.id == msg_id) else {
            return;
        };
        let mut removing = false;
        if let Some(r) = msg.reactions.iter_mut().find(|r| r.emoji == emoji) {
            if r.is_chosen {
                r.is_chosen = false;
                r.count -= 1;
                removing = true;
            } else {
                r.is_chosen = true;
                r.count += 1;
            }
        }
        if !removing
            && let Some(path) = self.media.animated_emoji_paths.get(emoji).cloned()
        {
            self.media.emoji_anims.replay(&path);
        } else {
            msg.reactions.push(ReactionInfo {
                emoji: emoji.to_string(),
                count: 1,
                is_chosen: true,
            });
        }
        msg.reactions.retain(|r| r.count > 0);
        if msg_id > 0
            && let Some(td) = &self.td
        {
            if removing {
                td.remove_reaction(chat_id, msg_id, emoji);
            } else {
                td.add_reaction(chat_id, msg_id, emoji);
            }
        }
    }

    pub fn run_chat_search(&mut self) {
        let Some(chat_id) = self.chat.selected_chat else {
            return;
        };
        let q = self.chat.chat_search_input.text.trim().to_string();
        if q.is_empty() {
            self.chat.chat_search_last_query.clear();
            self.chat.chat_search_matches.clear();
            self.chat.chat_search_index = 0;
            return;
        }
        self.chat.chat_search_last_query = q.clone();
        // Immediate local match while TDLib fetches full server history.
        let ql = q.to_lowercase();
        if let Some(list) = self.chat.messages.get(&chat_id) {
            let ids: Vec<i64> = list
                .iter()
                .rev()
                .filter(|m| m.text.to_lowercase().contains(&ql))
                .map(|m| m.id)
                .collect();
            if !ids.is_empty() {
                self.chat.chat_search_matches = ids;
                self.chat.chat_search_index = 0;
            }
        }
        if let Some(td) = &self.td {
            td.search_chat_messages(chat_id, &q);
        }
    }

    pub fn sender_display_name(&self, msg: &ChatMessage) -> String {
        if msg.is_outgoing {
            return "Вы".into();
        }
        if let Some(uid) = msg.sender_user_id
            && let Some(name) = self.profile.user_names.get(&uid)
            && !name.is_empty()
        {
            return name.clone();
        }
        if let Some(cid) = msg.sender_chat_id
            && let Some(chat) = self.sidebar.chats.get(&cid)
        {
            return chat.title.clone();
        }
        if let Some(chat) = self.sidebar.chats.get(&msg.chat_id) {
            return chat.title.clone();
        }
        "Сообщение".into()
    }

    pub fn jump_to_message(&mut self, msg_id: i64, tx: &mut Tx) {
        self.chat.reply_highlight_msg = Some((msg_id, std::time::Instant::now()));
        let render_key = self
            .chat
            .stable_msg_keys
            .get(&msg_id)
            .copied()
            .unwrap_or(msg_id);
        tx.release_stick_bottom("messages");
        tx.scroll_center_in("messages", format!("msg-{render_key}"));
    }

    pub fn step_chat_search(&mut self, delta: isize, tx: &mut Tx) {
        let len = self.chat.chat_search_matches.len();
        if len == 0 {
            return;
        }
        let next =
            (self.chat.chat_search_index as isize + delta).rem_euclid(len as isize) as usize;
        self.chat.chat_search_index = next;
        let msg_id = self.chat.chat_search_matches[next];
        let render_key = self
            .chat
            .stable_msg_keys
            .get(&msg_id)
            .copied()
            .unwrap_or(msg_id);
        tx.scroll_center_in("messages", format!("msg-{render_key}"));
    }

    pub fn forward_to_chat(&mut self, target_chat_id: i64) {
        let Some((from_chat_id, message_ids)) = self.chat.forward_draft.take() else {
            return;
        };
        if message_ids.is_empty() {
            return;
        }
        if let Some(td) = &self.td {
            td.forward_messages(target_chat_id, from_chat_id, message_ids);
        }
    }

    pub fn insert_emoji_in_composer(&mut self, emoji: &str) {
        self.chat.composer.text.push_str(emoji);
        let end = self.chat.composer.text.len();
        self.chat.composer.focus = end;
        self.chat.composer.anchor = end;
    }

    pub fn stage_attachments(&mut self, paths: Vec<PathBuf>) {
        for p in paths {
            let lower = p.to_string_lossy().to_lowercase();
            if lower.ends_with(".png")
                || lower.ends_with(".jpg")
                || lower.ends_with(".jpeg")
                || lower.ends_with(".webp")
                || lower.ends_with(".bmp")
            {
                self.media.images.request(p.clone(), false);
            }
            if !self.chat.pending_attachments.iter().any(|x| x == &p) {
                self.chat.pending_attachments.push(p);
            }
        }
    }

    pub fn remove_pending_attachment(&mut self, idx: usize) {
        if idx < self.chat.pending_attachments.len() {
            self.chat.pending_attachments.remove(idx);
        }
    }

    pub fn send_attached_files(&mut self, paths: Vec<PathBuf>, tx: &mut Tx) {
        let Some(chat_id) = self.chat.selected_chat else {
            return;
        };
        let caption = self.chat.composer.text.trim().to_string();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let topic_id = self.active_topic_for(chat_id);
        let mut last_temp_id = None;
        for (idx, path) in paths.into_iter().enumerate() {
            let cap = if idx == 0 { caption.as_str() } else { "" };
            let path_str = path.to_string_lossy().to_string();
            let file_name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "Файл".into());
            let file_size = std::fs::metadata(&path).ok().map(|m| m.len() as i64);
            let lower = path_str.to_lowercase();
            let is_image = lower.ends_with(".png")
                || lower.ends_with(".jpg")
                || lower.ends_with(".jpeg")
                || lower.ends_with(".webp")
                || lower.ends_with(".bmp");
            let is_video = lower.ends_with(".mp4")
                || lower.ends_with(".mov")
                || lower.ends_with(".mkv")
                || lower.ends_with(".webm");
            if is_image {
                self.media.images.request(path.clone(), false);
            }
            let temp_id = self.chat.next_temp_id;
            self.chat.next_temp_id -= 1;
            last_temp_id = Some(temp_id);
            self.chat.messages.entry(chat_id).or_default().push(ChatMessage {
                video_file_id: None,
                video_path: if is_video { Some(path.clone()) } else { None },
                id: temp_id,
                topic_id: topic_id.unwrap_or(0),
                chat_id,
                sender_user_id: None,
                sender_chat_id: None,
                text: cap.to_string(),
                date: now,
                is_outgoing: true,
                photo_file_id: None,
                photo_path: if is_image { Some(path) } else { None },
                media_kind: Some(
                    if is_image {
                        "photo"
                    } else if is_video {
                        "video"
                    } else {
                        "document"
                    }
                    .into(),
                ),
                file_name: if is_image { None } else { Some(file_name) },
                file_size: if is_image { None } else { file_size },
                duration: None,
                reply_to_message_id: None,
                reactions: Vec::new(),
                entities: Vec::new(),
                link_preview: None,
                voice_file_id: None,
                voice_path: None,
                waveform: Vec::new(),
                sticker_file_id: None,
                sticker_path: None,
                sticker_is_tgs: false,
                view_count: 0,
                forward_count: 0,
                reply_count: 0,
                author_signature: String::new(),
                media_album_id: 0,
                gift_info: None,
                forward_origin: None,
            });
            if let Some(td) = &self.td {
                td.send_file_message(chat_id, topic_id, &path_str, cap);
            }
        }
        if let Some(tid) = last_temp_id {
            tx.scroll_to_bottom("messages");
            tx.launch_rising("attach-btn", format!("msg-{tid}"), 18.0);
            self.chat.composer = TextEdit::new("");
            tx.focus("composer-input", false);
        }
    }

    pub fn send_current_message(&mut self, tx: &mut Tx) {
        if !self.chat.pending_attachments.is_empty() {
            let paths = std::mem::take(&mut self.chat.pending_attachments);
            self.send_attached_files(paths, tx);
            return;
        }
        let body = self.chat.composer.text.trim().to_string();
        if body.is_empty() {
            return;
        }
        let Some(chat_id) = self.chat.selected_chat else {
            return;
        };
        if let Some((edit_id, _)) = self.chat.editing.take() {
            if let Some(td) = &self.td {
                td.edit_message_text(chat_id, edit_id, &body);
            }
            if let Some(list) = self.chat.messages.get_mut(&chat_id)
                && let Some(m) = list.iter_mut().find(|m| m.id == edit_id)
            {
                m.text = body;
            }
        } else {
            let reply_id = self.chat.reply_to.take().map(|(id, _)| id);
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            let temp_id = self.chat.next_temp_id;
            self.chat.next_temp_id -= 1;

            let topic_id = self.active_topic_for(chat_id);
            let (plain, entities) = crate::markdown::parse_markdown(&body);
            self.chat.messages.entry(chat_id).or_default().push(ChatMessage {
                video_file_id: None,
                video_path: None,
                id: temp_id,
                topic_id: topic_id.unwrap_or(0),
                chat_id,
                sender_user_id: None,
                sender_chat_id: None,
                text: plain,
                date: now,
                is_outgoing: true,
                photo_file_id: None,
                photo_path: None,
                media_kind: None,
                file_name: None,
                file_size: None,
                duration: None,
                reply_to_message_id: reply_id,
                reactions: Vec::new(),
                entities,
                link_preview: None,
                voice_file_id: None,
                voice_path: None,
                waveform: Vec::new(),
                sticker_file_id: None,
                sticker_path: None,
                sticker_is_tgs: false,
                view_count: 0,
                forward_count: 0,
                reply_count: 0,
                author_signature: String::new(),
                media_album_id: 0,
                gift_info: None,
                forward_origin: None,
            });
            if let Some(chat) = self.sidebar.chats.get_mut(&chat_id) {
                chat.last_message = body.clone();
                chat.last_message_id = temp_id;
                chat.last_message_date = now;
                chat.last_message_outgoing = true;
            }
            tx.scroll_to_bottom("messages");
            tx.launch_rising("composer-input", format!("msg-{temp_id}"), 18.0);

            if let Some(td) = &self.td {
                if let Some(tid) = topic_id {
                    td.send_topic_text_message(
                        chat_id,
                        tid,
                        &body,
                        reply_id,
                        self.chat.silent_send,
                    );
                } else {
                    td.send_text_message_with_options(
                        chat_id,
                        &body,
                        reply_id,
                        self.chat.silent_send,
                    );
                }
            }
        }
        self.chat.composer = TextEdit::new("");
        tx.focus("composer-input", false);
    }

    pub fn open_channel_comments(&mut self, chat_id: i64, post_message_id: i64) {
        self.chat.comments_thread = Some((chat_id, post_message_id, 0, Vec::new()));
        self.chat.comment_input = TextEdit::new("");
        if let Some(td) = &self.td {
            td.get_message_thread(chat_id, post_message_id);
        }
    }

    pub fn send_channel_comment(&mut self) {
        let body = self.chat.comment_input.text.trim().to_string();
        if body.is_empty() {
            return;
        }
        let Some((thread_chat_id, _post_id, thread_id, list)) = self.chat.comments_thread.as_mut()
        else {
            return;
        };
        if *thread_id == 0 {
            return;
        }
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let temp_id = self.chat.next_temp_id;
        self.chat.next_temp_id -= 1;
        let (plain, entities) = crate::markdown::parse_markdown(&body);
        let c_id = *thread_chat_id;
        let t_id = *thread_id;
        list.push(ChatMessage {
            id: temp_id,
            chat_id: c_id,
            topic_id: 0,
            sender_user_id: self.settings.me.as_ref().map(|m| m.id),
            sender_chat_id: None,
            text: plain,
            date: now,
            is_outgoing: true,
            photo_file_id: None,
            photo_path: None,
            video_file_id: None,
            video_path: None,
            media_kind: None,
            file_name: None,
            file_size: None,
            duration: None,
            reply_to_message_id: None,
            reactions: Vec::new(),
            entities,
            link_preview: None,
            voice_file_id: None,
            voice_path: None,
            waveform: Vec::new(),
            sticker_file_id: None,
            sticker_path: None,
            sticker_is_tgs: false,
            view_count: 0,
            forward_count: 0,
            reply_count: 0,
            author_signature: String::new(),
            media_album_id: 0,
            gift_info: None,
            forward_origin: None,
        });
        if let Some(td) = &self.td {
            td.send_thread_message(c_id, t_id, &body);
        }
        self.chat.comment_input = TextEdit::new("");
    }

    pub fn open_channel_event_log(&mut self, chat_id: i64) {
        self.profile.event_log_open = true;
        if let Some(td) = &self.td {
            td.get_chat_event_log(chat_id, 100);
        }
    }

    pub fn open_channel_stats(&mut self, chat_id: i64) {
        self.profile.stats_open = true;
        self.profile.stats_tab = 0;
        if let Some(td) = &self.td {
            td.get_chat_statistics(chat_id, true);
        }
    }

    pub fn delete_channel_chat(&mut self, chat_id: i64) {
        if let Some(td) = &self.td {
            td.delete_chat(chat_id);
        }
        self.profile.open = false;
        self.chat.selected_chat = None;
        self.sidebar.chats.remove(&chat_id);
        self.sidebar.cache_dirty = true;
        self.rebuild_chat_order();
    }

    pub fn open_saved_messages(&mut self) {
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
            return;
        }
        if let Some(td) = &self.td {
            td.create_private_chat(me_id);
        }
        self.select_chat(me_id);
    }
}
