use super::*;

pub(crate) fn parse_update(val: &Value) -> Vec<TdEvent> {
    let mut events = Vec::new();
    match val.get("@type").and_then(|v| v.as_str()) {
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
                    Some("updateSupergroup") => {
                        if let Some(sg) = val.get("supergroup")
                            && let Some((supergroup_id, meta)) = parse_supergroup_meta(sg)
                        {
                            if let Some(ce_id) = sg
                                .get("emoji_status")
                                .and_then(extract_emoji_status_id)
                            {
                                events.push(TdEvent::GroupEmojiStatus {
                                    supergroup_id,
                                    custom_emoji_id: ce_id,
                                });
                            }
                            if let Some(arr) = sg
                                .get("usernames")
                                .and_then(|u| u.get("collectible_usernames"))
                                .and_then(|a| a.as_array())
                            {
                                let names: Vec<String> = arr
                                    .iter()
                                    .filter_map(|v| v.as_str().map(String::from))
                                    .collect();
                                if !names.is_empty() {
                                    events.push(TdEvent::CollectibleUsernames {
                                        is_user: false,
                                        id: supergroup_id,
                                        names,
                                    });
                                }
                            }
                            events.push(TdEvent::SupergroupMeta { supergroup_id, meta });
                        }
                    }
                    Some("updateTonWalletState") => {
                        if let Some(st) = val.get("state") {
                            let address = st
                                .get("address")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string();
                            let gram_amount = st
                                .get("gram_amount")
                                .and_then(|v| {
                                    v.as_i64()
                                        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                                })
                                .unwrap_or(0);
                            let is_being_created = st
                                .get("is_being_created")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false);
                            let is_backup_enabled = st
                                .get("is_backup_enabled")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false);
                            eprintln!("[TDLib] ton wallet state: addr={address} gram={gram_amount} creating={is_being_created} backup={is_backup_enabled}");
                            events.push(TdEvent::TonWalletState(WalletStateInfo {
                                address,
                                gram_amount,
                                is_being_created,
                                is_backup_enabled,
                            }));
                        }
                    }
                    Some("tonWalletTransactions") => {
                        let gram_amount = val
                            .get("gram_amount")
                            .and_then(|v| {
                                v.as_i64()
                                    .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                            })
                            .unwrap_or(0);
                        let mut txs = Vec::new();
                        if let Some(arr) = val.get("transactions").and_then(|v| v.as_array()) {
                            for tx in arr {
                                let id = tx
                                    .get("id")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                let date = tx.get("date").and_then(|v| v.as_i64()).unwrap_or(0);
                                let peer = tx
                                    .get("peer_domain")
                                    .and_then(|v| v.as_str())
                                    .filter(|s| !s.is_empty())
                                    .or_else(|| tx.get("peer_address").and_then(|v| v.as_str()))
                                    .unwrap_or("")
                                    .to_string();
                                let ty = tx.get("type");
                                let ty_name = ty
                                    .and_then(|t| t.get("@type"))
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("");
                                let amount = ty
                                    .and_then(|t| t.get("amount").or_else(|| t.get("price")))
                                    .and_then(|v| {
                                        v.as_i64()
                                            .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                                    })
                                    .unwrap_or(0);
                                let comment = ty
                                    .and_then(|t| t.get("comment"))
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                let kind = match ty_name {
                                    "tonWalletTransactionTypeTransfer" => "Перевод",
                                    "tonWalletTransactionTypeOnRampDeposit" => "Пополнение",
                                    "tonWalletTransactionTypeNftTransfer" => "Перевод NFT",
                                    "tonWalletTransactionTypeTelegramGiftTransfer" => "Подарок",
                                    "tonWalletTransactionTypeTelegramGiftPurchase" => "Покупка подарка",
                                    "tonWalletTransactionTypeTelegramGiftSale" => "Продажа подарка",
                                    "tonWalletTransactionTypeStakingDeposit" => "Стейкинг",
                                    "tonWalletTransactionTypeStakingWithdrawal" => "Вывод из стейкинга",
                                    _ => "Операция",
                                }
                                .to_string();
                                txs.push(WalletTxItem {
                                    id,
                                    date,
                                    peer,
                                    amount,
                                    kind,
                                    comment,
                                });
                            }
                        }
                        eprintln!("[TDLib] ton wallet txs: gram={gram_amount} count={}", txs.len());
                        events.push(TdEvent::TonWalletTransactions { gram_amount, txs });
                    }
                    Some("tonTransactions") => {
                        let gram_amount = val
                            .get("ton_amount")
                            .and_then(|v| {
                                v.as_i64()
                                    .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                            })
                            .unwrap_or(0);
                        eprintln!("[TDLib] tonTransactions: ton_amount={gram_amount}");
                        if gram_amount > 0 {
                            events.push(TdEvent::TonWalletTransactions {
                                gram_amount,
                                txs: Vec::new(),
                            });
                        }
                    }
                    Some("tonWalletStakingInfo") => {
                        let annual_rate = val
                            .get("annual_rate")
                            .and_then(|v| v.as_f64())
                            .unwrap_or(0.0);
                        let staked_amount = val
                            .get("staked_amount")
                            .and_then(|v| {
                                v.as_i64()
                                    .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                            })
                            .unwrap_or(0);
                        let expected_monthly = val
                            .get("expected_monthly_profit_amount")
                            .and_then(|v| {
                                v.as_i64()
                                    .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                            })
                            .unwrap_or(0);
                        let total_profit = val
                            .get("total_profit_amount")
                            .and_then(|v| {
                                v.as_i64()
                                    .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                            })
                            .unwrap_or(0);
                        events.push(TdEvent::TonWalletStaking(WalletStakingInfo {
                            annual_rate,
                            staked_amount,
                            expected_monthly,
                            total_profit,
                        }));
                    }
                    Some("tonNfts") => {
                        let mut nfts = Vec::new();
                        if let Some(arr) = val.get("nfts").and_then(|v| v.as_array()) {
                            for nft in arr {
                                let address = nft
                                    .get("address")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                let name = nft
                                    .get("name")
                                    .and_then(|v| v.as_str())
                                    .filter(|s| !s.is_empty())
                                    .or_else(|| {
                                        nft.get("gift")
                                            .and_then(|g| g.get("title"))
                                            .and_then(|v| v.as_str())
                                    })
                                    .unwrap_or("NFT")
                                    .to_string();
                                let description = nft
                                    .get("description")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                let thumb_file = nft
                                    .get("thumbnail")
                                    .and_then(|t| t.get("photo"))
                                    .or_else(|| nft.get("image").and_then(|t| t.get("photo")))
                                    .or_else(|| {
                                        nft.get("sticker")
                                            .and_then(|s| s.get("thumbnail"))
                                            .and_then(|t| t.get("file"))
                                    });
                                let (thumb_file_id, thumb_path, _) =
                                    thumb_file.map(extract_td_file).unwrap_or((None, None, None));
                                nfts.push(WalletNftItem {
                                    address,
                                    name,
                                    description,
                                    thumb_file_id,
                                    thumb_path,
                                });
                            }
                        }
                        events.push(TdEvent::TonWalletNfts(nfts));
                    }
                    Some("updateDefaultBackground") => {
                        if let Some(bg) = val.get("background") {
                            if let Some((file_id, path)) = parse_background_file(Some(bg)) {
                                eprintln!("[TDLib] default wallpaper: file_id={file_id}");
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
                    Some("updateScopeNotificationSettings") => {
                        if let Some(scope) = val
                            .get("scope")
                            .and_then(|s| s.get("@type"))
                            .and_then(|v| v.as_str())
                            .and_then(NotifScope::from_td_type)
                            && let Some(ns) = val.get("notification_settings")
                        {
                            events.push(TdEvent::ScopeNotif {
                                scope: scope.key().to_string(),
                                settings: parse_scope_notif(ns),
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
                    Some("updateUserPrivacySettingRules") => {
                        if let Some(kind) = val
                            .get("setting")
                            .and_then(|x| x.get("@type"))
                            .and_then(|v| v.as_str())
                            .and_then(PrivacyKind::from_td_type)
                            && let Some(rules) = val.get("rules")
                        {
                            events.push(TdEvent::Privacy {
                                setting: kind.key().to_string(),
                                mode: PrivacyMode::from_rules(rules),
                            });
                        }
                    }
                    Some("updateDefaultReactionType") => {
                        if let Some(rt) = val.get("reaction_type") {
                            let emoji = if rt.get("@type").and_then(|v| v.as_str())
                                == Some("reactionTypeEmoji")
                            {
                                rt.get("emoji")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string()
                            } else {
                                String::new()
                            };
                            if !emoji.is_empty() {
                                events.push(TdEvent::DefaultReaction(emoji));
                            }
                        }
                    }
                    Some("updateOption") => {
                        if let Some(name) = val.get("name").and_then(|v| v.as_str())
                            && let Some(v) = val.get("value")
                            && v.get("@type").and_then(|t| t.as_str()) == Some("optionValueBoolean")
                        {
                            events.push(TdEvent::BoolOption {
                                name: name.to_string(),
                                value: v.get("value").and_then(|x| x.as_bool()).unwrap_or(false),
                            });
                        }
                    }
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
                            if id != 0
                                && let Some((wp_fid, wp_path)) = chat
                                    .get("background")
                                    .and_then(|cb| parse_background_file(cb.get("background")))
                            {
                                eprintln!("[TDLib] chat wallpaper: chat={id} file_id={wp_fid}");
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

                            if id != 0 {
                                events.push(TdEvent::ChatUpdate(ChatSummary {
                                    is_channel,
                                    is_forum,
                                    permissions,
                                    notif,
                                    unread_mention_count,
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
                                if user
                                    .get("is_premium")
                                    .and_then(|v| v.as_bool())
                                    .unwrap_or(false)
                                {
                                    events.push(TdEvent::UserIsPremium {
                                        user_id,
                                        is_premium: true,
                                    });
                                }
                                if let Some(ce_id) = user
                                    .get("emoji_status")
                                    .and_then(extract_emoji_status_id)
                                {
                                    events.push(TdEvent::UserEmojiStatus {
                                        user_id,
                                        custom_emoji_id: ce_id,
                                    });
                                }
                                if let Some(es_type) = user
                                    .get("emoji_status")
                                    .and_then(|e| e.get("type"))
                                    .filter(|t| {
                                        t.get("@type").and_then(|v| v.as_str())
                                            == Some("emojiStatusTypeUpgradedGift")
                                    })
                                    && let Some(bc) = es_type.get("backdrop_colors")
                                {
                                    let center_rgb = bc
                                        .get("center_color")
                                        .and_then(|v| v.as_i64())
                                        .unwrap_or(0) as u32;
                                    let edge_rgb = bc
                                        .get("edge_color")
                                        .and_then(|v| v.as_i64())
                                        .unwrap_or(0) as u32;
                                    if center_rgb != 0 || edge_rgb != 0 {
                                        events.push(TdEvent::UserEmojiStatusBg {
                                            user_id,
                                            center_rgb,
                                            edge_rgb,
                                        });
                                    }
                                }
                                if let Some(arr) = user
                                    .get("usernames")
                                    .and_then(|u| u.get("collectible_usernames"))
                                    .and_then(|a| a.as_array())
                                {
                                    let names: Vec<String> = arr
                                        .iter()
                                        .filter_map(|v| v.as_str().map(String::from))
                                        .collect();
                                    if !names.is_empty() {
                                        events.push(TdEvent::CollectibleUsernames {
                                            is_user: true,
                                            id: user_id,
                                            names,
                                        });
                                    }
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
                            let personal_chat_id = val
                                .get("personal_chat_id")
                                .and_then(|v| v.as_i64())
                                .filter(|&id| id != 0);
                            let rating = val.get("rating").and_then(parse_user_rating);
                            let pending_rating =
                                val.get("pending_rating").and_then(parse_user_rating);
                            let pending_rating_date = val
                                .get("pending_rating_date")
                                .and_then(|v| v.as_i64())
                                .unwrap_or(0);
                            let ton_wallet_gram_amount = val
                                .get("ton_wallet_card")
                                .and_then(|w| w.get("gram_amount"))
                                .and_then(|v| {
                                    v.as_i64()
                                        .or_else(|| v.as_str().and_then(|s| s.parse::<i64>().ok()))
                                });
                            let ton_wallet_address = val
                                .get("ton_wallet_card")
                                .and_then(|w| w.get("address"))
                                .and_then(|v| v.as_str())
                                .filter(|s| !s.is_empty())
                                .map(String::from);
                            let bot_menu_button = val
                                .get("bot_info")
                                .and_then(|b| b.get("menu_button"))
                                .and_then(|mb| {
                                    let txt = mb.get("text").and_then(|v| v.as_str()).unwrap_or("");
                                    let url = mb.get("url").and_then(|v| v.as_str()).unwrap_or("");
                                    if !url.is_empty() {
                                        Some((
                                            if txt.is_empty() {
                                                "Открыть".to_string()
                                            } else {
                                                txt.to_string()
                                            },
                                            url.to_string(),
                                        ))
                                    } else {
                                        None
                                    }
                                });
                            let first_audio = val
                                .get("first_profile_audio")
                                .and_then(parse_profile_audio);
                            events.push(TdEvent::UserBio {
                                user_id,
                                bio: bio.clone(),
                            });
                            events.push(TdEvent::UserFullInfo {
                                user_id,
                                info: UserFullProfile {
                                    bio,
                                    birthdate,
                                    personal_chat_id,
                                    rating,
                                    pending_rating,
                                    pending_rating_date,
                                    ton_wallet_gram_amount,
                                    ton_wallet_address,
                                    first_audio,
                                    bot_menu_button,
                                },
                            });
                        }
                    }
                    Some("webAppInfo") => {
                        if let Some(url) = val
                            .get("url")
                            .and_then(|u| u.get("url"))
                            .and_then(|v| v.as_str())
                            .filter(|s| !s.is_empty())
                        {
                            events.push(TdEvent::WebAppOpened {
                                url: url.to_string(),
                            });
                        }
                    }
                    Some("audios") => {
                        if let Some(user_id) = val
                            .get("@extra")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.strip_prefix("paudios:"))
                            .and_then(|s| s.parse::<i64>().ok())
                        {
                            let audios = val
                                .get("audios")
                                .and_then(|a| a.as_array())
                                .map(|arr| {
                                    arr.iter().filter_map(parse_profile_audio).collect::<Vec<_>>()
                                })
                                .unwrap_or_default();
                            events.push(TdEvent::UserProfileAudios { user_id, audios });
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
                            let invite_link = val
                                .get("invite_link")
                                .and_then(|i| i.get("invite_link"))
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string();
                            let linked_chat_id = val
                                .get("linked_chat_id")
                                .and_then(|v| v.as_i64())
                                .filter(|&id| id != 0);
                            let slow_mode_delay = val
                                .get("slow_mode_delay")
                                .and_then(|v| v.as_i64())
                                .unwrap_or(0) as i32;
                            let admin_count = val
                                .get("administrator_count")
                                .and_then(|v| v.as_i64())
                                .unwrap_or(0) as i32;
                            let banned_count = val
                                .get("banned_count")
                                .and_then(|v| v.as_i64())
                                .unwrap_or(0) as i32;
                            let can_get_members = val
                                .get("can_get_members")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false);
                            let can_get_statistics = val
                                .get("can_get_statistics")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false);
                            let can_get_revenue_statistics = val
                                .get("can_get_revenue_statistics")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false);
                            events.push(TdEvent::GroupFullInfo {
                                chat_id,
                                info: GroupFullProfile {
                                    description,
                                    member_count,
                                    invite_link,
                                    linked_chat_id,
                                    slow_mode_delay,
                                    admin_count,
                                    banned_count,
                                    can_get_members,
                                    can_get_statistics,
                                    can_get_revenue_statistics,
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
                            let member_arr = val.get("members").and_then(|v| v.as_array());
                            let member_count = member_arr.map_or(0, |a| a.len() as i32);
                            let invite_link = val
                                .get("invite_link")
                                .and_then(|i| i.get("invite_link"))
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string();
                            events.push(TdEvent::GroupFullInfo {
                                chat_id,
                                info: GroupFullProfile {
                                    description,
                                    member_count,
                                    invite_link,
                                    linked_chat_id: None,
                                    slow_mode_delay: 0,
                                    admin_count: 0,
                                    banned_count: 0,
                                    can_get_members: true,
                                    can_get_statistics: false,
                                    can_get_revenue_statistics: false,
                                },
                            });
                            let members: Vec<GroupMemberItem> = member_arr
                                .map(|a| a.iter().filter_map(parse_member_item).collect())
                                .unwrap_or_default();
                            events.push(TdEvent::GroupMembers { chat_id, members });
                        }
                    }
                    Some("chatEvents") => {
                        if let Some(chat_id) = val
                            .get("@extra")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.strip_prefix("event_log:"))
                            .and_then(|s| s.parse::<i64>().ok())
                        {
                            let mut parsed = Vec::new();
                            if let Some(arr) = val.get("events").and_then(|v| v.as_array()) {
                                for ev in arr {
                                    let id = ev
                                        .get("id")
                                        .and_then(|v| {
                                            v.as_i64()
                                                .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                                        })
                                        .unwrap_or(0);
                                    let date =
                                        ev.get("date").and_then(|v| v.as_i64()).unwrap_or(0);
                                    let actor = ev.get("member_id");
                                    let actor_user_id = actor
                                        .filter(|s| {
                                            s.get("@type").and_then(|v| v.as_str())
                                                == Some("messageSenderUser")
                                        })
                                        .and_then(|s| s.get("user_id"))
                                        .and_then(|v| v.as_i64());
                                    let actor_chat_id = actor
                                        .filter(|s| {
                                            s.get("@type").and_then(|v| v.as_str())
                                                == Some("messageSenderChat")
                                        })
                                        .and_then(|s| s.get("chat_id"))
                                        .and_then(|v| v.as_i64());
                                    let act = ev.get("action");
                                    let act_ty = act
                                        .and_then(|a| a.get("@type"))
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("");
                                    let (summary, detail, is_system) = match act_ty {
                                        "chatEventMemberJoined"
                                        | "chatEventMemberJoinedByInviteLink"
                                        | "chatEventMemberJoinedByRequest" => (
                                            "теперь подписан(а) на канал".to_string(),
                                            String::new(),
                                            true,
                                        ),
                                        "chatEventMemberLeft" => (
                                            "покинул(а) канал".to_string(),
                                            String::new(),
                                            true,
                                        ),
                                        "chatEventMemberRestricted" => (
                                            "ограничил(а) / заблокировал(а) участника".to_string(),
                                            String::new(),
                                            false,
                                        ),
                                        "chatEventMemberPromoted" => (
                                            "изменил(а) права администратора".to_string(),
                                            String::new(),
                                            false,
                                        ),
                                        "chatEventMessageDeleted" => {
                                            let txt = act
                                                .and_then(|a| a.get("message"))
                                                .map(extract_message_preview)
                                                .unwrap_or_default();
                                            ("удалил(а) сообщение:".to_string(), txt, true)
                                        }
                                        "chatEventMessageEdited" => {
                                            let txt = act
                                                .and_then(|a| a.get("new_message"))
                                                .map(extract_message_preview)
                                                .unwrap_or_default();
                                            ("изменил(а) сообщение:".to_string(), txt, false)
                                        }
                                        "chatEventMessagePinned" => {
                                            let txt = act
                                                .and_then(|a| a.get("message"))
                                                .map(extract_message_preview)
                                                .unwrap_or_default();
                                            ("закрепил(а) сообщение:".to_string(), txt, true)
                                        }
                                        "chatEventMessageUnpinned" => (
                                            "открепил(а) сообщение".to_string(),
                                            String::new(),
                                            true,
                                        ),
                                        "chatEventTitleChanged" => {
                                            let t = act
                                                .and_then(|a| a.get("new_title"))
                                                .and_then(|v| v.as_str())
                                                .unwrap_or("")
                                                .to_string();
                                            ("изменил(а) название:".to_string(), t, true)
                                        }
                                        "chatEventDescriptionChanged" => {
                                            let d = act
                                                .and_then(|a| a.get("new_description"))
                                                .and_then(|v| v.as_str())
                                                .unwrap_or("")
                                                .to_string();
                                            ("изменил(а) описание:".to_string(), d, true)
                                        }
                                        other => (
                                            other.trim_start_matches("chatEvent").to_string(),
                                            String::new(),
                                            true,
                                        ),
                                    };
                                    parsed.push(ChatEventItem {
                                        id,
                                        date,
                                        actor_user_id,
                                        actor_chat_id,
                                        summary,
                                        detail,
                                        is_system,
                                    });
                                }
                            }
                            events.push(TdEvent::ChatEventLogLoaded {
                                chat_id,
                                events: parsed,
                            });
                        }
                    }
                    Some("chatStatisticsChannel") => {
                        if let Some(chat_id) = val
                            .get("@extra")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.strip_prefix("chat_stats:"))
                            .and_then(|s| s.parse::<i64>().ok())
                        {
                            let metric = |key: &str| -> StatMetric {
                                let m = val.get(key);
                                StatMetric {
                                    value: m
                                        .and_then(|o| o.get("value"))
                                        .and_then(|v| v.as_f64())
                                        .unwrap_or(0.0),
                                    prev: m
                                        .and_then(|o| o.get("previous_value"))
                                        .and_then(|v| v.as_f64())
                                        .unwrap_or(0.0),
                                    growth_pct: m
                                        .and_then(|o| o.get("growth_rate_percentage"))
                                        .and_then(|v| v.as_f64())
                                        .unwrap_or(0.0),
                                }
                            };
                            let period_start = val
                                .get("period")
                                .and_then(|p| p.get("start_date"))
                                .and_then(|v| v.as_i64())
                                .unwrap_or(0);
                            let period_end = val
                                .get("period")
                                .and_then(|p| p.get("end_date"))
                                .and_then(|v| v.as_i64())
                                .unwrap_or(0);
                            let stats = ChannelStats {
                                period_start,
                                period_end,
                                member_count: metric("member_count"),
                                mean_view_count: metric("mean_message_view_count"),
                                mean_share_count: metric("mean_message_share_count"),
                                mean_reaction_count: metric("mean_message_reaction_count"),
                                enabled_notifications_pct: val
                                    .get("enabled_notifications_percentage")
                                    .and_then(|v| v.as_f64())
                                    .unwrap_or(0.0),
                                member_graph: parse_stat_graph(
                                    val.get("member_count_graph"),
                                    false,
                                    false,
                                ),
                                join_graph: parse_stat_graph(val.get("join_graph"), false, false),
                                view_by_hour_graph: parse_stat_graph(
                                    val.get("view_count_by_hour_graph"),
                                    false,
                                    true,
                                ),
                                view_by_source_graph: parse_stat_graph(
                                    val.get("view_count_by_source_graph"),
                                    true,
                                    false,
                                ),
                            };
                            events.push(TdEvent::ChannelStatsLoaded { chat_id, stats });
                        }
                    }
                    Some("messageThreadInfo") => {
                        if let Some(rest) = val
                            .get("@extra")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.strip_prefix("thread:"))
                            && let Some((c_s, m_s)) = rest.split_once(':')
                            && let (Ok(chat_id), Ok(message_id)) =
                                (c_s.parse::<i64>(), m_s.parse::<i64>())
                        {
                            let thread_id = val
                                .get("message_thread_id")
                                .and_then(|v| v.as_i64())
                                .unwrap_or(message_id);
                            let thread_chat_id = val
                                .get("chat_id")
                                .and_then(|v| v.as_i64())
                                .unwrap_or(chat_id);
                            let messages = val
                                .get("messages")
                                .and_then(|v| v.as_array())
                                .map(|arr| arr.iter().filter_map(parse_message).collect())
                                .unwrap_or_default();
                            events.push(TdEvent::MessageThreadLoaded {
                                chat_id: thread_chat_id,
                                message_id,
                                thread_id,
                                messages,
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
                                    let parse_rarity_pm = |obj: Option<&Value>| -> i32 {
                                        obj.and_then(|o| o.get("rarity"))
                                            .and_then(|r| r.get("per_mille"))
                                            .and_then(|v| v.as_i64())
                                            .unwrap_or(0) as i32
                                    };
                                    let (
                                        title,
                                        star_count,
                                        number,
                                        is_upgraded,
                                        sticker,
                                        model_name,
                                        model_rarity_pm,
                                        backdrop_name,
                                        backdrop_rarity_pm,
                                        backdrop_center_rgb,
                                        backdrop_edge_rgb,
                                        symbol_name,
                                        symbol_rarity_pm,
                                        symbol_thumb_file_id,
                                        symbol_thumb_path,
                                        owner_address,
                                        owner_name,
                                        total_upgraded_count,
                                        max_upgraded_count,
                                        value_currency,
                                        value_amount,
                                    ) = if sent_type == Some("sentGiftUpgraded") {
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
                                        let model = g.and_then(|x| x.get("model"));
                                        let st = model.and_then(|m| m.get("sticker"));
                                        let m_name = model
                                            .and_then(|m| m.get("name"))
                                            .and_then(|v| v.as_str())
                                            .unwrap_or("")
                                            .to_string();
                                        let m_pm = parse_rarity_pm(model);
                                        let bd = g.and_then(|x| x.get("backdrop"));
                                        let bd_name = bd
                                            .and_then(|b| b.get("name"))
                                            .and_then(|v| v.as_str())
                                            .unwrap_or("")
                                            .to_string();
                                        let bd_pm = parse_rarity_pm(bd);
                                        let bd_colors = bd.and_then(|b| b.get("colors"));
                                        let bd_center = bd_colors
                                            .and_then(|c| c.get("center_color"))
                                            .and_then(|v| v.as_i64())
                                            .map(|n| (n as u32) & 0x00FF_FFFF);
                                        let bd_edge = bd_colors
                                            .and_then(|c| c.get("edge_color"))
                                            .and_then(|v| v.as_i64())
                                            .map(|n| (n as u32) & 0x00FF_FFFF);
                                        let sym = g.and_then(|x| x.get("symbol"));
                                        let sym_name = sym
                                            .and_then(|s| s.get("name"))
                                            .and_then(|v| v.as_str())
                                            .unwrap_or("")
                                            .to_string();
                                        let sym_pm = parse_rarity_pm(sym);
                                        let (sym_tfid, sym_tpath, _) = sym
                                            .and_then(|s| s.get("sticker"))
                                            .and_then(|s| s.get("thumbnail"))
                                            .and_then(|t| t.get("file"))
                                            .map(extract_td_file)
                                            .unwrap_or((None, None, None));
                                        let o_addr = g
                                            .and_then(|x| x.get("owner_address"))
                                            .and_then(|v| v.as_str())
                                            .unwrap_or("")
                                            .to_string();
                                        let o_name = g
                                            .and_then(|x| x.get("owner_name"))
                                            .and_then(|v| v.as_str())
                                            .unwrap_or("")
                                            .to_string();
                                        let total_u = g
                                            .and_then(|x| x.get("total_upgraded_count"))
                                            .and_then(|v| v.as_i64())
                                            .unwrap_or(0) as i32;
                                        let max_u = g
                                            .and_then(|x| x.get("max_upgraded_count"))
                                            .and_then(|v| v.as_i64())
                                            .unwrap_or(0) as i32;
                                        let v_cur = g
                                            .and_then(|x| x.get("value_currency"))
                                            .and_then(|v| v.as_str())
                                            .unwrap_or("")
                                            .to_string();
                                        let v_amt = g
                                            .and_then(|x| x.get("value_amount"))
                                            .and_then(|v| v.as_i64())
                                            .unwrap_or(0);
                                        (
                                            title, 0i64, num, true, st, m_name, m_pm, bd_name,
                                            bd_pm, bd_center, bd_edge, sym_name, sym_pm, sym_tfid,
                                            sym_tpath, o_addr, o_name, total_u, max_u, v_cur, v_amt,
                                        )
                                    } else {
                                        let g = sent.get("gift");
                                        let stars = g
                                            .and_then(|x| x.get("star_count"))
                                            .and_then(|v| v.as_i64())
                                            .unwrap_or(0);
                                        let st = g.and_then(|x| x.get("sticker"));
                                        (
                                            "Подарок".to_string(),
                                            stars,
                                            0i32,
                                            false,
                                            st,
                                            String::new(),
                                            0,
                                            String::new(),
                                            0,
                                            None,
                                            None,
                                            String::new(),
                                            0,
                                            None,
                                            None,
                                            String::new(),
                                            String::new(),
                                            0,
                                            0,
                                            String::new(),
                                            0,
                                        )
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
                                    let is_pinned = item
                                        .get("is_pinned")
                                        .and_then(|v| v.as_bool())
                                        .unwrap_or(false);
                                    gifts.push(GiftItem {
                                        title,
                                        emoji,
                                        star_count,
                                        number,
                                        is_upgraded,
                                        is_pinned,
                                        is_private,
                                        date,
                                        text,
                                        sender_user_id,
                                        sender_chat_id,
                                        sticker_file_id,
                                        sticker_path,
                                        thumb_file_id,
                                        thumb_path,
                                        model_name,
                                        model_rarity_pm,
                                        backdrop_name,
                                        backdrop_rarity_pm,
                                        backdrop_center_rgb,
                                        backdrop_edge_rgb,
                                        symbol_name,
                                        symbol_rarity_pm,
                                        symbol_thumb_file_id,
                                        symbol_thumb_path,
                                        owner_address,
                                        owner_name,
                                        total_upgraded_count,
                                        max_upgraded_count,
                                        value_currency,
                                        value_amount,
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
                    Some("userPrivacySettingRules") => {
                        if let Some(kind) = val
                            .get("@extra")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.strip_prefix("privacy:"))
                            .and_then(PrivacyKind::from_key)
                        {
                            events.push(TdEvent::Privacy {
                                setting: kind.key().to_string(),
                                mode: PrivacyMode::from_rules(val),
                            });
                        }
                    }
                    Some("readDatePrivacySettings") => {
                        if val.get("@extra").and_then(|v| v.as_str()) == Some("read_date") {
                            let show = val
                                .get("show_read_date")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(true);
                            events.push(TdEvent::ReadDatePrivacy(show));
                        }
                    }
                    Some("newChatPrivacySettings") => {
                        if val.get("@extra").and_then(|v| v.as_str()) == Some("new_chat") {
                            let allow = val
                                .get("allow_new_chats_from_unknown_users")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(true);
                            let paid = val
                                .get("incoming_paid_message_star_count")
                                .and_then(|v| v.as_i64())
                                .unwrap_or(0);
                            events.push(TdEvent::NewChatPrivacy {
                                allow_new_chats: allow,
                                paid_stars: paid,
                            });
                        }
                    }
                    Some("accountTtl") => {
                        if val.get("@extra").and_then(|v| v.as_str()) == Some("account_ttl") {
                            let days = val.get("days").and_then(|v| v.as_i64()).unwrap_or(0);
                            events.push(TdEvent::AccountTtl(days));
                        }
                    }
                    Some("sessions") => {
                        if val.get("@extra").and_then(|v| v.as_str()) == Some("sessions") {
                            let sessions = val
                                .get("sessions")
                                .and_then(|v| v.as_array())
                                .map(|arr| arr.iter().map(parse_session).collect())
                                .unwrap_or_default();
                            let ttl = val
                                .get("inactive_session_ttl_days")
                                .and_then(|v| v.as_i64())
                                .unwrap_or(180) as i32;
                            events.push(TdEvent::Sessions {
                                sessions,
                                inactive_ttl_days: ttl,
                            });
                        }
                    }
                    Some("archiveChatListSettings") => {
                        if val.get("@extra").and_then(|v| v.as_str()) == Some("archive") {
                            events.push(TdEvent::ArchiveSettings(parse_archive_settings(val)));
                        }
                    }
                    Some("messageAutoDeleteTime") => {
                        if val.get("@extra").and_then(|v| v.as_str()) == Some("auto_delete") {
                            let time = val.get("time").and_then(|v| v.as_i64()).unwrap_or(0);
                            events.push(TdEvent::DefaultAutoDelete(time));
                        }
                    }
                    Some("autoDownloadSettingsPresets") => {
                        if val.get("@extra").and_then(|v| v.as_str()) == Some("autodl") {
                            let presets = AutoDownloadPresets {
                                low: val.get("low").map(parse_auto_download).unwrap_or_default(),
                                medium: val
                                    .get("medium")
                                    .map(parse_auto_download)
                                    .unwrap_or_default(),
                                high: val.get("high").map(parse_auto_download).unwrap_or_default(),
                            };
                            events.push(TdEvent::AutoDownloadPresets(presets));
                        }
                    }
                    Some("optionValueBoolean") => {
                        if let Some(name) = val
                            .get("@extra")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.strip_prefix("opt:"))
                        {
                            let value = val.get("value").and_then(|v| v.as_bool()).unwrap_or(false);
                            events.push(TdEvent::BoolOption {
                                name: name.to_string(),
                                value,
                            });
                        }
                    }
                    Some("notificationSounds") => {
                        if val.get("@extra").and_then(|v| v.as_str()) == Some("sounds") {
                            let sounds = val
                                .get("notification_sounds")
                                .and_then(|v| v.as_array())
                                .map(|arr| {
                                    arr.iter()
                                        .map(|snd| SavedSound {
                                            id: snd.get("id").and_then(|v| v.as_i64()).unwrap_or(0),
                                            title: snd
                                                .get("title")
                                                .and_then(|v| v.as_str())
                                                .unwrap_or("")
                                                .to_string(),
                                        })
                                        .collect()
                                })
                                .unwrap_or_default();
                            events.push(TdEvent::SavedSounds(sounds));
                        }
                    }
                    Some("chat") => {
                        if val.get("@extra").and_then(|v| v.as_str()) == Some("openprofile")
                            && let Some(chat_id) = val.get("id").and_then(|v| v.as_i64())
                            && chat_id != 0
                        {
                            events.push(TdEvent::PublicChatResolved { chat_id });
                        }
                        if let Some(chat_id) = val
                            .get("@extra")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.strip_prefix("chatinfo:"))
                            .and_then(|s| s.parse::<i64>().ok())
                        {
                            if let Some(ns) = val.get("notification_settings") {
                                events.push(TdEvent::ChatNotifChanged {
                                    chat_id,
                                    notif: ChatNotif::from_json(ns),
                                });
                            }
                            if let Some(p) = val.get("permissions") {
                                events.push(TdEvent::ChatPermissionsChanged {
                                    chat_id,
                                    permissions: ChatPermissions::from_json(p),
                                });
                            }
                            if let Some(title) = val.get("title").and_then(|v| v.as_str())
                                && !title.is_empty()
                            {
                                events.push(TdEvent::ChatMetaChanged {
                                    chat_id,
                                    title: title.to_string(),
                                });
                            }
                        }
                    }
                    Some("supergroup") => {
                        if val.get("@extra").and_then(|v| v.as_str()).is_some()
                            && let Some((supergroup_id, meta)) = parse_supergroup_meta(val)
                        {
                            events.push(TdEvent::SupergroupMeta { supergroup_id, meta });
                        }
                    }
                    Some("chatMembers") => {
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
                    Some("scopeNotificationSettings") => {
                        if let Some(scope) = val
                            .get("@extra")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.strip_prefix("notif:"))
                            .and_then(NotifScope::from_key)
                        {
                            let settings = parse_scope_notif(val);
                            events.push(TdEvent::ScopeNotif { scope: scope.key().to_string(), settings });
                        }
                    }
                    Some("user") => {
                        let extra = val.get("@extra").and_then(|v| v.as_str());
                        if extra == Some("me")
                            && let Some(me) = parse_me(val)
                        {
                            events.push(TdEvent::Me(me));
                        } else if extra.is_some_and(|e| e.starts_with("mu:")) {
                            let user_id = val.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
                            let first = val
                                .get("first_name")
                                .and_then(|v| v.as_str())
                                .unwrap_or("");
                            let last = val
                                .get("last_name")
                                .and_then(|v| v.as_str())
                                .unwrap_or("");
                            let name = format!("{first} {last}").trim().to_string();
                            let username = active_username(val).unwrap_or_default();
                            let phone = val
                                .get("phone_number")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string();
                            if user_id != 0 {
                                events.push(TdEvent::UserIdentity {
                                    user_id,
                                    name,
                                    username,
                                    phone,
                                });
                            }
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
                    Some("ok") => {
                        let extra = val.get("@extra").and_then(|v| v.as_str());
                        if extra.is_some_and(is_settings_save_extra) {
                            let msg = match extra {
                                Some("logout") => "Выход…",
                                Some("delete_account") => "Аккаунт удалён",
                                _ => "Сохранено",
                            };
                            events.push(TdEvent::AccountStatus(msg.into()));
                        }
                        if matches!(extra, Some("term_session" | "term_others")) {
                            events.push(TdEvent::SessionsRefresh);
                        }
                        if extra == Some("setProfilePhoto") {
                            events.push(TdEvent::MeRefresh);
                        }
                        if let Some(scope) = extra.and_then(|s| s.strip_prefix("notif_set:")) {
                            events.push(TdEvent::ScopeNotifSaved(scope.to_string()));
                        }
                        if is_chat_manage_extra(extra) {
                            events.push(TdEvent::ChatSettingsStatus("Сохранено".into()));
                        }
                        if let Some(cid) = extra
                            .and_then(|x| x.strip_prefix("join:").or_else(|| x.strip_prefix("leave:")))
                            .and_then(|s| s.parse::<i64>().ok())
                        {
                            events.push(TdEvent::ChatMembershipRefresh(cid));
                            events.push(TdEvent::ChatSettingsStatus("Готово".into()));
                        }
                    }
                    Some("error") => {
                        let code = val.get("code").and_then(|v| v.as_i64()).unwrap_or(0);
                        let extra = val.get("@extra").and_then(|v| v.as_str());
                        let is_load_chats_end = code == 404 && extra == Some("loadChats");
                        if let Some(emoji) =
                            extra.and_then(|s| s.strip_prefix("anim_emoji:"))
                        {
                            if code == 404 {
                                events.push(TdEvent::AnimatedEmojiMissing(emoji.to_string()));
                            }
                        } else if !is_load_chats_end {
                            let is_account_save = extra.is_some_and(is_settings_save_extra);
                            let msg = val
                                .get("message")
                                .and_then(|v| v.as_str())
                                .unwrap_or("TDLib error")
                                .to_string();
                            eprintln!("[TDLib] error: {msg}");
                            if extra == Some("openprofile") {
                                events.push(TdEvent::ProfileResolveFailed { message: msg.clone() });
                            }
                            if matches!(extra, Some("logout" | "delete_account")) {
                                events.push(TdEvent::AuthActionFailed);
                            }
                            if is_chat_manage_extra(extra)
                                || extra.is_some_and(|x| {
                                    x.starts_with("join:") || x.starts_with("leave:")
                                })
                            {
                                events.push(TdEvent::ChatSettingsStatus(format!("Ошибка: {msg}")));
                            } else if is_account_save {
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
            | "archive_set"
            | "auto_delete_set"
            | "default_reaction_set"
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
        app_name,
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
