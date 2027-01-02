use super::*;
use rune::open_path;

fn decode_audio_clip(path: &std::path::Path) -> Result<rune::AudioClip, String> {
    let ext_hint = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| if e.eq_ignore_ascii_case("oga") { "ogg" } else { e });
    let bytes =
        std::fs::read(path).map_err(|e| format!("read failed {}: {e}", path.display()))?;
    rune::AudioClip::decode_with_hint(bytes, ext_hint, rune::AudioTrim::Auto)
        .map_err(|e| format!("decode failed {}: {e}", path.display()))
}

fn open_clip_player(
    clip: rune::AudioClip,
    waker: Option<rune::Waker>,
) -> Option<rune::AudioClipPlayer> {
    let player = match rune::AudioClipPlayer::open(clip) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("[audio] open failed: {e}");
            return None;
        }
    };
    player.set_muted(false);
    player.set_volume(1.0);
    if let Some(w) = waker {
        player.set_waker(w);
    }
    Some(player)
}

/// Creates a muted, looping video player (demuxer + decoder + audio sink) on a worker thread
/// and returns the receiver that yields the finished player; `poll_video` installs it.
pub(super) fn spawn_muted_video_player(
    path: &std::path::Path,
    waker: Option<rune::Waker>,
) -> std::sync::mpsc::Receiver<rune::Player> {
    let (tx, rx) = std::sync::mpsc::channel();
    let p = path.to_path_buf();
    std::thread::spawn(move || {
        let player = rune::Player::file(&p);
        player.set_muted(true);
        player.set_looping(true);
        if let Some(w) = waker.clone() {
            player.set_waker(w);
        }
        player.play();
        let _ = tx.send(player);
        if let Some(w) = waker {
            w();
        }
    });
    rx
}

fn clip_time_secs(p: &rune::AudioClipPlayer) -> f64 {
    p.frame_position() as f64 / p.sample_rate().max(1) as f64
}

impl State {
    pub fn toggle_voice_note(&mut self, chat_id: i64, msg_id: i64) {
        let mut mark_opened = false;
        if let Some(list) = self.chat.messages.get_mut(&chat_id)
            && let Some(m) = list.iter_mut().find(|m| m.id == msg_id)
            && !m.is_content_opened
        {
            m.is_content_opened = true;
            mark_opened = true;
        }
        if mark_opened
            && let Some(td) = &self.td
        {
            td.open_message_content(chat_id, msg_id);
        }
        let info = self
            .chat
            .messages
            .get(&chat_id)
            .and_then(|list| list.iter().find(|m| m.id == msg_id))
            .map(|m| (m.voice_file_id, m.voice_path.clone()));
        let Some((fid_opt, path_opt)) = info else {
            return;
        };
        if let Some((cid, mid, p)) = &self.media.active_voice
            && *cid == chat_id
            && *mid == msg_id
        {
            if p.is_playing() {
                p.pause();
            } else {
                p.play();
            }
            self.media.voice_ui_dirty = true;
            return;
        }
        if let Some((pc, pm, _)) = &self.media.voice_decode
            && *pc == chat_id
            && *pm == msg_id
        {
            // Second click while still decoding cancels the pending playback.
            self.media.voice_decode = None;
            return;
        }
        if let Some((_, _, old)) = self.media.active_voice.take() {
            old.pause();
        }
        if let Some((_, _, old)) = self.media.active_audio.take() {
            old.pause();
        }
        if let Some(path) = path_opt
            && path.exists()
        {
            eprintln!("[voice] decode msg={msg_id} path={}", path.display());
            // Decoding (M4A/OGG via rune-audio) can take hundreds of ms, so do it off the UI
            // thread and open/play the clip from `poll_voice` once the waker fires.
            let (tx, rx) = std::sync::mpsc::channel();
            let waker = self.td_waker.clone();
            let thread_waker = waker.clone();
            let p = path.clone();
            std::thread::spawn(move || {
                let res = decode_audio_clip(&p).and_then(|clip| {
                    open_clip_player(clip, thread_waker)
                        .ok_or_else(|| format!("open failed {}", p.display()))
                });
                let _ = tx.send((chat_id, msg_id, res));
                if let Some(w) = waker {
                    w();
                }
            });
            self.media.voice_decode = Some((chat_id, msg_id, rx));
        } else if let Some(fid) = fid_opt
            && fid != 0
        {
            eprintln!("[voice] downloading msg={msg_id} fid={fid}");
            self.media.pending_voice_play = Some((chat_id, msg_id, fid));
            self.request_file(fid, 28);
        } else {
            eprintln!("[voice] missing file for msg={msg_id}");
        }
    }

    pub fn poll_voice(&mut self) -> (bool, bool) {
        let mut changed = std::mem::take(&mut self.media.voice_ui_dirty);
        let mut ready: Option<(i64, i64, rune::AudioClipPlayer)> = None;
        if let Some((req_cid, req_mid, rx)) = self.media.voice_decode.take() {
            match rx.try_recv() {
                Ok((cid, mid, Ok(player))) => {
                    ready = Some((cid, mid, player));
                    changed = true;
                }
                Ok((cid, mid, Err(err))) => {
                    eprintln!("[voice] decode failed msg={mid}: {err}");
                    let _ = (cid, mid);
                    changed = true;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    self.media.voice_decode = Some((req_cid, req_mid, rx));
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    changed = true;
                }
            }
        }
        if let Some((cid, mid, p)) = ready
            && self.media.active_voice.is_none()
        {
            let rate = self.media.voice_rates.get(&mid).copied().unwrap_or(1.0);
            p.set_rate(rate);
            p.play();
            self.media.active_voice = Some((cid, mid, p));
        }
        let Some((cid, _, p)) = &self.media.active_voice else {
            return (changed, changed);
        };
        let playing = p.is_playing();
        let dur = p.duration().as_secs_f64();
        let cur = clip_time_secs(p);
        if !playing && dur > 0.1 && cur >= dur - 0.15 {
            self.media.active_voice = None;
            return (true, false);
        }
        // Only ask for redraws when the voice bubble is actually on screen; otherwise the
        // audio keeps advancing but the rendered tree would stay identical.
        let visible = self.chat.selected_chat == Some(*cid) && !self.profile.open;
        (changed || (playing && visible), playing)
    }

    pub fn play_profile_audio(&mut self, user_id: i64, idx: usize) {
        let info = self
            .profile
            .profile_audios
            .get(&user_id)
            .and_then(|list| list.get(idx))
            .map(|a| (a.file_id, a.local_path.clone()));
        let Some((fid_opt, path_opt)) = info else {
            return;
        };
        if let Some((uid, i, p)) = &self.media.active_audio
            && *uid == user_id
            && *i == idx
        {
            if p.is_playing() {
                p.pause();
            } else {
                p.play();
            }
            return;
        }
        if let Some((pu, pi, _)) = &self.media.audio_decode
            && *pu == user_id
            && *pi == idx
        {
            // Second click while the track is still decoding cancels the pending playback.
            self.media.audio_decode = None;
            return;
        }
        if let Some((_, _, old)) = self.media.active_voice.take() {
            old.pause();
        }
        if let Some((_, _, old)) = self.media.active_audio.take() {
            old.pause();
        }
        self.media.audio_decode = None;
        if let Some(path) = path_opt
            && path.exists()
        {
            eprintln!("[audio] decode uid={user_id} idx={idx} path={}", path.display());
            // Reading and decoding a full track (AAC/MP3) can take hundreds of ms, so do it
            // off the UI thread and open/play the clip from `poll_audio` once the waker fires.
            let (tx, rx) = std::sync::mpsc::channel();
            let waker = self.td_waker.clone();
            let thread_waker = waker.clone();
            let p = path.clone();
            std::thread::spawn(move || {
                let res = decode_audio_clip(&p).and_then(|clip| {
                    open_clip_player(clip, thread_waker)
                        .ok_or_else(|| format!("open failed {}", p.display()))
                });
                let _ = tx.send((user_id, idx, res));
                if let Some(w) = waker {
                    w();
                }
            });
            self.media.audio_decode = Some((user_id, idx, rx));
        } else if let Some(fid) = fid_opt
            && fid != 0
        {
            self.media.pending_audio_play = Some((user_id, idx, fid));
            self.request_file(fid, 30);
        }
    }

    pub fn toggle_audio_play_pause(&mut self) {
        if let Some((_, _, p)) = &self.media.active_audio {
            if p.is_playing() {
                p.pause();
            } else {
                p.play();
            }
        }
    }

    pub fn stop_audio(&mut self) {
        if let Some((_, _, p)) = self.media.active_audio.take() {
            p.pause();
        }
        self.media.pending_audio_play = None;
    }

    pub fn audio_seek_frac(&mut self, frac: f64) {
        if let Some((_, _, p)) = &self.media.active_audio {
            let dur = p.duration().as_secs_f64();
            if dur > 0.1 {
                p.seek(std::time::Duration::from_secs_f64(dur * frac.clamp(0.0, 1.0)));
            }
        }
    }

    pub fn audio_step(&mut self, delta: isize) {
        let Some((uid, cur_idx, p)) = &self.media.active_audio else {
            return;
        };
        // "Back" restarts the current track once it has played for 3+ seconds;
        // only earlier presses switch to the previous track.
        if delta < 0 && clip_time_secs(p) >= 3.0 {
            p.seek(std::time::Duration::ZERO);
            if !p.is_playing() {
                p.play();
            }
            return;
        }
        let uid = *uid;
        let cur_idx = *cur_idx;
        let len = self
            .profile
            .profile_audios
            .get(&uid)
            .map(|l| l.len())
            .unwrap_or(0);
        if len == 0 {
            return;
        }
        let next_idx = if self.media.audio_shuffle && len > 1 {
            let seed = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.subsec_nanos() as usize)
                .unwrap_or(1);
            let mut pick = seed % len;
            if pick == cur_idx {
                pick = (pick + 1) % len;
            }
            pick
        } else {
            ((cur_idx as isize + delta).rem_euclid(len as isize)) as usize
        };
        self.play_profile_audio(uid, next_idx);
    }

    pub fn poll_audio(&mut self) -> (bool, bool) {
        let mut changed = false;
        if let Some((ru, ri, rx)) = self.media.audio_decode.take() {
            match rx.try_recv() {
                Ok((uid, idx, Ok(p))) => {
                    p.play();
                    self.media.active_audio = Some((uid, idx, p));
                    changed = true;
                }
                Ok((_, _, Err(err))) => {
                    eprintln!("[audio] {err}");
                    changed = true;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    self.media.audio_decode = Some((ru, ri, rx));
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    changed = true;
                }
            }
        }
        let Some((_, _, p)) = &self.media.active_audio else {
            return (changed, false);
        };
        let playing = p.is_playing();
        let dur = p.duration().as_secs_f64();
        let cur = clip_time_secs(p);
        if !playing && dur > 0.1 && cur >= dur - 0.25 {
            if self.media.audio_repeat {
                p.seek(std::time::Duration::ZERO);
                p.play();
                return (true, true);
            }
            self.audio_step(1);
            return (true, true);
        }
        (changed || playing, playing)
    }

    pub fn cycle_voice_speed(&mut self, msg_id: i64) {
        let cur = self.media.voice_rates.get(&msg_id).copied().unwrap_or(1.0);
        let next = if (cur - 1.0).abs() < 0.05 {
            1.5
        } else if (cur - 1.5).abs() < 0.05 {
            2.0
        } else {
            1.0
        };
        self.media.voice_rates.insert(msg_id, next);
        if let Some((_, mid, p)) = &self.media.active_voice
            && *mid == msg_id
        {
            p.set_rate(next);
        }
        self.media.voice_ui_dirty = true;
    }

    pub fn toggle_voice_mute(&mut self) {
        if let Some((_, _, p)) = &self.media.active_voice {
            p.set_muted(!p.muted());
            self.media.voice_ui_dirty = true;
        }
    }

    pub fn stop_voice(&mut self) {
        if let Some((_, _, p)) = self.media.active_voice.take() {
            p.pause();
        }
        self.media.voice_decode = None;
        self.media.pending_voice_play = None;
        self.media.voice_ui_dirty = true;
    }

    /// Switches playback to the previous/next voice note in the active chat.
    pub fn voice_step(&mut self, delta: isize) {
        let Some((chat_id, cur_mid)) = self
            .media
            .active_voice
            .as_ref()
            .map(|(c, m, _)| (*c, *m))
        else {
            return;
        };
        let voices: Vec<i64> = self
            .chat
            .messages
            .get(&chat_id)
            .map(|list| {
                list.iter()
                    .filter(|m| m.media_kind.as_deref() == Some("voice"))
                    .map(|m| m.id)
                    .collect()
            })
            .unwrap_or_default();
        if voices.len() < 2 {
            return;
        }
        let Some(pos) = voices.iter().position(|id| *id == cur_mid) else {
            return;
        };
        let next = (pos as isize + delta).rem_euclid(voices.len() as isize) as usize;
        let target = voices[next];
        if let Some((_, _, p)) = self.media.active_voice.take() {
            p.pause();
        }
        self.toggle_voice_note(chat_id, target);
    }

    pub fn ensure_inline_video(&mut self, msg_id: i64, path: &std::path::Path) {
        if self.media.inline_videos.contains_key(&msg_id)
            || self.media.inline_video_pending.contains(&msg_id)
            || !path.exists()
        {
            return;
        }
        const MAX_INLINE_VIDEOS: usize = 3;
        if self.media.inline_videos.len() >= MAX_INLINE_VIDEOS
            && let Some(&old_id) = self
                .media
                .inline_videos
                .keys()
                .find(|&&k| Some(k) != self.media.expanded_video_note)
            && let Some(old_p) = self.media.inline_videos.remove(&old_id)
        {
            old_p.pause();
        }
        // Creating the player opens the demuxer and starts decoding; do it off the UI thread
        // and install the finished player from `poll_video`.
        self.media.inline_video_pending.insert(msg_id);
        let rx = spawn_muted_video_player(path, self.td_waker.clone());
        self.media.inline_video_rx.push((msg_id, rx));
    }

    pub fn toggle_video_note_expand(&mut self, chat_id: i64, msg_id: i64, path: Option<PathBuf>) {
        let mut mark_opened = false;
        if let Some(list) = self.chat.messages.get_mut(&chat_id)
            && let Some(m) = list.iter_mut().find(|m| m.id == msg_id)
            && !m.is_content_opened
        {
            m.is_content_opened = true;
            mark_opened = true;
        }
        if mark_opened
            && let Some(td) = &self.td
        {
            td.open_message_content(chat_id, msg_id);
        }
        if self.media.expanded_video_note == Some(msg_id) {
            self.media.expanded_video_note = None;
            if let Some(p) = self.media.inline_videos.get(&msg_id) {
                p.set_muted(true);
            }
            return;
        }
        if let Some(prev) = self.media.expanded_video_note.take()
            && let Some(old_p) = self.media.inline_videos.get(&prev)
        {
            old_p.set_muted(true);
        }
        if let Some(p) = path
            && p.exists()
        {
            self.ensure_inline_video(msg_id, &p);
        } else if let Some(fid) = self
            .chat
            .messages
            .get(&chat_id)
            .and_then(|list| list.iter().find(|m| m.id == msg_id))
            .and_then(|m| m.video_file_id)
        {
            self.request_file(fid, 28);
        }
        self.media.expanded_video_note = Some(msg_id);
        if let Some(p) = self.media.inline_videos.get(&msg_id) {
            p.set_muted(false);
            p.play();
        }
    }

    pub fn sync_inline_videos_for_chat(&mut self, chat_id: i64) {
        const MAX_INLINE_VIDEOS: usize = 3;
        let mut to_download: Vec<i32> = Vec::new();
        let candidates: Vec<(i64, std::path::PathBuf)> = self
            .chat
            .messages
            .get(&chat_id)
            .map(|list| {
                list.iter()
                    .rev()
                    .filter(|m| {
                        matches!(
                            m.media_kind.as_deref(),
                            Some("video" | "video_note" | "gif")
                        )
                    })
                    .filter_map(|m| {
                        if let Some(p) = m.video_path.as_ref()
                            && p.exists()
                        {
                            Some((m.id, p.clone()))
                        } else {
                            if m.media_kind.as_deref() == Some("video_note")
                                && let Some(fid) = m.video_file_id
                                && to_download.len() < MAX_INLINE_VIDEOS
                            {
                                to_download.push(fid);
                            }
                            None
                        }
                    })
                    .take(MAX_INLINE_VIDEOS)
                    .collect()
            })
            .unwrap_or_default();
        for fid in to_download {
            self.request_file(fid, 22);
        }
        for (mid, path) in candidates {
            self.ensure_inline_video(mid, &path);
        }
    }

    pub fn open_document(&mut self, file_id: Option<i32>, path: Option<PathBuf>) {
        if let Some(p) = path
            && p.exists()
        {
            let _ = open_path(p);
            return;
        }
        if let Some(fid) = file_id
            && fid != 0
        {
            self.media.pending_open_files.insert(fid);
            if let Some(td) = &self.td {
                // Priority 32 is the maximum TDLib download priority (dedicates full parallel chunk workers).
                td.download_file(fid, 32);
            }
        }
    }

    pub fn cancel_file_transfer(&mut self, file_id: i32) {
        if let Some((is_upload, _, _)) = self.media.file_transfers.remove(&file_id) {
            self.media.pending_open_files.remove(&file_id);
            self.media.upload_progress.remove(&file_id);
            if let Some(td) = &self.td {
                if is_upload {
                    td.cancel_upload_file(file_id);
                } else {
                    td.cancel_download_file(file_id);
                }
            }
        }
    }

    pub fn open_video_for_message(&mut self, chat_id: i64, message_id: i64, tx: &mut rune::Tx) {
        let info = self
            .chat
            .messages
            .get(&chat_id)
            .and_then(|list| list.iter().find(|m| m.id == message_id))
            .map(|m| (m.video_file_id, m.video_path.clone()));
        let Some((Some(fid), path)) = info else {
            return;
        };
        self.close_video();
        let ready_path = path.filter(|p| p.exists());
        let needs_download = ready_path.is_none();
        self.video_overlay = Some(VideoOverlay {
            chat_id,
            message_id,
            file_id: fid,
            file_path: ready_path.clone(),
            player: None,
            waiting: true,
            scrub_target: None,
            scrub_origin: None,
            last_time: 0.0,
            last_duration: 0.0,
            last_playing: false,
            last_muted: false,
            last_status: String::new(),
            last_activity: std::time::Instant::now(),
        });
        if let Some(p) = ready_path {
            self.spawn_video_player(chat_id, message_id, &p);
        } else if needs_download
            && let Some(td) = &self.td
        {
            td.download_file(fid, 32);
        }
        tx.focus("video-overlay", false);
    }

    /// Opens the video player (demuxer + decoder + audio sink) on a worker thread so the UI
    /// thread never blocks on file/device IO; `poll_video` installs it when ready.
    fn spawn_video_player(&mut self, chat_id: i64, message_id: i64, path: &std::path::Path) {
        self.media.video_player_rx = None;
        let (tx, rx) = std::sync::mpsc::channel();
        let waker = self.td_waker.clone();
        let path = path.to_path_buf();
        std::thread::spawn(move || {
            let p = rune::Player::file(&path);
            p.set_muted(false);
            p.set_volume(1.0);
            p.seek(0.0);
            if let Some(w) = waker.clone() {
                p.set_waker(w);
            }
            p.play();
            let _ = tx.send(p);
            if let Some(w) = waker {
                w();
            }
        });
        self.media.video_player_rx = Some((chat_id, message_id, rx));
    }

    pub fn cycle_video_speed(&mut self) {
        self.touch_video_hud();
        let Some(p) = self
            .video_overlay
            .as_ref()
            .and_then(|v| v.player.clone())
        else {
            return;
        };
        let cur = p.rate();
        let next = if (cur - 1.0).abs() < 0.05 {
            1.25
        } else if (cur - 1.25).abs() < 0.05 {
            1.5
        } else if (cur - 1.5).abs() < 0.05 {
            2.0
        } else if (cur - 2.0).abs() < 0.05 {
            0.5
        } else {
            1.0
        };
        p.set_rate(next);
    }

    /// Starts baking the photo-editor result (decode, rotate/flip, brush strokes, PNG encode)
    /// on a worker thread; `poll_photo_editor` sends/saves the result once ready.
    pub fn start_photo_editor_send(&mut self) {
        if self.media.photo_editor_bake.is_some() {
            return;
        }
        let Some(ed) = self.media.photo_editor.clone() else {
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let waker = self.td_waker.clone();
        std::thread::spawn(move || {
            let res = crate::overlays::bake_edited_png(&ed);
            let _ = tx.send(res);
            if let Some(w) = waker {
                w();
            }
        });
        self.media.photo_editor_bake = Some(rx);
    }

    pub fn poll_photo_editor(&mut self) -> (bool, bool) {
        let Some(rx) = self.media.photo_editor_bake.as_ref() else {
            return (false, false);
        };
        match rx.try_recv() {
            Ok(res) => {
                self.media.photo_editor_bake = None;
                match res {
                    Ok(out_path) => {
                        if let (Some(td), Some(cid)) = (&self.td, self.chat.selected_chat) {
                            let tid = self
                                .is_forum_chat(cid)
                                .then_some(self.forum.active_topic)
                                .flatten();
                            let (cap, spoiler, above, ttl) = self
                                .media
                                .photo_editor
                                .as_ref()
                                .map(|ed| {
                                    (
                                        ed.caption.text.trim().to_string(),
                                        ed.has_spoiler,
                                        ed.caption_above,
                                        ed.self_destruct_mode,
                                    )
                                })
                                .unwrap_or_default();
                            td.send_photo_with_options(
                                cid,
                                tid,
                                &out_path.to_string_lossy(),
                                &cap,
                                spoiler,
                                above,
                                ttl,
                            );
                            self.toast("Отредактированное фото отправлено!".into());
                        } else {
                            self.toast(format!("Сохранено: {}", out_path.display()));
                        }
                        self.media.photo_editor = None;
                        self.media.lightbox_path = None;
                    }
                    Err(e) => self.toast(e),
                }
                (true, false)
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => (false, false),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.media.photo_editor_bake = None;
                (true, false)
            }
        }
    }

    /// Handles Ctrl+V: files are staged immediately; a clipboard screenshot is encoded to PNG
    /// on a worker thread and staged from `poll_clipboard_paste`. Returns true if the paste
    /// was consumed (so plain-text paste should not run).
    pub fn start_clipboard_paste(&mut self) -> bool {
        if self.media.clipboard_rx.is_some() {
            return true;
        }
        let Some(payload) = crate::clipboard::read_clipboard_payload() else {
            return false;
        };
        match payload {
            crate::clipboard::ClipboardPayload::Files(paths) => {
                eprintln!("[clipboard] staging {} media file(s)", paths.len());
                self.stage_attachments(paths);
            }
            other => {
                let (tx, rx) = std::sync::mpsc::channel();
                let waker = self.td_waker.clone();
                std::thread::spawn(move || {
                    let res = crate::clipboard::resolve_clipboard_payload(other);
                    let _ = tx.send(res);
                    if let Some(w) = waker {
                        w();
                    }
                });
                self.media.clipboard_rx = Some(rx);
            }
        }
        true
    }

    pub fn poll_clipboard_paste(&mut self) -> (bool, bool) {
        let Some(rx) = self.media.clipboard_rx.as_ref() else {
            return (false, false);
        };
        match rx.try_recv() {
            Ok(Some(paths)) => {
                self.media.clipboard_rx = None;
                eprintln!("[clipboard] staging {} media file(s)", paths.len());
                self.stage_attachments(paths);
                (true, false)
            }
            Ok(None) => {
                self.media.clipboard_rx = None;
                (true, false)
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => (false, false),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.media.clipboard_rx = None;
                (true, false)
            }
        }
    }

    pub fn close_video(&mut self) {
        self.media.video_player_rx = None;
        if let Some(v) = self.video_overlay.take()
            && let Some(p) = v.player
        {
            p.pause();
        }
    }

    pub fn touch_video_hud(&mut self) {
        if let Some(v) = self.video_overlay.as_mut() {
            v.last_activity = std::time::Instant::now();
        }
    }

    pub fn toggle_video(&mut self) {
        self.touch_video_hud();
        if let Some(p) = self
            .video_overlay
            .as_ref()
            .and_then(|v| v.player.clone())
        {
            if p.is_playing() {
                p.pause();
            } else {
                p.play();
            }
        }
    }

    pub fn seek_video_by(&mut self, delta: f64) {
        if let Some(p) = self
            .video_overlay
            .as_ref()
            .and_then(|v| v.player.clone())
        {
            let dur = p.duration().unwrap_or(0.0);
            let next = (p.time() + delta).clamp(0.0, dur.max(0.0));
            p.seek(next);
        }
    }

    pub fn seek_video_to(&mut self, secs: f64) {
        if let Some(p) = self
            .video_overlay
            .as_ref()
            .and_then(|v| v.player.clone())
        {
            let dur = p.duration().unwrap_or(0.0);
            let next = secs.clamp(0.0, dur.max(0.0));
            p.seek(next);
        }
    }

    pub fn toggle_video_mute(&mut self) {
        self.touch_video_hud();
        if let Some(p) = self
            .video_overlay
            .as_ref()
            .and_then(|v| v.player.clone())
        {
            p.set_muted(!p.muted());
        }
    }

    pub fn video_scrub_begin(&mut self, frac: f32) {
        let Some(p) = self.video_overlay.as_ref().and_then(|v| v.player.clone()) else {
            return;
        };
        let dur = p.duration().unwrap_or(0.0).max(0.0);
        let target = f64::from(frac.clamp(0.0, 1.0)) * dur;
        if let Some(v) = self.video_overlay.as_mut() {
            v.scrub_origin = Some(p.time());
            v.scrub_target = Some(target);
        }
        p.seek_fast(target);
    }

    pub fn video_scrub_move(&mut self, frac: f32) {
        if self.video_overlay.as_ref().is_none_or(|v| v.scrub_target.is_none()) {
            return;
        }
        let Some(p) = self.video_overlay.as_ref().and_then(|v| v.player.clone()) else {
            return;
        };
        let dur = p.duration().unwrap_or(0.0).max(0.0);
        let target = f64::from(frac.clamp(0.0, 1.0)) * dur;
        if let Some(v) = self.video_overlay.as_mut() {
            v.scrub_target = Some(target);
        }
        p.seek_fast(target);
    }

    pub fn video_scrub_end(&mut self, frac: f32, cancelled: bool) {
        let Some(p) = self.video_overlay.as_ref().and_then(|v| v.player.clone()) else {
            return;
        };
        let dur = p.duration().unwrap_or(0.0).max(0.0);
        let target = f64::from(frac.clamp(0.0, 1.0)) * dur;
        let mut final_seek = Some(target);
        if let Some(v) = self.video_overlay.as_mut() {
            let origin = v.scrub_origin.take();
            v.scrub_target = None;
            if cancelled {
                final_seek = origin;
            }
        }
        if let Some(t) = final_seek {
            p.seek(t);
        }
    }

    pub(super) fn video_file_arrived(&mut self, file_id: i32, path: &std::path::Path) {
        for list in self.chat.messages.values_mut() {
            for m in list.iter_mut() {
                if m.video_file_id == Some(file_id) {
                    m.video_path = Some(path.to_path_buf());
                }
            }
        }
        let overlay_ids = self
            .video_overlay
            .as_ref()
            .filter(|v| v.file_id == file_id && v.player.is_none())
            .map(|v| (v.chat_id, v.message_id));
        if let Some((chat_id, message_id)) = overlay_ids {
            if let Some(v) = self.video_overlay.as_mut() {
                v.file_path = Some(path.to_path_buf());
                v.waiting = true;
            }
            self.spawn_video_player(chat_id, message_id, path);
        }
        if self.sidebar.peek_chat_id.is_some() {
            self.sync_chat_peek_video();
        }
    }

    /// Holds a display-sleep inhibitor while a video is playing, a voice/audio clip is
    /// playing, or a voice note is being recorded; releases it as soon as none is active.
    pub fn sync_keep_awake(&mut self) {
        let video_playing = self
            .video_overlay
            .as_ref()
            .and_then(|v| v.player.as_ref())
            .is_some_and(|p| p.is_playing())
            || self.media.inline_videos.values().any(|p| p.is_playing());
        let clip_playing = self
            .media
            .active_audio
            .as_ref()
            .is_some_and(|(_, _, p)| p.is_playing())
            || self
                .media
                .active_voice
                .as_ref()
                .is_some_and(|(_, _, p)| p.is_playing());
        let recording = self.chat.voice_rec.is_some();
        let want = video_playing || clip_playing || recording;
        if want && self.keep_awake.is_none() {
            self.keep_awake = rune::KeepAwakeGuard::display("RunaGram: воспроизведение медиа / запись голосового").ok();
        } else if !want && self.keep_awake.is_some() {
            self.keep_awake = None;
        }
    }

    pub fn poll_video(&mut self) -> (bool, bool) {
        let mut installed = false;
        // Install inline-video players finished on worker threads.
        if !self.media.inline_video_rx.is_empty() {
            let mut still: Vec<(i64, std::sync::mpsc::Receiver<rune::Player>)> = Vec::new();
            for (mid, rx) in std::mem::take(&mut self.media.inline_video_rx) {
                match rx.try_recv() {
                    Ok(p) => {
                        self.media.inline_video_pending.remove(&mid);
                        self.media.inline_videos.insert(mid, p);
                        installed = true;
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => still.push((mid, rx)),
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        self.media.inline_video_pending.remove(&mid);
                    }
                }
            }
            self.media.inline_video_rx = still;
        }
        // Install the video-overlay player once its worker thread finishes opening it.
        if let Some((cid, mid, rx)) = self.media.video_player_rx.take() {
            match rx.try_recv() {
                Ok(player) => {
                    if let Some(v) = self.video_overlay.as_mut()
                        && v.chat_id == cid
                        && v.message_id == mid
                    {
                        v.player = Some(player);
                        v.waiting = false;
                        v.last_playing = true;
                        installed = true;
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    self.media.video_player_rx = Some((cid, mid, rx));
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    if let Some(v) = self.video_overlay.as_mut()
                        && v.chat_id == cid
                        && v.message_id == mid
                    {
                        v.waiting = false;
                        installed = true;
                    }
                }
            }
        }
        // Chat-peek, avatar-viewer and premium-showcase players created on worker threads.
        if let Some((mid, rx)) = self.sidebar.peek_video_rx.take() {
            match rx.try_recv() {
                Ok(p) => {
                    if self.sidebar.peek_chat_id.is_some() {
                        if let Some((_, old)) = self.sidebar.peek_video_player.take() {
                            old.pause();
                        }
                        self.sidebar.peek_video_player = Some((mid, p));
                        installed = true;
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    self.sidebar.peek_video_rx = Some((mid, rx));
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {}
            }
        }
        if let Some(av) = self.profile.avatar_viewer.as_mut()
            && let Some((path, rx)) = av.video_rx.take()
        {
            match rx.try_recv() {
                Ok(p) => {
                    if let Some((_, old)) = av.video_player.take() {
                        old.pause();
                    }
                    av.video_player = Some((path, p));
                    installed = true;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    av.video_rx = Some((path, rx));
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {}
            }
        }
        if let Some((fid, rx)) = self.profile.premium_video_rx.take() {
            match rx.try_recv() {
                Ok(p) => {
                    if self.profile.premium_showcase_open
                        && self
                            .profile
                            .premium_promos
                            .get(self.profile.premium_showcase_idx)
                            .and_then(|it| it.video_file_id)
                            == Some(fid)
                    {
                        if let Some((_, old)) = self.profile.premium_showcase_player.take() {
                            old.pause();
                        }
                        self.profile.premium_showcase_player = Some((fid, p));
                        installed = true;
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    self.profile.premium_video_rx = Some((fid, rx));
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {}
            }
        }
        let Some(v) = self.video_overlay.as_ref() else {
            let inline_playing = self.media.inline_videos.values().any(|p| p.is_playing());
            if !inline_playing {
                self.media.inline_tick_at = None;
                return (installed, false);
            }
            // Refresh inline progress ring smoothly (~30 fps) while a video note plays.
            let now = std::time::Instant::now();
            let tick = self
                .media
                .inline_tick_at
                .is_none_or(|t| now.duration_since(t) >= std::time::Duration::from_millis(33));
            if tick {
                self.media.inline_tick_at = Some(now);
                return (true, true);
            }
            return (installed, true);
        };
        let Some(p) = &v.player else {
            return (installed, false);
        };
        let time = p.time();
        let duration = p.duration().unwrap_or(0.0);
        let playing = p.is_playing();
        let seeking = p.is_seeking();
        let muted = p.muted();
        let status = v.status_text();
        let changed = (time - v.last_time).abs() > 0.02
            || (duration - v.last_duration).abs() > 0.05
            || playing != v.last_playing
            || muted != v.last_muted
            || status != v.last_status;
        if changed
            && let Some(v) = self.video_overlay.as_mut()
        {
            v.last_time = time;
            v.last_duration = duration;
            v.last_playing = playing;
            v.last_muted = muted;
            v.last_status = status;
        }
        (installed || changed, playing || seeking)
    }
}
