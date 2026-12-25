use super::types::*;
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;

pub(super) fn extract_message_preview(msg: &Value) -> String {
    let text = extract_message_text(msg);
    if !text.trim().is_empty() {
        return text;
    }
    match msg
        .get("content")
        .and_then(|c| c.get("@type"))
        .and_then(|v| v.as_str())
    {
        Some("messagePhoto") => "Фото".to_string(),
        Some("messageVideo") => "Видео".to_string(),
        Some("messageAnimation") => "GIF".to_string(),
        Some("messageDocument") => "Документ".to_string(),
        Some("messageVoiceNote") => "Голосовое сообщение".to_string(),
        Some("messageVideoNote") => "Видеосообщение".to_string(),
        Some("messageAudio") => "Аудио".to_string(),
        Some("messageSticker") => "Стикер".to_string(),
        _ => String::new(),
    }
}

pub(super) fn extract_message_text(msg: &Value) -> String {
    let content = match msg.get("content") {
        Some(c) => c,
        None => return String::new(),
    };
    match content.get("@type").and_then(|v| v.as_str()) {
        Some("messageText") => content
            .get("text")
            .and_then(|t| t.get("text"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        Some("messagePhoto") => {
            let cap = content
                .get("caption")
                .and_then(|t| t.get("text"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            cap.to_string()
        }
        Some("messageVideo") => content
            .get("caption")
            .and_then(|t| t.get("text"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        Some("messageVoiceNote") => "Голосовое сообщение".to_string(),
        Some("messageSticker") => {
            let emoji = content
                .get("sticker")
                .and_then(|s| s.get("emoji"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if emoji.is_empty() {
                "Стикер".to_string()
            } else {
                emoji.to_string()
            }
        }
        Some("messageDocument") => content
            .get("caption")
            .and_then(|t| t.get("text"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        Some("messageAnimation") => content
            .get("caption")
            .and_then(|t| t.get("text"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        Some(_) => "Сообщение".to_string(),
        None => String::new(),
    }
}

pub(super) fn format_user_status(status: &Value) -> String {
    match status.get("@type").and_then(|v| v.as_str()) {
        Some("userStatusOnline") => "онлайн".to_string(),
        Some("userStatusRecently") => "был(а) недавно".to_string(),
        Some("userStatusLastWeek") => "был(а) на этой неделе".to_string(),
        Some("userStatusLastMonth") => "был(а) в этом месяце".to_string(),
        Some("userStatusOffline") => {
            let was = status.get("was_online").and_then(|v| v.as_i64()).unwrap_or(0);
            if was <= 0 {
                "был(а) давно".to_string()
            } else {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);
                let diff = (now - was).max(0);
                if diff < 60 {
                    "только что".to_string()
                } else if diff < 3600 {
                    format!("был(а) {} мин назад", diff / 60)
                } else if diff < 86400 {
                    format!("был(а) {} ч назад", diff / 3600)
                } else {
                    "был(а) давно".to_string()
                }
            }
        }
        _ => "был(а) давно".to_string(),
    }
}

pub(super) fn extract_message_photo(msg: &Value) -> (Option<i32>, Option<PathBuf>) {
    let Some(content) = msg.get("content") else {
        return (None, None);
    };
    if content.get("@type").and_then(|v| v.as_str()) != Some("messagePhoto") {
        return (None, None);
    }
    let Some(sizes) = content
        .get("photo")
        .and_then(|p| p.get("sizes"))
        .and_then(|s| s.as_array())
    else {
        return (None, None);
    };
    // Prefer "m" (~320px) or "x" (~800px), fallback to largest available
    let chosen = sizes
        .iter()
        .find(|s| s.get("type").and_then(|t| t.as_str()) == Some("x"))
        .or_else(|| {
            sizes
                .iter()
                .find(|s| s.get("type").and_then(|t| t.as_str()) == Some("m"))
        })
        .or_else(|| sizes.last());

    let Some(photo_file) = chosen.and_then(|s| s.get("photo")) else {
        return (None, None);
    };
    let file_id = photo_file
        .get("id")
        .and_then(|v| v.as_i64())
        .map(|n| n as i32);
    let mut path = None;
    if let Some(local) = photo_file.get("local") {
        let done = local
            .get("is_downloading_completed")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if done
            && let Some(p) = local.get("path").and_then(|v| v.as_str())
                && !p.is_empty() {
                    path = Some(PathBuf::from(p));
                }
    }
    (file_id, path)
}

pub(super) fn extract_td_file(file: &Value) -> (Option<i32>, Option<PathBuf>, Option<i64>) {
    let file_id = file.get("id").and_then(|v| v.as_i64()).map(|n| n as i32);
    let size = file
        .get("size")
        .or_else(|| file.get("expected_size"))
        .and_then(|v| v.as_i64());
    let mut path = None;
    if let Some(local) = file.get("local")
        && local
            .get("is_downloading_completed")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        && let Some(p) = local.get("path").and_then(|v| v.as_str())
        && !p.is_empty()
    {
        path = Some(PathBuf::from(p));
    }
    (file_id, path, size)
}

pub(super) fn extract_message_media(
    msg: &Value,
) -> (
    Option<i32>,
    Option<PathBuf>,
    Option<String>,
    Option<String>,
    Option<i64>,
    Option<i32>,
) {
    let Some(content) = msg.get("content") else {
        return (None, None, None, None, None, None);
    };
    match content.get("@type").and_then(|v| v.as_str()) {
        Some("messagePhoto") => {
            let (fid, path) = extract_message_photo(msg);
            (fid, path, Some("photo".to_string()), None, None, None)
        }
        Some("messageSticker") => {
            let Some(sticker) = content.get("sticker") else {
                return (None, None, Some("sticker".to_string()), None, None, None);
            };
            let is_static_webp = sticker
                .get("format")
                .and_then(|f| f.get("@type"))
                .and_then(|t| t.as_str())
                == Some("stickerFormatWebp");
            let file = if is_static_webp {
                sticker.get("sticker")
            } else {
                sticker
                    .get("thumbnail")
                    .and_then(|t| t.get("file"))
                    .or_else(|| sticker.get("sticker"))
            };
            let (fid, path, size) = file.map(extract_td_file).unwrap_or((None, None, None));
            (fid, path, Some("sticker".to_string()), None, size, None)
        }
        Some("messageVideo") => {
            let Some(video) = content.get("video") else {
                return (None, None, Some("video".to_string()), None, None, None);
            };
            let file_name = video
                .get("file_name")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());
            let duration = video
                .get("duration")
                .and_then(|v| v.as_i64())
                .map(|d| d as i32);
            let thumb = video.get("thumbnail").and_then(|t| t.get("file"));
            let (fid, path, _) = thumb.map(extract_td_file).unwrap_or((None, None, None));
            let (_, _, vsize) = video
                .get("video")
                .map(extract_td_file)
                .unwrap_or((None, None, None));
            (
                fid,
                path,
                Some("video".to_string()),
                file_name,
                vsize,
                duration,
            )
        }
        Some("messageAnimation") => {
            let Some(anim) = content.get("animation") else {
                return (None, None, Some("gif".to_string()), None, None, None);
            };
            let file_name = anim
                .get("file_name")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());
            let duration = anim
                .get("duration")
                .and_then(|v| v.as_i64())
                .map(|d| d as i32);
            let thumb = anim.get("thumbnail").and_then(|t| t.get("file"));
            let (fid, path, size) = thumb
                .or_else(|| anim.get("animation"))
                .map(extract_td_file)
                .unwrap_or((None, None, None));
            (fid, path, Some("gif".to_string()), file_name, size, duration)
        }
        Some("messageDocument") => {
            let Some(doc) = content.get("document") else {
                return (None, None, Some("document".to_string()), None, None, None);
            };
            let file_name = doc
                .get("file_name")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());
            let (fid, path, size) = doc
                .get("document")
                .map(extract_td_file)
                .unwrap_or((None, None, None));
            (
                fid,
                path,
                Some("document".to_string()),
                file_name,
                size,
                None,
            )
        }
        Some("messageVoiceNote") => {
            let duration = content
                .get("voice_note")
                .and_then(|v| v.get("duration"))
                .and_then(|v| v.as_i64())
                .map(|d| d as i32);
            let (fid, path, size) = content
                .get("voice_note")
                .and_then(|v| v.get("voice"))
                .map(extract_td_file)
                .unwrap_or((None, None, None));
            (fid, path, Some("voice".to_string()), None, size, duration)
        }
        _ => (None, None, None, None, None, None),
    }
}

pub(super) fn extract_reactions(interaction_info: &Value) -> Vec<ReactionInfo> {
    let Some(arr) = interaction_info
        .get("reactions")
        .and_then(|r| r.get("reactions"))
        .and_then(|v| v.as_array())
    else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in arr {
        let emoji = item
            .get("type")
            .filter(|t| t.get("@type").and_then(|v| v.as_str()) == Some("reactionTypeEmoji"))
            .and_then(|t| t.get("emoji"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if emoji.is_empty() {
            continue;
        }
        let count = item
            .get("total_count")
            .and_then(|v| v.as_i64())
            .unwrap_or(0) as i32;
        if count <= 0 {
            continue;
        }
        let is_chosen = item
            .get("is_chosen")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        out.push(ReactionInfo {
            emoji: emoji.to_string(),
            count,
            is_chosen,
        });
    }
    out
}

pub(super) fn parse_message(msg: &Value) -> Option<ChatMessage> {
    let id = msg.get("id")?.as_i64()?;
    let chat_id = msg.get("chat_id")?.as_i64()?;
    let date = msg.get("date").and_then(|v| v.as_i64()).unwrap_or(0);
    let is_outgoing = msg
        .get("is_outgoing")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let text = extract_message_text(msg);
    let (photo_file_id, photo_path, media_kind, file_name, file_size, duration) =
        extract_message_media(msg);
    let (video_file_id, video_path, _) = if media_kind.as_deref() == Some("video") {
        msg.get("content")
            .and_then(|c| c.get("video"))
            .and_then(|v| v.get("video"))
            .map(extract_td_file)
            .unwrap_or((None, None, None))
    } else {
        (None, None, None)
    };
    let reply_to_message_id = msg
        .get("reply_to")
        .filter(|r| r.get("@type").and_then(|v| v.as_str()) == Some("messageReplyToMessage"))
        .and_then(|r| r.get("message_id"))
        .and_then(|v| v.as_i64())
        .filter(|&n| n != 0);
    let sender = msg.get("sender_id");
    let sender_user_id = sender
        .filter(|s| s.get("@type").and_then(|v| v.as_str()) == Some("messageSenderUser"))
        .and_then(|s| s.get("user_id"))
        .and_then(|v| v.as_i64());
    let sender_chat_id = sender
        .filter(|s| s.get("@type").and_then(|v| v.as_str()) == Some("messageSenderChat"))
        .and_then(|s| s.get("chat_id"))
        .and_then(|v| v.as_i64());
    let reactions = msg
        .get("interaction_info")
        .map(extract_reactions)
        .unwrap_or_default();
    Some(ChatMessage {
        video_file_id,
        video_path,
        id,
        chat_id,
        sender_user_id,
        sender_chat_id,
        text,
        date,
        is_outgoing,
        photo_file_id,
        photo_path,
        media_kind,
        file_name,
        file_size,
        duration,
        reply_to_message_id,
        reactions,
    })
}

pub(super) fn parse_me(user: &Value) -> Option<MeProfile> {
    let id = user.get("id")?.as_i64()?;
    let first_name = user
        .get("first_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let last_name = user
        .get("last_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let username = user
        .get("usernames")
        .and_then(|u| u.get("active_usernames"))
        .and_then(|a| a.as_array())
        .and_then(|arr| arr.first())
        .and_then(|v| v.as_str())
        .or_else(|| {
            user.get("usernames")
                .and_then(|u| u.get("editable_username"))
                .and_then(|v| v.as_str())
        })
        .unwrap_or("")
        .to_string();
    let phone = user
        .get("phone_number")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let (photo_file_id, photo_path) = user
        .get("profile_photo")
        .and_then(|p| p.get("small"))
        .map(extract_td_file)
        .map(|(fid, path, _)| (fid, path))
        .unwrap_or((None, None));
    Some(MeProfile {
        id,
        first_name,
        last_name,
        username,
        phone,
        photo_file_id,
        photo_path,
    })
}

mod updates;
pub(crate) use updates::parse_update;
