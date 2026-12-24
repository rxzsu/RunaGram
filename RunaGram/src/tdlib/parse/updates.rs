use super::*;

pub(crate) fn parse_update(val: &Value) -> Vec<TdEvent> {
    let mut events = Vec::new();
    match val.get("@type").and_then(|v| v.as_str()) {
                    Some("updateConnectionState") => {
                        if let Some(st) = val
                            .get("state")
                            .and_then(|s| s.get("@type"))
                            .and_then(|t| t.as_str())
                            .and_then(ConnectionStatus::from_td_type)
                        {
                            events.push(TdEvent::ConnectionState(st));
                        }
                    }
                    Some("updateNewChat") => {
                        if let Some(chat) = val.get("chat") {
                            let id = chat.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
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

                            if id != 0 {
                                events.push(TdEvent::ChatUpdate(ChatSummary {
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
                    Some("updateFile") => {
                        if let Some(file) = val.get("file") {
                            let file_id = file.get("id").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                            if let Some(local) = file.get("local") {
                                let done = local
                                    .get("is_downloading_completed")
                                    .and_then(|v| v.as_bool())
                                    .unwrap_or(false);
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
                    Some("updateUser") => {
                        if let Some(user) = val.get("user") {
                            let user_id = user.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
                            if user_id != 0 {
                                if let Some(st) = user.get("status") {
                                    events.push(TdEvent::UserStatus {
                                        user_id,
                                        status: format_user_status(st),
                                    });
                                }
                                let first = user
                                    .get("first_name")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("");
                                let last = user
                                    .get("last_name")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("");
                                let name = format!("{first} {last}").trim().to_string();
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
                                if !name.is_empty() || !username.is_empty() || !phone.is_empty() {
                                    events.push(TdEvent::UserIdentity {
                                        user_id,
                                        name,
                                        username,
                                        phone,
                                    });
                                }
                            }
                        }
                    }
                    Some("updateUserStatus") => {
                        let user_id = val.get("user_id").and_then(|v| v.as_i64()).unwrap_or(0);
                        if user_id != 0
                            && let Some(st) = val.get("status") {
                                events.push(TdEvent::UserStatus {
                                    user_id,
                                    status: format_user_status(st),
                                });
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
                            let folder_id = match list_type {
                                Some("chatListMain") => Some(None),
                                Some("chatListFolder") => list
                                    .and_then(|l| l.get("chat_folder_id"))
                                    .and_then(|v| v.as_i64())
                                    .map(|n| Some(n as i32)),
                                _ => None,
                            };
                            if let Some(folder_id) = folder_id {
                                let order = pos
                                    .get("order")
                                    .and_then(|o| o.as_str())
                                    .and_then(|s| s.parse::<i64>().ok())
                                    .unwrap_or(0);
                                let is_pinned = pos
                                    .get("is_pinned")
                                    .and_then(|v| v.as_bool())
                                    .unwrap_or(false);
                                events.push(TdEvent::ChatPosition {
                                    chat_id,
                                    folder_id,
                                    order,
                                    is_pinned,
                                });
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
                                        events.push(TdEvent::ChatPosition {
                                            chat_id,
                                            folder_id: Some(fid),
                                            order: f_order,
                                            is_pinned: f_pinned,
                                        });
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
                    Some("userFullInfo") => {
                        if let Some(user_id) = val
                            .get("@extra")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.strip_prefix("bio:"))
                            .and_then(|s| s.parse::<i64>().ok())
                        {
                            let bio = val
                                .get("bio")
                                .and_then(|b| b.get("text"))
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string();
                            let birthdate = val
                                .get("birthdate")
                                .map(|b| {
                                    let d = b.get("day").and_then(|v| v.as_i64()).unwrap_or(0);
                                    let m = b.get("month").and_then(|v| v.as_i64()).unwrap_or(0);
                                    let y = b.get("year").and_then(|v| v.as_i64()).unwrap_or(0);
                                    if d > 0 && m > 0 {
                                        if y > 0 {
                                            format!("{d:02}.{m:02}.{y}")
                                        } else {
                                            format!("{d:02}.{m:02}")
                                        }
                                    } else {
                                        String::new()
                                    }
                                })
                                .unwrap_or_default();
                            events.push(TdEvent::UserBio {
                                user_id,
                                bio: bio.clone(),
                            });
                            events.push(TdEvent::UserFullInfo {
                                user_id,
                                info: UserFullProfile { bio, birthdate },
                            });
                        }
                    }
                    Some("supergroupFullInfo") => {
                        if let Some(chat_id) = val
                            .get("@extra")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.strip_prefix("sginfo:"))
                            .and_then(|s| s.parse::<i64>().ok())
                        {
                            let description = val
                                .get("description")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string();
                            let member_count = val
                                .get("member_count")
                                .and_then(|v| v.as_i64())
                                .unwrap_or(0) as i32;
                            events.push(TdEvent::GroupFullInfo {
                                chat_id,
                                info: GroupFullProfile {
                                    description,
                                    member_count,
                                },
                            });
                        }
                    }
                    Some("basicGroupFullInfo") => {
                        if let Some(chat_id) = val
                            .get("@extra")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.strip_prefix("bginfo:"))
                            .and_then(|s| s.parse::<i64>().ok())
                        {
                            let description = val
                                .get("description")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string();
                            let member_count = val
                                .get("members")
                                .and_then(|v| v.as_array())
                                .map_or(0, |a| a.len() as i32);
                            events.push(TdEvent::GroupFullInfo {
                                chat_id,
                                info: GroupFullProfile {
                                    description,
                                    member_count,
                                },
                            });
                        }
                    }
                    Some("receivedGifts") => {
                        if let Some(owner_chat_id) = val
                            .get("@extra")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.strip_prefix("gifts:"))
                            .and_then(|s| s.parse::<i64>().ok())
                        {
                            let total_count = val
                                .get("total_count")
                                .and_then(|v| v.as_i64())
                                .unwrap_or(0) as i32;
                            let mut gifts = Vec::new();
                            if let Some(arr) = val.get("gifts").and_then(|v| v.as_array()) {
                                for item in arr {
                                    let Some(sent) = item.get("gift") else {
                                        continue;
                                    };
                                    let sent_type = sent.get("@type").and_then(|v| v.as_str());
                                    let (title, star_count, number, is_upgraded, sticker) =
                                        if sent_type == Some("sentGiftUpgraded") {
                                            let g = sent.get("gift");
                                            let title = g
                                                .and_then(|x| x.get("title"))
                                                .and_then(|v| v.as_str())
                                                .unwrap_or("Подарок")
                                                .to_string();
                                            let num = g
                                                .and_then(|x| x.get("number"))
                                                .and_then(|v| v.as_i64())
                                                .unwrap_or(0) as i32;
                                            let st = g
                                                .and_then(|x| x.get("model"))
                                                .and_then(|m| m.get("sticker"));
                                            (title, 0i64, num, true, st)
                                        } else {
                                            let g = sent.get("gift");
                                            let stars = g
                                                .and_then(|x| x.get("star_count"))
                                                .and_then(|v| v.as_i64())
                                                .unwrap_or(0);
                                            let st = g.and_then(|x| x.get("sticker"));
                                            ("Подарок".to_string(), stars, 0i32, false, st)
                                        };
                                    let emoji = sticker
                                        .and_then(|s| s.get("emoji"))
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("🎁")
                                        .to_string();
                                    let (sticker_file_id, sticker_path, _) = sticker
                                        .and_then(|s| s.get("sticker"))
                                        .map(extract_td_file)
                                        .unwrap_or((None, None, None));
                                    let thumb_obj = sticker
                                        .and_then(|s| s.get("thumbnail"))
                                        .filter(|t| {
                                            matches!(
                                                t.get("format")
                                                    .and_then(|f| f.get("@type"))
                                                    .and_then(|v| v.as_str()),
                                                Some(
                                                    "thumbnailFormatWebp"
                                                        | "thumbnailFormatPng"
                                                        | "thumbnailFormatJpeg"
                                                )
                                            )
                                        });
                                    let (thumb_file_id, thumb_path, _) = thumb_obj
                                        .and_then(|t| t.get("file"))
                                        .map(extract_td_file)
                                        .unwrap_or((None, None, None));
                                    let is_private = item
                                        .get("is_private")
                                        .and_then(|v| v.as_bool())
                                        .unwrap_or(false);
                                    let date = item
                                        .get("date")
                                        .and_then(|v| v.as_i64())
                                        .unwrap_or(0);
                                    let text = item
                                        .get("text")
                                        .and_then(|t| t.get("text"))
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("")
                                        .to_string();
                                    let sender = item.get("sender_id");
                                    let sender_user_id = sender
                                        .filter(|s| {
                                            s.get("@type").and_then(|v| v.as_str())
                                                == Some("messageSenderUser")
                                        })
                                        .and_then(|s| s.get("user_id"))
                                        .and_then(|v| v.as_i64());
                                    let sender_chat_id = sender
                                        .filter(|s| {
                                            s.get("@type").and_then(|v| v.as_str())
                                                == Some("messageSenderChat")
                                        })
                                        .and_then(|s| s.get("chat_id"))
                                        .and_then(|v| v.as_i64());
                                    gifts.push(GiftItem {
                                        title,
                                        emoji,
                                        star_count,
                                        number,
                                        is_upgraded,
                                        is_private,
                                        date,
                                        text,
                                        sender_user_id,
                                        sender_chat_id,
                                        sticker_file_id,
                                        sticker_path,
                                        thumb_file_id,
                                        thumb_path,
                                    });
                                }
                            }
                            events.push(TdEvent::ReceivedGifts {
                                owner_chat_id,
                                total_count,
                                gifts,
                            });
                        }
                    }
                    Some("message") => {
                        if let Some(chat_id) = val
                            .get("@extra")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.strip_prefix("pin:"))
                            .and_then(|s| s.parse::<i64>().ok())
                            && let Some(msg) = parse_message(&val) {
                                events.push(TdEvent::PinnedMessage {
                                    chat_id,
                                    message: msg,
                                });
                            }
                    }
                    Some("messages") => {
                        let extra_chat_id = val
                            .get("@extra")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.strip_prefix("hist:"))
                            .and_then(|s| s.parse::<i64>().ok());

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

                        let chat_id = extra_chat_id
                            .or_else(|| list.first().map(|m| m.chat_id))
                            .unwrap_or(0);
                        if chat_id != 0 {
                            events.push(TdEvent::MessagesLoaded {
                                chat_id,
                                is_empty: list.is_empty(),
                                messages: list,
                            });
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
                    Some("chats") => {
                        if val.get("@extra").and_then(|v| v.as_str()) == Some("search_public") {
                            let chat_ids = val
                                .get("chat_ids")
                                .and_then(|v| v.as_array())
                                .map(|arr| arr.iter().filter_map(|v| v.as_i64()).collect())
                                .unwrap_or_default();
                            events.push(TdEvent::PublicChatsFound { chat_ids });
                        }
                    }
                    Some("scopeNotificationSettings") => {
                        if let Some(scope) = val
                            .get("@extra")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.strip_prefix("notif:"))
                            .map(str::to_string)
                        {
                            let settings = ScopeNotif {
                                mute_for: val.get("mute_for").and_then(|v| v.as_i64()).unwrap_or(0),
                                sound_id: val.get("sound_id").and_then(|v| v.as_i64()).unwrap_or(0),
                                show_preview: val
                                    .get("show_preview")
                                    .and_then(|v| v.as_bool())
                                    .unwrap_or(true),
                                use_default_mute_stories: val
                                    .get("use_default_mute_stories")
                                    .and_then(|v| v.as_bool())
                                    .unwrap_or(false),
                                mute_stories: val
                                    .get("mute_stories")
                                    .and_then(|v| v.as_bool())
                                    .unwrap_or(false),
                                story_sound_id: val
                                    .get("story_sound_id")
                                    .and_then(|v| v.as_i64())
                                    .unwrap_or(0),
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
                            };
                            events.push(TdEvent::ScopeNotif { scope, settings });
                        }
                    }
                    Some("user") => {
                        if val.get("@extra").and_then(|v| v.as_str()) == Some("me")
                            && let Some(me) = parse_me(val)
                        {
                            events.push(TdEvent::Me(me));
                        }
                    }
                    Some("proxies") => {
                        if val.get("@extra").and_then(|v| v.as_str()) == Some("proxies") {
                            let active = val
                                .get("proxies")
                                .and_then(|p| p.as_array())
                                .and_then(|arr| {
                                    arr.iter().find(|p| {
                                        p.get("is_enabled")
                                            .and_then(|v| v.as_bool())
                                            .unwrap_or(false)
                                    })
                                })
                                .and_then(|p| p.get("proxy"))
                                .map(|proxy| {
                                    let label = match proxy
                                        .get("type")
                                        .and_then(|t| t.get("@type"))
                                        .and_then(|v| v.as_str())
                                    {
                                        Some("proxyTypeHttp") => "HTTP",
                                        Some("proxyTypeMtproto") => "MTProto",
                                        _ => "SOCKS5",
                                    };
                                    let server =
                                        proxy.get("server").and_then(|v| v.as_str()).unwrap_or("");
                                    let port =
                                        proxy.get("port").and_then(|v| v.as_i64()).unwrap_or(0);
                                    format!("{label} {server}:{port}")
                                });
                            events.push(TdEvent::ProxyActive(active));
                        }
                    }
                    Some("ok") => {
                        let extra = val.get("@extra").and_then(|v| v.as_str());
                        if matches!(extra, Some("setName" | "setBio" | "setUsername")) {
                            events.push(TdEvent::AccountStatus("Сохранено".into()));
                        }
                        if let Some(scope) = extra.and_then(|s| s.strip_prefix("notif_set:")) {
                            events.push(TdEvent::ScopeNotifSaved(scope.to_string()));
                        }
                    }
                    Some("error") => {
                        let code = val.get("code").and_then(|v| v.as_i64()).unwrap_or(0);
                        let extra = val.get("@extra").and_then(|v| v.as_str());
                        let is_load_chats_end = code == 404 && extra == Some("loadChats");
                        let is_account_save =
                            matches!(extra, Some("setName" | "setBio" | "setUsername"));
                        if !is_load_chats_end {
                            let msg = val
                                .get("message")
                                .and_then(|v| v.as_str())
                                .unwrap_or("TDLib error")
                                .to_string();
                            eprintln!("[TDLib] error: {msg}");
                            if is_account_save {
                                events.push(TdEvent::AccountStatus(format!("Ошибка: {msg}")));
                            } else {
                                events.push(TdEvent::Error(msg));
                            }
                        }
                    }
        _ => {}
    }
    events
}
