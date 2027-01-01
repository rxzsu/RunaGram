use super::*;
use crate::tdlib::ReactionInfo;
use rune::Tx;

impl State {
    pub fn select_chat(&mut self, chat_id: i64) {
        // Persist draft for the previously open chat before switching.
        self.flush_draft_for_current();
        if self.chat.voice_rec.is_some() {
            self.cancel_voice_recording();
        }
        self.chat.voice_error.clear();
        self.chat.selected_chat = Some(chat_id);
        self.chat.saved_tab = 0;
        self.chat.saved_tag_filter = None;
        let unread_n = self
            .sidebar
            .chats
            .get(&chat_id)
            .map(|c| c.unread_count.max(0) as usize)
            .unwrap_or(0);
        self.chat.unread_divider = (unread_n > 0).then_some((chat_id, unread_n));
        self.chat.selected_msg = None;
        self.chat.scheduled_open = false;
        self.profile.open = false;
        self.profile.selected_gift = None;
        self.profile.rating_modal_open = false;
        self.profile.playlist_open = false;
        self.profile.gram_card_open = false;
        let me_prem = self
            .settings
            .me
            .as_ref()
            .is_some_and(|me| self.profile.user_is_premium.contains(&me.id));
        if !me_prem
            && !self.chat.sponsored_messages.contains_key(&chat_id)
            && let Some(td) = &self.td
        {
            td.get_chat_sponsored_messages(chat_id);
        }
        for (_, p) in self.media.inline_videos.drain() {
            p.pause();
        }
        self.sync_inline_videos_for_chat(chat_id);
        self.media.lottie.trim_unused();
        self.chat.reply_to = None;
        self.chat.editing = None;
        let draft = self
            .sidebar
            .chats
            .get(&chat_id)
            .map(|c| c.draft_text.clone())
            .unwrap_or_default();
        self.chat.composer = TextEdit::new(draft.clone());
        self.chat.last_draft_sent.insert(chat_id, draft);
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
        self.chat
            .pending_load_older
            .store(0, std::sync::atomic::Ordering::Relaxed);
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
            if self.is_saved_chat(chat_id)
                && let Some(tag) = self.chat.saved_tag_filter.clone()
            {
                // Next page of the tag-filtered Saved Messages search.
                td.search_saved_messages(Some(tag.as_str()), "", oldest_id - 1);
            } else if let Some(tid) = self.active_topic_for(chat_id) {
                td.get_forum_topic_history(chat_id, tid, oldest_id, 40);
            } else {
                td.get_chat_history(chat_id, oldest_id, 40);
            }
        }
    }

    pub fn maybe_query_inline_bot(&mut self) {
        let Some(chat_id) = self.chat.selected_chat else {
            return;
        };
        let raw = self.chat.composer.text.clone();
        let parsed = raw.strip_prefix('@').and_then(|rest| {
            let (bot, query) = rest.split_once(' ')?;
            if bot.len() >= 3
                && bot.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            {
                Some((bot.to_ascii_lowercase(), query.trim().to_string()))
            } else {
                None
            }
        });
        let Some((bot_name, query)) = parsed else {
            self.chat.inline_pending = None;
            self.chat.inline_results = None;
            self.chat.inline_last_sent.clear();
            return;
        };
        let sig = format!("{chat_id}:{bot_name}:{query}");
        if self.chat.inline_last_sent == sig {
            return;
        }
        self.chat.inline_last_sent = sig;
        self.chat.inline_pending = Some((bot_name.clone(), chat_id, query.clone()));
        let Some(td) = &self.td else {
            return;
        };
        if let Some(&bot_uid) = self.chat.inline_bot_cache.get(&bot_name) {
            td.get_inline_query_results(bot_uid, chat_id, &query, "");
        } else {
            td.resolve_inline_bot(&bot_name);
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
                is_paid: false,
                custom_emoji_id: None,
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
        let exists = self
            .chat
            .selected_chat
            .and_then(|cid| self.chat.messages.get(&cid))
            .is_some_and(|list| list.iter().any(|m| m.id == msg_id));
        if !exists
            && let (Some(cid), Some(td)) = (self.chat.selected_chat, &self.td)
        {
            // Fetch 20 newer + target + 19 older messages around the pinned/replied message.
            td.get_chat_history_around(cid, msg_id, -20, 40);
            self.toast("Загрузка сообщений рядом…".into());
        }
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
        let all_media = paths.len() >= 2
            && paths.iter().all(|p| {
                let l = p.to_string_lossy().to_lowercase();
                l.ends_with(".png")
                    || l.ends_with(".jpg")
                    || l.ends_with(".jpeg")
                    || l.ends_with(".webp")
                    || l.ends_with(".bmp")
                    || l.ends_with(".mp4")
                    || l.ends_with(".mov")
                    || l.ends_with(".mkv")
                    || l.ends_with(".webm")
            });
        let album_paths = if all_media { Some(paths.clone()) } else { None };
        let local_album_id = if all_media {
            let aid = self.chat.next_temp_id;
            self.chat.next_temp_id -= 1;
            aid
        } else {
            0
        };
        let mut last_temp_id = None;
        let first_caption = caption.clone();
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
                thread_id: 0,
                chat_id,
                sender_user_id: None,
                sender_chat_id: None,
                text: cap.to_string(),
                date: now,
                edit_date: 0,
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
            sticker_set_id: None,
                view_count: 0,
                forward_count: 0,
                reply_count: 0,
                recent_replier_ids: Vec::new(),
                author_signature: String::new(),
                media_album_id: local_album_id,
                gift_info: None,
                ton_transfer: None,
                poll: None,
                extra: None,
                forward_origin: None,
                reply_markup: Vec::new(),
                reply_keyboard: Vec::new(),
                rich_tables: Vec::new(),
                rich_partial: false,
            has_spoiler: false,
            self_destruct_seconds: 0,
            via_bot_user_id: 0,
            is_content_opened: true,
            });
            if album_paths.is_none()
                && let Some(td) = &self.td
            {
                td.send_file_message(chat_id, topic_id, &path_str, cap);
            }
        }
        if let Some(ap) = album_paths
            && let Some(td) = &self.td
        {
            td.send_media_album(chat_id, &ap, &caption, None, topic_id);
        }
        if let Some(tid) = last_temp_id {
            let max_order = self
                .sidebar
                .chats
                .values()
                .map(|c| c.order)
                .max()
                .unwrap_or(0);
            if let Some(chat) = self.sidebar.chats.get_mut(&chat_id) {
                chat.last_message = if first_caption.is_empty() {
                    if local_album_id != 0 {
                        "Альбом".into()
                    } else {
                        "Вложение".into()
                    }
                } else {
                    first_caption
                };
                chat.last_message_id = tid;
                chat.last_message_date = now;
                chat.last_message_outgoing = true;
                chat.draft_text.clear();
                if chat.order <= max_order {
                    chat.order = max_order.saturating_add(1);
                }
            }
            self.sidebar.manual_order.retain(|&id| id != chat_id);
            self.sidebar.cache_dirty = true;
            self.rebuild_chat_order();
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
                thread_id: 0,
                chat_id,
                sender_user_id: None,
                sender_chat_id: None,
                text: plain,
                date: now,
                edit_date: 0,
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
            sticker_set_id: None,
                view_count: 0,
                forward_count: 0,
                reply_count: 0,
                recent_replier_ids: Vec::new(),
                author_signature: String::new(),
                media_album_id: 0,
                gift_info: None,
                ton_transfer: None,
                poll: None,
                extra: None,
                forward_origin: None,
                reply_markup: Vec::new(),
                reply_keyboard: Vec::new(),
                rich_tables: Vec::new(),
                rich_partial: false,
            has_spoiler: false,
            self_destruct_seconds: 0,
            via_bot_user_id: 0,
            is_content_opened: true,
            });
            let max_order = self
                .sidebar
                .chats
                .values()
                .map(|c| c.order)
                .max()
                .unwrap_or(0);
            if let Some(chat) = self.sidebar.chats.get_mut(&chat_id) {
                chat.last_message = body.clone();
                chat.last_message_id = temp_id;
                chat.last_message_date = now;
                chat.last_message_outgoing = true;
                chat.draft_text.clear();
                if chat.order <= max_order {
                    chat.order = max_order.saturating_add(1);
                }
            }
            self.sidebar.manual_order.retain(|&id| id != chat_id);
            self.sidebar.cache_dirty = true;
            self.rebuild_chat_order();
            self.chat.last_draft_sent.insert(chat_id, String::new());
            if let Some(td) = &self.td {
                td.set_chat_draft_message(chat_id, topic_id, "");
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
        self.profile.comment_sender_current = None;
        self.profile.comment_senders.clear();
        self.profile.comment_sender_chat = 0;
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
            thread_id: 0,
            sender_user_id: self.settings.me.as_ref().map(|m| m.id),
            sender_chat_id: None,
            text: plain,
            date: now,
            edit_date: 0,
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
            sticker_set_id: None,
            view_count: 0,
            forward_count: 0,
            reply_count: 0,
            recent_replier_ids: Vec::new(),
            author_signature: String::new(),
            media_album_id: 0,
            gift_info: None,
            ton_transfer: None,
                poll: None,
                extra: None,
            forward_origin: None,
            reply_markup: Vec::new(),
            reply_keyboard: Vec::new(),
            rich_tables: Vec::new(),
            rich_partial: false,
            has_spoiler: false,
            self_destruct_seconds: 0,
            via_bot_user_id: 0,
            is_content_opened: true,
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
            td.get_saved_messages_tags(0);
            td.create_private_chat(me_id);
        }
        self.select_chat(me_id);
    }

    pub fn flush_draft_for_current(&mut self) {
        let Some(chat_id) = self.chat.selected_chat else {
            return;
        };
        if self.chat.editing.is_some() {
            return;
        }
        let text = self.chat.composer.text.trim().to_string();
        let prev = self.chat.last_draft_sent.get(&chat_id).map(|s| s.as_str()).unwrap_or("");
        if text == prev {
            return;
        }
        let topic_id = self.active_topic_for(chat_id);
        if let Some(td) = &self.td {
            td.set_chat_draft_message(chat_id, topic_id, &text);
        }
        if let Some(c) = self.sidebar.chats.get_mut(&chat_id) {
            c.draft_text = text.clone();
            self.sidebar.cache_dirty = true;
        }
        self.chat.last_draft_sent.insert(chat_id, text);
    }

    pub fn toggle_chat_pin(&mut self, chat_id: i64) {
        let (is_pinned, is_archived) = self
            .sidebar
            .chats
            .get(&chat_id)
            .map(|c| (c.is_pinned, c.is_archived))
            .unwrap_or((false, false));
        let next = !is_pinned;
        if next {
            let max_pins: usize = if is_archived {
                self.settings
                    .string_options
                    .get("pinned_archived_chat_count_max")
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(100)
            } else {
                let default_max = if self
                    .settings
                    .me
                    .as_ref()
                    .is_some_and(|me| self.profile.user_is_premium.contains(&me.id))
                {
                    10
                } else {
                    5
                };
                self.settings
                    .string_options
                    .get("pinned_chat_count_max")
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(default_max)
            };
            let current_pins = self
                .sidebar
                .chats
                .values()
                .filter(|c| c.is_archived == is_archived && c.is_pinned)
                .count();
            if current_pins >= max_pins {
                let msg = if is_archived {
                    format!("Достигнут лимит закреплённых чатов в архиве ({max_pins}).")
                } else {
                    format!(
                        "Достигнут лимит закреплённых чатов ({max_pins}). С Telegram Premium можно закрепить больше."
                    )
                };
                self.toast(msg);
                return;
            }
        }
        if let Some(td) = &self.td {
            td.toggle_chat_is_pinned(chat_id, next, is_archived);
        }
        if let Some(c) = self.sidebar.chats.get_mut(&chat_id) {
            c.is_pinned = next;
            self.sidebar.cache_dirty = true;
        }
        self.rebuild_chat_order();
    }

    pub fn toggle_chat_unread(&mut self, chat_id: i64) {
        let (unread_count, marked) = self
            .sidebar
            .chats
            .get(&chat_id)
            .map(|c| (c.unread_count, c.is_marked_as_unread))
            .unwrap_or((0, false));
        if unread_count > 0 || marked {
            self.mark_chat_read(chat_id);
            if let Some(td) = &self.td {
                td.toggle_chat_is_marked_as_unread(chat_id, false);
            }
            if let Some(c) = self.sidebar.chats.get_mut(&chat_id) {
                c.is_marked_as_unread = false;
                self.sidebar.cache_dirty = true;
            }
        } else {
            if let Some(td) = &self.td {
                td.toggle_chat_is_marked_as_unread(chat_id, true);
            }
            if let Some(c) = self.sidebar.chats.get_mut(&chat_id) {
                c.is_marked_as_unread = true;
                self.sidebar.cache_dirty = true;
            }
        }
    }

    pub fn toggle_chat_archive(&mut self, chat_id: i64) {
        let currently = self
            .sidebar
            .chats
            .get(&chat_id)
            .is_some_and(|c| c.is_archived);
        let next = !currently;
        if let Some(td) = &self.td {
            td.add_chat_to_list(chat_id, next);
        }
        if let Some(c) = self.sidebar.chats.get_mut(&chat_id) {
            c.is_archived = next;
            self.sidebar.cache_dirty = true;
        }
        self.rebuild_chat_order();
    }

    pub fn delete_chat_history_action(&mut self, chat_id: i64, remove_from_list: bool, revoke: bool) {
        if let Some(td) = &self.td {
            td.delete_chat_history(chat_id, remove_from_list, revoke);
        }
        self.chat.messages.remove(&chat_id);
        if remove_from_list {
            self.sidebar.chats.remove(&chat_id);
            if self.chat.selected_chat == Some(chat_id) {
                self.chat.selected_chat = None;
            }
            self.sidebar.cache_dirty = true;
            self.rebuild_chat_order();
        }
        self.toast(if remove_from_list {
            "Чат удалён".into()
        } else {
            "История очищена".into()
        });
    }

    pub fn toggle_archive_view(&mut self) {
        self.sidebar.show_archive = !self.sidebar.show_archive;
        if self.sidebar.show_archive {
            self.sidebar.chat_filter = ChatFilter::All;
            if !self.sidebar.archive_loaded
                && let Some(td) = &self.td
            {
                td.load_archive_chats(40);
                self.sidebar.archive_loaded = true;
            }
        }
        self.rebuild_chat_order();
    }

    pub fn open_contacts(&mut self) {
        self.contacts.open = true;
        self.contacts.status.clear();
        if !self.contacts.loaded
            && let Some(td) = &self.td
        {
            td.get_contacts();
        }
    }

    pub fn add_new_contact(&mut self) {
        let phone = self.contacts.phone_input.text.trim().to_string();
        let first = self.contacts.first_input.text.trim().to_string();
        let last = self.contacts.last_input.text.trim().to_string();
        if phone.is_empty() || first.is_empty() {
            self.contacts.status = "Введите номер и имя".into();
            return;
        }
        if let Some(td) = &self.td {
            td.add_contact(0, &phone, &first, &last);
            td.get_contacts();
        }
        self.contacts.status = "Контакт отправлен".into();
        self.contacts.first_input = TextEdit::new("");
        self.contacts.last_input = TextEdit::new("");
    }

    pub fn open_scheduled_messages(&mut self, chat_id: i64) {
        self.chat.scheduled_open = true;
        if let Some(td) = &self.td {
            td.get_chat_scheduled_messages(chat_id);
        }
    }

    pub fn schedule_current_message(&mut self, delay_secs: i64) {
        let Some(chat_id) = self.chat.selected_chat else {
            return;
        };
        let text = self.chat.composer.text.trim().to_string();
        if text.is_empty() {
            self.toast("Введите текст сообщения для отправки по расписанию".into());
            return;
        }
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let send_date = (now + delay_secs) as i32;
        let reply_id = self.chat.reply_to.as_ref().map(|(id, _)| *id);
        let topic_id = self.active_topic_for(chat_id);
        if let Some(td) = &self.td {
            td.send_text_message_scheduled(chat_id, &text, send_date, reply_id, topic_id);
            td.set_chat_draft_message(chat_id, topic_id, "");
            td.get_chat_scheduled_messages(chat_id);
        }
        self.chat.composer = TextEdit::new("");
        self.chat.reply_to = None;
        self.chat.last_draft_sent.insert(chat_id, String::new());
        if let Some(c) = self.sidebar.chats.get_mut(&chat_id) {
            c.draft_text.clear();
            c.has_scheduled_messages = true;
        }
        self.toast("Сообщение запланировано".into());
    }

    pub fn request_message_link(&mut self, chat_id: i64, message_id: i64) {
        if let Some(td) = &self.td {
            td.get_message_link(chat_id, message_id);
        }
        self.toast("Получение ссылки…".into());
    }

    pub fn toast(&mut self, msg: String) {
        self.chat.status_toast = Some((msg, std::time::Instant::now()));
    }

    pub fn cycle_reaction_notif_msg(&mut self) {
        let mut s = self.settings.reaction_notif;
        s.message_reaction_source = s.message_reaction_source.next();
        self.settings.reaction_notif = s;
        if let Some(td) = &self.td {
            td.set_reaction_notification_settings(&s);
        }
    }

    pub fn cycle_reaction_notif_story(&mut self) {
        let mut s = self.settings.reaction_notif;
        s.story_reaction_source = s.story_reaction_source.next();
        self.settings.reaction_notif = s;
        if let Some(td) = &self.td {
            td.set_reaction_notification_settings(&s);
        }
    }

    pub fn cycle_reaction_notif_poll(&mut self) {
        let mut s = self.settings.reaction_notif;
        s.poll_vote_source = s.poll_vote_source.next();
        self.settings.reaction_notif = s;
        if let Some(td) = &self.td {
            td.set_reaction_notification_settings(&s);
        }
    }

    pub fn toggle_reaction_notif_preview(&mut self) {
        let mut s = self.settings.reaction_notif;
        s.show_preview = !s.show_preview;
        self.settings.reaction_notif = s;
        if let Some(td) = &self.td {
            td.set_reaction_notification_settings(&s);
        }
    }

    pub fn set_language_pack(&mut self, pack_id: String) {
        self.settings
            .string_options
            .insert("language_pack_id".into(), pack_id.clone());
        self.i18n.set_lang(pack_id.clone());
        if let Some(td) = &self.td {
            td.set_string_option("localization_target", "tdesktop");
            td.set_string_option("language_pack_id", &pack_id);
            td.synchronize_language_pack(&pack_id);
            td.get_language_pack_strings(&pack_id, crate::i18n::CORE_KEYS);
        }
        self.settings.status = format!("Язык TDLib: {pack_id}");
    }

    pub fn set_profile_accent(&mut self, id: i32) {
        self.settings.profile_accent_id = id;
        if let Some(td) = &self.td {
            td.set_profile_accent_color(id);
        }
        self.settings.status = "Акцент профиля обновлён".into();
    }

    pub fn cycle_chat_auto_delete(&mut self, chat_id: i64) {
        let cur = self.profile.auto_delete_days.get(&chat_id).copied().unwrap_or(0);
        let next = match cur {
            0 => 1,
            1 => 7,
            7 => 30,
            _ => 0,
        };
        self.profile.auto_delete_days.insert(chat_id, next);
        if let Some(td) = &self.td {
            td.set_chat_auto_delete_time(chat_id, next * 86400);
        }
        self.toast(if next == 0 {
            "Автоудаление выключено".into()
        } else {
            format!("Автоудаление: {next} дн.")
        });
    }

    pub fn toggle_block_user(&mut self, user_id: i64) {
        let blocked = !self.profile.blocked_users.contains(&user_id);
        if blocked {
            self.profile.blocked_users.insert(user_id);
        } else {
            self.profile.blocked_users.remove(&user_id);
        }
        if let Some(td) = &self.td {
            td.set_user_blocked(user_id, blocked);
        }
        self.toast(if blocked {
            "Пользователь заблокирован".into()
        } else {
            "Пользователь разблокирован".into()
        });
    }

    pub fn remove_user_contact(&mut self, user_id: i64) {
        self.contacts.user_ids.retain(|&id| id != user_id);
        if let Some(td) = &self.td {
            td.remove_contacts(vec![user_id]);
        }
        self.toast("Контакт удалён".into());
    }

    pub fn start_secret_chat(&mut self, user_id: i64) {
        if let Some(td) = &self.td {
            td.create_new_secret_chat(user_id);
        }
        self.toast("Запрос на секретный чат отправлен".into());
    }

    pub fn toggle_protected_content(&mut self, chat_id: i64) {
        let protected = !self.profile.protected_chats.contains(&chat_id);
        if protected {
            self.profile.protected_chats.insert(chat_id);
        } else {
            self.profile.protected_chats.remove(&chat_id);
        }
        if let Some(td) = &self.td {
            td.toggle_chat_has_protected_content(chat_id, protected);
        }
        self.toast(if protected {
            "Копирование запрещено".into()
        } else {
            "Копирование разрешено".into()
        });
    }

    pub fn open_wallet_send_to(&mut self, address: String) {
        self.settings.wallet_open = true;
        self.settings.wallet_mode = 2; // send
        self.settings.wallet_send_to = TextEdit::new(address);
        self.settings.wallet_send_status.clear();
        if let Some(td) = &self.td {
            td.load_ton_wallet_state();
            td.get_ton_wallet_transactions(30);
            td.get_ton_wallet_staking_info();
            td.get_ton_wallet_nfts(20);
        }
    }

    pub fn open_story_viewer(&mut self, chat_id: i64) {
        let ids = self
            .sidebar
            .active_stories
            .get(&chat_id)
            .map(|st| st.story_ids.clone())
            .unwrap_or_default();
        if ids.is_empty() {
            if let Some(td) = &self.td {
                td.get_chat_active_stories(chat_id);
            }
            return;
        }
        let sid = ids[0];
        self.profile.story_viewer = Some((chat_id, 0));
        if let Some(td) = &self.td {
            td.get_story(chat_id, sid);
            td.open_story(chat_id, sid);
        }
    }

    pub fn step_story_viewer(&mut self, delta: isize) {
        let Some((chat_id, idx)) = self.profile.story_viewer else {
            return;
        };
        let ids = self
            .sidebar
            .active_stories
            .get(&chat_id)
            .map(|st| st.story_ids.clone())
            .unwrap_or_default();
        if ids.is_empty() {
            self.close_story_viewer();
            return;
        }
        let prev_sid = ids.get(idx).copied().unwrap_or(0);
        let next_i = idx as isize + delta;
        if next_i < 0 || next_i as usize >= ids.len() {
            self.close_story_viewer();
            return;
        }
        let next_idx = next_i as usize;
        let next_sid = ids[next_idx];
        self.profile.story_viewer = Some((chat_id, next_idx));
        if let Some(td) = &self.td {
            if prev_sid != 0 {
                td.close_story(chat_id, prev_sid);
            }
            td.get_story(chat_id, next_sid);
            td.open_story(chat_id, next_sid);
        }
    }

    pub fn close_story_viewer(&mut self) {
        if let Some((chat_id, idx)) = self.profile.story_viewer.take()
            && let Some(sid) = self
                .sidebar
                .active_stories
                .get(&chat_id)
                .and_then(|st| st.story_ids.get(idx))
                .copied()
            && let Some(td) = &self.td
        {
            td.close_story(chat_id, sid);
        }
    }

    pub fn open_gift_shop(&mut self, user_id: i64) {
        self.profile.gift_shop_user = Some(user_id);
        self.profile.gift_shop_note = TextEdit::new("");
        self.profile.gift_shop_anon = false;
        self.profile.gift_shop_tab = 0;
        self.profile.gift_shop_selected = None;
        self.profile.gift_shop_premium_selected = None;
        self.profile.gift_shop_resale_gift_id = None;
        self.profile.gift_shop_resale_items.clear();
        self.profile.gift_shop_resale_total = 0;
        self.profile.gift_shop_resale_offset.clear();
        self.profile.gift_shop_resale_loading = false;
        self.profile.gift_shop_resale_order = 0;
        self.profile.gift_shop_resale_currency = 0;
        self.profile.gift_shop_resale_query = TextEdit::new("");
        self.profile.gift_shop_resale_selected = None;
        if let Some(td) = &self.td {
            if self.profile.available_gifts.is_empty() {
                td.get_available_gifts();
            }
            if self.profile.premium_gift_options.is_empty() {
                td.get_premium_gift_payment_options();
            }
        }
    }

    pub fn check_for_updates(&mut self) {
        if self.settings.updater.checking || self.settings.updater.downloading {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        self.settings.updater_rx = Some(rx);
        self.settings.updater.checking = true;
        self.settings.updater.error = None;
        self.settings.updater.status = "Проверка обновлений…".into();
        crate::updater::spawn_check(tx, self.td_waker.clone());
    }

    pub fn start_update_download(&mut self) {
        if self.settings.updater.downloading {
            return;
        }
        let Some(plan) = self.settings.updater.plan.clone() else {
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        self.settings.updater_rx = Some(rx);
        self.settings.updater.downloading = true;
        self.settings.updater.error = None;
        self.settings.updater.progress_done = 0;
        self.settings.updater.progress_total = plan.download_bytes.max(1);
        self.settings.updater.status = "Подготовка загрузки…".into();
        crate::updater::spawn_download(plan, tx, self.td_waker.clone());
    }

    pub fn poll_updater(&mut self) -> bool {
        let mut events = Vec::new();
        if let Some(rx) = &self.settings.updater_rx {
            while let Ok(ev) = rx.try_recv() {
                events.push(ev);
            }
        }
        if events.is_empty() {
            return false;
        }
        for ev in events {
            match ev {
                crate::updater::UpdaterEvent::UpToDate(ver) => {
                    self.settings.updater.checking = false;
                    self.settings.updater.plan = None;
                    self.settings.updater.status = format!("У вас последняя версия (v{ver})");
                }
                crate::updater::UpdaterEvent::UpdateAvailable(plan) => {
                    self.settings.updater.checking = false;
                    let ver = plan.manifest.version.clone();
                    self.settings.updater.status = format!("Доступно обновление v{ver}");
                    self.settings.updater.plan = Some(plan);
                    self.toast(format!("Доступно обновление v{ver} — Настройки → О программе"));
                }
                crate::updater::UpdaterEvent::Progress {
                    stage,
                    done_bytes,
                    total_bytes,
                } => {
                    self.settings.updater.status = stage;
                    self.settings.updater.progress_done = done_bytes;
                    self.settings.updater.progress_total = total_bytes.max(1);
                }
                crate::updater::UpdaterEvent::ReadyToRestart {
                    version,
                    staged_exe,
                    setup_installer,
                } => {
                    self.settings.updater.downloading = false;
                    self.settings.updater.ready_version = Some(version.clone());
                    self.settings.updater.staged_exe = staged_exe;
                    self.settings.updater.setup_installer = setup_installer;
                    self.settings.updater.status =
                        format!("v{version} готова к установке (SHA-256 проверен)");
                }
                crate::updater::UpdaterEvent::Error(e) => {
                    self.settings.updater.checking = false;
                    self.settings.updater.downloading = false;
                    self.settings.updater.error = Some(e);
                }
            }
        }
        true
    }

    pub fn open_chat_peek(&mut self, chat_id: i64) {
        self.sidebar.peek_chat_id = Some(chat_id);
        self.sidebar.peek_video_rx = None;
        if let Some((_, p)) = self.sidebar.peek_video_player.take() {
            p.pause();
        }
        // Strictly read-only: NEVER call openChat or viewMessages here!
        if self.chat.messages.get(&chat_id).is_none_or(|v| v.len() < 4)
            && let Some(td) = &self.td
        {
            td.get_chat_history(chat_id, 0, 12);
        }
        self.sync_chat_peek_video();
    }

    pub fn close_chat_peek(&mut self) {
        self.sidebar.peek_chat_id = None;
        self.sidebar.peek_video_rx = None;
        if let Some((_, p)) = self.sidebar.peek_video_player.take() {
            p.pause();
        }
    }

    pub fn sync_chat_peek_video(&mut self) {
        let Some(cid) = self.sidebar.peek_chat_id else {
            return;
        };
        let Some(list) = self.chat.messages.get(&cid) else {
            return;
        };
        let latest_video = list
            .iter()
            .rev()
            .take(5)
            .find(|m| m.video_path.is_some() || m.video_file_id.is_some());
        if let Some(m) = latest_video {
            let mid = m.id;
            if let Some(path) = &m.video_path {
                if self
                    .sidebar
                    .peek_video_player
                    .as_ref()
                    .is_some_and(|(cur_mid, _)| *cur_mid == mid)
                    || self
                        .sidebar
                        .peek_video_rx
                        .as_ref()
                        .is_some_and(|(cur_mid, _)| *cur_mid == mid)
                {
                    return;
                }
                if let Some((_, old)) = self.sidebar.peek_video_player.take() {
                    old.pause();
                }
                // Open the peek player off the UI thread; `poll_video` installs it.
                let rx = super::media::spawn_muted_video_player(path, self.td_waker.clone());
                self.sidebar.peek_video_rx = Some((mid, rx));
            } else if let Some(fid) = m.video_file_id {
                self.request_file(fid, 20);
            }
        }
    }

    pub fn open_sticker_set_modal(&mut self, set_id: i64) {
        self.chat.sticker_set_modal_id = Some(set_id);
        self.chat.sticker_preview = None;
        self.chat.sticker_set_modal_pack = self
            .chat
            .sticker_packs
            .iter()
            .find(|p| p.id == set_id)
            .cloned();
        if let Some(td) = &self.td {
            td.get_sticker_set(set_id);
        }
    }

    pub fn open_collectible_info(&mut self, chat_id: i64, value: String, is_username: bool) {
        let clean = value.trim_start_matches('@').to_string();
        self.profile.collectible_modal = Some(crate::tdlib::CollectibleModalData {
            chat_id,
            value: clean.clone(),
            is_username,
            purchase_date: 0,
            currency: String::new(),
            amount: 0,
            cryptocurrency: String::new(),
            cryptocurrency_amount: 0,
            url: if is_username {
                format!("https://fragment.com/username/{clean}")
            } else {
                String::new()
            },
            loaded: false,
        });
        self.profile.collectible_spin_start = Some(std::time::Instant::now());
        if let Some(td) = &self.td {
            td.get_collectible_item_info(&clean, is_username);
        }
    }

    pub fn close_collectible_modal(&mut self) {
        self.profile.collectible_modal = None;
        self.profile.collectible_spin_start = None;
    }

    pub fn open_premium_showcase(&mut self) {
        self.profile.premium_showcase_open = true;
        self.profile.premium_showcase_idx = 0;
        if self.profile.premium_promos.is_empty()
            && let Some(td) = &self.td
        {
            td.get_premium_state();
        } else {
            self.sync_premium_showcase_player();
        }
    }

    pub fn close_premium_showcase(&mut self) {
        self.profile.premium_showcase_open = false;
        if let Some((_, p)) = self.profile.premium_showcase_player.take() {
            p.pause();
        }
    }

    pub fn step_premium_showcase(&mut self, delta: isize) {
        let len = self.profile.premium_promos.len();
        if len == 0 {
            return;
        }
        let cur = self.profile.premium_showcase_idx as isize;
        let next = (cur + delta).rem_euclid(len as isize) as usize;
        self.profile.premium_showcase_idx = next;
        self.sync_premium_showcase_player();
    }

    pub fn open_avatar_viewer(&mut self, chat_id: i64, user_id: Option<i64>) {
        if let Some(mut old) = self.profile.avatar_viewer.take()
            && let Some((_, p)) = old.video_player.take()
        {
            p.pause();
        }
        if let Some(p) = self
            .sidebar
            .chats
            .get(&chat_id)
            .and_then(|c| c.photo_path.clone())
        {
            self.media.images.request_pinned(p);
        }
        self.profile.avatar_viewer = Some(crate::state::AvatarViewerState {
            chat_id,
            user_id,
            index: 0,
            video_player: None,
            video_rx: None,
        });
        if let Some(uid) = user_id
            && let Some(td) = &self.td
        {
            td.get_user_profile_photos(uid, 0, 20);
        }
        self.sync_avatar_viewer_player();
    }

    pub fn close_avatar_viewer(&mut self) {
        if let Some(mut old) = self.profile.avatar_viewer.take()
            && let Some((_, p)) = old.video_player.take()
        {
            p.pause();
        }
    }

    pub fn step_avatar_viewer(&mut self, delta: isize) {
        let Some(v) = &mut self.profile.avatar_viewer else {
            return;
        };
        let len = v
            .user_id
            .and_then(|uid| self.profile.profile_photos.get(&uid))
            .map_or(0, Vec::len);
        if len <= 1 {
            return;
        }
        let next = (v.index as isize + delta).clamp(0, len as isize - 1) as usize;
        if next != v.index {
            v.index = next;
            self.sync_avatar_viewer_player();
        }
    }

    pub fn set_avatar_viewer_index(&mut self, idx: usize) {
        let Some(v) = &mut self.profile.avatar_viewer else {
            return;
        };
        let len = v
            .user_id
            .and_then(|uid| self.profile.profile_photos.get(&uid))
            .map_or(0, Vec::len);
        if idx < len && idx != v.index {
            v.index = idx;
            self.sync_avatar_viewer_player();
        }
    }

    pub fn sync_avatar_viewer_player(&mut self) {
        let (uid, idx) = match &self.profile.avatar_viewer {
            Some(v) => (v.user_id, v.index),
            None => return,
        };
        let vpath = uid
            .and_then(|u| self.profile.profile_photos.get(&u))
            .and_then(|list| list.get(idx))
            .and_then(|item| item.video_path.clone());
        let Some(v) = &mut self.profile.avatar_viewer else {
            return;
        };
        match vpath {
            Some(p) => {
                if v.video_player
                    .as_ref()
                    .is_some_and(|(cur_p, _)| cur_p == &p)
                    || v.video_rx.as_ref().is_some_and(|(cur_p, _)| cur_p == &p)
                {
                    return;
                }
                if let Some((_, old)) = v.video_player.take() {
                    old.pause();
                }
                // Open the avatar video player off the UI thread; `poll_video` installs it.
                let rx = super::media::spawn_muted_video_player(&p, self.td_waker.clone());
                v.video_rx = Some((p, rx));
            }
            None => {
                v.video_rx = None;
                if let Some((_, old)) = v.video_player.take() {
                    old.pause();
                }
            }
        }
    }

    pub fn sync_premium_showcase_player(&mut self) {
        if !self.profile.premium_showcase_open {
            return;
        }
        let idx = self.profile.premium_showcase_idx;
        let Some(item) = self.profile.premium_promos.get(idx) else {
            return;
        };
        let fid = item.video_file_id.unwrap_or(0);
        let path = item.video_path.clone();
        if let Some(p) = &path {
            if self
                .profile
                .premium_showcase_player
                .as_ref()
                .is_some_and(|(cur_fid, _)| *cur_fid == fid && fid != 0)
                || self
                    .profile
                    .premium_video_rx
                    .as_ref()
                    .is_some_and(|(cur_fid, _)| *cur_fid == fid && fid != 0)
            {
                return;
            }
            if let Some((_, old)) = self.profile.premium_showcase_player.take() {
                old.pause();
            }
            // Open the showcase video player off the UI thread; `poll_video` installs it.
            let rx = super::media::spawn_muted_video_player(p, self.td_waker.clone());
            self.profile.premium_video_rx = Some((fid, rx));
        } else if fid != 0 {
            self.profile.premium_video_rx = None;
            if let Some((_, old)) = self.profile.premium_showcase_player.take() {
                old.pause();
            }
            self.request_file(fid, 28);
        }
    }

    pub fn open_resale_marketplace(&mut self, gift_id: i64) {
        self.profile.gift_shop_selected = None;
        self.profile.gift_shop_premium_selected = None;
        self.profile.gift_shop_resale_gift_id = Some(gift_id);
        self.profile.gift_shop_resale_items.clear();
        self.profile.gift_shop_resale_total = 0;
        self.profile.gift_shop_resale_offset.clear();
        self.profile.gift_shop_resale_loading = true;
        self.profile.gift_shop_resale_selected = None;
        self.profile.gift_shop_resale_query = TextEdit::new("");
        if let Some(td) = &self.td {
            td.search_gifts_for_resale(
                gift_id,
                "",
                self.profile.gift_shop_resale_order,
                self.profile.gift_shop_resale_currency,
                "",
                30,
            );
        }
    }

    pub fn reload_resale_marketplace(&mut self, append: bool) {
        let Some(gift_id) = self.profile.gift_shop_resale_gift_id else {
            return;
        };
        let offset = if append {
            self.profile.gift_shop_resale_offset.clone()
        } else {
            self.profile.gift_shop_resale_items.clear();
            self.profile.gift_shop_resale_offset.clear();
            String::new()
        };
        let query = self.profile.gift_shop_resale_query.text.clone();
        self.profile.gift_shop_resale_loading = true;
        if let Some(td) = &self.td {
            td.search_gifts_for_resale(
                gift_id,
                &query,
                self.profile.gift_shop_resale_order,
                self.profile.gift_shop_resale_currency,
                &offset,
                30,
            );
        }
    }

    // ---- Composer attachment drafts (location / contact / poll / checklist) ----

    /// Sends the first picked audio file as a music message (`inputMessageAudio`).
    pub fn send_music_files(&mut self, paths: Vec<PathBuf>) {
        let Some(chat_id) = self.chat.selected_chat else {
            return;
        };
        let Some(path) = paths.first() else {
            return;
        };
        let title = path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "Аудио".into());
        let topic = self.active_topic_for(chat_id);
        let reply = self.chat.reply_to.take().map(|(id, _)| id);
        let silent = self.chat.silent_send;
        if let Some(td) = &self.td {
            td.send_audio_message(
                chat_id,
                topic,
                &path.to_string_lossy(),
                &title,
                "",
                reply,
                silent,
            );
        }
        self.chat.composer = TextEdit::new("");
    }

    pub fn send_article_draft(&mut self) {
        let Some(d) = self.chat.article_draft.as_ref() else {
            return;
        };
        let title = d.title.text.trim().to_string();
        let body = d.body.text.trim().to_string();
        if title.is_empty() && body.is_empty() {
            self.toast("Введите заголовок или текст статьи".into());
            return;
        }
        let Some(chat_id) = self.chat.selected_chat else {
            return;
        };
        let topic = self.active_topic_for(chat_id);
        let reply = self.chat.reply_to.take().map(|(id, _)| id);
        let silent = self.chat.silent_send;
        if let Some(td) = &self.td {
            td.send_rich_message(chat_id, topic, &title, &body, reply, silent);
        }
        self.chat.article_draft = None;
        self.chat.attach_menu_open = false;
    }

    pub fn send_location_draft(&mut self) {
        let Some(d) = self.chat.location_draft.as_ref() else {
            return;
        };
        let lat = d.lat.text.trim().replace(',', ".").parse::<f64>();
        let lon = d.lon.text.trim().replace(',', ".").parse::<f64>();
        let (Ok(lat), Ok(lon)) = (lat, lon) else {
            self.toast("Введите широту и долготу числами".into());
            return;
        };
        if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
            self.toast("Широта: -90…90, долгота: -180…180".into());
            return;
        }
        let Some(chat_id) = self.chat.selected_chat else {
            return;
        };
        let topic = self.active_topic_for(chat_id);
        if let Some(td) = &self.td {
            td.send_location_message(chat_id, topic, lat, lon);
        }
        self.chat.location_draft = None;
        self.chat.attach_menu_open = false;
    }

    pub fn send_contact_draft(&mut self) {
        let Some(d) = self.chat.contact_draft.as_ref() else {
            return;
        };
        let phone = d.phone.text.trim().to_string();
        let first = d.first.text.trim().to_string();
        let last = d.last.text.trim().to_string();
        if phone.is_empty() || first.is_empty() {
            self.toast("Укажите телефон и имя".into());
            return;
        }
        let Some(chat_id) = self.chat.selected_chat else {
            return;
        };
        let topic = self.active_topic_for(chat_id);
        if let Some(td) = &self.td {
            td.send_contact_message(chat_id, topic, &phone, &first, &last, 0);
        }
        self.chat.contact_draft = None;
        self.chat.attach_menu_open = false;
    }

    pub fn send_poll_draft(&mut self) {
        let Some(d) = self.chat.poll_draft.as_ref() else {
            return;
        };
        let question = d.question.text.trim().to_string();
        let options: Vec<String> = d
            .options
            .iter()
            .map(|o| o.text.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if question.is_empty() {
            self.toast("Введите вопрос опроса".into());
            return;
        }
        if options.len() < 2 {
            self.toast("Нужно минимум два варианта ответа".into());
            return;
        }
        let anonymous = d.anonymous;
        let multiple = d.multiple;
        let quiz = d.quiz;
        let explanation = d.explanation.text.trim().to_string();
        // Map the draft option index to the filtered (non-empty) option index.
        let correct = d.correct.and_then(|ci| {
            let mut filtered_idx = 0usize;
            for (i, o) in d.options.iter().enumerate() {
                if !o.text.trim().is_empty() {
                    if i == ci {
                        return Some(filtered_idx as i32);
                    }
                    filtered_idx += 1;
                }
            }
            None
        });
        if quiz && correct.is_none() {
            self.toast("Отметьте правильный вариант викторины".into());
            return;
        }
        let Some(chat_id) = self.chat.selected_chat else {
            return;
        };
        let topic = self.active_topic_for(chat_id);
        let reply = self.chat.reply_to.take().map(|(id, _)| id);
        let silent = self.chat.silent_send;
        if let Some(td) = &self.td {
            td.send_poll_message(
                chat_id,
                topic,
                &question,
                &options,
                anonymous,
                multiple,
                quiz,
                correct,
                &explanation,
                reply,
                silent,
            );
        }
        self.chat.poll_draft = None;
        self.chat.attach_menu_open = false;
    }

    pub fn send_checklist_draft(&mut self) {
        let Some(d) = self.chat.checklist_draft.as_ref() else {
            return;
        };
        let title = d.title.text.trim().to_string();
        let tasks: Vec<String> = d
            .tasks
            .iter()
            .map(|x| x.text.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if title.is_empty() || tasks.is_empty() {
            self.toast("Нужны название и хотя бы один пункт".into());
            return;
        }
        let Some(chat_id) = self.chat.selected_chat else {
            return;
        };
        let topic = self.active_topic_for(chat_id);
        let reply = self.chat.reply_to.take().map(|(id, _)| id);
        let silent = self.chat.silent_send;
        if let Some(td) = &self.td {
            td.send_checklist_message(chat_id, topic, &title, &tasks, reply, silent);
        }
        self.chat.checklist_draft = None;
        self.chat.attach_menu_open = false;
    }

    // ---- Chat photo / invite link edit ----

    pub fn set_chat_photo_from_path(&mut self, chat_id: i64, path: &std::path::Path) {
        if let Some(td) = &self.td {
            td.set_chat_photo(chat_id, &path.to_string_lossy());
            self.toast("Фото чата обновляется…".into());
        }
    }

    pub fn delete_chat_photo_action(&mut self, chat_id: i64) {
        if let Some(td) = &self.td {
            td.delete_chat_photo(chat_id);
            self.toast("Фото чата удаляется…".into());
        }
    }

    pub fn save_invite_edit(&mut self) {
        let Some(d) = self.chat.invite_edit.as_ref() else {
            return;
        };
        let name = d.name.text.trim().to_string();
        let limit = d.limit.text.trim().parse::<i32>().unwrap_or(0).max(0);
        let chat_id = d.chat_id;
        let link = d.link.clone();
        let creates = d.creates_join_request;
        if let Some(td) = &self.td {
            td.edit_chat_invite_link(chat_id, &link, &name, 0, limit, creates);
            self.toast("Ссылка обновлена".into());
        }
        self.chat.invite_edit = None;
    }

    // ---- Saved Messages tags / read date / t.me links ----

    /// True when the chat is the account's own Saved Messages chat.
    pub fn is_saved_chat(&self, chat_id: i64) -> bool {
        self.settings.me.as_ref().is_some_and(|me| {
            me.id == chat_id
                || self
                    .sidebar
                    .chats
                    .get(&chat_id)
                    .is_some_and(|c| c.user_id == Some(me.id))
        })
    }

    pub fn set_saved_tab(&mut self, tab: u8) {
        self.chat.saved_tab = tab;
        let Some(cid) = self.chat.selected_chat else {
            return;
        };
        if tab == 0 {
            // Back to the normal history view.
            if let Some(td) = &self.td {
                td.get_chat_history(cid, 0, 40);
            }
            return;
        }
        let key = match tab {
            1 => "media",
            2 => "files",
            3 => "links",
            4 => "music",
            5 => "voice",
            _ => "gif",
        };
        if let Some(td) = &self.td {
            td.search_saved_tab(cid, key);
        }
    }

    pub fn open_attach_bot(&mut self, bot_user_id: i64) {
        self.chat.attach_menu_open = false;
        let Some(chat_id) = self.chat.selected_chat else {
            return;
        };
        let bot = self
            .chat
            .attach_bots
            .iter()
            .find(|b| b.bot_user_id == bot_user_id)
            .cloned();
        let Some(bot) = bot else {
            return;
        };
        let Some(td) = &self.td else {
            return;
        };
        if bot.is_added {
            td.open_web_app(chat_id, bot_user_id, "");
        } else {
            td.toggle_bot_is_added_to_attachment_menu(
                bot_user_id,
                chat_id,
                true,
                bot.request_write_access,
            );
        }
    }

    pub fn set_saved_tag_filter(&mut self, tag: Option<String>) {
        self.chat.saved_tag_filter = tag.clone();
        if let Some(cid) = self.chat.selected_chat {
            self.chat.loading_more.remove(&cid);
            self.chat.history_exhausted.remove(&cid);
        }
        if let Some(td) = &self.td {
            td.search_saved_messages(tag.as_deref(), "", 0);
        }
    }

    pub fn request_message_read_date(&mut self, chat_id: i64, message_id: i64) {
        if let Some(td) = &self.td {
            td.get_message_read_date(chat_id, message_id);
        }
    }

    pub fn open_message_link(&mut self, url: &str) {
        if let Some(td) = &self.td {
            td.get_message_link_info(url);
        } else {
            self.toast("Нет подключения к TDLib".into());
        }
    }

    /// Resolves the current coordinates via the Windows Geolocation API (WinRT through
    /// PowerShell) on a worker thread; `poll_geolocation` fills the location draft.
    pub fn request_current_location(&mut self) {
        if self.media.geo_rx.is_some() {
            return;
        }
        if self.chat.location_draft.is_none() {
            self.chat.location_draft = Some(LocationDraft {
                lat: TextEdit::new(""),
                lon: TextEdit::new(""),
            });
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let waker = self.td_waker.clone();
        std::thread::spawn(move || {
            let res = query_windows_location();
            let _ = tx.send(res);
            if let Some(w) = waker {
                w();
            }
        });
        self.media.geo_rx = Some(rx);
    }

    pub fn poll_geolocation(&mut self) -> (bool, bool) {
        let Some(rx) = self.media.geo_rx.as_ref() else {
            return (false, false);
        };
        match rx.try_recv() {
            Ok(Ok((lat, lon))) => {
                self.media.geo_rx = None;
                if let Some(d) = self.chat.location_draft.as_mut() {
                    d.lat = TextEdit::new(format!("{lat:.6}"));
                    d.lon = TextEdit::new(format!("{lon:.6}"));
                }
                (true, false)
            }
            Ok(Err(e)) => {
                self.media.geo_rx = None;
                self.toast(e);
                (true, false)
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => (false, false),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.media.geo_rx = None;
                (true, false)
            }
        }
    }
}

#[cfg(windows)]
fn query_windows_location() -> Result<(f64, f64), String> {
    // WinRT Geolocator has no pure-Rust binding in our dependency set, so query it through
    // Windows PowerShell (built into Windows) on a worker thread.
    const SCRIPT: &str = r#"
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Runtime.WindowsRuntime | Out-Null
$null = [Windows.Devices.Geolocation.Geolocator, Windows.Devices.Geolocation, ContentType = WindowsRuntime]
$asTask = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
    $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'
})[0]
$locator = New-Object Windows.Devices.Geolocation.Geolocator
$locator.DesiredAccuracy = [Windows.Devices.Geolocation.PositionAccuracy]::Default
$task = $asTask.MakeGenericMethod([Windows.Devices.Geolocation.Geoposition]).Invoke($null, @($locator.GetGeopositionAsync()))
if (-not $task.Wait(15000)) { throw 'timeout' }
$pos = $task.Result
Write-Output ("{0};{1}" -f $pos.Coordinate.Point.Position.Latitude, $pos.Coordinate.Point.Position.Longitude)
"#;
    let out = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            SCRIPT,
        ])
        .output()
        .map_err(|e| format!("Не удалось запустить геолокацию: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let line = stdout
        .lines()
        .rev()
        .find(|l| l.contains(';'))
        .map(str::trim)
        .unwrap_or("");
    let (lat_s, lon_s) = line.split_once(';').ok_or_else(|| {
        "Не удалось определить местоположение. Разрешите доступ к геолокации в параметрах Windows."
            .to_string()
    })?;
    let lat = lat_s
        .trim()
        .parse::<f64>()
        .map_err(|_| "Некорректный ответ геолокации".to_string())?;
    let lon = lon_s
        .trim()
        .parse::<f64>()
        .map_err(|_| "Некорректный ответ геолокации".to_string())?;
    Ok((lat, lon))
}

#[cfg(not(windows))]
fn query_windows_location() -> Result<(f64, f64), String> {
    Err("Определение геолокации поддерживается только в Windows".into())
}
