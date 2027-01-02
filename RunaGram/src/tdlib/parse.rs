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
        Some("messageGift") | Some("messageUpgradedGift") => "Подарок".to_string(),
        Some("messageGiftedStars") => {
            let stars = msg
                .get("content")
                .and_then(|c| c.get("star_count"))
                .and_then(|v| v.as_i64())
                .unwrap_or(0);
            if stars > 0 {
                format!("Подарок · ★ {stars}")
            } else {
                "Подарок".to_string()
            }
        }
        Some("messageTonWalletTransfer") => {
            let amount = msg
                .get("content")
                .and_then(|c| c.get("amount"))
                .and_then(|v| {
                    v.as_i64()
                        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                })
                .unwrap_or(0);
            let gram = (amount as f64) / 1_000_000_000.0;
            format!("◆ {:.2} GRAM", gram).replace('.', ",")
        }
        Some("messageChecklist") => msg
            .get("content")
            .and_then(|c| c.get("list"))
            .and_then(|l| l.get("title"))
            .and_then(|t| t.get("text"))
            .and_then(|v| v.as_str())
            .map(|s| format!("Чек-лист: {s}"))
            .unwrap_or_else(|| "Чек-лист".to_string()),
        Some("messagePoll") => {
            let q = msg
                .get("content")
                .and_then(|c| c.get("poll"))
                .and_then(|p| p.get("question"))
                .and_then(|x| x.get("text"))
                .and_then(|v| v.as_str())
                .unwrap_or("Опрос");
            format!("Опрос: {q}")
        }
        Some("messageDice") => {
            let emoji = msg
                .get("content")
                .and_then(|c| c.get("emoji"))
                .and_then(|v| v.as_str())
                .unwrap_or("🎲");
            let val = msg
                .get("content")
                .and_then(|c| c.get("value"))
                .and_then(|v| v.as_i64())
                .unwrap_or(0);
            if val > 0 {
                format!("{emoji} {val}")
            } else {
                emoji.to_string()
            }
        }
        Some("messageLocation") => "Геолокация".to_string(),
        Some("messageContact") => "Контакт".to_string(),
        Some("messageAnimatedEmoji") => msg
            .get("content")
            .and_then(|c| c.get("emoji"))
            .and_then(|v| v.as_str())
            .unwrap_or("Эмодзи")
            .to_string(),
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
        Some("messageVoiceNote") => content
            .get("caption")
            .and_then(|t| t.get("text"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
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
        Some("messageAnimatedEmoji") => content
            .get("emoji")
            .and_then(|v| v.as_str())
            .unwrap_or("🙂")
            .to_string(),
        Some("messageGiftedStars") => {
            let stars = content
                .get("star_count")
                .and_then(|v| v.as_i64())
                .unwrap_or(0);
            if stars > 0 {
                format!("Подарок · {stars} звёзд")
            } else {
                "Подарок".to_string()
            }
        }
        Some("messageGift") | Some("messageUpgradedGift") => content
            .get("text")
            .and_then(|t| t.get("text"))
            .and_then(|v| v.as_str())
            .unwrap_or("Подарок")
            .to_string(),
        Some("messageDocument") => content
            .get("caption")
            .and_then(|t| t.get("text"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        Some("messageAnimation") | Some("messagePaidMedia") => content
            .get("caption")
            .and_then(|t| t.get("text"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        Some("messageRichMessage") => extract_rich_message_text(content),
        Some("messageAudio") => content
            .get("caption")
            .and_then(|t| t.get("text"))
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(String::from)
            .or_else(|| {
                content
                    .get("audio")
                    .and_then(|a| a.get("title"))
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                    .map(String::from)
            })
            .unwrap_or_else(|| "Аудио".into()),
        Some("messageVideoNote") => String::new(),
        Some("messageTonWalletTransfer") => String::new(),
        Some("messageChatSetMessageAutoDeleteTime") => {
            let secs = content
                .get("message_auto_delete_time")
                .and_then(|v| v.as_i64())
                .unwrap_or(0);
            if secs <= 0 {
                "Автоудаление сообщений отключено".to_string()
            } else {
                let period = match secs {
                    86_400 => "1 дн.".to_string(),
                    604_800 => "1 нед.".to_string(),
                    2_678_400 | 2_592_000 => "1 мес.".to_string(),
                    d if d >= 86_400 => format!("{} дн.", d / 86_400),
                    h if h >= 3_600 => format!("{} ч.", h / 3_600),
                    m if m >= 60 => format!("{} мин.", m / 60),
                    s => format!("{s} сек."),
                };
                format!("Включено автоудаление сообщений: через {period}")
            }
        }
        Some("messagePinMessage") => "Закрепил(а) сообщение".to_string(),
        Some("messageSupergroupChatCreate") | Some("messageBasicGroupChatCreate") => {
            "Группа создана".to_string()
        }
        Some("messageChatJoinByLink") => "Присоединился(лась) по ссылке".to_string(),
        Some("messageChatJoinByRequest") => "Вступил(а) по заявке".to_string(),
        Some("messagePoll") => content
            .get("poll")
            .and_then(|p| p.get("question"))
            .and_then(|q| q.get("text"))
            .and_then(|v| v.as_str())
            .unwrap_or("Опрос")
            .to_string(),
        Some("messageChatAddMembers") => "Добавлен(ы) участник(и)".to_string(),
        Some("messageChatChangePhoto") => "Фото чата обновлено".to_string(),
        Some("messageDice") => {
            let emoji = content
                .get("emoji")
                .and_then(|v| v.as_str())
                .unwrap_or("🎲");
            let val = content.get("value").and_then(|v| v.as_i64()).unwrap_or(0);
            if val > 0 {
                format!("{emoji} {val}")
            } else {
                emoji.to_string()
            }
        }
        Some("messageGiveawayCreated") => "Розыгрыш создан".to_string(),
        Some("messageGiveaway") => "Розыгрыш".to_string(),
        Some("messageGiveawayCompleted") => "Розыгрыш завершён".to_string(),
        Some("messageGiveawayWinners") => "Итоги розыгрыша".to_string(),
        Some("messageGiveawayPrizeStars") => "Розыгрыш звёзд".to_string(),
        Some("messagePaidMessagesRefunded") => "Возврат за платные сообщения".to_string(),
        Some("messagePaidMessagePriceChanged") => "Изменена цена платного сообщения".to_string(),
        Some("messageSuggestedPostPaid") => "Оплата поста".to_string(),
        Some(other) => {
            crate::log::td(format!("unhandled message content @type: {other}"));
            "Сообщение".to_string()
        }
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

#[allow(clippy::type_complexity)]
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
        Some("messageAnimatedEmoji") => {
            let sticker = content.get("animated_emoji").and_then(|ae| ae.get("sticker"));
            let file = sticker
                .and_then(|s| s.get("thumbnail"))
                .and_then(|t| t.get("file"))
                .or_else(|| sticker.and_then(|s| s.get("sticker")));
            let (fid, path, size) = file.map(extract_td_file).unwrap_or((None, None, None));
            (fid, path, Some("sticker".to_string()), None, size, None)
        }
        Some("messageGiftedStars") => {
            let sticker = content.get("sticker");
            let file = sticker
                .and_then(|s| s.get("thumbnail"))
                .and_then(|t| t.get("file"))
                .or_else(|| sticker.and_then(|s| s.get("sticker")));
            let (fid, path, size) = file.map(extract_td_file).unwrap_or((None, None, None));
            (fid, path, Some("gift".to_string()), None, size, None)
        }
        Some("messageGift") => {
            let sticker = content.get("gift").and_then(|g| g.get("sticker"));
            let file = sticker
                .and_then(|s| s.get("thumbnail"))
                .and_then(|t| t.get("file"))
                .or_else(|| sticker.and_then(|s| s.get("sticker")));
            let (fid, path, size) = file.map(extract_td_file).unwrap_or((None, None, None));
            (fid, path, Some("gift".to_string()), None, size, None)
        }
        Some("messageUpgradedGift") => {
            let sticker = content
                .get("gift")
                .and_then(|g| g.get("model"))
                .and_then(|m| m.get("sticker"));
            let file = sticker
                .and_then(|s| s.get("thumbnail"))
                .and_then(|t| t.get("file"))
                .or_else(|| sticker.and_then(|s| s.get("sticker")));
            let (fid, path, size) = file.map(extract_td_file).unwrap_or((None, None, None));
            (fid, path, Some("gift".to_string()), None, size, None)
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
        Some("messageLocation") | Some("messageVenue") => {
            (None, None, Some("location".to_string()), None, None, None)
        }
        Some("messageContact") => (None, None, Some("contact".to_string()), None, None, None),
        Some("messageDice") => (None, None, Some("dice".to_string()), None, None, None),
        Some("messageChecklist") => {
            (None, None, Some("checklist".to_string()), None, None, None)
        }
        Some(
            "messageChatSetMessageAutoDeleteTime"
            | "messagePinMessage"
            | "messageSupergroupChatCreate"
            | "messageBasicGroupChatCreate"
            | "messageChatJoinByLink"
            | "messageChatAddMembers"
            | "messageChatChangePhoto",
        ) => (None, None, Some("service".to_string()), None, None, None),
        Some("messageRichMessage") => {
            if let Some(blocks) = content
                .get("message")
                .and_then(|m| m.get("blocks"))
                .and_then(|b| b.as_array())
            {
                for blk in blocks {
                    match blk.get("@type").and_then(|v| v.as_str()) {
                        Some("pageBlockAnimation") => {
                            if let Some(anim) = blk.get("animation") {
                                let fname = anim
                                    .get("file_name")
                                    .and_then(|v| v.as_str())
                                    .filter(|s| !s.is_empty())
                                    .map(String::from);
                                let dur = anim
                                    .get("duration")
                                    .and_then(|v| v.as_i64())
                                    .map(|d| d as i32);
                                let thumb = anim.get("thumbnail").and_then(|t| t.get("file"));
                                let (fid, path, size) = thumb
                                    .or_else(|| anim.get("animation"))
                                    .map(extract_td_file)
                                    .unwrap_or((None, None, None));
                                return (fid, path, Some("gif".to_string()), fname, size, dur);
                            }
                        }
                        Some("pageBlockPhoto") => {
                            if let Some(photo) = blk.get("photo") {
                                let (fid, path, size) = photo
                                    .get("sizes")
                                    .and_then(|v| v.as_array())
                                    .and_then(|arr| arr.last())
                                    .and_then(|sz| sz.get("photo"))
                                    .map(extract_td_file)
                                    .unwrap_or((None, None, None));
                                return (fid, path, Some("photo".to_string()), None, size, None);
                            }
                        }
                        Some("pageBlockVideo") => {
                            if let Some(vid) = blk.get("video") {
                                let fname = vid
                                    .get("file_name")
                                    .and_then(|v| v.as_str())
                                    .filter(|s| !s.is_empty())
                                    .map(String::from);
                                let dur = vid
                                    .get("duration")
                                    .and_then(|v| v.as_i64())
                                    .map(|d| d as i32);
                                let thumb = vid.get("thumbnail").and_then(|t| t.get("file"));
                                let (fid, path, size) = thumb
                                    .or_else(|| vid.get("video"))
                                    .map(extract_td_file)
                                    .unwrap_or((None, None, None));
                                return (fid, path, Some("video".to_string()), fname, size, dur);
                            }
                        }
                        _ => {}
                    }
                }
            }
            (None, None, None, None, None, None)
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
        Some("messageVideoNote") => {
            let vn = content.get("video_note");
            let duration = vn
                .and_then(|v| v.get("duration"))
                .and_then(|v| v.as_i64())
                .map(|d| d as i32);
            let (fid, path, size) = vn
                .and_then(|v| v.get("thumbnail"))
                .and_then(|t| t.get("file"))
                .map(extract_td_file)
                .unwrap_or((None, None, None));
            (
                fid,
                path,
                Some("video_note".to_string()),
                None,
                size,
                duration,
            )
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
        let Some(rtype) = item.get("type") else {
            continue;
        };
        let rtype_name = rtype.get("@type").and_then(|v| v.as_str()).unwrap_or("");
        let (emoji, is_paid, custom_emoji_id) = match rtype_name {
            "reactionTypeEmoji" => {
                let e = rtype.get("emoji").and_then(|v| v.as_str()).unwrap_or("");
                if e.is_empty() {
                    continue;
                }
                (e.to_string(), false, None)
            }
            "reactionTypePaid" => ("★".to_string(), true, None),
            "reactionTypeCustomEmoji" => {
                let cid = rtype
                    .get("custom_emoji_id")
                    .and_then(|v| {
                        v.as_i64()
                            .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                    })
                    .unwrap_or(0);
                if cid == 0 {
                    continue;
                }
                (format!("ce:{cid}"), false, Some(cid))
            }
            _ => continue,
        };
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
            emoji,
            count,
            is_chosen,
            is_paid,
            custom_emoji_id,
        });
    }
    out
}

/// Extracts structured payload (location / contact / dice / checklist) from message content.
/// True if the content is a rich message that only carries a partial `richMessage`
/// (`is_full == false`) and needs `getFullRichMessage`.
fn is_partial_rich_content(content: &Value) -> bool {
    content.get("@type").and_then(|v| v.as_str()) == Some("messageRichMessage")
        && content
            .get("message")
            .and_then(|m| m.get("is_full"))
            .and_then(|v| v.as_bool())
            == Some(false)
}

/// Parses the fields of a message that can change via `updateMessageContent` (or that come
/// with the full version of a rich message).
pub(super) fn parse_content_patch(content: &Value) -> ContentPatch {
    let fake = serde_json::json!({ "content": content });
    let (photo_file_id, photo_path, media_kind, file_name, file_size, duration) =
        extract_message_media(&fake);
    ContentPatch {
        text: extract_message_text(&fake),
        entities: extract_message_entities(&fake),
        link_preview: extract_link_preview(&fake),
        media_kind,
        file_name,
        file_size,
        duration,
        photo_file_id,
        photo_path,
        extra: parse_message_extra(&fake),
        rich_tables: extract_rich_tables(&fake),
        rich_partial: is_partial_rich_content(content),
    }
}

pub(super) fn parse_message_extra(msg: &Value) -> Option<MessageExtra> {
    let content = msg.get("content")?;
    match content.get("@type").and_then(|v| v.as_str())? {
        "messageLocation" => {
            let loc = content.get("location")?;
            Some(MessageExtra::Location {
                latitude: loc.get("latitude").and_then(|v| v.as_f64()).unwrap_or(0.0),
                longitude: loc.get("longitude").and_then(|v| v.as_f64()).unwrap_or(0.0),
                title: String::new(),
                address: String::new(),
            })
        }
        "messageVenue" => {
            let venue = content.get("venue")?;
            let loc = venue.get("location")?;
            Some(MessageExtra::Location {
                latitude: loc.get("latitude").and_then(|v| v.as_f64()).unwrap_or(0.0),
                longitude: loc.get("longitude").and_then(|v| v.as_f64()).unwrap_or(0.0),
                title: venue
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                address: venue
                    .get("address")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
            })
        }
        "messageContact" => {
            let c = content.get("contact")?;
            Some(MessageExtra::Contact {
                phone_number: c
                    .get("phone_number")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                first_name: c
                    .get("first_name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                last_name: c
                    .get("last_name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                user_id: c.get("user_id").and_then(|v| v.as_i64()).unwrap_or(0),
            })
        }
        "messageDice" => Some(MessageExtra::Dice {
            emoji: content
                .get("emoji")
                .and_then(|v| v.as_str())
                .unwrap_or("🎲")
                .to_string(),
            value: content.get("value").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        }),
        "messageChecklist" => {
            let list = content.get("list")?;
            let title = list
                .get("title")
                .and_then(|t| t.get("text"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let tasks = list
                .get("tasks")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .map(|task| ChecklistTaskItem {
                            text: task
                                .get("text")
                                .and_then(|t| t.get("text"))
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            done: task
                                .get("completion_date")
                                .and_then(|v| v.as_i64())
                                .unwrap_or(0)
                                > 0,
                        })
                        .collect()
                })
                .unwrap_or_default();
            Some(MessageExtra::Checklist { title, tasks })
        }
        _ => None,
    }
}

pub(super) fn parse_message(msg: &Value) -> Option<ChatMessage> {
    let id = msg.get("id")?.as_i64()?;
    let chat_id = msg.get("chat_id")?.as_i64()?;
    let date = msg.get("date").and_then(|v| v.as_i64()).unwrap_or(0);
    let is_outgoing = msg
        .get("is_outgoing")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let topic_id = msg
        .get("topic_id")
        .and_then(|t| {
            (t.get("@type").and_then(|v| v.as_str()) == Some("messageTopicForum"))
                .then(|| t.get("forum_topic_id").and_then(|v| v.as_i64()))
                .flatten()
        })
        .map(|v| v as i32)
        .unwrap_or(0);
    let thread_id = msg
        .get("topic_id")
        .and_then(|t| {
            (t.get("@type").and_then(|v| v.as_str()) == Some("messageTopicThread"))
                .then(|| t.get("message_thread_id").and_then(|v| v.as_i64()))
                .flatten()
        })
        .or_else(|| msg.get("message_thread_id").and_then(|v| v.as_i64()))
        .unwrap_or(0);
    let text = extract_message_text(msg);
    let (photo_file_id, photo_path, media_kind, file_name, file_size, duration) =
        extract_message_media(msg);
    let (video_file_id, video_path, _) = match media_kind.as_deref() {
        Some("video") => msg
            .get("content")
            .and_then(|c| c.get("video"))
            .and_then(|v| v.get("video"))
            .map(extract_td_file)
            .unwrap_or((None, None, None)),
        Some("video_note") => msg
            .get("content")
            .and_then(|c| c.get("video_note"))
            .and_then(|v| v.get("video"))
            .map(extract_td_file)
            .unwrap_or((None, None, None)),
        Some("gif") => msg
            .get("content")
            .and_then(|c| {
                c.get("animation").or_else(|| {
                    c.get("message")
                        .and_then(|m| m.get("blocks"))
                        .and_then(|b| b.as_array())
                        .and_then(|arr| {
                            arr.iter().find(|blk| {
                                blk.get("@type").and_then(|v| v.as_str())
                                    == Some("pageBlockAnimation")
                            })
                        })
                        .and_then(|blk| blk.get("animation"))
                })
            })
            .and_then(|a| a.get("animation"))
            .map(extract_td_file)
            .unwrap_or((None, None, None)),
        _ => (None, None, None),
    };
    let (voice_file_id, voice_path, waveform) = if media_kind.as_deref() == Some("voice") {
        let vn = msg.get("content").and_then(|c| c.get("voice_note"));
        let (fid, path, _) = vn
            .and_then(|v| v.get("voice"))
            .map(extract_td_file)
            .unwrap_or((None, None, None));
        let wf = vn
            .and_then(|v| v.get("waveform"))
            .and_then(|v| v.as_str())
            .map(decode_td_waveform)
            .unwrap_or_default();
        (fid, path, wf)
    } else {
        (None, None, Vec::new())
    };
    let (sticker_file_id, sticker_path, sticker_is_tgs, sticker_set_id) =
        if matches!(media_kind.as_deref(), Some("sticker") | Some("gift")) {
            let content = msg.get("content");
            let st = content
                .and_then(|c| c.get("sticker"))
                .or_else(|| {
                    content
                        .and_then(|c| c.get("animated_emoji"))
                        .and_then(|ae| ae.get("sticker"))
                })
                .or_else(|| {
                    content
                        .and_then(|c| c.get("gift"))
                        .and_then(|g| g.get("sticker"))
                })
                .or_else(|| {
                    content
                        .and_then(|c| c.get("gift"))
                        .and_then(|g| g.get("model"))
                        .and_then(|m| m.get("sticker"))
                });
            let is_tgs = st
                .and_then(|s| s.get("format"))
                .and_then(|f| f.get("@type"))
                .and_then(|v| v.as_str())
                == Some("stickerFormatTgs");
            let set_id = st
                .and_then(|s| s.get("set_id"))
                .and_then(|v| {
                    v.as_i64()
                        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                })
                .filter(|&id| id != 0);
            let (fid, path, _) = st
                .and_then(|s| s.get("sticker"))
                .map(extract_td_file)
                .unwrap_or((None, None, None));
            (fid, path, is_tgs, set_id)
        } else {
            (None, None, false, None)
        };
    let gift_info = match msg.get("content").and_then(|c| c.get("@type")).and_then(|t| t.as_str()) {
        Some("messageGiftedStars") => {
            let c = msg.get("content")?;
            let star_count = c.get("star_count").and_then(|v| v.as_i64()).unwrap_or(0);
            let title = if star_count > 0 {
                format!("{star_count} звёзд")
            } else {
                "Подарок".to_string()
            };
            Some(GiftMessageInfo {
                title,
                star_count,
                sell_star_count: 0,
                number: 0,
                is_upgraded: false,
                note: "Используйте звёзды, чтобы открывать контент и получать услуги в Telegram."
                    .to_string(),
            })
        }
        Some("messageGift") => {
            let c = msg.get("content")?;
            let g = c.get("gift");
            let star_count = g
                .and_then(|x| x.get("star_count"))
                .and_then(|v| v.as_i64())
                .unwrap_or(0);
            let sell_star_count = c
                .get("sell_star_count")
                .and_then(|v| v.as_i64())
                .unwrap_or(0);
            let note = c
                .get("text")
                .and_then(|t| t.get("text"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let number = c
                .get("unique_gift_number")
                .and_then(|v| v.as_i64())
                .unwrap_or(0) as i32;
            Some(GiftMessageInfo {
                title: String::new(),
                star_count,
                sell_star_count,
                note,
                is_upgraded: false,
                number,
            })
        }
        Some("messageUpgradedGift") => {
            let c = msg.get("content")?;
            let g = c.get("gift");
            let title = g
                .and_then(|x| x.get("title"))
                .and_then(|v| v.as_str())
                .unwrap_or("Подарок")
                .to_string();
            let number = g
                .and_then(|x| x.get("number"))
                .and_then(|v| v.as_i64())
                .unwrap_or(0) as i32;
            let note = c
                .get("text")
                .and_then(|t| t.get("text"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            Some(GiftMessageInfo {
                title,
                star_count: 0,
                sell_star_count: 0,
                note,
                is_upgraded: true,
                number,
            })
        }
        _ => None,
    };
    let ton_transfer = msg
        .get("content")
        .filter(|c| c.get("@type").and_then(|t| t.as_str()) == Some("messageTonWalletTransfer"))
        .map(|c| {
            let sender_user_id = c
                .get("sender_user_id")
                .and_then(|v| v.as_i64())
                .unwrap_or(0);
            let transaction_id = c
                .get("transaction_id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let peer_address = c
                .get("peer_address")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let amount = c
                .get("amount")
                .and_then(|v| {
                    v.as_i64()
                        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                })
                .unwrap_or(0);
            let comment = c
                .get("comment")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            TonTransferInfo {
                sender_user_id,
                transaction_id,
                peer_address,
                amount,
                comment,
            }
        });
    let poll = msg
        .get("content")
        .filter(|c| c.get("@type").and_then(|t| t.as_str()) == Some("messagePoll"))
        .and_then(|c| c.get("poll"))
        .map(|p| {
            let question = p
                .get("question")
                .and_then(|x| x.get("text"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let total_voter_count = p
                .get("total_voter_count")
                .and_then(|v| v.as_i64())
                .unwrap_or(0) as i32;
            let is_closed = p.get("is_closed").and_then(|v| v.as_bool()).unwrap_or(false);
            let is_anonymous = p.get("is_anonymous").and_then(|v| v.as_bool()).unwrap_or(true);
            let allows_multiple_answers = p
                .get("allows_multiple_answers")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let options = p
                .get("options")
                .and_then(|a| a.as_array())
                .map(|arr| {
                    arr.iter()
                        .map(|o| PollOptionInfo {
                            text: o
                                .get("text")
                                .and_then(|x| x.get("text"))
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            voter_count: o
                                .get("voter_count")
                                .and_then(|v| v.as_i64())
                                .unwrap_or(0) as i32,
                            vote_percentage: o
                                .get("vote_percentage")
                                .and_then(|v| v.as_i64())
                                .unwrap_or(0) as i32,
                            is_chosen: o
                                .get("is_chosen")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false),
                        })
                        .collect()
                })
                .unwrap_or_default();
            let is_quiz = p
                .get("type")
                .and_then(|ty| ty.get("@type"))
                .and_then(|v| v.as_str())
                == Some("pollTypeQuiz");
            PollInfo {
                question,
                options,
                total_voter_count,
                is_closed,
                is_anonymous,
                allows_multiple_answers,
                is_quiz,
            }
        });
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
    let interaction = msg.get("interaction_info");
    let reactions = interaction
        .map(extract_reactions)
        .unwrap_or_default();
    let view_count = interaction
        .and_then(|i| i.get("view_count"))
        .and_then(|v| v.as_i64())
        .unwrap_or(0) as i32;
    let forward_count = interaction
        .and_then(|i| i.get("forward_count"))
        .and_then(|v| v.as_i64())
        .unwrap_or(0) as i32;
    let reply_count = interaction
        .and_then(|i| i.get("reply_info"))
        .and_then(|r| r.get("reply_count"))
        .and_then(|v| v.as_i64())
        .unwrap_or(0) as i32;
    let recent_replier_ids: Vec<i64> = interaction
        .and_then(|i| i.get("reply_info"))
        .and_then(|r| r.get("recent_replier_ids"))
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|s| match s.get("@type").and_then(|v| v.as_str()) {
                    Some("messageSenderUser") => s.get("user_id").and_then(|v| v.as_i64()),
                    Some("messageSenderChat") => s.get("chat_id").and_then(|v| v.as_i64()),
                    _ => None,
                })
                .take(3)
                .collect()
        })
        .unwrap_or_default();
    let author_signature = msg
        .get("author_signature")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let media_album_id = msg
        .get("media_album_id")
        .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
        .unwrap_or(0);
    let entities = extract_message_entities(msg);
    let link_preview = extract_link_preview(msg);
    let forward_origin = msg
        .get("forward_info")
        .and_then(|f| f.get("origin"))
        .and_then(|o| match o.get("@type").and_then(|v| v.as_str()) {
            Some("messageOriginUser") => o
                .get("sender_user_id")
                .and_then(|v| v.as_i64())
                .filter(|&id| id != 0)
                .map(ForwardOrigin::User),
            Some("messageOriginChat") => o
                .get("sender_chat_id")
                .and_then(|v| v.as_i64())
                .filter(|&id| id != 0)
                .map(ForwardOrigin::Chat),
            Some("messageOriginChannel") => o
                .get("chat_id")
                .and_then(|v| v.as_i64())
                .filter(|&id| id != 0)
                .map(ForwardOrigin::Channel),
            Some("messageOriginHiddenUser") => o
                .get("sender_name")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(|s| ForwardOrigin::Hidden(s.to_string())),
            _ => None,
        });
    let edit_date = msg.get("edit_date").and_then(|v| v.as_i64()).unwrap_or(0);
    let reply_markup = extract_reply_markup(msg);
    let reply_keyboard = extract_reply_keyboard(msg);
    let rich_tables = extract_rich_tables(msg);
    let rich_partial = msg.get("content").is_some_and(is_partial_rich_content);
    let has_spoiler = msg
        .get("content")
        .and_then(|c| c.get("has_spoiler"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let self_destruct_seconds = msg
        .get("self_destruct_type")
        .and_then(|sd| match sd.get("@type").and_then(|v| v.as_str()) {
            Some("messageSelfDestructTypeTimer") => sd
                .get("self_destruct_time")
                .and_then(|v| v.as_i64())
                .map(|n| n as i32),
            Some("messageSelfDestructTypeImmediately") => Some(-1),
            _ => None,
        })
        .unwrap_or(0);
    let via_bot_user_id = msg
        .get("via_bot_user_id")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    let is_content_opened = if is_outgoing {
        true
    } else {
        match media_kind.as_deref() {
            Some("voice") => msg
                .get("content")
                .and_then(|c| c.get("is_listened"))
                .and_then(|v| v.as_bool())
                .unwrap_or(true),
            Some("video_note") => msg
                .get("content")
                .and_then(|c| c.get("is_viewed"))
                .and_then(|v| v.as_bool())
                .unwrap_or(true),
            _ => true,
        }
    };
    let extra = parse_message_extra(msg);
    Some(ChatMessage {
        extra,
        video_file_id,
        video_path,
        id,
        chat_id,
        topic_id,
        thread_id,
        sender_user_id,
        sender_chat_id,
        text,
        date,
        edit_date,
        is_outgoing,
        photo_file_id,
        photo_path,
        media_kind,
        file_name,
        file_size,
        duration,
        reply_to_message_id,
        reactions,
        entities,
        link_preview,
        voice_file_id,
        voice_path,
        waveform,
        sticker_file_id,
        sticker_path,
        sticker_is_tgs,
        sticker_set_id,
        view_count,
        forward_count,
        reply_count,
        recent_replier_ids,
        author_signature,
        media_album_id,
        gift_info,
        ton_transfer,
        poll,
        forward_origin,
        reply_markup,
        reply_keyboard,
        rich_tables,
        rich_partial,
        has_spoiler,
        self_destruct_seconds,
        via_bot_user_id,
        is_content_opened,
    })
}

fn extract_reply_keyboard(msg: &Value) -> Vec<Vec<String>> {
    let Some(rm) = msg.get("reply_markup") else {
        return Vec::new();
    };
    if rm.get("@type").and_then(|v| v.as_str()) != Some("replyMarkupShowKeyboard") {
        return Vec::new();
    }
    let Some(rows) = rm.get("rows").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    rows.iter()
        .filter_map(|row_val| {
            let btns = row_val.as_array()?;
            let labels: Vec<String> = btns
                .iter()
                .filter_map(|b| b.get("text").and_then(|v| v.as_str()).map(String::from))
                .filter(|s| !s.is_empty())
                .collect();
            if labels.is_empty() {
                None
            } else {
                Some(labels)
            }
        })
        .collect()
}

fn extract_reply_markup(msg: &Value) -> Vec<Vec<InlineKeyboardButtonData>> {
    let Some(rm) = msg.get("reply_markup") else {
        return Vec::new();
    };
    if rm.get("@type").and_then(|v| v.as_str()) != Some("replyMarkupInlineKeyboard") {
        return Vec::new();
    }
    let Some(rows) = rm.get("rows").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(rows.len());
    for row_val in rows {
        let Some(btns) = row_val.as_array() else {
            continue;
        };
        let mut row_out = Vec::with_capacity(btns.len());
        for btn in btns {
            let text = btn
                .get("text")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let icon_custom_emoji_id = btn
                .get("icon_custom_emoji_id")
                .and_then(|v| {
                    v.as_i64()
                        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                })
                .unwrap_or(0);
            let style = match btn
                .get("style")
                .and_then(|s| s.get("@type"))
                .and_then(|v| v.as_str())
            {
                Some("buttonStylePrimary") => InlineButtonStyle::Primary,
                Some("buttonStyleSuccess") => InlineButtonStyle::Success,
                Some("buttonStyleDanger") => InlineButtonStyle::Danger,
                Some("buttonStyleLink") => InlineButtonStyle::Link,
                _ => InlineButtonStyle::Default,
            };
            let btype = btn.get("type");
            let action = match btype.and_then(|t| t.get("@type")).and_then(|v| v.as_str()) {
                Some("inlineKeyboardButtonTypeUrl") => btype
                    .and_then(|t| t.get("url"))
                    .and_then(|v| v.as_str())
                    .map(|u| InlineButtonAction::Url(u.to_string()))
                    .unwrap_or(InlineButtonAction::None),
                Some("inlineKeyboardButtonTypeWebApp") => btype
                    .and_then(|t| t.get("url"))
                    .and_then(|v| v.as_str())
                    .map(|u| InlineButtonAction::WebApp(u.to_string()))
                    .unwrap_or(InlineButtonAction::None),
                Some("inlineKeyboardButtonTypeCallback") => btype
                    .and_then(|t| t.get("data"))
                    .and_then(|v| v.as_str())
                    .map(|d| InlineButtonAction::Callback(d.to_string()))
                    .unwrap_or(InlineButtonAction::None),
                Some("inlineKeyboardButtonTypeCopyText") => btype
                    .and_then(|t| t.get("text"))
                    .and_then(|v| v.as_str())
                    .map(|s| InlineButtonAction::CopyText(s.to_string()))
                    .unwrap_or(InlineButtonAction::None),
                _ => InlineButtonAction::None,
            };
            if !text.is_empty() {
                row_out.push(InlineKeyboardButtonData {
                    text,
                    style,
                    action,
                    icon_custom_emoji_id,
                });
            }
        }
        if !row_out.is_empty() {
            out.push(row_out);
        }
    }
    out
}

fn extract_link_preview(msg: &Value) -> Option<LinkPreviewInfo> {
    let lp = msg.get("content")?.get("link_preview")?;
    let url = lp.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let site_name = lp
        .get("site_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let title = lp
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let description = lp
        .get("description")
        .and_then(|d| d.get("text"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if url.is_empty() && title.is_empty() && description.is_empty() {
        return None;
    }
    let lp_type = lp.get("type");
    let is_upgraded_gift = lp_type
        .and_then(|t| t.get("@type"))
        .and_then(|v| v.as_str())
        == Some("linkPreviewTypeUpgradedGift");
    let title = if title.is_empty() && is_upgraded_gift {
        lp_type
            .and_then(|t| t.get("gift"))
            .map(|g| {
                let gtitle = g.get("title").and_then(|v| v.as_str()).unwrap_or("Подарок");
                let num = g.get("number").and_then(|v| v.as_i64()).unwrap_or(0);
                if num > 0 {
                    format!("{gtitle} #{num}")
                } else {
                    gtitle.to_string()
                }
            })
            .unwrap_or_else(|| "Коллекционный подарок".into())
    } else {
        title
    };
    let photo_obj = lp_type.and_then(|t| t.get("photo"));
    let (photo_file_id, photo_path) = photo_obj
        .and_then(|p| p.get("sizes"))
        .and_then(|v| v.as_array())
        .and_then(|sizes| sizes.last())
        .and_then(|sz| sz.get("photo"))
        .map(|f| {
            let (fid, path, _) = extract_td_file(f);
            (fid, path)
        })
        .unwrap_or((None, None));
    let instant_view_version = lp
        .get("instant_view_version")
        .and_then(|v| v.as_i64())
        .unwrap_or(0) as i32;
    Some(LinkPreviewInfo {
        url,
        site_name,
        title,
        description,
        photo_file_id,
        photo_path,
        is_upgraded_gift,
        instant_view_version,
    })
}

pub(super) fn extract_message_entities(msg: &Value) -> Vec<TextEntity> {
    let Some(content) = msg.get("content") else {
        return Vec::new();
    };
    let formatted = content.get("text").or_else(|| content.get("caption"));
    let Some(arr) = formatted
        .and_then(|f| f.get("entities"))
        .and_then(|v| v.as_array())
    else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|e| {
            let offset = e.get("offset").and_then(|v| v.as_u64())? as usize;
            let length = e.get("length").and_then(|v| v.as_u64())? as usize;
            let ty = e.get("type")?;
            let kind = match ty.get("@type").and_then(|v| v.as_str())? {
                "textEntityTypeBold" => EntityKind::Bold,
                "textEntityTypeItalic" => EntityKind::Italic,
                "textEntityTypeUnderline" => EntityKind::Underline,
                "textEntityTypeStrikethrough" => EntityKind::Strikethrough,
                "textEntityTypeSpoiler" => EntityKind::Spoiler,
                "textEntityTypeCode" => EntityKind::Code,
                "textEntityTypePre" | "textEntityTypePreCode" => EntityKind::Pre,
                "textEntityTypeUrl" => EntityKind::Url,
                "textEntityTypeTextUrl" => EntityKind::TextUrl(
                    ty.get("url")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                ),
                "textEntityTypeMention" => EntityKind::Mention,
                "textEntityTypeMentionName" => {
                    let uid = ty
                        .get("user_id")
                        .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
                        .unwrap_or(0);
                    if uid == 0 {
                        EntityKind::Mention
                    } else {
                        EntityKind::MentionName(uid)
                    }
                }
                "textEntityTypeHashtag" => EntityKind::Hashtag,
                "textEntityTypeBlockQuote" => EntityKind::BlockQuote,
                "textEntityTypeExpandableBlockQuote" => EntityKind::ExpandableBlockQuote,
                "textEntityTypeCustomEmoji" => {
                    let cid = ty
                        .get("custom_emoji_id")
                        .and_then(|v| v.as_str())
                        .and_then(|s| s.parse::<i64>().ok())
                        .or_else(|| ty.get("custom_emoji_id").and_then(|v| v.as_i64()))
                        .unwrap_or(0);
                    if cid == 0 {
                        return None;
                    }
                    EntityKind::CustomEmoji(cid)
                }
                _ => return None,
            };
            Some(TextEntity {
                offset,
                length,
                kind,
            })
        })
        .collect()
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
    let str_vec = |key: &str| -> Vec<String> {
        user.get("usernames")
            .and_then(|u| u.get(key))
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    };
    let active_usernames = str_vec("active_usernames");
    let disabled_usernames = str_vec("disabled_usernames");
    let collectible_usernames = str_vec("collectible_usernames");
    let username = active_usernames
        .first()
        .cloned()
        .or_else(|| {
            user.get("usernames")
                .and_then(|u| u.get("editable_username"))
                .and_then(|v| v.as_str())
                .map(str::to_string)
        })
        .unwrap_or_default();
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
        active_usernames,
        disabled_usernames,
        collectible_usernames,
        phone,
        photo_file_id,
        photo_path,
    })
}

/// Decodes TDLib's base64-encoded 5-bit packed voice waveform (`voiceNote.waveform:bytes`, `td_api.tl:670`)
/// into a vector of bar amplitudes in `0..=31`.
fn decode_td_waveform(b64: &str) -> Vec<u8> {
    let mut raw = Vec::with_capacity(b64.len() * 3 / 4);
    let mut buf = 0u32;
    let mut bits = 0u32;
    for b in b64.bytes() {
        let val = match b {
            b'A'..=b'Z' => (b - b'A') as u32,
            b'a'..=b'z' => (b - b'a' + 26) as u32,
            b'0'..=b'9' => (b - b'0' + 52) as u32,
            b'+' => 62,
            b'/' => 63,
            b'=' | b'\r' | b'\n' | b' ' => continue,
            _ => return Vec::new(),
        };
        buf = (buf << 6) | val;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            raw.push(((buf >> bits) & 0xFF) as u8);
        }
    }
    let total_bits = raw.len() * 8;
    let count = total_bits / 5;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let bit_pos = i * 5;
        let byte_idx = bit_pos / 8;
        let bit_off = bit_pos % 8;
        let lo = raw[byte_idx] as u16;
        let hi = raw.get(byte_idx + 1).copied().unwrap_or(0) as u16;
        let sample = (((lo | (hi << 8)) >> bit_off) & 0x1F) as u8;
        out.push(sample);
    }
    out
}

fn extract_rich_tables(msg: &Value) -> Vec<Vec<Vec<String>>> {
    let Some(content) = msg.get("content") else {
        return Vec::new();
    };
    if content.get("@type").and_then(|v| v.as_str()) != Some("messageRichMessage") {
        return Vec::new();
    }
    content
        .get("message")
        .map(rich_message_tables_from)
        .unwrap_or_default()
}

/// Extracts tables from a standalone `richMessage` object (used by `getFullRichMessage`).
pub(super) fn rich_message_tables_from(rich: &Value) -> Vec<Vec<Vec<String>>> {
    let mut tables = Vec::new();
    if let Some(blocks) = rich.get("blocks").and_then(|b| b.as_array()) {
        for blk in blocks {
            collect_page_block_tables(blk, &mut tables);
        }
    }
    tables
}

pub(super) fn collect_page_block_tables(blk: &Value, out: &mut Vec<Vec<Vec<String>>>) {
    match blk.get("@type").and_then(|v| v.as_str()) {
        Some("pageBlockTable") => {
            if let Some(rows) = blk.get("cells").and_then(|v| v.as_array()) {
                let mut parsed_rows = Vec::with_capacity(rows.len());
                for row_val in rows {
                    if let Some(cells) = row_val.as_array() {
                        let mut cols = Vec::with_capacity(cells.len());
                        for cell in cells {
                            let mut cbuf = String::new();
                            if let Some(t) = cell.get("text") {
                                flatten_rich_text(t, &mut cbuf);
                            }
                            cols.push(cbuf.trim().to_string());
                        }
                        if cols.iter().any(|c| !c.is_empty()) {
                            parsed_rows.push(cols);
                        }
                    }
                }
                if !parsed_rows.is_empty() {
                    out.push(parsed_rows);
                }
            }
        }
        Some("pageBlockDetails" | "pageBlockCollage" | "pageBlockSlideshow") => {
            if let Some(pblks) = blk.get("page_blocks").and_then(|v| v.as_array()) {
                for sub in pblks {
                    collect_page_block_tables(sub, out);
                }
            }
        }
        Some("pageBlockList") => {
            if let Some(items) = blk.get("items").and_then(|v| v.as_array()) {
                for item in items {
                    if let Some(pblks) = item.get("page_blocks").and_then(|v| v.as_array()) {
                        for sub in pblks {
                            collect_page_block_tables(sub, out);
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

fn extract_rich_message_text(content: &Value) -> String {
    content
        .get("message")
        .map(rich_message_text_from)
        .unwrap_or_default()
}

/// Flattens a standalone `richMessage` object into plain text (used by `getFullRichMessage`).
pub(super) fn rich_message_text_from(rich: &Value) -> String {
    let Some(blocks) = rich.get("blocks").and_then(|b| b.as_array()) else {
        return String::new();
    };
    let mut parts = Vec::new();
    for blk in blocks {
        collect_page_block_text(blk, &mut parts);
    }
    parts.join("\n")
}

pub(super) fn collect_instant_view_blocks(blk: &Value, out: &mut Vec<InstantViewBlock>) {
    let rich_str = |key: &str| -> String {
        let mut buf = String::new();
        if let Some(rt) = blk.get(key) {
            flatten_rich_text(rt, &mut buf);
        }
        buf.trim().to_string()
    };
    match blk.get("@type").and_then(|v| v.as_str()) {
        Some("pageBlockTitle") => {
            let s = rich_str("title");
            if !s.is_empty() {
                out.push(InstantViewBlock::Title(s));
            }
        }
        Some("pageBlockSubtitle") => {
            let s = rich_str("subtitle");
            if !s.is_empty() {
                out.push(InstantViewBlock::Subtitle(s));
            }
        }
        Some("pageBlockHeader") => {
            let s = rich_str("header");
            if !s.is_empty() {
                out.push(InstantViewBlock::Header(s));
            }
        }
        Some("pageBlockSubheader") => {
            let s = rich_str("subheader");
            if !s.is_empty() {
                out.push(InstantViewBlock::Header(s));
            }
        }
        Some("pageBlockKicker") => {
            let s = rich_str("kicker");
            if !s.is_empty() {
                out.push(InstantViewBlock::Subtitle(s));
            }
        }
        Some("pageBlockAuthorDate") => {
            let author = rich_str("author");
            let ts = blk.get("publish_date").and_then(|v| v.as_i64()).unwrap_or(0);
            let date_str = if ts > 0 {
                // Howard Hinnant's civil_from_days (UTC)
                let z = ts.div_euclid(86_400) + 719_468;
                let era = z.div_euclid(146_097);
                let doe = z - era * 146_097;
                let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
                let y = yoe + era * 400;
                let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
                let mp = (5 * doy + 2) / 153;
                let d = doy - (153 * mp + 2) / 5 + 1;
                let m = if mp < 10 { mp + 3 } else { mp - 9 };
                let y = if m <= 2 { y + 1 } else { y };
                format!("{d:02}.{m:02}.{y}")
            } else {
                String::new()
            };
            let combined = match (author.is_empty(), date_str.is_empty()) {
                (false, false) => format!("{author} · {date_str}"),
                (false, true) => author,
                (true, false) => date_str,
                (true, true) => String::new(),
            };
            if !combined.is_empty() {
                out.push(InstantViewBlock::AuthorDate(combined));
            }
        }
        Some("pageBlockParagraph" | "pageBlockFooter") => {
            let s = rich_str("text");
            if !s.is_empty() {
                out.push(InstantViewBlock::Paragraph(s));
            }
        }
        Some("pageBlockPullQuote") => {
            let s = rich_str("text");
            if !s.is_empty() {
                out.push(InstantViewBlock::Quote(s));
            }
        }
        Some("pageBlockBlockQuote") => {
            if let Some(sub_blocks) = blk.get("blocks").and_then(|v| v.as_array()) {
                let mut parts = Vec::new();
                for sub in sub_blocks {
                    collect_page_block_text(sub, &mut parts);
                }
                let joined = parts.join("\n");
                if !joined.trim().is_empty() {
                    out.push(InstantViewBlock::Quote(joined.trim().to_string()));
                }
            }
        }
        Some("pageBlockPreformatted") => {
            let mut buf = String::new();
            if let Some(rt) = blk.get("text") {
                flatten_rich_text(rt, &mut buf);
            }
            let code = buf.trim_end_matches('\n').to_string();
            let language = blk
                .get("language")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if !code.trim().is_empty() {
                out.push(InstantViewBlock::Code {
                    text: code,
                    language,
                });
            }
        }
        Some("pageBlockTable") => {
            let mut tables = Vec::new();
            collect_page_block_tables(blk, &mut tables);
            for t in tables {
                out.push(InstantViewBlock::Table(t));
            }
        }
        Some("pageBlockPhoto" | "pageBlockAnimation" | "pageBlockVideo") => {
            let mut buf = String::new();
            if let Some(cap) = blk.get("caption").and_then(|c| c.get("text")) {
                flatten_rich_text(cap, &mut buf);
            }
            let caption = buf.trim().to_string();
            let photo_file = blk
                .get("photo")
                .and_then(|p| p.get("sizes"))
                .and_then(|v| v.as_array())
                .and_then(|sizes| sizes.last())
                .and_then(|sz| sz.get("photo"))
                .or_else(|| {
                    blk.get("video")
                        .or_else(|| blk.get("animation"))
                        .and_then(|m| m.get("thumbnail"))
                        .and_then(|t| t.get("file"))
                });
            if let Some(f) = photo_file {
                let (fid, path, _) = extract_td_file(f);
                if let Some(file_id) = fid {
                    out.push(InstantViewBlock::Photo {
                        file_id,
                        path,
                        caption,
                    });
                    return;
                }
            }
            if !caption.is_empty() {
                out.push(InstantViewBlock::AuthorDate(caption));
            }
        }
        Some("pageBlockCover") => {
            if let Some(cover) = blk.get("cover") {
                collect_instant_view_blocks(cover, out);
            }
        }
        Some("pageBlockList") => {
            if let Some(items) = blk.get("items").and_then(|v| v.as_array()) {
                for item in items {
                    if let Some(pblks) = item.get("page_blocks").and_then(|v| v.as_array()) {
                        for sub in pblks {
                            collect_instant_view_blocks(sub, out);
                        }
                    }
                }
            }
        }
        Some("pageBlockDetails") => {
            let h = rich_str("header");
            if !h.is_empty() {
                out.push(InstantViewBlock::Header(h));
            }
            if let Some(pblks) = blk.get("page_blocks").and_then(|v| v.as_array()) {
                for sub in pblks {
                    collect_instant_view_blocks(sub, out);
                }
            }
        }
        Some("pageBlockCollage" | "pageBlockSlideshow") => {
            if let Some(pblks) = blk.get("page_blocks").and_then(|v| v.as_array()) {
                for sub in pblks {
                    collect_instant_view_blocks(sub, out);
                }
            }
        }
        _ => {}
    }
}

pub(super) fn collect_page_block_text(blk: &Value, out: &mut Vec<String>) {
    let mut buf = String::new();
    match blk.get("@type").and_then(|v| v.as_str()) {
        Some(
            "pageBlockParagraph"
            | "pageBlockTitle"
            | "pageBlockSubtitle"
            | "pageBlockHeader"
            | "pageBlockSubheader"
            | "pageBlockKicker"
            | "pageBlockBlockQuote"
            | "pageBlockPullQuote"
            | "pageBlockPreformatted"
            | "pageBlockFooter",
        ) => {
            if let Some(t) = blk.get("text") {
                flatten_rich_text(t, &mut buf);
            }
        }
        Some("pageBlockPhoto" | "pageBlockAnimation" | "pageBlockVideo") => {
            if let Some(cap) = blk.get("caption").and_then(|c| c.get("text")) {
                flatten_rich_text(cap, &mut buf);
            }
        }
        Some("pageBlockTable") => {
            // Rendered visually via `extract_rich_tables` instead of plain pipe text.
            if let Some(cap) = blk.get("caption") {
                flatten_rich_text(cap, &mut buf);
                if !buf.trim().is_empty() {
                    out.push(buf.trim().to_string());
                    buf.clear();
                }
            }
        }
        Some("pageBlockList") => {
            if let Some(items) = blk.get("items").and_then(|v| v.as_array()) {
                for item in items {
                    if let Some(pblks) = item.get("page_blocks").and_then(|v| v.as_array()) {
                        for sub in pblks {
                            collect_page_block_text(sub, out);
                        }
                    }
                }
            }
        }
        Some("pageBlockDetails") => {
            if let Some(h) = blk.get("header") {
                flatten_rich_text(h, &mut buf);
                if !buf.trim().is_empty() {
                    out.push(buf.trim().to_string());
                    buf.clear();
                }
            }
            if let Some(pblks) = blk.get("page_blocks").and_then(|v| v.as_array()) {
                for sub in pblks {
                    collect_page_block_text(sub, out);
                }
            }
        }
        Some("pageBlockCollage" | "pageBlockSlideshow") => {
            if let Some(pblks) = blk.get("page_blocks").and_then(|v| v.as_array()) {
                for sub in pblks {
                    collect_page_block_text(sub, out);
                }
            }
            if let Some(cap) = blk.get("caption").and_then(|c| c.get("text")) {
                flatten_rich_text(cap, &mut buf);
            }
        }
        _ => {}
    }
    let trimmed = buf.trim();
    if !trimmed.is_empty() {
        out.push(trimmed.to_string());
    }
}

fn flatten_rich_text(rt: &Value, out: &mut String) {
    match rt.get("@type").and_then(|v| v.as_str()) {
        Some("richTextPlain") => {
            if let Some(s) = rt.get("text").and_then(|v| v.as_str()) {
                out.push_str(s);
            }
        }
        Some("richTexts") => {
            if let Some(arr) = rt.get("texts").and_then(|v| v.as_array()) {
                for child in arr {
                    flatten_rich_text(child, out);
                }
            }
        }
        Some("richTextCustomEmoji") => {
            if let Some(e) = rt.get("emoji").and_then(|v| v.as_str()) {
                out.push_str(e);
            }
        }
        Some(_) => {
            if let Some(inner) = rt.get("text") {
                if let Some(s) = inner.as_str() {
                    out.push_str(s);
                } else {
                    flatten_rich_text(inner, out);
                }
            }
        }
        None => {}
    }
}

mod updates;
pub(crate) use updates::parse_update;
