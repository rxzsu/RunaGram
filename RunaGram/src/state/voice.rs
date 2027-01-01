use super::*;
use rune::Tx;

/// Friendly Russian text for a recorder error message from `rune::Recorder`.
fn voice_error_text(raw: &str) -> String {
    let lower = raw.to_lowercase();
    if lower.contains("permission") || lower.contains("denied") || lower.contains("restricted") {
        "Нет доступа к микрофону. Разрешите доступ в параметрах конфиденциальности Windows.".into()
    } else if lower.contains("no microphone")
        || lower.contains("device")
        || lower.contains("input device")
    {
        "Микрофон не найден. Подключите микрофон и попробуйте снова.".into()
    } else if lower.contains("unsupported") {
        "Запись звука не поддерживается на этом устройстве.".into()
    } else {
        format!("Не удалось записать голосовое: {raw}")
    }
}

/// Builds a 64-bar normalized waveform (`0..=31`, 5-bit) from decoded PCM samples.
fn waveform_bars(samples: &[f32], channels: usize) -> Vec<u8> {
    const BARS: usize = 64;
    let ch = channels.max(1);
    let frames = samples.len() / ch;
    if frames == 0 {
        return Vec::new();
    }
    let mut peaks = Vec::with_capacity(BARS);
    let mut max_amp = 0.0f32;
    for i in 0..BARS {
        let start = i * frames / BARS;
        let end = ((i + 1) * frames / BARS).max(start + 1).min(frames);
        let mut peak = 0.0f32;
        for f in start..end {
            for c in 0..ch {
                peak = peak.max(samples[f * ch + c].abs());
            }
        }
        max_amp = max_amp.max(peak);
        peaks.push(peak);
    }
    let norm = if max_amp > 0.0001 { max_amp } else { 1.0 };
    peaks
        .into_iter()
        .map(|p| ((p / norm).powf(0.6) * 31.0).round().clamp(0.0, 31.0) as u8)
        .collect()
}

fn base64_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

/// Packs 5-bit bars into TDLib's little-endian bit layout (`voiceNote.waveform:bytes`)
/// and base64-encodes the result for JSON.
fn encode_waveform_base64(bars: &[u8]) -> String {
    let mut raw = Vec::with_capacity((bars.len() * 5).div_ceil(8));
    let mut acc: u32 = 0;
    let mut bits: u32 = 0;
    for &b in bars {
        acc |= ((b & 0x1F) as u32) << bits;
        bits += 5;
        while bits >= 8 {
            raw.push((acc & 0xFF) as u8);
            acc >>= 8;
            bits -= 8;
        }
    }
    if bits > 0 {
        raw.push((acc & 0xFF) as u8);
    }
    base64_encode(&raw)
}

/// Decodes the recorded file into waveform bars + the base64 string TDLib expects.
fn build_voice_waveform(path: &std::path::Path) -> (Vec<u8>, String) {
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("[voice] read failed {}: {e}", path.display());
            return (Vec::new(), String::new());
        }
    };
    let hint = match path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("m4a") | Some("mp4") => Some("m4a"),
        Some("wav") => Some("wav"),
        _ => None,
    };
    let clip = match rune::AudioClip::decode_with_hint(bytes, hint, rune::AudioTrim::Auto) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("[voice] waveform decode failed: {e}");
            return (Vec::new(), String::new());
        }
    };
    let bars = waveform_bars(clip.samples(), clip.channels() as usize);
    let b64 = encode_waveform_base64(&bars);
    (bars, b64)
}

impl State {
    pub fn start_voice_recording(&mut self) {
        if self.chat.voice_rec.is_some() {
            return;
        }
        let Some(chat_id) = self.chat.selected_chat else {
            return;
        };
        self.chat.voice_error.clear();
        let millis = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let path = std::env::temp_dir().join(format!(
            "runagram_voice_{}_{}.m4a",
            std::process::id(),
            millis
        ));
        // M4A/AAC mono is accepted by TDLib for `inputMessageVoiceNote` and encodes via
        // Windows Media Foundation without external DLLs.
        let recorder = rune::Recorder::to_file(path.clone())
            .sample_rate(44_100)
            .channels(1);
        if let Some(waker) = &self.td_waker {
            recorder.set_waker(waker.clone());
        }
        recorder.start();
        if let rune::RecorderState::Failed(msg) = recorder.state() {
            self.chat.voice_error = voice_error_text(&msg);
            return;
        }
        if let Some(td) = &self.td {
            td.send_chat_action(chat_id, "chatActionRecordingVoiceNote");
        }
        let level = recorder.live_level();
        self.chat.voice_rec = Some(VoiceRecording {
            recorder,
            chat_id,
            path,
            level,
            last_secs: 0,
            last_action_at: std::time::Instant::now(),
        });
    }

    pub fn cancel_voice_recording(&mut self) {
        if let Some(rec) = self.chat.voice_rec.take() {
            rec.recorder.cancel();
            let _ = std::fs::remove_file(&rec.path);
        }
    }

    pub fn stop_voice_recording(&mut self) {
        let Some(rec) = self.chat.voice_rec.take() else {
            return;
        };
        let chat_id = rec.chat_id;
        match rec.recorder.stop() {
            Ok(recording) => {
                let path = if recording.path.as_os_str().is_empty() {
                    rec.path.clone()
                } else {
                    recording.path.clone()
                };
                let duration = recording.duration.max(0.0);
                if duration < 0.5 {
                    let _ = std::fs::remove_file(&path);
                    self.chat.voice_error = "Голосовое слишком короткое — удерживайте дольше.".into();
                    return;
                }
                let secs = duration.round().max(1.0) as i32;
                let reply_id = self.chat.reply_to.take().map(|(id, _)| id);
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);
                let temp_id = self.chat.next_temp_id;
                self.chat.next_temp_id -= 1;
                let topic_id = self.active_topic_for(chat_id);
                let file_size = std::fs::metadata(&path).ok().map(|m| m.len() as i64);
                // Decoding the recorded file for its waveform can take hundreds of ms on a long
                // note; do it on a worker thread and finish the send from `poll_voice_recording`.
                let (wave_tx, wave_rx) = std::sync::mpsc::channel();
                let waker = self.td_waker.clone();
                let wave_path = path.clone();
                std::thread::spawn(move || {
                    let res = build_voice_waveform(&wave_path);
                    let _ = wave_tx.send(res);
                    if let Some(w) = waker {
                        w();
                    }
                });
                self.chat.pending_voice_send = Some(super::PendingVoiceSend {
                    rx: wave_rx,
                    chat_id,
                    path,
                    secs,
                    reply_id,
                    topic_id,
                    temp_id,
                    now,
                    file_size,
                });
            }
            Err(err) => {
                let _ = std::fs::remove_file(&rec.path);
                self.chat.voice_error = voice_error_text(&err);
            }
        }
    }

    /// Completes a pending voice-note send once its waveform has been built off-thread.
    fn poll_pending_voice_send(&mut self, tx: &mut Tx) -> (bool, bool) {
        let Some(pending) = self.chat.pending_voice_send.as_ref() else {
            return (false, false);
        };
        let wave = match pending.rx.try_recv() {
            Ok(w) => w,
            Err(std::sync::mpsc::TryRecvError::Empty) => return (false, false),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.chat.pending_voice_send = None;
                return (true, false);
            }
        };
        let Some(PendingVoiceSend {
            chat_id,
            path,
            secs,
            reply_id,
            topic_id,
            temp_id,
            now,
            file_size,
            ..
        }) = self.chat.pending_voice_send.take()
        else {
            return (false, false);
        };
        let (bars, waveform_b64) = wave;
        self.chat.messages.entry(chat_id).or_default().push(ChatMessage {
            id: temp_id,
            topic_id: topic_id.unwrap_or(0),
            thread_id: 0,
            chat_id,
            sender_user_id: None,
            sender_chat_id: None,
            text: String::new(),
            date: now,
            edit_date: 0,
            is_outgoing: true,
            photo_file_id: None,
            photo_path: None,
            video_file_id: None,
            video_path: None,
            media_kind: Some("voice".into()),
            file_name: None,
            file_size,
            duration: Some(secs),
            reply_to_message_id: reply_id,
            reactions: Vec::new(),
            entities: Vec::new(),
            link_preview: None,
            voice_file_id: None,
            voice_path: Some(path.clone()),
            waveform: bars,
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
        if let Some(chat) = self.sidebar.chats.get_mut(&chat_id) {
            chat.last_message = "Голосовое сообщение".into();
            chat.last_message_id = temp_id;
            chat.last_message_date = now;
            chat.last_message_outgoing = true;
        }
        if let Some(td) = &self.td {
            td.send_voice_note(
                chat_id,
                &path.to_string_lossy(),
                secs,
                &waveform_b64,
                reply_id,
                self.chat.silent_send,
                topic_id,
            );
        }
        self.chat.voice_error.clear();
        tx.scroll_to_bottom("messages");
        tx.launch_rising("composer-input", format!("msg-{temp_id}"), 18.0);
        (true, false)
    }

    /// Updates elapsed timer and recorder health while recording; returns `(changed, wake)`.
    pub fn poll_voice_recording(&mut self, tx: &mut Tx) -> (bool, bool) {
        if self.chat.pending_voice_send.is_some() {
            let (sent, wake) = self.poll_pending_voice_send(tx);
            // While a new recording is already running, keep updating its timer instead of
            // returning early; the recording poll below reports `changed` on its own.
            if self.chat.voice_rec.is_none() {
                return (sent, wake);
            }
        }
        let state = match self.chat.voice_rec.as_ref() {
            Some(rec) => rec.recorder.state(),
            None => return (false, false),
        };
        match state {
            rune::RecorderState::Failed(msg) => {
                if let Some(rec) = self.chat.voice_rec.take() {
                    let _ = std::fs::remove_file(&rec.path);
                }
                self.chat.voice_error = voice_error_text(&msg);
                return (true, false);
            }
            rune::RecorderState::Interrupted(msg)
                if self.chat.voice_error.is_empty() => {
                    self.chat.voice_error = format!(
                        "Запись прервана: {msg}. Нажмите «Отправить», чтобы сохранить её."
                    );
                    return (true, true);
                }
            _ => {}
        }
        let Some(rec) = self.chat.voice_rec.as_mut() else {
            return (false, false);
        };
        let secs = rec.recorder.elapsed().floor().max(0.0) as u64;
        let mut changed = false;
        if secs != rec.last_secs {
            rec.last_secs = secs;
            changed = true;
        }
        let mut send_action = None;
        if rec.last_action_at.elapsed().as_secs_f32() >= 4.0 {
            rec.last_action_at = std::time::Instant::now();
            send_action = Some(rec.chat_id);
        }
        if let Some(cid) = send_action
            && let Some(td) = &self.td
        {
            td.send_chat_action(cid, "chatActionRecordingVoiceNote");
        }
        (changed, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode_waveform(b64: &str) -> Vec<u8> {
        let mut raw = Vec::new();
        let mut buf = 0u32;
        let mut bits = 0u32;
        for b in b64.bytes() {
            let val = match b {
                b'A'..=b'Z' => (b - b'A') as u32,
                b'a'..=b'z' => (b - b'a' + 26) as u32,
                b'0'..=b'9' => (b - b'0' + 52) as u32,
                b'+' => 62,
                b'/' => 63,
                b'=' => continue,
                _ => panic!("bad base64"),
            };
            buf = (buf << 6) | val;
            bits += 6;
            if bits >= 8 {
                bits -= 8;
                raw.push(((buf >> bits) & 0xFF) as u8);
            }
        }
        let count = raw.len() * 8 / 5;
        (0..count)
            .map(|i| {
                let bit_pos = i * 5;
                let byte_idx = bit_pos / 8;
                let bit_off = bit_pos % 8;
                let lo = raw[byte_idx] as u16;
                let hi = raw.get(byte_idx + 1).copied().unwrap_or(0) as u16;
                (((lo | (hi << 8)) >> bit_off) & 0x1F) as u8
            })
            .collect()
    }

    #[test]
    fn waveform_pack_roundtrip() {
        let bars: Vec<u8> = (0..64).map(|i| ((i * 7) % 32) as u8).collect();
        let b64 = encode_waveform_base64(&bars);
        assert_eq!(decode_waveform(&b64), bars);
        assert_eq!(base64_encode(b"Man"), "TWFu");
        assert_eq!(base64_encode(b"M"), "TQ==");
    }

    #[test]
    fn decodes_m4a_fixture_for_waveform() {
        let bytes = include_bytes!("../../vendor/rune/crates/rune/tests/fixtures/silence.m4a").to_vec();
        let clip = rune::AudioClip::decode_with_hint(bytes, Some("m4a"), rune::AudioTrim::Auto)
            .expect("m4a decode");
        let bars = waveform_bars(clip.samples(), clip.channels() as usize);
        assert_eq!(bars.len(), 64);
        assert!(!encode_waveform_base64(&bars).is_empty());
    }

    #[test]
    fn waveform_bars_normalize_peaks() {
        let samples: Vec<f32> = (0..4410)
            .map(|i| if i < 2205 { 0.0 } else { (i as f32 * 0.05).sin() * 0.8 })
            .collect();
        let bars = waveform_bars(&samples, 1);
        assert_eq!(bars.len(), 64);
        assert_eq!(*bars.iter().max().unwrap(), 31);
        assert!(bars[..8].iter().all(|&b| b == 0));
    }
}
