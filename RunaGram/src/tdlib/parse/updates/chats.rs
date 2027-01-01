use super::*;

pub(super) fn handle(val: &Value, events: &mut Vec<TdEvent>) -> bool {
    match val.get("@type").and_then(|v| v.as_str()) {
        Some("updateAttachmentMenuBots") => {
            let mut bots = Vec::new();
            if let Some(arr) = val.get("bots").and_then(|v| v.as_array()) {
                for b in arr {
                    let bot_user_id = b.get("bot_user_id").and_then(|v| v.as_i64()).unwrap_or(0);
                    if bot_user_id == 0 {
                        continue;
                    }
                    let name = b
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let (icon_file_id, icon_path, _) = b
                        .get("default_icon")
                        .and_then(|f| f.get("file"))
                        .map(extract_td_file)
                        .unwrap_or((None, None, None));
                    bots.push(AttachBotItem {
                        bot_user_id,
                        name,
                        is_added: b.get("is_added").and_then(|v| v.as_bool()).unwrap_or(false),
                        request_write_access: b
                            .get("request_write_access")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false),
                        show_in_attachment_menu: b
                            .get("show_in_attachment_menu")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(true),
                        icon_file_id,
                        icon_path,
                    });
                }
            }
            events.push(TdEvent::AttachMenuBots(bots));
        }
        Some("updateChatAvailableReactions") => {
            let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
            if chat_id != 0 {
                let mode = match val
                    .get("available_reactions")
                    .and_then(|a| a.get("@type"))
                    .and_then(|v| v.as_str())
                {
                    Some("chatAvailableReactionsAll") => 0,
                    Some("chatAvailableReactionsSome") => {
                        let n = val
                            .get("available_reactions")
                            .and_then(|a| a.get("reactions"))
                            .and_then(|r| r.as_array())
                            .map_or(0, |arr| arr.len());
                        if n == 0 { 2 } else { 1 }
                    }
                    _ => 0,
                };
                events.push(TdEvent::ChatReactionsMode { chat_id, mode });
            }
        }
        Some("updateChatNotificationSettings") => {
            let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
            if chat_id != 0 {
                let notif = ChatNotif::from_json(
                    val.get("notification_settings").unwrap_or(&Value::Null),
                );
                events.push(TdEvent::ChatNotifChanged { chat_id, notif });
            }
        }
        Some("updateChatPermissions") => {
            let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
            if chat_id != 0 {
                let permissions = ChatPermissions::from_json(
                    val.get("permissions").unwrap_or(&Value::Null),
                );
                events.push(TdEvent::ChatPermissionsChanged {
                    chat_id,
                    permissions,
                });
            }
        }
        Some("updateChatTitle") => {
            let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
            let title = val
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if chat_id != 0 && !title.is_empty() {
                events.push(TdEvent::ChatMetaChanged { chat_id, title });
            }
        }
        Some("updateNewChat") => {
            if let Some(chat) = val.get("chat") {
                let id = chat.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
                if id != 0
                    && let Some((wp_fid, wp_path)) = chat
                        .get("background")
                        .and_then(|cb| parse_background_file(cb.get("background")))
                {
                    crate::log::td(format!("chat wallpaper: chat={id} file_id={wp_fid}"));
                    events.push(TdEvent::ChatBackground {
                        chat_id: id,
                        file_id: wp_fid,
                        path: wp_path,
                    });
                }
                let title = chat
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Без названия")
                    .to_string();
                let last_msg = chat.get("last_message");
                let last_message = last_msg
                    .map(extract_message_preview)
                    .unwrap_or_default();
                let last_message_id = last_msg
                    .and_then(|m| m.get("id"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0);
                let last_message_date = last_msg
                    .and_then(|m| m.get("date"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0);
                let last_message_outgoing = last_msg
                    .and_then(|m| m.get("is_outgoing"))
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let unread_count = chat
                    .get("unread_count")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32;
                let last_read_outbox_message_id = chat
                    .get("last_read_outbox_message_id")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0);
                let positions_arr = chat.get("positions").and_then(|p| p.as_array());
                let main_pos = positions_arr.and_then(|arr| {
                    arr.iter()
                        .find(|pos| {
                            pos.get("list")
                                .and_then(|l| l.get("@type"))
                                .and_then(|t| t.as_str())
                                == Some("chatListMain")
                        })
                        .or_else(|| arr.first())
                });
                let order = main_pos
                    .and_then(|pos| pos.get("order"))
                    .and_then(|o| o.as_str())
                    .and_then(|s| s.parse::<i64>().ok())
                    .unwrap_or(0);
                let is_pinned = main_pos
                    .and_then(|pos| pos.get("is_pinned"))
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let mut folder_positions = HashMap::new();
                if let Some(arr) = positions_arr {
                    for pos in arr {
                        let list = pos.get("list");
                        if list
                            .and_then(|l| l.get("@type"))
                            .and_then(|t| t.as_str())
                            == Some("chatListFolder")
                            && let Some(fid) = list
                                .and_then(|l| l.get("chat_folder_id"))
                                .and_then(|v| v.as_i64())
                                .map(|n| n as i32)
                        {
                            let f_order = pos
                                .get("order")
                                .and_then(|o| o.as_str())
                                .and_then(|s| s.parse::<i64>().ok())
                                .unwrap_or(0);
                            let f_pinned = pos
                                .get("is_pinned")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false);
                            folder_positions.insert(fid, (f_order, f_pinned));
                        }
                    }
                }

                let mut photo_file_id = None;
                let mut photo_path = None;
                if let Some(small) = chat
                    .get("photo")
                    .and_then(|p| p.get("small"))
                {
                    photo_file_id =
                        small.get("id").and_then(|v| v.as_i64()).map(|n| n as i32);
                    if let Some(local) = small.get("local") {
                        let done = local
                            .get("is_downloading_completed")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false);
                        if done
                            && let Some(p) = local.get("path").and_then(|v| v.as_str())
                                && !p.is_empty() {
                                    photo_path = Some(PathBuf::from(p));
                                }
                    }
                }

                let chat_type = chat.get("type");
                let user_id = chat_type
                    .filter(|t| t.get("@type").and_then(|v| v.as_str()) == Some("chatTypePrivate"))
                    .and_then(|t| t.get("user_id"))
                    .and_then(|v| v.as_i64());
                let supergroup_id = chat_type
                    .filter(|t| t.get("@type").and_then(|v| v.as_str()) == Some("chatTypeSupergroup"))
                    .and_then(|t| t.get("supergroup_id"))
                    .and_then(|v| v.as_i64());
                let basic_group_id = chat_type
                    .filter(|t| t.get("@type").and_then(|v| v.as_str()) == Some("chatTypeBasicGroup"))
                    .and_then(|t| t.get("basic_group_id"))
                    .and_then(|v| v.as_i64());

                let is_channel = chat_type
                    .filter(|t| t.get("@type").and_then(|v| v.as_str()) == Some("chatTypeSupergroup"))
                    .and_then(|t| t.get("is_channel"))
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let is_forum = chat
                    .get("view_as_topics")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let permissions = chat
                    .get("permissions")
                    .map(ChatPermissions::from_json)
                    .unwrap_or_default();
                let notif = chat
                    .get("notification_settings")
                    .map(ChatNotif::from_json)
                    .unwrap_or_default();
                let unread_mention_count = chat
                    .get("unread_mention_count")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32;
                let is_marked_as_unread = chat
                    .get("is_marked_as_unread")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let has_scheduled_messages = chat
                    .get("has_scheduled_messages")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let accent_color_id = chat
                    .get("accent_color_id")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(-1) as i32;
                let is_archived = positions_arr.is_some_and(|arr| {
                    arr.iter().any(|pos| {
                        pos.get("list")
                            .and_then(|l| l.get("@type"))
                            .and_then(|t| t.as_str())
                            == Some("chatListArchive")
                            && pos
                                .get("order")
                                .and_then(|o| o.as_str())
                                .and_then(|s| s.parse::<i64>().ok())
                                .unwrap_or(0)
                                != 0
                    })
                });
                let draft_text = chat
                    .get("draft_message")
                    .map(extract_draft_text)
                    .unwrap_or_default();

                let reactions_mode = match chat
                    .get("available_reactions")
                    .and_then(|a| a.get("@type"))
                    .and_then(|v| v.as_str())
                {
                    Some("chatAvailableReactionsAll") => 0,
                    Some("chatAvailableReactionsSome") => {
                        let n = chat
                            .get("available_reactions")
                            .and_then(|a| a.get("reactions"))
                            .and_then(|r| r.as_array())
                            .map_or(0, |arr| arr.len());
                        if n == 0 { 2 } else { 1 }
                    }
                    _ => 0,
                };
                if id != 0 {
                    events.push(TdEvent::ChatUpdate(ChatSummary {
                        reactions_mode,
                        is_channel,
                        is_forum,
                        permissions,
                        notif,
                        unread_mention_count,
                        is_marked_as_unread,
                        is_archived,
                        draft_text,
                        has_scheduled_messages,
                        accent_color_id,
                        id,
                        user_id,
                        supergroup_id,
                        basic_group_id,
                        title,
                        last_message,
                        last_message_id,
                        last_message_date,
                        last_message_outgoing,
                        unread_count,
                        order,
                        is_pinned,
                        folder_positions,
                        last_read_outbox_message_id,
                        photo_file_id,
                        photo_path,
                    }));
                }
            }
        }
        Some("updateChatFolders") => {
            let mut folders = Vec::new();
            if let Some(arr) = val.get("chat_folders").and_then(|v| v.as_array()) {
                for f in arr {
                    let id = f.get("id").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                    let title = f
                        .get("name")
                        .and_then(|n| n.get("text"))
                        .and_then(|t| t.get("text"))
                        .and_then(|s| s.as_str())
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    if id != 0 && !title.is_empty() {
                        folders.push(ChatFolderInfo { id, title });
                    }
                }
            }
            events.push(TdEvent::ChatFoldersUpdated(folders));
        }
        Some("updateChatPosition") => {
            let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
            if chat_id != 0
                && let Some(pos) = val.get("position")
            {
                let list = pos.get("list");
                let list_type = list
                    .and_then(|l| l.get("@type"))
                    .and_then(|t| t.as_str());
                let order = pos
                    .get("order")
                    .and_then(|o| o.as_str())
                    .and_then(|s| s.parse::<i64>().ok())
                    .unwrap_or(0);
                let is_pinned = pos
                    .get("is_pinned")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                match list_type {
                    Some("chatListArchive") => {
                        events.push(TdEvent::ChatArchiveChanged {
                            chat_id,
                            is_archived: order != 0,
                        });
                    }
                    Some("chatListMain") => {
                        events.push(TdEvent::ChatPosition {
                            chat_id,
                            folder_id: None,
                            order,
                            is_pinned,
                        });
                    }
                    Some("chatListFolder") => {
                        if let Some(fid) = list
                            .and_then(|l| l.get("chat_folder_id"))
                            .and_then(|v| v.as_i64())
                            .map(|n| n as i32)
                        {
                            events.push(TdEvent::ChatPosition {
                                chat_id,
                                folder_id: Some(fid),
                                order,
                                is_pinned,
                            });
                        }
                    }
                    _ => {}
                }
            }
        }
        Some("updateChatLastMessage") => {
            let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
            if chat_id != 0 {
                let positions_arr = val.get("positions").and_then(|p| p.as_array());
                let main_pos = positions_arr.and_then(|arr| {
                    arr.iter().find(|pos| {
                        pos.get("list")
                            .and_then(|l| l.get("@type"))
                            .and_then(|t| t.as_str())
                            == Some("chatListMain")
                    })
                });
                let order = main_pos
                    .and_then(|pos| pos.get("order"))
                    .and_then(|o| o.as_str())
                    .and_then(|s| s.parse::<i64>().ok());
                let is_pinned = main_pos
                    .and_then(|pos| pos.get("is_pinned"))
                    .and_then(|v| v.as_bool());
                let last_msg = val.get("last_message");
                let preview = last_msg
                    .map(extract_message_preview)
                    .unwrap_or_default();
                let message_id = last_msg
                    .and_then(|m| m.get("id"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0);
                let date = last_msg
                    .and_then(|m| m.get("date"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0);
                let is_outgoing = last_msg
                    .and_then(|m| m.get("is_outgoing"))
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                events.push(TdEvent::ChatLastMessage {
                    chat_id,
                    text: preview,
                    message_id,
                    date,
                    is_outgoing,
                    order,
                    is_pinned,
                });
                if let Some(arr) = positions_arr {
                    for pos in arr {
                        let list = pos.get("list");
                        match list.and_then(|l| l.get("@type")).and_then(|t| t.as_str()) {
                            Some("chatListArchive") => {
                                let a_order = pos
                                    .get("order")
                                    .and_then(|o| o.as_str())
                                    .and_then(|s| s.parse::<i64>().ok())
                                    .unwrap_or(0);
                                events.push(TdEvent::ChatArchiveChanged {
                                    chat_id,
                                    is_archived: a_order != 0,
                                });
                            }
                            Some("chatListFolder") => {
                                if let Some(fid) = list
                                    .and_then(|l| l.get("chat_folder_id"))
                                    .and_then(|v| v.as_i64())
                                    .map(|n| n as i32)
                                {
                                    let f_order = pos
                                        .get("order")
                                        .and_then(|o| o.as_str())
                                        .and_then(|s| s.parse::<i64>().ok())
                                        .unwrap_or(0);
                                    let f_pinned = pos
                                        .get("is_pinned")
                                        .and_then(|v| v.as_bool())
                                        .unwrap_or(false);
                                    events.push(TdEvent::ChatPosition {
                                        chat_id,
                                        folder_id: Some(fid),
                                        order: f_order,
                                        is_pinned: f_pinned,
                                    });
                                }
                            }
                            _ => {}
                        }
                    }
                }
                if let Some(lm) = last_msg
                    && let Some(msg) = parse_message(lm)
                {
                    events.push(TdEvent::NewMessage(msg));
                }
            }
        }
        Some("updateChatReadInbox") => {
            let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
            if chat_id != 0 {
                let unread_count = val
                    .get("unread_count")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32;
                events.push(TdEvent::ChatUnreadCount {
                    chat_id,
                    unread_count,
                });
            }
        }
        Some("updateChatDraftMessage") => {
            let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
            if chat_id != 0 {
                let draft_text = val
                    .get("draft_message")
                    .map(extract_draft_text)
                    .unwrap_or_default();
                let order = val
                    .get("positions")
                    .and_then(|a| a.as_array())
                    .and_then(|arr| {
                        arr.iter().find(|pos| {
                            pos.get("list")
                                .and_then(|l| l.get("@type"))
                                .and_then(|t| t.as_str())
                                == Some("chatListMain")
                        })
                    })
                    .and_then(|pos| pos.get("order"))
                    .and_then(|o| o.as_str())
                    .and_then(|s| s.parse::<i64>().ok());
                events.push(TdEvent::ChatDraftChanged {
                    chat_id,
                    draft_text,
                    order,
                });
            }
        }
        Some("updateChatIsMarkedAsUnread") => {
            let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
            if chat_id != 0 {
                let is_marked_as_unread = val
                    .get("is_marked_as_unread")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                events.push(TdEvent::ChatMarkedUnread {
                    chat_id,
                    is_marked_as_unread,
                });
            }
        }
        Some("updateChatAddedToList") => {
            let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
            let is_archive = val
                .get("chat_list")
                .and_then(|l| l.get("@type"))
                .and_then(|t| t.as_str())
                == Some("chatListArchive");
            if chat_id != 0 && is_archive {
                events.push(TdEvent::ChatArchiveChanged {
                    chat_id,
                    is_archived: true,
                });
            }
        }
        Some("updateChatRemovedFromList") => {
            let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
            let is_archive = val
                .get("chat_list")
                .and_then(|l| l.get("@type"))
                .and_then(|t| t.as_str())
                == Some("chatListArchive");
            if chat_id != 0 && is_archive {
                events.push(TdEvent::ChatArchiveChanged {
                    chat_id,
                    is_archived: false,
                });
            }
        }
        Some("messageLink") => {
            let extra = val.get("@extra").and_then(|v| v.as_str()).unwrap_or("");
            if let Some(rest) = extra.strip_prefix("msglink:")
                && let Some((c, m)) = rest.split_once(':')
                && let (Ok(chat_id), Ok(message_id)) = (c.parse::<i64>(), m.parse::<i64>())
                && let Some(link) = val.get("link").and_then(|v| v.as_str())
            {
                events.push(TdEvent::MessageLinkReady {
                    chat_id,
                    message_id,
                    link: link.to_string(),
                });
            }
        }
        Some("formattedText") => {
            let extra = val.get("@extra").and_then(|v| v.as_str()).unwrap_or("");
            if let Some(rest) = extra.strip_prefix("tr:")
                && let Some((c, m)) = rest.split_once(':')
                && let (Ok(chat_id), Ok(message_id)) = (c.parse::<i64>(), m.parse::<i64>())
            {
                let text = val
                    .get("text")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                if !text.is_empty() {
                    events.push(TdEvent::MessageTranslated {
                        chat_id,
                        message_id,
                        text,
                    });
                }
            }
        }
        Some("savedMessagesTags") => {
            let mut tags = Vec::new();
            if let Some(arr) = val.get("tags").and_then(|v| v.as_array()) {
                for t in arr {
                    let emoji = t
                        .get("tag")
                        .and_then(|r| r.get("emoji"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let label = t
                        .get("label")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let count = t.get("count").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                    tags.push(SavedTagItem { emoji, label, count });
                }
            }
            events.push(TdEvent::SavedTagsLoaded(tags));
        }
        Some("updateChatReadOutbox") => {
            let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
            let last_read_outbox_message_id = val
                .get("last_read_outbox_message_id")
                .and_then(|v| v.as_i64())
                .unwrap_or(0);
            if chat_id != 0 && last_read_outbox_message_id != 0 {
                events.push(TdEvent::ChatReadOutbox {
                    chat_id,
                    last_read_outbox_message_id,
                });
            }
        }
        Some("updateChatAction") => {
            let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
            if chat_id != 0 {
                let action = val
                    .get("action")
                    .and_then(|a| a.get("@type"))
                    .and_then(|t| t.as_str())
                    .and_then(|t| match t {
                        "chatActionTyping" => Some("печатает…".to_string()),
                        "chatActionRecordingVoiceNote" => {
                            Some("записывает голосовое…".to_string())
                        }
                        "chatActionRecordingVideo" => {
                            Some("записывает видео…".to_string())
                        }
                        "chatActionUploadingPhoto" => {
                            Some("отправляет фото…".to_string())
                        }
                        "chatActionUploadingDocument" => {
                            Some("отправляет файл…".to_string())
                        }
                        _ => None,
                    });
                events.push(TdEvent::ChatAction { chat_id, action });
            }
        }
        Some("updateDeleteMessages") => {
            let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
            let is_permanent = val
                .get("is_permanent")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if chat_id != 0 && is_permanent {
                let message_ids: Vec<i64> = val
                    .get("message_ids")
                    .and_then(|a| a.as_array())
                    .map(|arr| arr.iter().filter_map(|v| v.as_i64()).collect())
                    .unwrap_or_default();
                if !message_ids.is_empty() {
                    events.push(TdEvent::MessagesDeleted {
                        chat_id,
                        message_ids,
                    });
                }
            }
        }
        Some("updateMessageSendSucceeded") => {
            let old_id = val
                .get("old_message_id")
                .and_then(|v| v.as_i64())
                .unwrap_or(0);
            if old_id != 0
                && let Some(msg) = val.get("message").and_then(parse_message)
            {
                events.push(TdEvent::MessageSendSucceeded {
                    old_message_id: old_id,
                    message: msg,
                });
            }
        }
        Some("updateNewMessage") => {
            if let Some(msg) = val.get("message").and_then(parse_message) {
                events.push(TdEvent::NewMessage(msg));
            }
        }
        Some("message") => {
            if let Some(chat_id) = val
                .get("@extra")
                .and_then(|v| v.as_str())
                .and_then(|s| s.strip_prefix("pin:"))
                .and_then(|s| s.parse::<i64>().ok())
                && let Some(msg) = parse_message(val) {
                    events.push(TdEvent::PinnedMessage {
                        chat_id,
                        message: msg,
                    });
                }
        }
        Some("messages") => {
            let extra_str = val.get("@extra").and_then(|v| v.as_str());
            let extra_chat_id = extra_str
                .and_then(|s| s.strip_prefix("hist:"))
                .and_then(|s| s.parse::<i64>().ok());
            let topic_extra = extra_str
                .and_then(|s| s.strip_prefix("topic_hist:"))
                .and_then(|rest| rest.split_once(':'))
                .and_then(|(c, t)| {
                    Some((c.parse::<i64>().ok()?, t.parse::<i32>().ok()?))
                });
            let scheduled_chat_id = extra_str
                .and_then(|s| s.strip_prefix("scheduled:"))
                .and_then(|s| s.parse::<i64>().ok());
            if let Some(rest) = extra_str.and_then(|s| s.strip_prefix("thread_hist:"))
                && let Some((c_s, m_s)) = rest.split_once(':')
                && let (Ok(chat_id), Ok(message_id)) = (c_s.parse::<i64>(), m_s.parse::<i64>())
            {
                let mut messages: Vec<ChatMessage> = val
                    .get("messages")
                    .and_then(|m| m.as_array())
                    .map(|arr| arr.iter().filter_map(parse_message).collect())
                    .unwrap_or_default();
                messages.sort_by_key(|m| (m.date, m.id));
                events.push(TdEvent::MessageThreadLoaded {
                    chat_id,
                    message_id,
                    thread_id: 0,
                    messages,
                });
                return true;
            }

            let list: Vec<ChatMessage> = val
                .get("messages")
                .and_then(|m| m.as_array())
                .map(|arr| {
                    let mut out: Vec<ChatMessage> =
                        arr.iter().filter_map(parse_message).collect();
                    out.reverse();
                    out
                })
                .unwrap_or_default();

            if let Some(chat_id) = scheduled_chat_id {
                events.push(TdEvent::ChatScheduledLoaded {
                    chat_id,
                    messages: list,
                });
            } else {
                let chat_id = extra_chat_id
                    .or_else(|| topic_extra.map(|(c, _)| c))
                    .or_else(|| list.first().map(|m| m.chat_id))
                    .unwrap_or(0);
                if chat_id != 0 {
                    events.push(TdEvent::MessagesLoaded {
                        chat_id,
                        topic_id: topic_extra.map(|(_, t)| t),
                        is_empty: list.is_empty(),
                        messages: list,
                    });
                }
            }
        }
        Some("updateMessageInteractionInfo") => {
            let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
            let message_id =
                val.get("message_id").and_then(|v| v.as_i64()).unwrap_or(0);
            if chat_id != 0 && message_id != 0 {
                let reactions = val
                    .get("interaction_info")
                    .map(extract_reactions)
                    .unwrap_or_default();
                events.push(TdEvent::MessageReactions {
                    chat_id,
                    message_id,
                    reactions,
                });
            }
        }
        Some("foundChatMessages") => {
            let extra = val.get("@extra").and_then(|v| v.as_str()).unwrap_or("");
            if let Some(chat_id) = extra
                .strip_prefix("search_chat:")
                .and_then(|s| s.parse::<i64>().ok())
            {
                let mut messages = Vec::new();
                let mut message_ids = Vec::new();
                if let Some(arr) = val.get("messages").and_then(|v| v.as_array()) {
                    for m in arr {
                        if let Some(parsed) = parse_message(m) {
                            message_ids.push(parsed.id);
                            messages.push(parsed);
                        }
                    }
                }
                events.push(TdEvent::ChatSearchResults {
                    chat_id,
                    message_ids,
                    messages,
                });
            } else if let Some(rest) = extra.strip_prefix("saved_search:") {
                let (tag, from_s) = rest.rsplit_once(':').unwrap_or((rest, "0"));
                let from_message_id = from_s.parse::<i64>().unwrap_or(0);
                let messages: Vec<ChatMessage> = val
                    .get("messages")
                    .and_then(|v| v.as_array())
                    .map(|arr| arr.iter().filter_map(parse_message).collect())
                    .unwrap_or_default();
                events.push(TdEvent::SavedSearchResults {
                    tag: tag.to_string(),
                    from_message_id,
                    messages,
                });
            } else if let Some(tab) = extra.strip_prefix("saved_tab:") {
                let mut messages: Vec<ChatMessage> = val
                    .get("messages")
                    .and_then(|v| v.as_array())
                    .map(|arr| arr.iter().filter_map(parse_message).collect())
                    .unwrap_or_default();
                messages.reverse();
                events.push(TdEvent::SavedTabResults {
                    tab: tab.to_string(),
                    messages,
                });
            } else if let Some(rest) = extra.strip_prefix("ptab:") {
                let mut parts = rest.splitn(2, ':');
                if let (Some(cid_s), Some(tab_s)) = (parts.next(), parts.next())
                    && let Ok(chat_id) = cid_s.parse::<i64>()
                    && let Some(tab) = ProfileTab::from_key(tab_s)
                {
                    let messages: Vec<ChatMessage> = val
                        .get("messages")
                        .and_then(|v| v.as_array())
                        .map(|arr| arr.iter().filter_map(parse_message).collect())
                        .unwrap_or_default();
                    events.push(TdEvent::ProfileTabMessages {
                        chat_id,
                        tab,
                        messages,
                    });
                }
            }
        }
        Some("updateChatActionBar") => {
            let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
            if chat_id != 0 {
                let bar = val.get("action_bar").and_then(|ab| {
                    match ab.get("@type").and_then(|v| v.as_str()) {
                        Some("chatActionBarReportAddBlock") => {
                            let info = ab.get("account_info");
                            Some(ChatActionBarInfo {
                                can_block: true,
                                can_add_contact: true,
                                registration_month: info
                                    .and_then(|i| i.get("registration_month"))
                                    .and_then(|v| v.as_i64())
                                    .unwrap_or(0) as i32,
                                registration_year: info
                                    .and_then(|i| i.get("registration_year"))
                                    .and_then(|v| v.as_i64())
                                    .unwrap_or(0) as i32,
                                country_code: info
                                    .and_then(|i| i.get("phone_number_country_code"))
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string(),
                            })
                        }
                        Some("chatActionBarAddContact") => Some(ChatActionBarInfo {
                            can_block: false,
                            can_add_contact: true,
                            registration_month: 0,
                            registration_year: 0,
                            country_code: String::new(),
                        }),
                        _ => None,
                    }
                });
                events.push(TdEvent::ChatActionBarUpdated { chat_id, bar });
            }
        }
        Some("chat") => {
            if let Some(username) = val
                .get("@extra")
                .and_then(|v| v.as_str())
                .and_then(|s| s.strip_prefix("inline_bot:"))
            {
                let bot_user_id = val
                    .get("type")
                    .filter(|t| t.get("@type").and_then(|v| v.as_str()) == Some("chatTypePrivate"))
                    .and_then(|t| t.get("user_id"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0);
                if bot_user_id != 0 {
                    events.push(TdEvent::InlineBotResolved {
                        username: username.to_string(),
                        bot_user_id,
                    });
                }
            }
        }
        Some("chats") => {
            let extra = val.get("@extra").and_then(|v| v.as_str());
            if extra == Some("search_public") {
                let chat_ids = val
                    .get("chat_ids")
                    .and_then(|v| v.as_array())
                    .map(|arr| arr.iter().filter_map(|v| v.as_i64()).collect())
                    .unwrap_or_default();
                events.push(TdEvent::PublicChatsFound { chat_ids });
            } else if extra == Some("suitable_discussion") {
                let chat_ids = val
                    .get("chat_ids")
                    .and_then(|v| v.as_array())
                    .map(|arr| arr.iter().filter_map(|v| v.as_i64()).collect())
                    .unwrap_or_default();
                events.push(TdEvent::SuitableDiscussionChats(chat_ids));
            } else if let Some(cid) = extra
                .and_then(|s| s.strip_prefix("similar:"))
                .and_then(|s| s.parse::<i64>().ok())
            {
                let chat_ids = val
                    .get("chat_ids")
                    .and_then(|v| v.as_array())
                    .map(|arr| arr.iter().filter_map(|v| v.as_i64()).collect())
                    .unwrap_or_default();
                events.push(TdEvent::SimilarChatsLoaded {
                    chat_id: cid,
                    chat_ids,
                });
            } else if let Some(uid) = extra
                .and_then(|s| s.strip_prefix("common:"))
                .and_then(|s| s.parse::<i64>().ok())
            {
                let chat_ids = val
                    .get("chat_ids")
                    .and_then(|v| v.as_array())
                    .map(|arr| arr.iter().filter_map(|v| v.as_i64()).collect())
                    .unwrap_or_default();
                events.push(TdEvent::GroupsInCommonLoaded {
                    user_id: uid,
                    chat_ids,
                });
            }
        }
        Some("chatMembers") => {
            let extra = val.get("@extra").and_then(|v| v.as_str()).unwrap_or("");
            if let Some(cid_s) = extra.strip_prefix("banned:")
                && let Ok(chat_id) = cid_s.parse::<i64>()
            {
                let members = val
                    .get("members")
                    .and_then(|v| v.as_array())
                    .map(|arr| arr.iter().filter_map(parse_member_item).collect())
                    .unwrap_or_default();
                events.push(TdEvent::BannedMembersLoaded { chat_id, members });
                return true;
            }
            if let Some(chat_id) = val
                .get("@extra")
                .and_then(|v| v.as_str())
                .and_then(|s| s.strip_prefix("members:"))
                .and_then(|s| s.parse::<i64>().ok())
            {
                let members: Vec<GroupMemberItem> = val
                    .get("members")
                    .and_then(|v| v.as_array())
                    .map(|a| a.iter().filter_map(parse_member_item).collect())
                    .unwrap_or_default();
                events.push(TdEvent::GroupMembers { chat_id, members });
            }
        }
        Some("forumTopics") => {
            let extra = val.get("@extra").and_then(|v| v.as_str()).unwrap_or("");
            let (chat_id, append) = if let Some(rest) = extra.strip_prefix("topics_more:") {
                (rest.parse::<i64>().ok().unwrap_or(0), true)
            } else if let Some(rest) = extra.strip_prefix("topics:") {
                (rest.parse::<i64>().ok().unwrap_or(0), false)
            } else {
                (0, false)
            };
            if chat_id != 0 {
                let topics = val
                    .get("topics")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|t| parse_forum_topic(t, chat_id))
                            .collect()
                    })
                    .unwrap_or_default();
                events.push(TdEvent::ForumTopics {
                    chat_id,
                    topics,
                    total_count: val.get("total_count").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                    next_offset_date: val.get("next_offset_date").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                    next_offset_message_id: val
                        .get("next_offset_message_id")
                        .and_then(parse_json_i64)
                        .unwrap_or(0),
                    next_offset_forum_topic_id: val
                        .get("next_offset_forum_topic_id")
                        .and_then(|v| v.as_i64())
                        .unwrap_or(0) as i32,
                    append,
                });
            }
        }
        Some("forumTopicInfo") => {
            if let Some(chat_id) = val
                .get("@extra")
                .and_then(|v| v.as_str())
                .and_then(|s| s.strip_prefix("new_topic:"))
                .and_then(|s| s.parse::<i64>().ok())
                && let Some(topic) = parse_forum_topic(val, chat_id)
            {
                events.push(TdEvent::ForumTopicCreated { topic });
            }
        }
        Some("updateForumTopicInfo") => {
            if let Some(info) = val.get("info")
                && let Some(chat_id) = info.get("chat_id").and_then(|v| v.as_i64())
                && let Some(topic_id) = info.get("forum_topic_id").and_then(|v| v.as_i64())
            {
                let icon = info.get("icon");
                events.push(TdEvent::ForumTopicInfoUpdated {
                    chat_id,
                    topic_id: topic_id as i32,
                    name: info
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    icon_color: icon
                        .and_then(|i| i.get("color"))
                        .and_then(|v| v.as_i64())
                        .unwrap_or(0) as i32,
                    icon_emoji_id: icon
                        .and_then(|i| i.get("custom_emoji_id"))
                        .and_then(parse_json_i64)
                        .unwrap_or(0),
                });
            }
        }
        Some("updateForumTopic") => {
            let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
            let topic_id = val
                .get("forum_topic_id")
                .and_then(|v| v.as_i64())
                .unwrap_or(0);
            if chat_id != 0 && topic_id != 0 {
                events.push(TdEvent::ForumTopicChanged {
                    chat_id,
                    topic_id: topic_id as i32,
                    is_pinned: val.get("is_pinned").and_then(|v| v.as_bool()),
                    is_closed: None,
                    unread_mention_count: val
                        .get("unread_mention_count")
                        .and_then(|v| v.as_i64())
                        .map(|v| v as i32),
                });
            }
        }
        Some("checkChatUsernameResultOk")
        | Some("checkChatUsernameResultUsernameInvalid")
        | Some("checkChatUsernameResultUsernameOccupied")
        | Some("checkChatUsernameResultUsernamePurchasable")
        | Some("checkChatUsernameResultPublicChatsTooMany")
        | Some("checkChatUsernameResultPublicGroupsUnavailable") => {
            let extra = val.get("@extra").and_then(|v| v.as_str()).unwrap_or("");
            if let Some(rest) = extra.strip_prefix("uname_check:")
                && let Some((cid_s, username)) = rest.split_once(':')
                && let Ok(chat_id) = cid_s.parse::<i64>()
            {
                let ty = val.get("@type").and_then(|v| v.as_str()).unwrap_or("");
                let (ok, message) = match ty {
                    "checkChatUsernameResultOk" => (true, "Имя свободно".to_string()),
                    "checkChatUsernameResultUsernameInvalid" => {
                        (false, "Недопустимое имя пользователя".to_string())
                    }
                    "checkChatUsernameResultUsernameOccupied" => {
                        (false, "Имя уже занято".to_string())
                    }
                    "checkChatUsernameResultUsernamePurchasable" => {
                        (false, "Имя можно купить на fragment.com".to_string())
                    }
                    "checkChatUsernameResultPublicChatsTooMany" => {
                        (false, "Слишком много публичных чатов".to_string())
                    }
                    "checkChatUsernameResultPublicGroupsUnavailable" => {
                        (false, "Публичные группы недоступны".to_string())
                    }
                    _ => (false, "Имя недоступно".to_string()),
                };
                events.push(TdEvent::UsernameChecked {
                    chat_id,
                    username: username.to_string(),
                    ok,
                    message,
                });
            }
        }
        Some("chatMessageSenders") => {
            let extra = val.get("@extra").and_then(|v| v.as_str()).unwrap_or("");
            if let Some(cid_s) = extra.strip_prefix("senders:")
                && let Ok(chat_id) = cid_s.parse::<i64>()
            {
                let mut senders = Vec::new();
                if let Some(arr) = val.get("senders").and_then(|v| v.as_array()) {
                    for item in arr {
                        let Some(ms) = item.get("message_sender") else {
                            continue;
                        };
                        match ms.get("@type").and_then(|v| v.as_str()) {
                            Some("messageSenderUser") => {
                                if let Some(uid) = ms.get("user_id").and_then(|v| v.as_i64()) {
                                    senders.push(CommentSenderItem {
                                        kind: "user".to_string(),
                                        id: uid,
                                    });
                                }
                            }
                            Some("messageSenderChat") => {
                                if let Some(cid) = ms.get("chat_id").and_then(|v| v.as_i64()) {
                                    senders.push(CommentSenderItem {
                                        kind: "chat".to_string(),
                                        id: cid,
                                    });
                                }
                            }
                            _ => {}
                        }
                    }
                }
                events.push(TdEvent::ChatMessageSenders { chat_id, senders });
            }
        }
        Some("foundChatBoosts") => {
            let extra = val.get("@extra").and_then(|v| v.as_str()).unwrap_or("");
            if let Some(cid_s) = extra.strip_prefix("boosts:")
                && let Ok(chat_id) = cid_s.parse::<i64>()
            {
                let total_count = val
                    .get("total_count")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32;
                let mut items = Vec::new();
                if let Some(arr) = val.get("boosts").and_then(|v| v.as_array()) {
                    for b in arr {
                        let source = b.get("source");
                        let st = source
                            .and_then(|s| s.get("@type"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("");
                        let (kind, user_id) = match st {
                            "chatBoostSourcePremium" => (
                                "premium",
                                source
                                    .and_then(|s| s.get("user_id"))
                                    .and_then(|v| v.as_i64())
                                    .unwrap_or(0),
                            ),
                            "chatBoostSourceGiftCode" => (
                                "gift",
                                source
                                    .and_then(|s| s.get("user_id"))
                                    .and_then(|v| v.as_i64())
                                    .unwrap_or(0),
                            ),
                            "chatBoostSourceGiveaway" => (
                                "giveaway",
                                source
                                    .and_then(|s| s.get("user_id"))
                                    .and_then(|v| v.as_i64())
                                    .unwrap_or(0),
                            ),
                            _ => ("premium", 0),
                        };
                        items.push(ChatBoostItem {
                            user_id,
                            count: b.get("count").and_then(|v| v.as_i64()).unwrap_or(1) as i32,
                            source: kind.to_string(),
                            expiration_date: b
                                .get("expiration_date")
                                .and_then(|v| v.as_i64())
                                .unwrap_or(0),
                        });
                    }
                }
                events.push(TdEvent::ChatBoostsLoaded {
                    chat_id,
                    total_count,
                    items,
                });
            }
        }
        Some("richMessage") => {
            let extra = val.get("@extra").and_then(|v| v.as_str()).unwrap_or("");
            if let Some(rest) = extra.strip_prefix("fullrich:")
                && let Some((c_s, m_s)) = rest.split_once(':')
                && let (Ok(chat_id), Ok(message_id)) = (c_s.parse::<i64>(), m_s.parse::<i64>())
            {
                let content = serde_json::json!({
                    "@type": "messageRichMessage",
                    "message": val,
                    "has_spoiler": false
                });
                let patch = parse_content_patch(&content);
                events.push(TdEvent::RichMessageFull {
                    chat_id,
                    message_id,
                    patch,
                });
            }
        }
        Some("updateMessageContent") => {
            let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
            let message_id = val.get("message_id").and_then(|v| v.as_i64()).unwrap_or(0);
            if chat_id != 0
                && message_id != 0
                && let Some(content) = val.get("new_content")
            {
                events.push(TdEvent::MessageContentUpdated {
                    chat_id,
                    message_id,
                    patch: parse_content_patch(content),
                });
            }
        }
        Some("messageReadDateRead")
        | Some("messageReadDateUnread")
        | Some("messageReadDateTooOld")
        | Some("messageReadDateUserPrivacyRestricted")
        | Some("messageReadDateMyPrivacyRestricted") => {
            let extra = val.get("@extra").and_then(|v| v.as_str()).unwrap_or("");
            if let Some(rest) = extra.strip_prefix("readdate:") {
                let mut parts = rest.splitn(2, ':');
                let parsed = parts
                    .next()
                    .and_then(|s| s.parse::<i64>().ok())
                    .zip(parts.next().and_then(|s| s.parse::<i64>().ok()));
                if let Some((chat_id, message_id)) = parsed {
                    let ty = val.get("@type").and_then(|v| v.as_str()).unwrap_or("");
                    let text = match ty {
                        "messageReadDateRead" => {
                            let ts = val.get("read_date").and_then(|v| v.as_i64()).unwrap_or(0);
                            format!("Прочитано: {}", crate::format::format_date_time(ts))
                        }
                        "messageReadDateUnread" => "Ещё не прочитано".to_string(),
                        "messageReadDateTooOld" => {
                            "Слишком старое сообщение — статус прочтения недоступен".to_string()
                        }
                        "messageReadDateUserPrivacyRestricted" => {
                            "Собеседник скрыл статус прочтения".to_string()
                        }
                        "messageReadDateMyPrivacyRestricted" => {
                            "Вы скрыли статус прочтения в настройках приватности".to_string()
                        }
                        _ => "Статус прочтения недоступен".to_string(),
                    };
                    events.push(TdEvent::MessageReadDate {
                        chat_id,
                        message_id,
                        text,
                    });
                }
            }
        }
        Some("messageLinkInfo") => {
            let extra = val.get("@extra").and_then(|v| v.as_str()).unwrap_or("");
            if extra == "linkinfo" {
                let chat_id = val.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
                let message_id = val
                    .get("message")
                    .and_then(|m| m.get("id"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0);
                if chat_id != 0 {
                    events.push(TdEvent::MessageLinkInfo {
                        chat_id,
                        message_id,
                    });
                }
            }
        }
        _ => return false,
    }
    true
}

fn parse_json_i64(v: &Value) -> Option<i64> {
    v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse().ok()))
}

fn parse_forum_topic(val: &Value, chat_id: i64) -> Option<ForumTopicItem> {
    let info = val.get("info").unwrap_or(val);
    let cid = info.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(chat_id);
    let topic_id = info.get("forum_topic_id").and_then(|v| v.as_i64())? as i32;
    let icon = info.get("icon");
    let icon_color = icon
        .and_then(|i| i.get("color"))
        .and_then(|v| v.as_i64())
        .unwrap_or(0) as i32;
    let icon_emoji_id = icon
        .and_then(|i| i.get("custom_emoji_id"))
        .and_then(parse_json_i64)
        .unwrap_or(0);
    let last_msg = val.get("last_message").filter(|v| v.is_object());
    let (last_message, last_message_date, last_message_outgoing) = last_msg
        .map(|lm| {
            (
                extract_message_preview(lm),
                lm.get("date").and_then(|v| v.as_i64()).unwrap_or(0),
                lm.get("is_outgoing").and_then(|v| v.as_bool()).unwrap_or(false),
            )
        })
        .unwrap_or_default();
    let last_message_sender_id = last_msg
        .and_then(|lm| lm.get("sender_id"))
        .filter(|s| s.get("@type").and_then(|v| v.as_str()) == Some("messageSenderUser"))
        .and_then(|s| s.get("user_id"))
        .and_then(parse_json_i64);
    let last_message_entities = last_msg
        .map(|lm| {
            extract_message_entities(lm)
                .into_iter()
                .filter(|e| matches!(e.kind, crate::tdlib::EntityKind::CustomEmoji(_)))
                .collect()
        })
        .unwrap_or_default();
    let notif = ChatNotif::from_json(val.get("notification_settings").unwrap_or(&Value::Null));
    Some(ForumTopicItem {
        chat_id: cid,
        id: topic_id,
        name: info
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        icon_color,
        icon_emoji_id,
        is_general: info
            .get("is_general")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        is_closed: info
            .get("is_closed")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        is_pinned: val.get("is_pinned").and_then(|v| v.as_bool()).unwrap_or(false),
        order: val.get("order").and_then(parse_json_i64).unwrap_or(0),
        unread_count: val
            .get("unread_count")
            .and_then(|v| v.as_i64())
            .unwrap_or(0) as i32,
        unread_mention_count: val
            .get("unread_mention_count")
            .and_then(|v| v.as_i64())
            .unwrap_or(0) as i32,
        is_muted: notif.muted(),
        last_message,
        last_message_date,
        last_message_outgoing,
        last_message_sender_id,
        last_message_entities,
    })
}

fn extract_draft_text(val: &Value) -> String {
    let Some(content) = val.get("content") else {
        return String::new();
    };
    match content.get("@type").and_then(|v| v.as_str()) {
        Some("draftMessageContentText") => content
            .get("text")
            .and_then(|t| t.get("text"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        Some("draftMessageContentVoiceNote") => "Голосовое сообщение".into(),
        Some("draftMessageContentVideoNote") => "Видеосообщение".into(),
        _ => String::new(),
    }
}
