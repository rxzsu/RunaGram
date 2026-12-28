use super::*;

pub(super) fn handle(val: &Value, events: &mut Vec<TdEvent>) -> bool {
    match val.get("@type").and_then(|v| v.as_str()) {
        Some("updateDefaultBackground") => {
            if let Some(bg) = val.get("background") {
                if let Some((file_id, path)) = parse_background_file(Some(bg)) {
                    crate::log::td(format!("default wallpaper: file_id={file_id}"));
                    events.push(TdEvent::DefaultBackground { file_id, path });
                } else if let Some(rgb) = parse_background_fill_rgb(Some(bg)) {
                    events.push(TdEvent::DefaultBackgroundFill(rgb));
                }
            }
        }
        Some("updateChatBackground") => {
            let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
            if chat_id != 0
                && let Some((file_id, path)) = val
                    .get("background")
                    .and_then(|cb| parse_background_file(cb.get("background")))
            {
                events.push(TdEvent::ChatBackground {
                    chat_id,
                    file_id,
                    path,
                });
            }
        }
        Some("updateAccentColors") => {
            if let Some(arr) = val.get("colors").and_then(|v| v.as_array()) {
                let available: std::collections::HashSet<i32> = val
                    .get("available_accent_color_ids")
                    .and_then(|v| v.as_array())
                    .map(|ids| {
                        ids.iter()
                            .filter_map(|v| v.as_i64())
                            .map(|v| v as i32)
                            .collect()
                    })
                    .unwrap_or_default();
                let colors: Vec<AccentSwatch> = arr
                    .iter()
                    .filter_map(|c| {
                        let id = c.get("id").and_then(|v| v.as_i64())? as i32;
                        if id <= 6 || (!available.is_empty() && !available.contains(&id)) {
                            return None;
                        }
                        let rgb = c
                            .get("dark_theme_colors")
                            .and_then(|v| v.as_array())
                            .and_then(|a| a.first())
                            .and_then(|v| v.as_i64())
                            .or_else(|| {
                                c.get("light_theme_colors")
                                    .and_then(|v| v.as_array())
                                    .and_then(|a| a.first())
                                    .and_then(|v| v.as_i64())
                            })?;
                        Some(AccentSwatch {
                            id,
                            rgb: (rgb as u32) & 0x00FF_FFFF,
                        })
                    })
                    .collect();
                events.push(TdEvent::AccentColors(colors));
            }
        }
        Some("updateFile") => {
            if let Some(file) = val.get("file") {
                let file_id = file.get("id").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                let expected = file
                    .get("expected_size")
                    .and_then(|v| v.as_i64())
                    .filter(|&n| n > 0)
                    .or_else(|| file.get("size").and_then(|v| v.as_i64()))
                    .unwrap_or(0);
                if let Some(remote) = file.get("remote") {
                    let uploading = remote
                        .get("is_uploading_active")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    let upload_done = remote
                        .get("is_uploading_completed")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    if uploading {
                        let uploaded = remote
                            .get("uploaded_size")
                            .and_then(|v| v.as_i64())
                            .unwrap_or(0);
                        let progress = if expected > 0 {
                            (uploaded as f32 / expected as f32).clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        events.push(TdEvent::FileUploadProgress { file_id, progress });
                        events.push(TdEvent::FileTransferProgress {
                            file_id,
                            is_upload: true,
                            current: uploaded,
                            total: expected,
                            active: true,
                        });
                    } else if upload_done {
                        events.push(TdEvent::FileTransferProgress {
                            file_id,
                            is_upload: true,
                            current: expected,
                            total: expected,
                            active: false,
                        });
                    }
                }
                if let Some(local) = file.get("local") {
                    let downloading = local
                        .get("is_downloading_active")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    let done = local
                        .get("is_downloading_completed")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    if downloading && !done {
                        let downloaded = local
                            .get("downloaded_size")
                            .and_then(|v| v.as_i64())
                            .unwrap_or(0);
                        events.push(TdEvent::FileTransferProgress {
                            file_id,
                            is_upload: false,
                            current: downloaded,
                            total: expected,
                            active: true,
                        });
                    } else if done {
                        events.push(TdEvent::FileTransferProgress {
                            file_id,
                            is_upload: false,
                            current: expected,
                            total: expected,
                            active: false,
                        });
                    }
                    if done
                        && let Some(p) = local.get("path").and_then(|v| v.as_str())
                        && !p.is_empty()
                    {
                        events.push(TdEvent::FileDownloaded {
                            file_id,
                            path: PathBuf::from(p),
                        });
                    }
                }
            }
        }
        Some("file") => {
            let done = val
                .get("local")
                .and_then(|l| l.get("is_downloading_completed"))
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if done
                && let Some(p) = val
                    .get("local")
                    .and_then(|l| l.get("path"))
                    .and_then(|v| v.as_str())
                && !p.is_empty()
            {
                let file_id =
                    val.get("id").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                events.push(TdEvent::FileDownloaded {
                    file_id,
                    path: PathBuf::from(p),
                });
            }
        }
        Some("backgrounds")
            if val.get("@extra").and_then(|v| v.as_str())
                == Some("installed_backgrounds") =>
        {
            if let Some(arr) = val.get("backgrounds").and_then(|v| v.as_array()) {
                let list: Vec<InstalledBackground> = arr
                    .iter()
                    .filter_map(|bg| {
                        let id = bg
                            .get("id")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.parse::<i64>().ok())
                            .or_else(|| bg.get("id").and_then(|v| v.as_i64()))?;
                        let name = bg
                            .get("name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        let ty_name = bg
                            .get("type")
                            .and_then(|t| t.get("@type"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("");
                        let is_pattern = ty_name == "backgroundTypePattern";
                        let (file_id, path) = parse_background_file(Some(bg))
                            .map(|(f, p)| (Some(f), p))
                            .unwrap_or((None, None));
                        let fill_rgb = parse_background_fill_rgb(Some(bg));
                        Some(InstalledBackground {
                            id,
                            name,
                            file_id,
                            path,
                            fill_rgb,
                            is_pattern,
                        })
                    })
                    .collect();
                events.push(TdEvent::InstalledBackgrounds(list));
            }
        }
        Some("animations")
            if val.get("@extra").and_then(|v| v.as_str()) == Some("saved_gifs") =>
        {
            let mut out = Vec::new();
            if let Some(arr) = val.get("animations").and_then(|v| v.as_array()) {
                for a in arr.iter().take(48) {
                    let file = a.get("animation");
                    let fid = file
                        .and_then(|f| f.get("id"))
                        .and_then(|v| v.as_i64())
                        .unwrap_or(0) as i32;
                    let remote_id = file
                        .and_then(|f| f.get("remote"))
                        .and_then(|r| r.get("id"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let local = file.and_then(|f| f.get("local"));
                    let path = if local
                        .and_then(|l| l.get("is_downloading_completed"))
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false)
                    {
                        local
                            .and_then(|l| l.get("path"))
                            .and_then(|v| v.as_str())
                            .filter(|s| !s.is_empty())
                            .map(PathBuf::from)
                    } else {
                        None
                    };
                    let tfile = a.get("thumbnail").and_then(|t| t.get("file"));
                    let thumb_file_id = tfile
                        .and_then(|f| f.get("id"))
                        .and_then(|v| v.as_i64())
                        .map(|id| id as i32);
                    let tlocal = tfile.and_then(|f| f.get("local"));
                    let thumb_path = if tlocal
                        .and_then(|l| l.get("is_downloading_completed"))
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false)
                    {
                        tlocal
                            .and_then(|l| l.get("path"))
                            .and_then(|v| v.as_str())
                            .filter(|s| !s.is_empty())
                            .map(PathBuf::from)
                    } else {
                        None
                    };
                    let width = a.get("width").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                    let height = a.get("height").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                    if !remote_id.is_empty() {
                        out.push(SavedGifItem {
                            file_id: fid,
                            path,
                            thumb_file_id,
                            thumb_path,
                            remote_id,
                            width,
                            height,
                        });
                    }
                }
            }
            events.push(TdEvent::SavedAnimations(out));
        }
        Some("emojiCategories")
            if val.get("@extra").and_then(|v| v.as_str()) == Some("emoji_categories") =>
        {
            let mut out = Vec::new();
            if let Some(arr) = val.get("categories").and_then(|v| v.as_array()) {
                for cat in arr {
                    let name = cat
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let emojis: Vec<String> = cat
                        .get("source")
                        .and_then(|s| s.get("emojis"))
                        .and_then(|e| e.as_array())
                        .map(|list| {
                            list.iter()
                                .filter_map(|x| x.as_str().map(String::from))
                                .collect()
                        })
                        .unwrap_or_default();
                    if !name.is_empty() && !emojis.is_empty() {
                        out.push(EmojiCategoryItem { name, emojis });
                    }
                }
            }
            events.push(TdEvent::EmojiCategories(out));
        }
        Some("stickerSets")
            if matches!(
                val.get("@extra").and_then(|v| v.as_str()),
                Some("sticker_sets" | "custom_emoji_sets")
            ) =>
        {
            let is_ce = val.get("@extra").and_then(|v| v.as_str())
                == Some("custom_emoji_sets");
            let mut out = Vec::new();
            if let Some(arr) = val.get("sets").and_then(|v| v.as_array()) {
                for s in arr.iter().take(12) {
                    let id = s
                        .get("id")
                        .and_then(|v| {
                            v.as_i64()
                                .or_else(|| v.as_str().and_then(|x| x.parse().ok()))
                        })
                        .unwrap_or(0);
                    let title = s
                        .get("title")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Стикеры")
                        .to_string();
                    if id != 0 {
                        out.push((id, title));
                    }
                }
            }
            if is_ce {
                events.push(TdEvent::CustomEmojiSets(out));
            } else {
                events.push(TdEvent::StickerSets(out));
            }
        }
        Some("stickerSet")
            if matches!(
                val.get("@extra").and_then(|v| v.as_str()),
                Some("sticker_set" | "custom_emoji_set")
            ) =>
        {
            let is_ce = val.get("@extra").and_then(|v| v.as_str())
                == Some("custom_emoji_set");
            let id = val
                .get("id")
                .and_then(|v| {
                    v.as_i64()
                        .or_else(|| v.as_str().and_then(|x| x.parse().ok()))
                })
                .unwrap_or(0);
            let title = val
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("Стикеры")
                .to_string();
            let mut stickers = Vec::new();
            if let Some(arr) = val.get("stickers").and_then(|v| v.as_array()) {
                for st in arr.iter().take(32) {
                    let file = st.get("sticker");
                    let fid = file
                        .and_then(|f| f.get("id"))
                        .and_then(|v| v.as_i64())
                        .unwrap_or(0) as i32;
                    let remote_id = file
                        .and_then(|f| f.get("remote"))
                        .and_then(|r| r.get("id"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let local = file.and_then(|f| f.get("local"));
                    let path = if local
                        .and_then(|l| l.get("is_downloading_completed"))
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false)
                    {
                        local
                            .and_then(|l| l.get("path"))
                            .and_then(|v| v.as_str())
                            .filter(|s| !s.is_empty())
                            .map(PathBuf::from)
                    } else {
                        None
                    };
                    let tfile = st.get("thumbnail").and_then(|t| t.get("file"));
                    let thumb_file_id = tfile
                        .and_then(|f| f.get("id"))
                        .and_then(|v| v.as_i64())
                        .map(|id| id as i32);
                    let tlocal = tfile.and_then(|f| f.get("local"));
                    let thumb_path = if tlocal
                        .and_then(|l| l.get("is_downloading_completed"))
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false)
                    {
                        tlocal
                            .and_then(|l| l.get("path"))
                            .and_then(|v| v.as_str())
                            .filter(|s| !s.is_empty())
                            .map(PathBuf::from)
                    } else {
                        None
                    };
                    let emoji = st
                        .get("emoji")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    if !remote_id.is_empty() {
                        stickers.push(StickerItem {
                            file_id: fid,
                            path,
                            thumb_file_id,
                            thumb_path,
                            remote_id,
                            emoji,
                        });
                    }
                }
            }
            if id != 0 && !stickers.is_empty() {
                let pack = StickerPackItem {
                    id,
                    title,
                    stickers,
                };
                if is_ce {
                    events.push(TdEvent::CustomEmojiSetLoaded(pack));
                } else {
                    events.push(TdEvent::StickerSetLoaded(pack));
                }
            }
        }
        Some("stickers")
            if val.get("@extra").and_then(|v| v.as_str())
                == Some("custom_emoji_stickers") =>
        {
            if let Some(arr) = val.get("stickers").and_then(|v| v.as_array()) {
                let mut out = Vec::new();
                for st in arr {
                    let cid = st
                        .get("full_type")
                        .and_then(|ft| ft.get("custom_emoji_id"))
                        .and_then(|v| v.as_str())
                        .and_then(|s| s.parse::<i64>().ok())
                        .unwrap_or(0);
                    let fmt = st
                        .get("format")
                        .and_then(|f| f.get("@type"))
                        .and_then(|v| v.as_str());
                    let file = if fmt == Some("stickerFormatWebm") {
                        st.get("thumbnail")
                            .and_then(|th| th.get("file"))
                            .or_else(|| st.get("sticker"))
                    } else {
                        st.get("sticker")
                    };
                    let fid = file
                        .and_then(|f| f.get("id"))
                        .and_then(|v| v.as_i64())
                        .unwrap_or(0) as i32;
                    let local = file.and_then(|f| f.get("local"));
                    let done = local
                        .and_then(|l| l.get("is_downloading_completed"))
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    let path = if done {
                        local
                            .and_then(|l| l.get("path"))
                            .and_then(|v| v.as_str())
                            .filter(|s| !s.is_empty())
                            .map(PathBuf::from)
                    } else {
                        None
                    };
                    if cid != 0 && fid != 0 {
                        out.push((cid, fid, path));
                    }
                }
                if !out.is_empty() {
                    events.push(TdEvent::CustomEmojiStickers(out));
                }
            }
        }
        Some("animatedEmoji") => {
            if let Some(emoji) = val
                .get("@extra")
                .and_then(|v| v.as_str())
                .and_then(|s| s.strip_prefix("anim_emoji:"))
            {
                let sticker = val.get("sticker");
                let format_type = sticker
                    .and_then(|s| s.get("format"))
                    .and_then(|f| f.get("@type"))
                    .and_then(|v| v.as_str());
                let file = sticker.and_then(|s| s.get("sticker"));
                let file_id = file
                    .and_then(|f| f.get("id"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32;
                let local_path = file
                    .and_then(|f| f.get("local"))
                    .and_then(|l| l.get("path"))
                    .and_then(|v| v.as_str())
                    .filter(|p| !p.is_empty())
                    .map(PathBuf::from);
                if format_type == Some("stickerFormatTgs") && file_id != 0 {
                    events.push(TdEvent::AnimatedEmoji {
                        emoji: emoji.to_string(),
                        file_id,
                        path: local_path,
                    });
                } else {
                    events.push(TdEvent::AnimatedEmojiMissing(emoji.to_string()));
                }
            }
        }
        _ => return false,
    }
    true
}
