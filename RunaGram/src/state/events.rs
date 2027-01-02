use super::*;
use crate::tdlib::{AuthStateEvent, ContentPatch, TdEvent};
use rune::open_path;

impl State {
    fn attach_file_path(&mut self, file_id: i32, path: &PathBuf) {
        self.media.file_paths.insert(file_id, path.clone());
        let mut need_avatar = false;
        for chat in self.sidebar.chats.values_mut() {
            if chat.photo_file_id == Some(file_id) {
                chat.photo_path = Some(path.clone());
                need_avatar = true;
            }
        }
        if need_avatar {
            self.media.images.request(path.clone(), true);
        }
        let mut need_av_photo = false;
        let mut need_av_video = false;
        for list in self.profile.profile_photos.values_mut() {
            for item in list.iter_mut() {
                if item.photo_file_id == Some(file_id) {
                    item.photo_path = Some(path.clone());
                    need_av_photo = true;
                }
                if item.video_file_id == Some(file_id) {
                    item.video_path = Some(path.clone());
                    need_av_video = true;
                }
            }
        }
        if need_av_photo {
            self.media.images.request_pinned(path.clone());
        }
        if need_av_video {
            self.sync_avatar_viewer_player();
        }
        let mut need_picker_thumb = false;
        for g in &mut self.chat.saved_gifs {
            if g.file_id == file_id {
                g.path = Some(path.clone());
                if g.thumb_file_id.is_none() {
                    need_picker_thumb = true;
                }
            }
            if g.thumb_file_id == Some(file_id) {
                g.thumb_path = Some(path.clone());
                need_picker_thumb = true;
            }
        }
        for pack in &mut self.chat.sticker_packs {
            for st in &mut pack.stickers {
                if st.file_id == file_id {
                    st.path = Some(path.clone());
                    if st.thumb_file_id.is_none() {
                        need_picker_thumb = true;
                    }
                }
                if st.thumb_file_id == Some(file_id) {
                    st.thumb_path = Some(path.clone());
                    need_picker_thumb = true;
                }
            }
        }
        for pack in &mut self.chat.custom_emoji_packs {
            for st in &mut pack.stickers {
                if st.file_id == file_id {
                    st.path = Some(path.clone());
                    if st.thumb_file_id.is_none() {
                        need_picker_thumb = true;
                    }
                }
                if st.thumb_file_id == Some(file_id) {
                    st.thumb_path = Some(path.clone());
                    need_picker_thumb = true;
                }
            }
        }
        if need_picker_thumb {
            self.media.images.request(path.clone(), false);
        }
        for b in &mut self.chat.attach_bots {
            if b.icon_file_id == Some(file_id) {
                b.icon_path = Some(path.clone());
                self.media.images.request(path.clone(), false);
            }
        }
        let mut need_story_media = false;
        for st in self.profile.loaded_stories.values_mut() {
            if st.photo_file_id == Some(file_id) {
                st.photo_path = Some(path.clone());
                need_story_media = true;
            }
            if st.video_file_id == Some(file_id) {
                st.video_path = Some(path.clone());
            }
        }
        if need_story_media {
            self.media.images.request(path.clone(), false);
        }
        let mut need_cover = false;
        for list in self.profile.profile_audios.values_mut() {
            for a in list.iter_mut() {
                if a.file_id == Some(file_id) {
                    a.local_path = Some(path.clone());
                }
                if a.cover_file_id == Some(file_id) {
                    a.cover_path = Some(path.clone());
                    need_cover = true;
                }
            }
        }
        for p in self.profile.user_full_profiles.values_mut() {
            if let Some(a) = p.first_audio.as_mut() {
                if a.file_id == Some(file_id) {
                    a.local_path = Some(path.clone());
                }
                if a.cover_file_id == Some(file_id) {
                    a.cover_path = Some(path.clone());
                    need_cover = true;
                }
            }
        }
        if need_cover {
            self.media.images.request(path.clone(), true);
        }
        if let Some((uid, idx, fid)) = self.media.pending_audio_play
            && fid == file_id
        {
            self.media.pending_audio_play = None;
            self.play_profile_audio(uid, idx);
        }
        if self
            .settings
            .me
            .as_ref()
            .is_some_and(|m| m.photo_file_id == Some(file_id))
        {
            if let Some(me) = self.settings.me.as_mut() {
                me.photo_path = Some(path.clone());
            }
            self.media.images.request(path.clone(), true);
        }
        let mut need_photo = false;
        for msgs in self.chat.messages.values_mut() {
            for msg in msgs.iter_mut() {
                if msg.photo_file_id == Some(file_id) {
                    msg.photo_path = Some(path.clone());
                    if msg.media_kind.as_deref() != Some("document") {
                        need_photo = true;
                    }
                }
                if let Some(lp) = msg.link_preview.as_mut()
                    && lp.photo_file_id == Some(file_id)
                {
                    lp.photo_path = Some(path.clone());
                    need_photo = true;
                }
                if msg.voice_file_id == Some(file_id) {
                    msg.voice_path = Some(path.clone());
                }
                if msg.sticker_file_id == Some(file_id) {
                    msg.sticker_path = Some(path.clone());
                    if msg.sticker_is_tgs {
                        self.media.emoji_anims.ensure_playing(path);
                    } else {
                        self.media.images.request(path.clone(), false);
                    }
                }
            }
        }
        if need_photo {
            self.media.images.request(path.clone(), false);
        }
        for g in &mut self.profile.available_gifts {
            if g.sticker_file_id == Some(file_id) {
                g.sticker_path = Some(path.clone());
            }
            if g.thumb_file_id == Some(file_id) {
                g.thumb_path = Some(path.clone());
                self.media.images.request(path.clone(), true);
            }
        }
        for opt in &mut self.profile.premium_gift_options {
            if opt.sticker_file_id == Some(file_id) {
                opt.sticker_path = Some(path.clone());
            }
            if opt.thumb_file_id == Some(file_id) {
                opt.thumb_path = Some(path.clone());
                self.media.images.request(path.clone(), true);
            }
        }
        let mut sync_promo = false;
        for (i, pr) in self.profile.premium_promos.iter_mut().enumerate() {
            if pr.video_file_id == Some(file_id) {
                pr.video_path = Some(path.clone());
                if i == self.profile.premium_showcase_idx {
                    sync_promo = true;
                }
            }
            if pr.thumb_file_id == Some(file_id) {
                pr.thumb_path = Some(path.clone());
                self.media.images.request(path.clone(), true);
            }
        }
        if sync_promo {
            self.sync_premium_showcase_player();
        }
        for g in &mut self.profile.gift_shop_resale_items {
            if g.sticker_file_id == Some(file_id) {
                g.sticker_path = Some(path.clone());
            }
            if g.thumb_file_id == Some(file_id) {
                g.thumb_path = Some(path.clone());
                self.media.images.request(path.clone(), true);
            }
        }
        if let Some(pack) = &mut self.chat.sticker_set_modal_pack {
            for st in &mut pack.stickers {
                if st.file_id == file_id {
                    st.path = Some(path.clone());
                }
                if st.thumb_file_id == Some(file_id) {
                    st.thumb_path = Some(path.clone());
                    self.media.images.request(path.clone(), false);
                }
            }
        }
        if let Some(iv) = &mut self.chat.instant_view {
            for b in &mut iv.blocks {
                if let crate::tdlib::InstantViewBlock::Photo {
                    file_id: fid,
                    path: p,
                    ..
                } = b
                    && *fid == file_id
                {
                    *p = Some(path.clone());
                    self.media.images.request(path.clone(), false);
                }
            }
        }
        for sm in self.chat.sponsored_messages.values_mut() {
            if sm.photo_file_id == Some(file_id) {
                sm.photo_path = Some(path.clone());
                self.media.images.request(path.clone(), true);
            }
        }
        for (_, list) in self.profile.gifts.values_mut() {
            for g in list.iter_mut() {
                if g.sticker_file_id == Some(file_id) {
                    g.sticker_path = Some(path.clone());
                }
                if g.thumb_file_id == Some(file_id) {
                    g.thumb_path = Some(path.clone());
                    self.media.images.request(path.clone(), true);
                }
                if g.symbol_thumb_file_id == Some(file_id) {
                    g.symbol_thumb_path = Some(path.clone());
                    self.media.images.request(path.clone(), true);
                }
            }
        }
        for nft in &mut self.settings.wallet_nfts {
            if nft.thumb_file_id == Some(file_id) {
                nft.thumb_path = Some(path.clone());
                self.media.images.request(path.clone(), true);
            }
        }
        for list in self.profile.profile_tab_items.values_mut() {
            for msg in list.iter_mut() {
                if msg.photo_file_id == Some(file_id) {
                    msg.photo_path = Some(path.clone());
                    if msg.media_kind.as_deref() == Some("photo")
                        || msg.media_kind.as_deref() == Some("video")
                        || msg.media_kind.as_deref() == Some("gif")
                    {
                        self.media.images.request(path.clone(), false);
                    }
                }
            }
        }
        let matched_emojis: Vec<String> = self
            .media
            .animated_emoji_files
            .iter()
            .filter(|(_, fid)| **fid == file_id)
            .map(|(em, _)| em.clone())
            .collect();
        for em in matched_emojis {
            self.media
                .animated_emoji_paths
                .insert(em, path.clone());
            self.media.emoji_anims.ensure_playing(path);
        }
        if self.media.default_wallpaper_file_id == Some(file_id) {
            self.media.default_wallpaper_path = Some(path.clone());
            self.media.images.request_pinned(path.clone());
        }
        let matched_wp_chats: Vec<i64> = self
            .media
            .chat_wallpaper_files
            .iter()
            .filter(|(_, fid)| **fid == file_id)
            .map(|(cid, _)| *cid)
            .collect();
        for cid in matched_wp_chats {
            self.media.chat_wallpaper_paths.insert(cid, path.clone());
            self.media.images.request_pinned(path.clone());
        }
        if let Some((cid, mid, pending_fid)) = self.media.pending_voice_play
            && pending_fid == file_id
        {
            self.media.pending_voice_play = None;
            self.toggle_voice_note(cid, mid);
        }
        let matched_custom: Vec<i64> = self
            .media
            .custom_emoji_files
            .iter()
            .filter(|(_, fid)| **fid == file_id)
            .map(|(cid, _)| *cid)
            .collect();
        for cid in matched_custom {
            self.media.custom_emoji_paths.insert(cid, path.clone());
            self.media.emoji_anims.ensure_playing(path);
            self.media.images.request(path.clone(), false);
        }
        let mut ready_inline_vids: Vec<(i64, PathBuf)> = Vec::new();
        for msgs in self.chat.messages.values() {
            for m in msgs {
                if m.video_file_id == Some(file_id)
                    && matches!(m.media_kind.as_deref(), Some("video" | "video_note"))
                {
                    ready_inline_vids.push((m.id, path.clone()));
                }
            }
        }
        for (mid, vp) in ready_inline_vids {
            self.ensure_inline_video(mid, &vp);
        }
        if self.media.pending_open_files.remove(&file_id) {
            let _ = open_path(path);
        }
    }

    pub(super) fn apply_event(&mut self, ev: TdEvent) {
        if let TdEvent::NewMessage(msg) = &ev
            && self.sidebar.chats.get(&msg.chat_id).is_some_and(|c| c.is_forum)
        {
            let active = self.forum.active_topic;
            if let Some(list) = self.forum.topics.get_mut(&msg.chat_id)
                && let Some(t) = list.iter_mut().find(|t| t.id == msg.topic_id)
            {
                t.last_message = super::forum::message_preview(msg);
                t.last_message_date = msg.date;
                t.last_message_outgoing = msg.is_outgoing;
                if active != Some(msg.topic_id) && !msg.is_outgoing {
                    t.unread_count += 1;
                }
            }
            if active != Some(msg.topic_id) {
                return;
            }
        }
        match ev {
            TdEvent::AuthState(auth) => match auth {
                AuthStateEvent::WaitPhoneNumber => {
                    if self.accounts.get(self.active).is_some_and(|a| a.pending_remove) {
                        self.remove_active_account();
                        return;
                    }
                    if let Some(a) = self.accounts.get_mut(self.active) {
                        a.ready = false;
                    }
                    self.screen = Screen::AuthPhone;
                    self.status_hint.clear();
                    self.settings.open = false;
                    self.settings.confirm = None;
                    self.settings.me = None;
                    self.settings.delete_password = TextEdit::new("");
                    self.sidebar.chats.clear();
                    self.sidebar.chat_order.clear();
                    self.sidebar.folders.clear();
                    self.sidebar.cached_ids.clear();
                    self.sidebar.cache_loaded_at = None;
                    self.sidebar.cache_dirty = false;
                    self.chat.selected_chat = None;
                    self.chat.messages.clear();
                    self.profile.open = false;
                    self.auth.code = TextEdit::new("");
                    self.auth.password = TextEdit::new("");
                    self.auth.code_feedback = 0;
                    self.auth.code_error_at = None;
                    self.auth.code_last_submitted.clear();
                }
                AuthStateEvent::WaitCode(len) => {
                    if let Some(a) = self.accounts.get_mut(self.active) {
                        a.ready = false;
                    }
                    self.screen = Screen::AuthCode;
                    self.auth.code = TextEdit::new("");
                    self.auth.code_digit_at = [None; 8];
                    self.auth.code_length = len.clamp(4, 8);
                    self.auth.code_feedback = 0;
                    self.auth.code_success_at = None;
                    self.auth.code_success_target = None;
                    self.auth.code_error_at = None;
                    self.auth.code_last_submitted.clear();
                    self.status_hint.clear();
                }
                AuthStateEvent::WaitPassword => {
                    if let Some(a) = self.accounts.get_mut(self.active) {
                        a.ready = false;
                    }
                    if matches!(self.screen, Screen::AuthCode) {
                        self.auth.code_feedback = 1;
                        self.auth.code_error_at = None;
                        self.auth.code_success_at = Some(std::time::Instant::now());
                        self.auth.code_success_target = Some(1);
                    } else {
                        self.screen = Screen::AuthPassword;
                    }
                    self.status_hint.clear();
                }
                AuthStateEvent::WaitOtherDeviceConfirmation(link) => {
                    if let Some(a) = self.accounts.get_mut(self.active) {
                        a.ready = false;
                    }
                    self.screen = Screen::AuthQr(link);
                }
                AuthStateEvent::Ready => {
                    if let Some(a) = self.accounts.get_mut(self.active) {
                        a.ready = true;
                    }
                    if matches!(self.screen, Screen::AuthCode) {
                        self.auth.code_feedback = 1;
                        self.auth.code_error_at = None;
                        self.auth.code_success_at = Some(std::time::Instant::now());
                        self.auth.code_success_target = Some(2);
                    } else {
                        self.screen = Screen::Ready;
                    }
                    self.status_hint.clear();
                    if let Some(td) = &self.td {
                        td.load_chats(50);
                        td.load_active_stories(false);
                        td.load_active_stories(true);
                        for sc in crate::tdlib::NotifScope::ALL {
                            td.get_scope_notification_settings(sc);
                        }
                        td.get_me();
                        td.get_installed_backgrounds(true);
                        if self.settings.bool_options.get("can_use_ton_wallet") != Some(&false) {
                            td.load_ton_wallet_state();
                            td.get_ton_transactions(20);
                        }
                    }
                    if !self.settings.startup_update_checked {
                        self.settings.startup_update_checked = true;
                        self.check_for_updates();
                    }
                }
                AuthStateEvent::Closed => {
                    let was_pending_remove = self
                        .accounts
                        .get(self.active)
                        .is_some_and(|a| a.pending_remove);
                    self.remove_active_account();
                    if !was_pending_remove && !matches!(self.screen, Screen::Ready) {
                        self.status_hint = "Сессия завершена. Войдите снова.".into();
                    }
                }
            },
            TdEvent::ConnectionState(st) => {
                self.note_connection(st);
            }
            TdEvent::ChatUpdate(chat) => {
                if let Some(p) = &chat.photo_path {
                    self.media.images.request(p.clone(), true);
                } else if let Some(fid) = chat.photo_file_id {
                    self.request_file(fid, 24);
                }
                let chat_id = chat.id;
                let is_private = chat_id > 0;
                let preload_limit = if is_private { 16 } else { 10 };
                let should_preload = self.chat.preloaded_chats.len() < preload_limit
                    && !self.chat.preloaded_chats.contains(&chat_id)
                    && !chat.is_archived
                    && (chat.order != 0 || chat.is_pinned);
                self.sidebar.chats.insert(chat_id, chat);
                self.confirm_cached_chat(chat_id);
                self.sidebar.cache_dirty = true;
                if should_preload && let Some(td) = &self.td {
                    self.chat.preloaded_chats.insert(chat_id);
                    td.get_chat_history(chat_id, 0, if is_private { 40 } else { 30 });
                }
            }
            TdEvent::ChatFoldersUpdated(folders) => {
                if let ChatFilter::Folder(fid) = self.sidebar.chat_filter
                    && !folders.iter().any(|f| f.id == fid)
                {
                    self.sidebar.chat_filter = ChatFilter::All;
                }
                if let Some(td) = &self.td {
                    for f in &folders {
                        td.load_folder_chats(f.id, 50);
                    }
                }
                self.sidebar.folders = folders;
            }
            TdEvent::ChatPosition {
                chat_id,
                folder_id,
                order,
                is_pinned,
            } => {
                if let Some(c) = self.sidebar.chats.get_mut(&chat_id) {
                    if let Some(fid) = folder_id {
                        if order == 0 && !is_pinned {
                            c.folder_positions.remove(&fid);
                        } else {
                            c.folder_positions.insert(fid, (order, is_pinned));
                        }
                    } else {
                        c.order = order;
                        c.is_pinned = is_pinned;
                    }
                    self.confirm_cached_chat(chat_id);
                    self.sidebar.cache_dirty = true;
                }
            }
            TdEvent::ChatLastMessage {
                chat_id,
                text,
                message_id,
                date,
                is_outgoing,
                order,
                is_pinned,
            } => {
                if let Some(c) = self.sidebar.chats.get_mut(&chat_id) {
                    if message_id == 0 {
                        c.last_message.clear();
                    } else if !text.is_empty() {
                        c.last_message = text;
                    }
                    c.last_message_id = message_id;
                    c.last_message_date = date;
                    c.last_message_outgoing = is_outgoing;
                    if let Some(o) = order {
                        c.order = o;
                    }
                    if let Some(p) = is_pinned {
                        c.is_pinned = p;
                    }
                    self.confirm_cached_chat(chat_id);
                    self.sidebar.cache_dirty = true;
                }
            }
            TdEvent::ChatUnreadCount {
                chat_id,
                unread_count,
            } => {
                if let Some(c) = self.sidebar.chats.get_mut(&chat_id) {
                    c.unread_count = unread_count;
                    self.sidebar.cache_dirty = true;
                }
            }
            TdEvent::ChatReadOutbox {
                chat_id,
                last_read_outbox_message_id,
            } => {
                if let Some(c) = self.sidebar.chats.get_mut(&chat_id) {
                    c.last_read_outbox_message_id = last_read_outbox_message_id;
                    self.sidebar.cache_dirty = true;
                }
            }
            TdEvent::UserBio { user_id, bio } => {
                self.profile.user_bios.insert(user_id, bio);
            }
            TdEvent::UserIdentity {
                user_id,
                name,
                username,
                phone,
            } => {
                if !name.is_empty() {
                    self.profile.user_names.insert(user_id, name);
                }
                let entry = self.profile.user_identities.entry(user_id).or_default();
                if !username.is_empty() {
                    entry.0 = username;
                }
                if !phone.is_empty() {
                    entry.1 = phone;
                }
            }
            TdEvent::UserFullInfo { user_id, info } => {
                if !info.bio.is_empty() {
                    self.profile.user_bios.insert(user_id, info.bio.clone());
                }
                let bio = info.bio.clone();
                let birthdate = info.birthdate.clone();
                let personal_chat_id = info.personal_chat_id;
                self.profile.user_full_profiles.insert(user_id, info);
                if let Some(pcid) = personal_chat_id
                    && let Some(td) = &self.td
                {
                    if !self.sidebar.chats.contains_key(&pcid) {
                        td.get_chat(pcid);
                    }
                    if let Some(sgid) = self.sidebar.chats.get(&pcid).and_then(|c| c.supergroup_id)
                        && !self.profile.group_full_profiles.contains_key(&pcid)
                    {
                        td.get_supergroup_full_info(pcid, sgid);
                    }
                }
                if self.settings.me.as_ref().is_some_and(|m| m.id == user_id) {
                    if !self.settings.bio_loaded {
                        self.settings.bio_input = TextEdit::new(bio);
                        self.settings.bio_loaded = true;
                    }
                    if !self.settings.birth_loaded {
                        self.settings.birth_input = TextEdit::new(birthdate);
                        self.settings.birth_loaded = true;
                    }
                }
            }
            TdEvent::UserProfileAudios { user_id, audios } => {
                for a in &audios {
                    if let Some(cp) = &a.cover_path {
                        self.media.images.request(cp.clone(), true);
                    } else if let Some(cid) = a.cover_file_id
                        && self.media.requested_files.insert(cid)
                        && let Some(td) = &self.td
                    {
                        td.download_file(cid, 16);
                    }
                }
                self.profile.profile_audios.insert(user_id, audios);
            }
            TdEvent::UserEmojiStatusBg {
                user_id,
                center_rgb,
                edge_rgb,
            } => {
                self.profile
                    .user_emoji_status_bg
                    .insert(user_id, (center_rgb, edge_rgb));
            }
            TdEvent::UserEmojiStatus {
                user_id,
                custom_emoji_id,
            } => {
                self.profile
                    .user_emoji_status
                    .insert(user_id, custom_emoji_id);
                if !self.media.custom_emoji_paths.contains_key(&custom_emoji_id)
                    && self.media.custom_emoji_requested.insert(custom_emoji_id)
                    && let Some(td) = &self.td
                {
                    td.get_custom_emoji_stickers(vec![custom_emoji_id]);
                }
            }
            TdEvent::UserIsPremium {
                user_id,
                is_premium,
            } => {
                if is_premium {
                    self.profile.user_is_premium.insert(user_id);
                } else {
                    self.profile.user_is_premium.remove(&user_id);
                }
            }
            TdEvent::GroupEmojiStatus {
                supergroup_id,
                custom_emoji_id,
            } => {
                self.profile
                    .group_emoji_status
                    .insert(supergroup_id, custom_emoji_id);
                if !self.media.custom_emoji_paths.contains_key(&custom_emoji_id)
                    && self.media.custom_emoji_requested.insert(custom_emoji_id)
                    && let Some(td) = &self.td
                {
                    td.get_custom_emoji_stickers(vec![custom_emoji_id]);
                }
            }
            TdEvent::WebAppOpened { url } => {
                crate::miniapp::open(&url);
                self.profile.chat_status = crate::miniapp::status_message().into();
            }
            TdEvent::SavedAnimations(gifs) => {
                for g in &gifs {
                    if let Some(tp) = &g.thumb_path {
                        self.media.images.request(tp.clone(), false);
                    } else if let Some(tid) = g.thumb_file_id {
                        self.request_file(tid, 12);
                    } else if let Some(p) = &g.path {
                        self.media.images.request(p.clone(), false);
                    }
                }
                self.chat.saved_gifs = gifs;
            }
            TdEvent::StickerSets(sets) => {
                if let Some(td) = &self.td {
                    for (id, _) in sets {
                        td.get_sticker_set(id);
                    }
                }
            }
            TdEvent::StickerSetLoaded(pack) => {
                for st in &pack.stickers {
                    if let Some(tp) = &st.thumb_path {
                        self.media.images.request(tp.clone(), false);
                    } else if let Some(tid) = st.thumb_file_id {
                        self.request_file(tid, 10);
                    } else if let Some(p) = &st.path {
                        self.media.images.request(p.clone(), false);
                    } else if st.file_id != 0 {
                        self.request_file(st.file_id, 10);
                    }
                }
                if self.chat.sticker_set_modal_id == Some(pack.id) {
                    self.chat.sticker_set_modal_pack = Some(pack.clone());
                }
                if let Some(existing) = self
                    .chat
                    .sticker_packs
                    .iter_mut()
                    .find(|p| p.id == pack.id)
                {
                    *existing = pack;
                } else {
                    self.chat.sticker_packs.push(pack);
                }
            }
            TdEvent::CustomEmojiSets(sets) => {
                if let Some(td) = &self.td {
                    for (id, _) in sets {
                        td.get_custom_emoji_set(id);
                    }
                }
            }
            TdEvent::CustomEmojiSetLoaded(pack) => {
                for st in &pack.stickers {
                    if let Some(tp) = &st.thumb_path {
                        self.media.images.request(tp.clone(), false);
                    } else if let Some(tid) = st.thumb_file_id {
                        self.request_file(tid, 12);
                    } else if let Some(p) = &st.path {
                        self.media.images.request(p.clone(), false);
                    } else if st.file_id != 0 {
                        self.request_file(st.file_id, 12);
                    }
                }
                if let Some(existing) = self
                    .chat
                    .custom_emoji_packs
                    .iter_mut()
                    .find(|p| p.id == pack.id)
                {
                    *existing = pack;
                } else {
                    self.chat.custom_emoji_packs.push(pack);
                }
            }
            TdEvent::EmojiCategories(cats) => {
                self.chat.emoji_categories = cats;
            }
            TdEvent::PublicChatResolved { chat_id } => {
                self.profile.chat_status.clear();
                self.select_chat(chat_id);
                self.profile.open = true;
                self.request_profile_data(chat_id);
            }
            TdEvent::ProfileResolveFailed { message } => {
                eprintln!("[profile] resolve failed: {message}");
                self.profile.chat_status =
                    "Такого пользователя или канала не существует".into();
            }
            TdEvent::GroupFullInfo { chat_id, info } => {
                if !self.profile.group_desc_dirty {
                    self.profile.group_desc_input =
                        TextEdit::new(info.description.clone());
                }
                let can_star = info.can_get_star_revenue_statistics;
                self.profile.group_full_profiles.insert(chat_id, info);
                if self.chat.selected_chat == Some(chat_id) {
                    // Preload the channel Stars balance for the profile "Баланс" row, and
                    // fill the monetization tab once full info (and its rights) is known.
                    if can_star
                        && self.profile.open
                        && let Some(td) = &self.td
                    {
                        td.get_star_revenue_statistics(chat_id, true);
                    }
                    if self.profile.stats_open && self.profile.stats_tab == 2 {
                        self.load_monetization_data(chat_id);
                    }
                }
            }
            TdEvent::ChatNotifChanged { chat_id, notif } => {
                if let Some(c) = self.sidebar.chats.get_mut(&chat_id) {
                    c.notif = notif;
                    self.sidebar.cache_dirty = true;
                }
            }
            TdEvent::ChatPermissionsChanged {
                chat_id,
                permissions,
            } => {
                if let Some(c) = self.sidebar.chats.get_mut(&chat_id) {
                    c.permissions = permissions;
                    self.sidebar.cache_dirty = true;
                }
            }
            TdEvent::ChatMetaChanged { chat_id, title } => {
                if let Some(c) = self.sidebar.chats.get_mut(&chat_id) {
                    c.title = title.clone();
                    self.sidebar.cache_dirty = true;
                }
                if !self.profile.group_title_dirty {
                    self.profile.group_title_input = TextEdit::new(title);
                }
            }
            TdEvent::SupergroupMeta { supergroup_id, meta } => {
                let chat_ids: Vec<i64> = self
                    .sidebar
                    .chats
                    .iter()
                    .filter(|(_, c)| c.supergroup_id == Some(supergroup_id))
                    .map(|(&id, _)| id)
                    .collect();
                for cid in chat_ids {
                    if let Some(c) = self.sidebar.chats.get_mut(&cid) {
                        c.is_channel = meta.is_channel;
                        c.is_forum = meta.is_forum;
                    }
                    self.profile.group_meta.insert(cid, meta.clone());
                }
            }
            TdEvent::GroupMembers { chat_id, members } => {
                let missing: Vec<i64> = members
                    .iter()
                    .map(|m| m.user_id)
                    .filter(|uid| {
                        !self.profile.user_names.contains_key(uid)
                            && !self.profile.user_identities.contains_key(uid)
                    })
                    .collect();
                if let Some(td) = &self.td {
                    for uid in missing.into_iter().take(60) {
                        td.get_user_by_id(uid);
                    }
                }
                self.profile.group_members.insert(chat_id, members);
            }
            TdEvent::ChatSettingsStatus(msg) => {
                self.profile.chat_status = msg;
            }
            TdEvent::ChatMembershipRefresh(chat_id) => {
                self.refresh_chat_membership_data(chat_id);
            }
            TdEvent::ReceivedGifts {
                owner_chat_id,
                total_count,
                mut gifts,
            } => {
                let mut dl = Vec::new();
                for g in &mut gifts {
                    if g.sticker_path.is_none()
                        && let Some(fid) = g.sticker_file_id
                    {
                        dl.push((fid, 16));
                    }
                    if let Some(p) = &g.thumb_path {
                        self.media.images.request(p.clone(), true);
                    } else if let Some(fid) = g.thumb_file_id {
                        dl.push((fid, 12));
                    }
                    if let Some(p) = &g.symbol_thumb_path {
                        self.media.images.request(p.clone(), true);
                    } else if let Some(fid) = g.symbol_thumb_file_id {
                        dl.push((fid, 10));
                    }
                }
                for (fid, prio) in dl {
                    self.request_file(fid, prio);
                }
                self.profile.gifts.insert(owner_chat_id, (total_count, gifts));
            }
            TdEvent::UserProfilePhotos {
                user_id,
                mut photos,
            } => {
                let mut dl = Vec::new();
                for item in &mut photos {
                    if let Some(p) = &item.photo_path {
                        self.media.images.request_pinned(p.clone());
                    } else if let Some(fid) = item.photo_file_id {
                        dl.push((fid, 24));
                    }
                    if let Some(fid) = item.video_file_id
                        && item.video_path.is_none()
                    {
                        dl.push((fid, 22));
                    }
                }
                for (fid, prio) in dl {
                    self.request_file(fid, prio);
                }
                self.profile.profile_photos.insert(user_id, photos);
                self.sync_avatar_viewer_player();
            }
            TdEvent::ProfileTabMessages {
                chat_id,
                tab,
                messages,
            } => {
                let mut dl = Vec::new();
                for m in &messages {
                    if m.media_kind.as_deref() == Some("photo")
                        || m.media_kind.as_deref() == Some("video")
                        || m.media_kind.as_deref() == Some("gif")
                    {
                        if let Some(p) = &m.photo_path {
                            self.media.images.request(p.clone(), false);
                        } else if let Some(fid) = m.photo_file_id {
                            dl.push(fid);
                        }
                    }
                }
                for fid in dl {
                    self.request_file(fid, 10);
                }
                self.profile.profile_tab_items.insert((chat_id, tab), messages);
            }
            TdEvent::PinnedMessage { chat_id, message } => {
                self.chat.pinned_messages.insert(chat_id, message);
            }
            TdEvent::FileDownloaded { file_id, path } => {
                self.attach_file_path(file_id, &path);
                self.video_file_arrived(file_id, &path);
                let matched = self
                    .accounts
                    .get(self.active)
                    .is_some_and(|a| a.meta.photo_file_id == Some(file_id));
                if matched {
                    if let Some(a) = self.accounts.get_mut(self.active) {
                        a.meta.photo_path = Some(path.clone());
                    }
                    self.sync_meta_to_file(self.active);
                }
            }
            TdEvent::UserStatus { user_id, status } => {
                self.profile.user_statuses.insert(user_id, status);
            }
            TdEvent::ChatAction { chat_id, action } => {
                if let Some(a) = action {
                    self.chat.chat_actions.insert(chat_id, a);
                } else {
                    self.chat.chat_actions.remove(&chat_id);
                }
            }
            TdEvent::MessagesLoaded {
                chat_id,
                topic_id,
                messages,
                is_empty,
            } => {
                if topic_id.is_some_and(|t| self.forum.active_topic != Some(t)) {
                    return;
                }
                self.chat.loading_more.remove(&chat_id);
                if is_empty {
                    self.chat.history_exhausted.insert(chat_id);
                }
                self.merge_messages(chat_id, messages);
                if self.chat.selected_chat == Some(chat_id) {
                    self.sync_inline_videos_for_chat(chat_id);
                }
                if let Some(list) = self.chat.messages.get(&chat_id).cloned() {
                    if self.chat.selected_chat == Some(chat_id) {
                        for m in list.iter().rev().take(40) {
                            self.prefetch_animated_emojis_for_message(m);
                        }
                    } else if chat_id > 0 {
                        // Light background cache for private chats: thumbnails/photos only (low priority),
                        // never heavy videos or voice notes.
                        for m in list.iter().rev().take(20) {
                            if let Some(fid) = m.photo_file_id
                                && m.photo_path.is_none()
                                && m.media_kind.as_deref() == Some("photo")
                            {
                                self.request_file(fid, 1);
                            }
                        }
                    }
                }
                if self.chat.selected_chat == Some(chat_id) {
                    self.mark_chat_read(chat_id);
                    let count = self.chat.messages.get(&chat_id).map_or(0, Vec::len);
                    // Only top up if the very first batch returned fewer than a screenful;
                    // chaining up to 200 prepends messages above the viewport and jumps scroll.
                    if !is_empty && count < 30 {
                        self.load_older_messages(chat_id);
                    }
                }
            }
            TdEvent::NewMessage(msg) => {
                self.prefetch_animated_emojis_for_message(&msg);
                let chat_id = msg.chat_id;
                if let Some((orig_c, orig_m, tid, list)) = self.chat.comments_thread.as_mut()
                    && msg.chat_id == *orig_c
                    && ((*tid != 0 && msg.thread_id == *tid)
                        || msg.reply_to_message_id == Some(*orig_m)
                        || (*tid != 0 && msg.reply_to_message_id == Some(*tid)))
                {
                    if let Some(ex) = list.iter_mut().find(|m| m.id == msg.id) {
                        *ex = msg.clone();
                    } else if msg.is_outgoing
                        && let Some(pos) = list
                            .iter()
                            .position(|m| m.id < 0 && m.text == msg.text)
                    {
                        list[pos] = msg.clone();
                    } else {
                        list.push(msg.clone());
                        list.sort_by_key(|m| (m.date, m.id));
                    }
                }
                let is_doc = msg.media_kind.as_deref() == Some("document");
                if !is_doc {
                    if let Some(p) = &msg.photo_path {
                        self.media.images.request(p.clone(), false);
                    } else if let Some(fid) = msg.photo_file_id {
                        self.request_file(fid, 12);
                    }
                }
                if let Some(lp) = &msg.link_preview {
                    if let Some(p) = &lp.photo_path {
                        self.media.images.request(p.clone(), false);
                    } else if let Some(fid) = lp.photo_file_id {
                        self.request_file(fid, 8);
                    }
                }
                let entry = self.chat.messages.entry(chat_id).or_default();
                if let Some(existing) = entry.iter_mut().find(|m| m.id == msg.id) {
                    *existing = msg;
                } else if msg.is_outgoing
                    && let Some(pos) = entry.iter().position(|m| {
                        if m.id >= 0 || m.media_kind != msg.media_kind {
                            return false;
                        }
                        if msg.media_kind.as_deref() == Some("voice") {
                            return true;
                        }
                        m.text == msg.text
                    })
                {
                    let local_id = entry[pos].id;
                    let stable_key = self
                        .chat
                        .stable_msg_keys
                        .remove(&local_id)
                        .unwrap_or(local_id);
                    self.chat.stable_msg_keys.insert(msg.id, stable_key);
                    entry[pos] = msg;
                } else {
                    if !msg.is_outgoing && self.chat.selected_chat != Some(chat_id)
                        && let Some(chat) = self.sidebar.chats.get(&chat_id)
                        && !chat.notif.muted()
                    {
                        let allow = if chat.user_id.is_some() {
                            self.prefs.notify_private
                        } else if chat.is_channel {
                            self.prefs.notify_channels
                        } else {
                            self.prefs.notify_groups
                        };
                        if allow {
                            let body = if !msg.text.is_empty() {
                                msg.text.clone()
                            } else {
                                msg.media_kind
                                    .as_deref()
                                    .map(|k| match k {
                                        "photo" => "Фото",
                                        "video" => "Видео",
                                        "video_note" => "Видеосообщение",
                                        "voice" => "Голосовое сообщение",
                                        "sticker" => "Стикер",
                                        "gift" => "🎁 Подарок",
                                        "document" => "Файл",
                                        _ => "Новое сообщение",
                                    })
                                    .unwrap_or("Новое сообщение")
                                    .to_string()
                            };
                            let notif = rune_notify::Notification::new(
                                format!("msg-{chat_id}-{}", msg.id),
                                chat.title.clone(),
                            )
                            .body(body)
                            .info("chat_id", chat_id.to_string())
                            .sound(self.prefs.notify_sound);
                            let _ = rune_notify::post(&notif);
                        }
                    }
                    entry.push(msg);
                    entry.sort_by_key(|m| (m.date, m.id));
                }
                if self.chat.selected_chat == Some(chat_id) {
                    self.mark_chat_read(chat_id);
                }
            }
            TdEvent::MessageSendSucceeded {
                old_message_id,
                message,
            } => {
                let stable_key = self
                    .chat
                    .stable_msg_keys
                    .remove(&old_message_id)
                    .unwrap_or(old_message_id);
                self.chat.stable_msg_keys.insert(message.id, stable_key);
                let entry = self.chat.messages.entry(message.chat_id).or_default();
                if let Some(pos) = entry.iter().position(|m| m.id == old_message_id) {
                    entry[pos] = message;
                } else if !entry.iter().any(|m| m.id == message.id) {
                    entry.push(message);
                }
                entry.sort_by_key(|m| (m.date, m.id));
            }
            TdEvent::MessagesDeleted {
                chat_id,
                message_ids,
            } => {
                if let Some(entry) = self.chat.messages.get_mut(&chat_id) {
                    entry.retain(|m| !message_ids.contains(&m.id));
                }
            }
            TdEvent::MessageReactions {
                chat_id,
                message_id,
                reactions,
            } => {
                let mut missing_ce = Vec::new();
                for r in &reactions {
                    if let Some(ce_id) = r.custom_emoji_id {
                        if !self.media.custom_emoji_paths.contains_key(&ce_id)
                            && self.media.custom_emoji_requested.insert(ce_id)
                        {
                            missing_ce.push(ce_id);
                        }
                    } else if !r.emoji.is_empty() && !r.is_paid {
                        self.request_animated_emoji(&r.emoji);
                    }
                }
                if !missing_ce.is_empty()
                    && let Some(td) = &self.td
                {
                    td.get_custom_emoji_stickers(missing_ce);
                }
                if let Some(entry) = self.chat.messages.get_mut(&chat_id)
                    && let Some(m) = entry.iter_mut().find(|m| m.id == message_id)
                {
                    m.reactions = reactions;
                }
            }
            TdEvent::ChatSearchResults {
                chat_id,
                message_ids,
                messages,
            } => {
                self.merge_messages(chat_id, messages);
                if self.chat.selected_chat == Some(chat_id) {
                    self.sync_inline_videos_for_chat(chat_id);
                }
                if let Some(list) = self.chat.messages.get(&chat_id).cloned() {
                    if self.chat.selected_chat == Some(chat_id) {
                        for m in list.iter().rev().take(40) {
                            self.prefetch_animated_emojis_for_message(m);
                        }
                    } else if chat_id > 0 {
                        // Light background cache for private chats: thumbnails/photos only (low priority),
                        // never heavy videos or voice notes.
                        for m in list.iter().rev().take(20) {
                            if let Some(fid) = m.photo_file_id
                                && m.photo_path.is_none()
                                && m.media_kind.as_deref() == Some("photo")
                            {
                                self.request_file(fid, 1);
                            }
                        }
                    }
                }
                if self.chat.selected_chat == Some(chat_id) {
                    self.chat.chat_search_matches = message_ids;
                    self.chat.chat_search_index = 0;
                }
            }
            TdEvent::PublicChatsFound { chat_ids } => {
                self.sidebar.public_chat_ids = chat_ids;
            }
            TdEvent::Me(me) => {
                if let Some(p) = &me.photo_path {
                    self.media.images.request(p.clone(), true);
                } else if let Some(fid) = me.photo_file_id {
                    self.request_file(fid, 28);
                }
                if !self.settings.name_loaded {
                    self.settings.first_input = TextEdit::new(me.first_name.clone());
                    self.settings.last_input = TextEdit::new(me.last_name.clone());
                    self.settings.name_loaded = true;
                }
                if !self.settings.star_count_loaded
                    && let Some(td) = &self.td
                {
                    td.get_star_transactions(me.id, self.settings.star_filter, 50);
                    td.get_star_subscriptions();
                }
                if !self.settings.username_loaded {
                    self.settings.username_input = TextEdit::new(me.username.clone());
                    self.settings.username_loaded = true;
                }
                let me_id = me.id;
                self.settings.me = Some(me);
                self.sync_active_meta_from_me();
                if let Some(td) = &self.td {
                    td.get_user_full_info(me_id);
                }
            }
            TdEvent::AccountStatus(msg) => {
                self.settings.status = msg;
            }
            TdEvent::ScopeNotif { scope, settings } => {
                self.settings.notifs.insert(scope, settings);
            }
            TdEvent::ScopeNotifSaved(scope) => {
                if let Some(td) = &self.td
                    && let Some(sc) = NotifScope::from_key(&scope)
                {
                    td.get_scope_notification_settings(sc);
                }
            }
            TdEvent::Privacy { setting, mode } => {
                self.settings.privacy.insert(setting, mode);
            }
            TdEvent::ReadDatePrivacy(v) => {
                self.settings.read_date = v;
                self.settings.read_date_loaded = true;
            }
            TdEvent::NewChatPrivacy {
                allow_new_chats,
                paid_stars,
            } => {
                self.settings.allow_new_chats = allow_new_chats;
                self.settings.paid_stars = paid_stars;
                self.settings.new_chats_loaded = true;
            }
            TdEvent::AccountTtl(days) => {
                self.settings.account_ttl_days = days;
                self.settings.account_ttl_loaded = true;
            }
            TdEvent::Sessions {
                sessions,
                inactive_ttl_days,
            } => {
                self.settings.sessions = sessions;
                self.settings.inactive_ttl_days = inactive_ttl_days;
                self.settings.sessions_loaded = true;
            }
            TdEvent::SessionsRefresh => {
                self.load_devices();
            }
            TdEvent::ArchiveSettings(a) => {
                self.settings.archive = a;
                self.settings.archive_loaded = true;
            }
            TdEvent::DefaultAutoDelete(t) => {
                self.settings.default_auto_delete = t;
                self.settings.auto_delete_loaded = true;
            }
            TdEvent::DefaultReaction(emoji) => {
                self.settings.default_reaction = emoji;
            }
            TdEvent::AutoDownloadPresets(p) => {
                self.settings.auto_download = p;
                self.settings.auto_download_loaded = true;
            }
            TdEvent::AutosaveSettings(a) => {
                self.settings.autosave = a;
                self.settings.autosave_loaded = true;
            }
            TdEvent::NetworkStats(ns) => {
                self.settings.network_stats = Some(ns);
            }
            TdEvent::PrivacyExceptionsLoaded {
                setting,
                exceptions,
            } => {
                self.settings
                    .privacy_exceptions
                    .insert(setting, exceptions);
            }
            TdEvent::ChatFolderLoaded(f) => {
                self.settings.folder_edit_name = TextEdit::new(f.title.clone());
                self.settings.folder_edit = Some(f);
            }
            TdEvent::ChatFolderInviteLinksLoaded { folder_id, links } => {
                self.settings.folder_links.insert(folder_id, links);
            }
            TdEvent::ChatFolderInviteLinkCreated { folder_id, link } => {
                let url = link.invite_link.clone();
                self.settings
                    .folder_links
                    .entry(folder_id)
                    .or_default()
                    .push(link);
                self.settings.status = format!("Ссылка создана: {url}");
            }
            TdEvent::BusinessChatLinksLoaded(links) => {
                self.settings.biz_links = links;
                self.settings.biz_links_loaded = true;
            }
            TdEvent::SavedSounds(sounds) => {
                self.settings.sounds = sounds;
                self.settings.sounds_loaded = true;
            }
            TdEvent::AuthActionFailed => {
                if let Some(a) = self.accounts.get_mut(self.active) {
                    a.pending_remove = false;
                }
            }
            TdEvent::AnimatedEmoji {
                emoji,
                file_id,
                path,
            } => {
                self.media
                    .animated_emoji_files
                    .insert(emoji.clone(), file_id);
                if let Some(p) = path
                    && p.exists()
                {
                    self.media
                        .animated_emoji_paths
                        .insert(emoji, p.clone());
                    self.media.emoji_anims.ensure_playing(&p);
                } else {
                    self.request_file(file_id, 10);
                }
            }
            TdEvent::AnimatedEmojiMissing(emoji) => {
                self.media.animated_emoji_requested.insert(emoji);
            }
            TdEvent::DefaultBackground { file_id, path } => {
                self.media.default_wallpaper_file_id = Some(file_id);
                if let Some(p) = path
                    && p.exists()
                {
                    self.media.default_wallpaper_path = Some(p.clone());
                    self.media.images.request_pinned(p);
                } else {
                    self.request_file(file_id, 6);
                }
            }
            TdEvent::FileUploadProgress { file_id, progress } => {
                if progress >= 0.999 {
                    self.media.upload_progress.remove(&file_id);
                } else {
                    self.media.upload_progress.insert(file_id, progress);
                }
            }
            TdEvent::FileTransferProgress {
                file_id,
                is_upload,
                current,
                total,
                active,
            } => {
                if !active || (total > 0 && current >= total) {
                    self.media.file_transfers.remove(&file_id);
                } else {
                    self.media
                        .file_transfers
                        .insert(file_id, (is_upload, current, total));
                }
            }
            TdEvent::DefaultBackgroundFill(rgb) => {
                self.media.default_wallpaper_rgb = Some(rgb);
            }
            TdEvent::InstalledBackgrounds(list) => {
                // Keep metadata only; do not eagerly download/decode every installed
                // wallpaper on startup (evicts active wallpapers & stalls decoding).
                self.media.installed_backgrounds = list;
            }
            TdEvent::CustomEmojiStickers(items) => {
                for (cid, fid, path) in items {
                    self.media.custom_emoji_files.insert(cid, fid);
                    if let Some(p) = path
                        && p.exists()
                    {
                        self.media.custom_emoji_paths.insert(cid, p.clone());
                        self.media.emoji_anims.ensure_playing(&p);
                        self.media.images.request(p, false);
                    } else {
                        self.request_file(fid, 20);
                    }
                }
            }
            TdEvent::ChatBackground {
                chat_id,
                file_id,
                path,
            } => {
                self.media.chat_wallpaper_files.insert(chat_id, file_id);
                if let Some(p) = path
                    && p.exists()
                {
                    self.media.chat_wallpaper_paths.insert(chat_id, p.clone());
                    self.media.images.request_pinned(p);
                } else {
                    self.request_file(file_id, 8);
                }
            }
            TdEvent::AccentColors(colors) => {
                self.settings.custom_accents = colors;
                let id = self.prefs.accent_color_id;
                if id > 6
                    && let Some(c) = self.settings.custom_accents.iter().find(|c| c.id == id)
                {
                    set_accent_rgb(c.rgb);
                }
            }
            TdEvent::MeRefresh => {
                if let Some(td) = &self.td {
                    td.get_me();
                }
            }
            TdEvent::BoolOption { name, value } => {
                self.settings.bool_options.insert(name, value);
            }
            TdEvent::StringOption { name, value } => {
                self.settings.string_options.insert(name, value);
            }
            TdEvent::ChatDraftChanged {
                chat_id,
                draft_text,
                order,
            } => {
                if let Some(c) = self.sidebar.chats.get_mut(&chat_id) {
                    c.draft_text = draft_text.clone();
                    if let Some(o) = order {
                        c.order = o;
                    }
                    self.sidebar.cache_dirty = true;
                }
                self.chat.last_draft_sent.insert(chat_id, draft_text);
                self.rebuild_chat_order();
            }
            TdEvent::ChatMarkedUnread {
                chat_id,
                is_marked_as_unread,
            } => {
                if let Some(c) = self.sidebar.chats.get_mut(&chat_id) {
                    c.is_marked_as_unread = is_marked_as_unread;
                    self.sidebar.cache_dirty = true;
                }
            }
            TdEvent::ChatArchiveChanged {
                chat_id,
                is_archived,
            } => {
                if let Some(c) = self.sidebar.chats.get_mut(&chat_id) {
                    c.is_archived = is_archived;
                    self.sidebar.cache_dirty = true;
                }
                self.rebuild_chat_order();
            }
            TdEvent::ChatScheduledLoaded { chat_id, messages } => {
                if let Some(c) = self.sidebar.chats.get_mut(&chat_id) {
                    c.has_scheduled_messages = !messages.is_empty();
                }
                self.chat.scheduled_messages.insert(chat_id, messages);
            }
            TdEvent::MessageLinkReady { link, .. } => {
                self.chat.pending_copy = Some(link);
                self.toast("Ссылка скопирована".into());
            }
            TdEvent::SavedTabResults { tab, messages } => {
                let current = match self.chat.saved_tab {
                    1 => "media",
                    2 => "files",
                    3 => "links",
                    4 => "music",
                    5 => "voice",
                    6 => "gif",
                    _ => "",
                };
                if current == tab
                    && let Some(cid) = self.chat.selected_chat
                {
                    self.chat.messages.insert(cid, messages);
                    self.chat.loading_more.remove(&cid);
                }
            }
            TdEvent::AttachMenuBots(bots) => {
                for b in &bots {
                    if let Some(fid) = b.icon_file_id
                        && b.icon_path.is_none()
                    {
                        self.request_file(fid, 20);
                    }
                }
                self.chat.attach_bots = bots;
            }
            TdEvent::AttachBotAdded {
                bot_user_id,
                chat_id,
            } => {
                if let Some(td) = &self.td {
                    td.open_web_app(chat_id, bot_user_id, "");
                }
            }
            TdEvent::StarRevenueStatsLoaded { chat_id, info } => {
                self.profile.star_revenue.insert(chat_id, info);
            }
            TdEvent::ChatRevenueStatsLoaded { chat_id, info } => {
                self.profile.chat_revenue.insert(chat_id, info);
            }
            TdEvent::ChatRevenueTransactionsLoaded {
                chat_id,
                items,
                next_offset: _,
            } => {
                self.profile.chat_revenue_txs.insert(chat_id, items);
            }
            TdEvent::ChannelStarTransactionsLoaded { chat_id, items } => {
                for tx in &items {
                    let uid = tx.peer_user_id;
                    if uid <= 0 {
                        continue;
                    }
                    if let Some(td) = &self.td {
                        if !self.profile.user_names.contains_key(&uid) {
                            td.get_user_by_id(uid);
                        }
                        if !self.profile.profile_photos.contains_key(&uid) {
                            td.get_user_profile_photos(uid, 0, 1);
                        }
                    }
                }
                self.profile.channel_star_txs.insert(chat_id, items);
            }
            TdEvent::ConnectedAffiliatesLoaded(items) => {
                for it in &items {
                    if it.bot_user_id > 0
                        && !self.profile.user_names.contains_key(&it.bot_user_id)
                        && let Some(td) = &self.td
                    {
                        td.get_user_by_id(it.bot_user_id);
                    }
                }
                self.profile.affiliate_programs = items;
            }
            TdEvent::WelcomeMessagesLoaded { chat_id, items } => {
                self.profile.welcome_messages.insert(chat_id, items);
            }
            TdEvent::BannedMembersLoaded { chat_id, members } => {
                for m in &members {
                    if !self.profile.user_names.contains_key(&m.user_id)
                        && let Some(td) = &self.td
                    {
                        td.get_user_by_id(m.user_id);
                    }
                }
                self.profile.banned_members.insert(chat_id, members);
            }
            TdEvent::WithdrawalUrlReady(url) => {
                self.chat.pending_open_url = Some(url);
            }
            TdEvent::ContactsLoaded(ids) => {
                for &uid in &ids {
                    if !self.profile.user_names.contains_key(&uid)
                        && let Some(td) = &self.td
                    {
                        td.get_user_by_id(uid);
                    }
                }
                self.contacts.user_ids = ids;
                self.contacts.loaded = true;
            }
            TdEvent::ReactionNotifSettings(ns) => {
                self.settings.reaction_notif = ns;
            }
            TdEvent::LanguagePacksLoaded(packs) => {
                self.settings.language_packs = packs;
            }
            TdEvent::LanguagePackStringsLoaded(entries) => {
                self.i18n.apply(entries);
            }
            TdEvent::ProfileAccentColors(colors) => {
                self.settings.profile_accents = colors;
            }
            TdEvent::OwnedStarCount {
                star_count,
                nanostar_count,
            } => {
                self.settings.star_count = star_count;
                self.settings.nanostar_count = nanostar_count;
                self.settings.star_count_loaded = true;
            }
            TdEvent::OwnedGramCount(gram_amount) => {
                if let Some(ws) = self.settings.wallet_state.as_mut() {
                    ws.gram_amount = gram_amount;
                }
            }
            TdEvent::StarTransactionsLoaded {
                direction,
                star_count,
                nanostar_count,
                items,
            } => {
                self.settings.star_count = star_count;
                self.settings.nanostar_count = nanostar_count;
                self.settings.star_count_loaded = true;
                if direction == self.settings.star_filter {
                    self.settings.star_txs = items;
                    self.settings.star_txs_loaded = true;
                }
            }
            TdEvent::StarSubscriptionsLoaded(subs) => {
                self.settings.star_subs = subs;
            }
            TdEvent::MessageTranslated { text, .. } => {
                self.toast(format!("Перевод: {text}"));
            }
            TdEvent::SavedTagsLoaded(tags) => {
                self.chat.saved_tags = tags;
            }
            TdEvent::SavedSearchResults {
                tag,
                from_message_id,
                messages,
            } => {
                // Only apply results for the currently selected tag filter.
                let current = self.chat.saved_tag_filter.clone().unwrap_or_default();
                if current == tag
                    && let Some(cid) = self.chat.selected_chat
                {
                    self.chat.loading_more.remove(&cid);
                    let page_empty = messages.is_empty();
                    let page_len = messages.len();
                    if from_message_id == 0 {
                        self.chat.messages.insert(cid, messages);
                    } else {
                        // Older page: prepend, skipping ids already loaded.
                        let existing = self.chat.messages.remove(&cid).unwrap_or_default();
                        let mut merged = messages;
                        let seen: HashSet<i64> = merged.iter().map(|m| m.id).collect();
                        merged.extend(
                            existing.into_iter().filter(|m| !seen.contains(&m.id)),
                        );
                        self.chat.messages.insert(cid, merged);
                    }
                    if page_empty || page_len < 50 {
                        self.chat.history_exhausted.insert(cid);
                    } else {
                        self.chat.history_exhausted.remove(&cid);
                    }
                }
            }
            TdEvent::SavedSearchError(msg) => {
                self.chat.saved_tag_filter = None;
                self.toast(msg);
            }
            TdEvent::RichMessageFull {
                chat_id,
                message_id,
                patch,
            } => {
                self.chat.rich_pending.remove(&(chat_id, message_id));
                self.apply_message_patch(chat_id, message_id, &patch);
            }
            TdEvent::RichMessageFailed {
                chat_id,
                message_id,
            } => {
                self.chat.rich_pending.remove(&(chat_id, message_id));
            }
            TdEvent::MessageContentUpdated {
                chat_id,
                message_id,
                patch,
            } => {
                self.apply_message_patch(chat_id, message_id, &patch);
                if patch.rich_partial
                    && self.chat.rich_pending.insert((chat_id, message_id))
                    && let Some(td) = &self.td
                {
                    td.get_full_rich_message(chat_id, message_id);
                }
            }
            TdEvent::UsernameChecked {
                chat_id,
                username,
                ok,
                message,
            } => {
                if ok {
                    self.profile.group_username_status = "Сохранение…".into();
                    if let Some(sgid) = self
                        .sidebar
                        .chats
                        .get(&chat_id)
                        .and_then(|c| c.supergroup_id)
                        && let Some(td) = &self.td
                    {
                        td.set_supergroup_username(sgid, &username);
                    }
                } else {
                    self.profile.group_username_status = format!("✕ {message}");
                }
            }
            TdEvent::UsernameSet {
                supergroup_id,
                username,
                ok,
                message,
            } => {
                if ok {
                    self.profile.group_username_status = "✓ Имя сохранено".into();
                    let cids: Vec<i64> = self
                        .sidebar
                        .chats
                        .iter()
                        .filter(|(_, c)| c.supergroup_id == Some(supergroup_id))
                        .map(|(&id, _)| id)
                        .collect();
                    for cid in cids {
                        if let Some(m) = self.profile.group_meta.get_mut(&cid) {
                            m.username = username.clone();
                        }
                    }
                } else {
                    self.profile.group_username_status = format!("✕ {message}");
                    self.toast(format!("Имя не изменено: {message}"));
                }
            }
            TdEvent::SuitableDiscussionChats(ids) => {
                if ids.is_empty() {
                    self.profile.discussion_picker = None;
                    self.toast("Нет подходящих групп для обсуждения".into());
                } else {
                    self.profile.discussion_picker = Some(ids);
                }
            }
            TdEvent::ChatMessageSenders { chat_id, senders } => {
                if self.profile.comment_sender_chat == chat_id {
                    self.profile.comment_senders = senders;
                }
            }
            TdEvent::ChatBoostsLoaded {
                chat_id,
                total_count,
                items,
            } => {
                self.profile.chat_boost_total.insert(chat_id, total_count);
                self.profile.chat_boosts.insert(chat_id, items);
            }
            TdEvent::ChatReactionsMode { chat_id, mode } => {
                if let Some(c) = self.sidebar.chats.get_mut(&chat_id) {
                    c.reactions_mode = mode;
                    self.sidebar.cache_dirty = true;
                }
            }
            TdEvent::MessageReadDate {
                chat_id,
                message_id: _,
                text,
            } => {
                if self.chat.selected_chat == Some(chat_id) {
                    self.chat.read_date_text = Some(text);
                }
            }
            TdEvent::MessageLinkInfo {
                chat_id,
                message_id,
            } => {
                self.select_chat(chat_id);
                if message_id > 0 {
                    self.chat.pending_jump = Some((chat_id, message_id));
                    if !self.chat.messages.contains_key(&chat_id)
                        && let Some(td) = &self.td
                    {
                        td.get_chat_history(chat_id, 0, 20);
                    }
                }
            }
            TdEvent::AvailableGiftsLoaded(mut gifts) => {
                let mut dl = Vec::new();
                for g in &mut gifts {
                    if g.sticker_path.is_none()
                        && let Some(fid) = g.sticker_file_id
                    {
                        dl.push((fid, 14));
                    }
                    if let Some(p) = &g.thumb_path {
                        self.media.images.request(p.clone(), true);
                    } else if let Some(fid) = g.thumb_file_id {
                        dl.push((fid, 10));
                    }
                }
                for (fid, prio) in dl {
                    self.request_file(fid, prio);
                }
                self.profile.available_gifts = gifts;
            }
            TdEvent::PremiumGiftOptionsLoaded(mut opts) => {
                let mut dl = Vec::new();
                for o in &mut opts {
                    if o.sticker_path.is_none()
                        && let Some(fid) = o.sticker_file_id
                    {
                        dl.push((fid, 14));
                    }
                    if let Some(p) = &o.thumb_path {
                        self.media.images.request(p.clone(), true);
                    } else if let Some(fid) = o.thumb_file_id {
                        dl.push((fid, 10));
                    }
                }
                for (fid, prio) in dl {
                    self.request_file(fid, prio);
                }
                self.profile.premium_gift_options = opts;
            }
            TdEvent::PremiumStateLoaded {
                state_text,
                mut promos,
                monthly_price_label,
            } => {
                let mut dl = Vec::new();
                for (i, pr) in promos.iter_mut().enumerate() {
                    if let Some(p) = &pr.thumb_path {
                        self.media.images.request(p.clone(), true);
                    } else if let Some(fid) = pr.thumb_file_id {
                        dl.push((fid, 12));
                    }
                    if pr.video_path.is_none()
                        && let Some(fid) = pr.video_file_id
                    {
                        let prio = if i == 0 { 28 } else { 8 };
                        dl.push((fid, prio));
                    }
                }
                for (fid, prio) in dl {
                    self.request_file(fid, prio);
                }
                self.profile.premium_state_text = state_text;
                self.profile.premium_monthly_price = monthly_price_label;
                self.profile.premium_promos = promos;
                self.sync_premium_showcase_player();
            }
            TdEvent::CanPostStoryChecked {
                ok,
                premium_needed,
                reason,
            } => {
                if ok {
                    self.profile.can_post_story_err = None;
                } else {
                    self.profile.can_post_story_err = Some((premium_needed, reason.clone()));
                    self.toast(reason);
                }
            }
            TdEvent::SponsoredMessagesLoaded { chat_id, first } => {
                if let Some(mut msg) = first {
                    if let Some(p) = &msg.photo_path {
                        self.media.images.request(p.clone(), true);
                    } else if let Some(fid) = msg.photo_file_id {
                        self.request_file(fid, 10);
                    }
                    if let Some(td) = &self.td {
                        td.view_sponsored_message(chat_id, msg.message_id);
                    }
                    let _ = &mut msg;
                    self.chat.sponsored_messages.insert(chat_id, msg);
                } else {
                    self.chat.sponsored_messages.remove(&chat_id);
                }
            }
            TdEvent::StorageStatisticsLoaded { size, count } => {
                self.settings.storage_stats = Some((size, count));
            }
            TdEvent::CollectibleItemInfoLoaded {
                value,
                is_username,
                purchase_date,
                currency,
                amount,
                cryptocurrency,
                cryptocurrency_amount,
                url,
            } => {
                if let Some(m) = self.profile.collectible_modal.as_mut()
                    && m.is_username == is_username
                    && m.value.eq_ignore_ascii_case(&value)
                {
                    m.purchase_date = purchase_date;
                    m.currency = currency;
                    m.amount = amount;
                    m.cryptocurrency = cryptocurrency;
                    m.cryptocurrency_amount = cryptocurrency_amount;
                    if !url.is_empty() {
                        m.url = url;
                    }
                    m.loaded = true;
                }
            }
            TdEvent::PremiumGiftPaymentFormReady {
                form_id,
                user_id,
                star_count,
                month_count,
                text,
            } => {
                let note = if text.is_empty() {
                    self.profile.gift_shop_note.text.clone()
                } else {
                    text
                };
                if let Some(td) = &self.td {
                    td.send_premium_gift_payment_form(form_id, user_id, star_count, month_count, &note);
                }
                self.profile.gift_shop_premium_selected = None;
                self.profile.gift_shop_user = None;
                self.profile.gift_shop_note = rune::TextEdit::new("");
                self.toast("Оплата подарка Premium отправлена!".into());
            }
            TdEvent::OnChainGiftTxReady {
                is_fragment,
                address,
                gram_amount,
                payload_b64,
                messages,
            } => {
                let phrase = self.settings.wallet_seed_phrase.clone();
                if phrase.trim().is_empty() {
                    self.toast(
                        "Сначала разблокируйте кошелёк (seed-фраза) в Настройки → Кошелёк."
                            .into(),
                    );
                    return;
                }
                let from_addr = self
                    .settings
                    .wallet_state
                    .as_ref()
                    .map(|w| w.address.clone())
                    .unwrap_or_default();
                let seqno = self
                    .settings
                    .wallet_seqno
                    .text
                    .trim()
                    .parse::<u32>()
                    .unwrap_or(0);
                let valid_until = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs() as u32 + 120)
                    .unwrap_or(0);

                let target = if is_fragment {
                    Some((
                        address,
                        gram_amount,
                        crate::wallet_sign::DEFAULT_SEND_MODE,
                        payload_b64,
                    ))
                } else if messages.len() == 1 {
                    messages.into_iter().next()
                } else {
                    self.toast(format!(
                        "Fixed-price счёт содержит {} сообщений — пакетная подпись пока не поддерживается.",
                        messages.len()
                    ));
                    None
                };

                if let Some((to_addr, amt, mode, body_b64)) = target {
                    match crate::wallet_sign::build_wallet_tg_raw_message_boc(
                        &phrase,
                        &from_addr,
                        &to_addr,
                        amt,
                        &body_b64,
                        mode,
                        seqno,
                        crate::wallet_sign::DEFAULT_SUBWALLET_ID,
                        valid_until,
                    ) {
                        Ok(signed_b64) => {
                            if let Some(td) = &self.td {
                                td.send_ton_wallet_transaction(&signed_b64, "");
                            }
                            self.profile.gift_shop_user = None;
                            self.profile.gift_shop_selected = None;
                            self.profile.gift_shop_resale_gift_id = None;
                            self.profile.gift_shop_resale_selected = None;
                            self.toast("Ончейн-покупка NFT подписана и отправлена в TON!".into());
                        }
                        Err(e) => {
                            self.toast(format!("Ошибка подписи ончейн-транзакции: {e}"));
                        }
                    }
                }
            }
            TdEvent::ResaleGiftsLoaded {
                gift_id,
                total_count,
                mut gifts,
                next_offset,
                append,
            } => {
                if self.profile.gift_shop_resale_gift_id != Some(gift_id) {
                    return;
                }
                let mut dl = Vec::new();
                for g in &mut gifts {
                    if g.sticker_path.is_none()
                        && let Some(fid) = g.sticker_file_id
                    {
                        dl.push((fid, 14));
                    }
                    if let Some(p) = &g.thumb_path {
                        self.media.images.request(p.clone(), true);
                    } else if let Some(fid) = g.thumb_file_id {
                        dl.push((fid, 10));
                    }
                }
                for (fid, prio) in dl {
                    self.request_file(fid, prio);
                }
                self.profile.gift_shop_resale_total = total_count;
                self.profile.gift_shop_resale_offset = next_offset;
                self.profile.gift_shop_resale_loading = false;
                if append {
                    self.profile.gift_shop_resale_items.extend(gifts);
                } else {
                    self.profile.gift_shop_resale_items = gifts;
                }
            }
            TdEvent::ResoldGiftResult {
                ok,
                new_star_price,
                new_gram_cent_price,
            } => {
                if ok {
                    self.profile.gift_shop_user = None;
                    self.profile.gift_shop_selected = None;
                    self.profile.gift_shop_resale_gift_id = None;
                    self.profile.gift_shop_resale_selected = None;
                    self.profile.gift_shop_note = rune::TextEdit::new("");
                    self.toast("Коллекционный подарок отправлен!".into());
                } else if let Some(stars) = new_star_price {
                    self.toast(format!("Цена выросла до ★ {stars}. Обновите список."));
                    self.reload_resale_marketplace(false);
                } else if let Some(gc) = new_gram_cent_price {
                    self.toast(format!(
                        "Цена выросла до {:.2} GRAM. Обновите список.",
                        gc as f64 / 100.0
                    ));
                    self.reload_resale_marketplace(false);
                } else {
                    self.toast("Не удалось купить подарок.".into());
                }
            }
            TdEvent::ChatActiveStoriesUpdated(info) => {
                if info.story_count == 0 {
                    self.sidebar.active_stories.remove(&info.chat_id);
                } else {
                    let chat_id = info.chat_id;
                    self.sidebar.active_stories.insert(chat_id, info);
                    if let Some(chat) = self.sidebar.chats.get(&chat_id) {
                        if let Some(p) = &chat.photo_path {
                            self.media.images.request(p.clone(), true);
                        } else if let Some(fid) = chat.photo_file_id {
                            self.request_file(fid, 4);
                        }
                    } else if let Some(td) = &self.td {
                        td.get_chat(chat_id);
                    }
                }
            }
            TdEvent::CallbackQueryAnswer {
                text,
                show_alert: _,
                url,
            } => {
                if !url.is_empty() {
                    let _ = open_path(&url);
                }
                if !text.is_empty() {
                    self.toast(text);
                }
            }
            TdEvent::InlineBotResolved {
                username,
                bot_user_id,
            } => {
                self.chat
                    .inline_bot_cache
                    .insert(username.clone(), bot_user_id);
                if let Some((pending_user, chat_id, query)) = self.chat.inline_pending.clone()
                    && pending_user == username
                    && let Some(td) = &self.td
                {
                    td.get_inline_query_results(bot_user_id, chat_id, &query, "");
                }
            }
            TdEvent::InlineQueryResultsLoaded {
                chat_id,
                query_id,
                results,
            } => {
                if self.chat.selected_chat == Some(chat_id) {
                    for it in &results {
                        if let Some(p) = &it.thumb_path {
                            self.media.images.request(p.clone(), false);
                        } else if let Some(fid) = it.thumb_file_id {
                            self.request_file(fid, 16);
                        }
                    }
                    if results.is_empty() {
                        self.chat.inline_results = None;
                    } else {
                        self.chat.inline_results = Some((chat_id, query_id, results));
                    }
                }
            }
            TdEvent::SimilarChatsLoaded { chat_id, chat_ids } => {
                self.profile.similar_chats.insert(chat_id, chat_ids);
            }
            TdEvent::InstantViewLoaded(iv) => {
                let mut dl = Vec::new();
                for b in &iv.blocks {
                    if let crate::tdlib::InstantViewBlock::Photo { file_id, path, .. } = b {
                        if let Some(p) = path {
                            self.media.images.request(p.clone(), false);
                        } else if *file_id != 0 {
                            dl.push(*file_id);
                        }
                    }
                }
                for fid in dl {
                    self.request_file(fid, 20);
                }
                self.chat.instant_view = Some(iv);
            }
            TdEvent::ReactionsModalLoaded(data) => {
                self.chat.reactions_modal = Some(data);
            }
            TdEvent::InviteLinksLoaded { chat_id, links } => {
                self.chat.invite_links.insert(chat_id, links);
            }
            TdEvent::JoinRequestsLoaded { chat_id, requests } => {
                self.chat.join_requests.insert(chat_id, requests);
            }
            TdEvent::GlobalSearchMessagesLoaded(msgs) => {
                self.chat.global_search_messages = msgs;
            }
            TdEvent::GroupsInCommonLoaded { user_id, chat_ids } => {
                self.chat.groups_in_common.insert(user_id, chat_ids);
            }
            TdEvent::PasswordStateLoaded(info) => {
                self.chat.password_state = Some(info);
            }
            TdEvent::BlockedSendersLoaded(senders) => {
                self.settings.blocked_senders = senders;
                self.settings.blocked_senders_loaded = true;
            }
            TdEvent::ConnectedWebsitesLoaded(websites) => {
                self.settings.connected_websites = websites;
                self.settings.connected_websites_loaded = true;
            }
            TdEvent::PrivacyRefresh => {
                self.load_privacy();
            }
            TdEvent::ProxyPingResult { proxy_id, ms } => {
                self.chat.proxy_pings.insert(proxy_id, ms);
                self.toast(format!("Пинг прокси: {ms} мс"));
            }
            TdEvent::ChatActionBarUpdated { chat_id, bar } => {
                if let Some(b) = bar {
                    self.chat.action_bars.insert(chat_id, b);
                } else {
                    self.chat.action_bars.remove(&chat_id);
                }
            }
            TdEvent::StoryLoaded(st) => {
                if let Some(p) = &st.photo_path {
                    self.media.images.request(p.clone(), false);
                } else if let Some(fid) = st.photo_file_id {
                    self.request_file(fid, 16);
                }
                self.profile
                    .loaded_stories
                    .insert((st.poster_chat_id, st.id), st);
            }
            TdEvent::ProxyActive { label, id } => {
                self.proxy.active = label;
                self.proxy.active_id = id;
                self.proxy.loaded = true;
            }
            TdEvent::ProxyActionResult { ok, message } => {
                self.proxy.status = message;
                self.proxy.status_is_error = !ok;
                if ok {
                    self.load_proxies();
                }
            }
            TdEvent::ChatEventLogLoaded { chat_id, events } => {
                self.profile.event_log.insert(chat_id, events);
            }
            TdEvent::ChannelStatsLoaded { chat_id, stats } => {
                self.profile.channel_stats.insert(chat_id, stats);
            }
            TdEvent::MessageThreadLoaded {
                chat_id,
                message_id,
                thread_id,
                messages,
            } => {
                if let Some((orig_c, orig_m, tid, list)) = self.chat.comments_thread.as_mut()
                    && (*orig_m == message_id || *tid == thread_id)
                {
                    let was_empty = list.len() <= 1;
                    *orig_c = chat_id;
                    if thread_id != 0 {
                        *tid = thread_id;
                    }
                    if messages.len() >= list.len() {
                        *list = messages;
                    } else {
                        for m in messages {
                            if !list.iter().any(|x| x.id == m.id) {
                                list.push(m);
                            }
                        }
                        list.sort_by_key(|m| (m.date, m.id));
                    }
                    if was_empty
                        && let Some(td) = &self.td
                    {
                        let target_mid = if thread_id != 0 {
                            thread_id
                        } else {
                            message_id
                        };
                        td.get_message_thread_history(chat_id, target_mid, 50);
                    }
                }
                self.load_comment_senders(chat_id);
            }
            TdEvent::TonWalletState(ws) => {
                let addr = ws.address.clone();
                self.settings.wallet_state = Some(ws);
                if !addr.is_empty()
                    && let (Some(tx), Some(waker)) = (self.td_tx.clone(), self.td_waker.clone())
                {
                    let acc_id = self.accounts_file.active_id;
                    std::thread::spawn(move || {
                        let body = format!(
                            "{{\"address\":\"{addr}\",\"method\":\"seqno\",\"stack\":[]}}"
                        );
                        let mut cmd = std::process::Command::new("curl.exe");
                        cmd.args([
                            "-sS",
                            "--max-time",
                            "6",
                            "-X",
                            "POST",
                            "-H",
                            "Content-Type: application/json",
                            "-d",
                            &body,
                            "https://toncenter.com/api/v2/runGetMethod",
                        ]);
                        #[cfg(windows)]
                        {
                            use std::os::windows::process::CommandExt as _;
                            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
                        }
                        if let Ok(out) = cmd.output()
                            && out.status.success()
                            && let Ok(text) = String::from_utf8(out.stdout)
                            && let Some(seqno) = crate::wallet_sign::parse_toncenter_seqno(&text)
                        {
                            crate::log::td(format!("ton wallet seqno fetched: {seqno}"));
                            let _ = tx.send((acc_id, TdEvent::TonWalletSeqno(seqno)));
                            waker();
                        }
                    });
                }
            }
            TdEvent::TonWalletSeqno(seqno) => {
                self.settings.wallet_seqno = TextEdit::new(seqno.to_string());
            }
            TdEvent::TonWalletSecretPhrase(phrase) => {
                // Keep strictly in memory, never log words or write to disk.
                let word_count = phrase
                    .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
                    .filter(|w| !w.trim().is_empty())
                    .count();
                crate::log::td(format!("ton wallet secret phrase unlocked: words={word_count}"));
                self.settings.wallet_seed_phrase = phrase;
                self.settings.wallet_password_input = TextEdit::new("");
                self.settings.wallet_send_status = if self.settings.wallet_seed_phrase.is_empty() {
                    "Seed-фраза пуста или неверный пароль 2FA".into()
                } else {
                    format!("Ключ разблокирован ({word_count} слов, только в памяти)")
                };
            }
            TdEvent::TonWalletTransactions { gram_amount, txs } => {
                if let Some(ws) = self.settings.wallet_state.as_mut() {
                    ws.gram_amount = gram_amount;
                } else {
                    self.settings.wallet_state = Some(crate::tdlib::WalletStateInfo {
                        gram_amount,
                        ..Default::default()
                    });
                }
                self.settings.wallet_txs = txs;
            }
            TdEvent::TonWalletStaking(st) => {
                self.settings.wallet_staking = Some(st);
            }
            TdEvent::TonWalletNfts(mut nfts) => {
                let mut dl = Vec::new();
                for n in &mut nfts {
                    if let Some(p) = &n.thumb_path {
                        self.media.images.request(p.clone(), true);
                    } else if let Some(fid) = n.thumb_file_id {
                        dl.push(fid);
                    }
                }
                self.settings.wallet_nfts = nfts;
                for fid in dl {
                    self.request_file(fid, 10);
                }
            }
            TdEvent::CollectibleUsernames { is_user, id, names } => {
                if is_user {
                    self.profile.user_collectibles.insert(id, names);
                } else {
                    self.profile.group_collectibles.insert(id, names);
                }
            }
            TdEvent::ForumTopics {
                chat_id,
                topics,
                total_count,
                next_offset_date,
                next_offset_message_id,
                next_offset_forum_topic_id,
                append,
            } => {
                self.forum.loading.remove(&chat_id);
                self.forum.loaded.insert(chat_id);
                self.forum.total.insert(chat_id, total_count);
                if append {
                    let list = self.forum.topics.entry(chat_id).or_default();
                    for t in topics {
                        if let Some(existing) = list.iter_mut().find(|x| x.id == t.id) {
                            *existing = t;
                        } else {
                            list.push(t);
                        }
                    }
                } else {
                    self.forum.topics.insert(chat_id, topics);
                }
                if next_offset_date != 0
                    || next_offset_message_id != 0
                    || next_offset_forum_topic_id != 0
                {
                    self.forum.next.insert(
                        chat_id,
                        (
                            next_offset_date,
                            next_offset_message_id,
                            next_offset_forum_topic_id,
                        ),
                    );
                } else {
                    self.forum.next.remove(&chat_id);
                }
                if let Some(list) = self.forum.topics.get_mut(&chat_id) {
                    list.sort_by(|a, b| {
                        b.is_pinned
                            .cmp(&a.is_pinned)
                            .then_with(|| b.order.cmp(&a.order))
                    });
                }
                if let Some(list) = self.forum.topics.get(&chat_id).cloned() {
                    self.request_topic_emojis(&list);
                }
            }
            TdEvent::ForumTopicInfoUpdated {
                chat_id,
                topic_id,
                name,
                icon_color,
                icon_emoji_id,
            } => {
                if let Some(list) = self.forum.topics.get_mut(&chat_id)
                    && let Some(t) = list.iter_mut().find(|t| t.id == topic_id)
                {
                    if !name.is_empty() {
                        t.name = name.clone();
                    }
                    t.icon_color = icon_color;
                    t.icon_emoji_id = icon_emoji_id;
                }
                if icon_emoji_id != 0 {
                    self.request_custom_emojis([icon_emoji_id]);
                }
                if self.forum.active_topic == Some(topic_id) && !name.is_empty() {
                    self.forum.active_topic_name = name;
                }
            }
            TdEvent::ForumTopicChanged {
                chat_id,
                topic_id,
                is_pinned,
                is_closed,
                unread_mention_count,
            } => {
                if let Some(list) = self.forum.topics.get_mut(&chat_id)
                    && let Some(t) = list.iter_mut().find(|t| t.id == topic_id)
                {
                    if let Some(p) = is_pinned {
                        t.is_pinned = p;
                    }
                    if let Some(c) = is_closed {
                        t.is_closed = c;
                    }
                    if let Some(m) = unread_mention_count {
                        t.unread_mention_count = m;
                    }
                }
            }
            TdEvent::ForumTopicCreated { topic } => {
                let chat_id = topic.chat_id;
                let emoji_ids: Vec<i64> = std::iter::once(topic.icon_emoji_id)
                    .chain(topic.last_message_entities.iter().filter_map(|e| match e.kind {
                        crate::tdlib::EntityKind::CustomEmoji(id) => Some(id),
                        _ => None,
                    }))
                    .collect();
                let list = self.forum.topics.entry(chat_id).or_default();
                if let Some(existing) = list.iter_mut().find(|x| x.id == topic.id) {
                    *existing = topic;
                } else {
                    list.push(topic);
                }
                self.request_custom_emojis(emoji_ids);
                self.forum.status.clear();
            }
            TdEvent::Error(err) => {
                if matches!(self.screen, Screen::AuthCode)
                    && self.auth.code_feedback != 1
                    && (err.contains("PHONE_CODE_INVALID") || err.contains("PHONE_CODE_EXPIRED"))
                {
                    self.auth.code_feedback = 2;
                    self.auth.code_error_at = Some(std::time::Instant::now());
                    self.auth.code = TextEdit::new("");
                    self.auth.code_digit_at = [None; 8];
                    self.auth.code_last_submitted.clear();
                    self.status_hint = if err.contains("EXPIRED") {
                        "Код истёк — запросите новый".into()
                    } else {
                        "Неверный код — попробуйте ещё раз".into()
                    };
                } else if !err.eq_ignore_ascii_case("Request canceled")
                    && !err.contains("WALLET_UNAVAILABLE")
                {
                    self.status_hint = err;
                }
            }
        }
    }

    /// Collects partial rich messages from incoming events and asks TDLib for their full
    /// versions (`getFullRichMessage`), deduplicating in-flight requests.
    pub(super) fn collect_rich_requests(&mut self, events: &[(u64, TdEvent)]) {
        let mut need: Vec<(i64, i64)> = Vec::new();
        for (_, ev) in events {
            match ev {
                TdEvent::NewMessage(m) => {
                    if m.rich_partial {
                        need.push((m.chat_id, m.id));
                    }
                }
                TdEvent::MessageSendSucceeded { message, .. } => {
                    if message.rich_partial {
                        need.push((message.chat_id, message.id));
                    }
                }
                TdEvent::PinnedMessage { message, .. } => {
                    if message.rich_partial {
                        need.push((message.chat_id, message.id));
                    }
                }
                TdEvent::MessagesLoaded { messages, .. }
                | TdEvent::MessageThreadLoaded { messages, .. }
                | TdEvent::SavedSearchResults { messages, .. }
                | TdEvent::ChatScheduledLoaded { messages, .. } => {
                    for m in messages {
                        if m.rich_partial {
                            need.push((m.chat_id, m.id));
                        }
                    }
                }
                _ => {}
            }
        }
        for (chat_id, message_id) in need {
            if self.chat.rich_pending.insert((chat_id, message_id))
                && let Some(td) = &self.td
            {
                td.get_full_rich_message(chat_id, message_id);
            }
        }
    }

    /// Applies a content patch (edit, rich-message upgrade) to every copy of the message:
    /// the open chat history, the pinned message and the comments thread.
    fn apply_message_patch(&mut self, chat_id: i64, message_id: i64, patch: &ContentPatch) {
        if let Some(list) = self.chat.messages.get_mut(&chat_id)
            && let Some(m) = list.iter_mut().find(|m| m.id == message_id)
        {
            apply_patch_to_message(m, patch);
        }
        if let Some(m) = self.chat.pinned_messages.get_mut(&chat_id)
            && m.id == message_id
        {
            apply_patch_to_message(m, patch);
        }
        if let Some((_, _, _, list)) = self.chat.comments_thread.as_mut()
            && let Some(m) = list
                .iter_mut()
                .find(|m| m.id == message_id && m.chat_id == chat_id)
        {
            apply_patch_to_message(m, patch);
        }
    }

    fn merge_messages(&mut self, chat_id: i64, messages: Vec<ChatMessage>) {
        let mut to_download = Vec::new();
        let mut to_decode = Vec::new();
        let mut to_anim = Vec::new();
        let entry = self.chat.messages.entry(chat_id).or_default();
        for msg in messages {
            let is_doc = msg.media_kind.as_deref() == Some("document");
            if !is_doc {
                if let Some(p) = &msg.photo_path {
                    to_decode.push(p.clone());
                } else if let Some(fid) = msg.photo_file_id {
                    to_download.push(fid);
                }
            }
            if matches!(msg.media_kind.as_deref(), Some("sticker") | Some("gift")) {
                if let Some(p) = &msg.sticker_path
                    && p.exists()
                {
                    if msg.sticker_is_tgs {
                        to_anim.push(p.clone());
                    } else {
                        to_decode.push(p.clone());
                    }
                } else if let Some(fid) = msg.sticker_file_id {
                    to_download.push(fid);
                }
            }
            if msg.media_kind.as_deref() == Some("voice")
                && msg.voice_path.is_none()
                && let Some(fid) = msg.voice_file_id
            {
                to_download.push(fid);
            }
            if !entry.iter().any(|m| m.id == msg.id) {
                entry.push(msg);
            }
        }
        entry.sort_by_key(|m| (m.date, m.id));
        for p in to_decode {
            self.media.images.request(p, false);
        }
        for p in to_anim {
            self.media.emoji_anims.ensure_playing(&p);
        }
        for fid in to_download {
            self.request_file(fid, 12);
        }
    }
}

/// Applies a [`ContentPatch`] to a message, clearing stale media fields when the content kind
/// changes (e.g. a photo message edited into plain text).
fn apply_patch_to_message(m: &mut ChatMessage, p: &ContentPatch) {
    let kind_changed = m.media_kind != p.media_kind;
    m.text = p.text.clone();
    m.entities = p.entities.clone();
    m.link_preview = p.link_preview.clone();
    m.extra = p.extra.clone();
    m.rich_tables = p.rich_tables.clone();
    m.rich_partial = p.rich_partial;
    m.media_kind = p.media_kind.clone();
    m.file_name = p.file_name.clone();
    m.file_size = p.file_size;
    m.duration = p.duration;
    m.photo_file_id = p.photo_file_id;
    m.photo_path = p.photo_path.clone();
    if kind_changed {
        m.video_file_id = None;
        m.video_path = None;
        m.voice_file_id = None;
        m.voice_path = None;
        m.waveform.clear();
        m.sticker_file_id = None;
        m.sticker_path = None;
        m.sticker_is_tgs = false;
        m.sticker_set_id = None;
        m.poll = None;
        m.gift_info = None;
        m.ton_transfer = None;
    }
}
