use super::*;

mod appearance;
mod chats;
mod profiles;
mod settings;
mod wallet;

/// Routes a raw TDLib update to the domain module that owns its `@type`.
pub(crate) fn parse_update(val: &Value) -> Vec<TdEvent> {
    let mut events = Vec::new();
    if chats::handle(val, &mut events)
        || wallet::handle(val, &mut events)
        || appearance::handle(val, &mut events)
        || settings::handle(val, &mut events)
        || profiles::handle(val, &mut events)
    {
        return events;
    }
    events
}

fn parse_background_fill_rgb(bg: Option<&Value>) -> Option<u32> {
    let ty = bg?.get("type")?;
    let fill = match ty.get("@type").and_then(|v| v.as_str())? {
        "backgroundTypeFill" | "backgroundTypePattern" => ty.get("fill")?,
        _ => return None,
    };
    match fill.get("@type").and_then(|v| v.as_str())? {
        "backgroundFillSolid" => fill.get("color").and_then(|v| v.as_i64()).map(|c| (c as u32) & 0x00FF_FFFF),
        "backgroundFillGradient" => fill.get("top_color").and_then(|v| v.as_i64()).map(|c| (c as u32) & 0x00FF_FFFF),
        "backgroundFillFreeformGradient" => fill
            .get("colors")
            .and_then(|v| v.as_array())
            .and_then(|a| a.first())
            .and_then(|v| v.as_i64())
            .map(|c| (c as u32) & 0x00FF_FFFF),
        _ => None,
    }
}

fn parse_background_file(bg: Option<&Value>) -> Option<(i32, Option<PathBuf>)> {
    let bg = bg?;
    let bg_type = bg
        .get("type")
        .and_then(|t| t.get("@type"))
        .and_then(|v| v.as_str());
    if !matches!(bg_type, Some("backgroundTypeWallpaper" | "backgroundTypePattern")) {
        return None;
    }
    let file = bg.get("document")?.get("document")?;
    let file_id = file.get("id").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
    if file_id == 0 {
        return None;
    }
    let path = file
        .get("local")
        .and_then(|l| l.get("path"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    Some((file_id, path))
}

fn parse_scope_notif(val: &Value) -> ScopeNotif {
    ScopeNotif {
        mute_for: val.get("mute_for").and_then(|v| v.as_i64()).unwrap_or(0),
        sound_id: val.get("sound_id").and_then(|v| v.as_i64()).unwrap_or(0),
        show_preview: val.get("show_preview").and_then(|v| v.as_bool()).unwrap_or(true),
        use_default_mute_stories: val
            .get("use_default_mute_stories")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        mute_stories: val.get("mute_stories").and_then(|v| v.as_bool()).unwrap_or(false),
        story_sound_id: val.get("story_sound_id").and_then(|v| v.as_i64()).unwrap_or(0),
        show_story_poster: val
            .get("show_story_poster")
            .and_then(|v| v.as_bool())
            .unwrap_or(true),
        disable_pinned_message_notifications: val
            .get("disable_pinned_message_notifications")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        disable_mention_notifications: val
            .get("disable_mention_notifications")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
    }
}

fn is_settings_save_extra(extra: &str) -> bool {
    matches!(
        extra,
        "setName"
            | "setBio"
            | "setUsername"
            | "setBirthdate"
            | "read_date_set"
            | "new_chat_set"
            | "account_ttl_set"
            | "term_session"
            | "term_others"
            | "session_ttl_set"
            | "session_calls_set"
            | "session_secret_set"
            | "archive_set"
            | "auto_delete_set"
            | "default_reaction_set"
            | "autosave_set"
            | "autosave_clear"
            | "folder_tags_set"
            | "notif_reset_all"
            | "net_stats_reset"
            | "block_list_set"
            | "folder_edit"
            | "folder_reorder"
            | "bg_default_set"
            | "uname_toggle"
            | "uname_reorder"
            | "setProfilePhoto"
            | "accent_set"
            | "logout"
            | "delete_account"
    ) || extra.starts_with("privacy_set:")
        || extra.starts_with("autodl_set:")
        || extra.starts_with("opt_set:")
}

fn parse_session(val: &Value) -> SessionInfo {
    let app_name = val
        .get("application_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let device_model = val
        .get("device_model")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    SessionInfo {
        id: val.get("id").and_then(|v| v.as_i64()).unwrap_or(0),
        is_current: val.get("is_current").and_then(|v| v.as_bool()).unwrap_or(false),
        is_unconfirmed: val.get("is_unconfirmed").and_then(|v| v.as_bool()).unwrap_or(false),
        can_accept_calls: val
            .get("can_accept_calls")
            .and_then(|v| v.as_bool())
            .unwrap_or(true),
        can_accept_secret_chats: val
            .get("can_accept_secret_chats")
            .and_then(|v| v.as_bool())
            .unwrap_or(true),
        is_official_application: val
            .get("is_official_application")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        app_name,
        app_version: val
            .get("application_version")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        device_model,
        platform: val
            .get("platform")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        system_version: val
            .get("system_version")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        ip_address: val
            .get("ip_address")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        location: val
            .get("location")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        log_in_date: val
            .get("log_in_date")
            .and_then(|v| v.as_i64())
            .unwrap_or(0),
        last_active_date: val
            .get("last_active_date")
            .and_then(|v| v.as_i64())
            .unwrap_or(0),
    }
}

fn parse_archive_settings(val: &Value) -> ArchiveSettings {
    ArchiveSettings {
        archive_and_mute_new_chats_from_unknown_users: val
            .get("archive_and_mute_new_chats_from_unknown_users")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        keep_unmuted_chats_archived: val
            .get("keep_unmuted_chats_archived")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        keep_chats_from_folders_archived: val
            .get("keep_chats_from_folders_archived")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
    }
}

fn parse_auto_download(val: &Value) -> AutoDownload {
    AutoDownload {
        is_auto_download_enabled: val
            .get("is_auto_download_enabled")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        max_photo_file_size: val
            .get("max_photo_file_size")
            .and_then(|v| v.as_i64())
            .unwrap_or(0) as i32,
        max_video_file_size: val
            .get("max_video_file_size")
            .and_then(|v| v.as_i64())
            .unwrap_or(0),
        max_other_file_size: val
            .get("max_other_file_size")
            .and_then(|v| v.as_i64())
            .unwrap_or(0),
        video_upload_bitrate: val
            .get("video_upload_bitrate")
            .and_then(|v| v.as_i64())
            .unwrap_or(0) as i32,
        preload_large_videos: val
            .get("preload_large_videos")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        preload_next_audio: val
            .get("preload_next_audio")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        preload_stories: val
            .get("preload_stories")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        use_less_data_for_calls: val
            .get("use_less_data_for_calls")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
    }
}

fn is_chat_manage_extra(extra: Option<&str>) -> bool {
    extra.is_some_and(|x| {
        ["notifc:", "permc:", "gset_title:", "gset_desc:"]
            .iter()
            .any(|p| x.starts_with(p))
    })
}

fn active_username(obj: &Value) -> Option<String> {
    obj.get("usernames")
        .and_then(|u| u.get("active_usernames"))
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            obj.get("usernames")
                .and_then(|u| u.get("editable_username"))
                .and_then(|v| v.as_str())
                .map(str::to_string)
                .filter(|s| !s.is_empty())
        })
}

fn parse_supergroup_meta(sg: &Value) -> Option<(i64, GroupMeta)> {
    let id = sg.get("id").and_then(|v| v.as_i64())?;
    let status_val = sg.get("status");
    let st_type = status_val
        .and_then(|s| s.get("@type"))
        .and_then(|v| v.as_str())
        .unwrap_or("chatMemberStatusMember");
    let (status, can_change_info) = match st_type {
        "chatMemberStatusCreator" => ("creator".to_string(), true),
        "chatMemberStatusAdministrator" => {
            let can = status_val
                .and_then(|s| s.get("rights"))
                .and_then(|r| r.get("can_change_info"))
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            ("admin".to_string(), can)
        }
        "chatMemberStatusMember" => ("member".to_string(), false),
        "chatMemberStatusRestricted" => ("restricted".to_string(), false),
        "chatMemberStatusBanned" => ("banned".to_string(), false),
        _ => ("left".to_string(), false),
    };
    let username = active_username(sg).unwrap_or_default();
    Some((
        id,
        GroupMeta {
            is_channel: sg.get("is_channel").and_then(|v| v.as_bool()).unwrap_or(false),
            is_forum: sg.get("is_forum").and_then(|v| v.as_bool()).unwrap_or(false),
            status,
            can_change_info,
            username,
            sign_messages: sg
                .get("sign_messages")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            show_message_sender: sg
                .get("show_message_sender")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            join_by_request: sg
                .get("join_by_request")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            join_to_send_messages: sg
                .get("join_to_send_messages")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            has_automatic_translation: sg
                .get("has_automatic_translation")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            has_direct_messages_group: sg
                .get("has_direct_messages_group")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
        },
    ))
}

fn parse_member_item(m: &Value) -> Option<GroupMemberItem> {
    let uid = m
        .get("member_id")
        .filter(|s| {
            s.get("@type").and_then(|v| v.as_str()) == Some("messageSenderUser")
        })
        .and_then(|s| s.get("user_id"))
        .and_then(|v| v.as_i64())?;
    let role = match m
        .get("status")
        .and_then(|s| s.get("@type"))
        .and_then(|v| v.as_str())
        .unwrap_or("chatMemberStatusMember")
    {
        "chatMemberStatusCreator" => "creator",
        "chatMemberStatusAdministrator" => "admin",
        "chatMemberStatusRestricted" => "restricted",
        "chatMemberStatusLeft" => "left",
        "chatMemberStatusBanned" => "banned",
        _ => "member",
    };
    Some(GroupMemberItem {
        user_id: uid,
        role: role.to_string(),
    })
}

fn parse_stat_graph(v: Option<&Value>, is_stacked_bar: bool, is_step: bool) -> Option<StatGraph> {
    let obj = v?;
    if obj.get("@type").and_then(|t| t.as_str()) != Some("statisticalGraphData") {
        return None;
    }
    let json_str = obj.get("json_data").and_then(|s| s.as_str())?;
    let parsed: Value = serde_json::from_str(json_str).ok()?;
    let cols = parsed.get("columns")?.as_array()?;
    let names = parsed.get("names").and_then(|n| n.as_object());
    let colors = parsed.get("colors").and_then(|c| c.as_object());

    let mut labels = Vec::new();
    let mut series = Vec::new();

    for col in cols {
        let Some(arr) = col.as_array() else {
            continue;
        };
        let Some(key) = arr.first().and_then(|k| k.as_str()) else {
            continue;
        };
        if key == "x" {
            for item in arr.iter().skip(1) {
                let raw = item.as_i64().unwrap_or(0);
                let s = if raw > 1_000_000_000_000 {
                    // Milliseconds timestamp
                    crate::format::format_date_label(raw / 1000)
                } else if raw > 1_000_000_000 {
                    crate::format::format_date_label(raw)
                } else {
                    format!("{raw:02}:00")
                };
                labels.push(s);
            }
        } else {
            let label = names
                .and_then(|n| n.get(key))
                .and_then(|s| s.as_str())
                .unwrap_or(key)
                .to_string();
            let color_hex = colors
                .and_then(|c| c.get(key))
                .and_then(|s| s.as_str())
                .unwrap_or("#2AABEE")
                .to_string();
            let values = arr
                .iter()
                .skip(1)
                .map(|x| x.as_f64().unwrap_or(0.0))
                .collect::<Vec<f64>>();
            if !values.is_empty() {
                series.push(StatGraphSeries {
                    label,
                    color_hex,
                    values,
                });
            }
        }
    }

    if series.is_empty() {
        return None;
    }
    Some(StatGraph {
        labels,
        series,
        is_stacked_bar,
        is_step,
    })
}

fn parse_profile_audio(val: &Value) -> Option<ProfileAudioItem> {
    if val.is_null() {
        return None;
    }
    let title = val
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let performer = val
        .get("performer")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let file_name = val
        .get("file_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let duration = val
        .get("duration")
        .and_then(|v| v.as_i64())
        .unwrap_or(0) as i32;
    let audio_file = val.get("audio");
    let file_id = audio_file
        .and_then(|f| f.get("id"))
        .and_then(|v| v.as_i64())
        .map(|id| id as i32);
    let file_size = audio_file
        .and_then(|f| {
            f.get("size")
                .and_then(|v| v.as_i64())
                .filter(|&n| n > 0)
                .or_else(|| f.get("expected_size").and_then(|v| v.as_i64()))
        })
        .filter(|&n| n > 0);
    let local_path = audio_file
        .and_then(|f| f.get("local"))
        .and_then(|l| {
            let done = l
                .get("is_downloading_completed")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let p = l.get("path").and_then(|v| v.as_str()).unwrap_or("");
            if done && !p.is_empty() {
                Some(PathBuf::from(p))
            } else {
                None
            }
        });
    let cover_file = val
        .get("album_cover_thumbnail")
        .or_else(|| {
            val.get("external_album_covers")
                .and_then(|a| a.as_array())
                .and_then(|arr| arr.first())
        })
        .and_then(|th| th.get("file"));
    let cover_file_id = cover_file
        .and_then(|f| f.get("id"))
        .and_then(|v| v.as_i64())
        .map(|id| id as i32);
    let cover_path = cover_file
        .and_then(|f| f.get("local"))
        .and_then(|l| {
            let done = l
                .get("is_downloading_completed")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let p = l.get("path").and_then(|v| v.as_str()).unwrap_or("");
            if done && !p.is_empty() {
                Some(PathBuf::from(p))
            } else {
                None
            }
        });
    if title.is_empty() && performer.is_empty() && file_name.is_empty() {
        return None;
    }
    Some(ProfileAudioItem {
        title,
        performer,
        file_name,
        duration,
        file_id,
        file_size,
        local_path,
        cover_file_id,
        cover_path,
    })
}

fn extract_emoji_status_id(emoji_status: &Value) -> Option<i64> {
    let ty = emoji_status.get("type")?;
    match ty.get("@type").and_then(|v| v.as_str()) {
        Some("emojiStatusTypeCustomEmoji") => ty
            .get("custom_emoji_id")
            .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
            .filter(|&id| id != 0),
        Some("emojiStatusTypeUpgradedGift") => ty
            .get("model_custom_emoji_id")
            .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
            .filter(|&id| id != 0),
        _ => None,
    }
}

fn parse_user_rating(val: &Value) -> Option<UserRatingInfo> {
    if val.is_null() {
        return None;
    }
    let level = val.get("level").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
    let is_maximum_level_reached = val
        .get("is_maximum_level_reached")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let parse_i64 = |k: &str| {
        val.get(k)
            .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
            .unwrap_or(0)
    };
    Some(UserRatingInfo {
        level,
        is_maximum_level_reached,
        rating: parse_i64("rating"),
        current_level_rating: parse_i64("current_level_rating"),
        next_level_rating: parse_i64("next_level_rating"),
    })
}
