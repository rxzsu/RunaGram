use super::*;
use rune::open_path;

impl State {
    pub fn toggle_voice_note(&mut self, chat_id: i64, msg_id: i64) {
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
            return;
        }
        if let Some((_, _, old)) = self.media.active_voice.take() {
            old.pause();
        }
        if let Some(path) = path_opt
            && path.exists()
        {
            // Windows Media Foundation rejects `.oga` by extension; alias it to `.ogg` (hardlink or copy).
            let play_path = if path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("oga"))
            {
                let ogg = path.with_extension("ogg");
                if !ogg.exists() {
                    if std::fs::hard_link(&path, &ogg).is_err() {
                        let _ = std::fs::copy(&path, &ogg);
                    }
                }
                if ogg.exists() { ogg } else { path.clone() }
            } else {
                path.clone()
            };
            eprintln!("[voice] play msg={msg_id} path={}", play_path.display());
            let p = rune::Player::file(&play_path);
            let rate = self.media.voice_rates.get(&msg_id).copied().unwrap_or(1.0);
            p.set_rate(rate);
            p.set_muted(false);
            if let Some(w) = self.td_waker.clone() {
                p.set_waker(w);
            }
            p.play();
            self.media.active_voice = Some((chat_id, msg_id, p));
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
        let Some((_, _, p)) = &self.media.active_voice else {
            return (false, false);
        };
        let playing = p.is_playing();
        let dur = p.duration().unwrap_or(0.0);
        let cur = p.time();
        if !playing && dur > 0.1 && cur >= dur - 0.15 {
            self.media.active_voice = None;
            return (true, false);
        }
        (playing, playing)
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
    }

    pub fn ensure_inline_video(&mut self, msg_id: i64, path: &std::path::Path) {
        if self.media.inline_videos.contains_key(&msg_id) || !path.exists() {
            return;
        }
        const MAX_INLINE_VIDEOS: usize = 4;
        if self.media.inline_videos.len() >= MAX_INLINE_VIDEOS
            && let Some(&old_id) = self.media.inline_videos.keys().next()
            && let Some(old_p) = self.media.inline_videos.remove(&old_id)
        {
            old_p.pause();
        }
        let p = rune::Player::file(path);
        p.set_muted(true);
        p.set_looping(true);
        if let Some(w) = self.td_waker.clone() {
            p.set_waker(w);
        }
        p.play();
        self.media.inline_videos.insert(msg_id, p);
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
                td.download_file(fid, 24);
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
        let player = ready_path
            .as_ref()
            .map(|p| Self::make_video_player(p, self.td_waker.clone()));
        let waiting = player.is_none();
        self.video_overlay = Some(VideoOverlay {
            chat_id,
            message_id,
            file_id: fid,
            file_path: ready_path,
            player,
            waiting,
            scrub_target: None,
            scrub_origin: None,
            last_time: 0.0,
            last_duration: 0.0,
            last_playing: false,
            last_muted: false,
            last_status: String::new(),
            last_activity: std::time::Instant::now(),
        });
        if waiting
            && let Some(td) = &self.td
        {
            td.download_file(fid, 32);
        }
        tx.focus("video-overlay", false);
    }

    fn make_video_player(path: &std::path::Path, waker: Option<rune::Waker>) -> rune::Player {
        let p = rune::Player::file(path);
        p.set_muted(false);
        p.set_volume(1.0);
        p.seek(0.0);
        if let Some(w) = waker {
            p.set_waker(w);
        }
        p.play();
        p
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

    pub fn close_video(&mut self) {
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

    pub(super) fn video_file_arrived(&mut self, file_id: i32, path: &PathBuf) {
        for list in self.chat.messages.values_mut() {
            for m in list.iter_mut() {
                if m.video_file_id == Some(file_id) {
                    m.video_path = Some(path.clone());
                }
            }
        }
        let should_start = self
            .video_overlay
            .as_ref()
            .is_some_and(|v| v.file_id == file_id && v.player.is_none());
        if should_start {
            let player = Self::make_video_player(path, self.td_waker.clone());
            if let Some(v) = self.video_overlay.as_mut() {
                v.file_path = Some(path.clone());
                v.player = Some(player);
                v.waiting = false;
                v.last_playing = true;
            }
        }
    }

    pub fn poll_video(&mut self) -> (bool, bool) {
        let Some(v) = self.video_overlay.as_ref() else {
            return (false, false);
        };
        let Some(p) = &v.player else {
            return (false, false);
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
        (changed, playing || seeking)
    }
}
