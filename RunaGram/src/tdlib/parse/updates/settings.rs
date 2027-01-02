use super::*;

pub(super) fn handle(val: &Value, events: &mut Vec<TdEvent>) -> bool {
    match val.get("@type").and_then(|v| v.as_str()) {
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
                events.push(TdEvent::PrivacyExceptionsLoaded {
                    setting: kind.key().to_string(),
                    exceptions: PrivacyExceptions::from_rules(rules),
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
            {
                match v.get("@type").and_then(|t| t.as_str()) {
                    Some("optionValueBoolean") => {
                        events.push(TdEvent::BoolOption {
                            name: name.to_string(),
                            value: v.get("value").and_then(|x| x.as_bool()).unwrap_or(false),
                        });
                    }
                    Some("optionValueString") => {
                        events.push(TdEvent::StringOption {
                            name: name.to_string(),
                            value: v
                                .get("value")
                                .and_then(|x| x.as_str())
                                .unwrap_or("")
                                .to_string(),
                        });
                    }
                    _ => {}
                }
            }
        }
        Some("updateReactionNotificationSettings") => {
            if let Some(ns) = val.get("notification_settings") {
                let msg_src = ns
                    .get("message_reaction_source")
                    .and_then(|x| x.get("@type"))
                    .and_then(|v| v.as_str())
                    .map(ReactionNotifSource::from_td_type)
                    .unwrap_or_default();
                let story_src = ns
                    .get("story_reaction_source")
                    .and_then(|x| x.get("@type"))
                    .and_then(|v| v.as_str())
                    .map(ReactionNotifSource::from_td_type)
                    .unwrap_or_default();
                let poll_src = ns
                    .get("poll_vote_source")
                    .and_then(|x| x.get("@type"))
                    .and_then(|v| v.as_str())
                    .map(ReactionNotifSource::from_td_type)
                    .unwrap_or_default();
                let sound_id = ns.get("sound_id").and_then(|v| v.as_i64()).unwrap_or(-1);
                let show_preview = ns
                    .get("show_preview")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(true);
                events.push(TdEvent::ReactionNotifSettings(ReactionNotifSettings {
                    message_reaction_source: msg_src,
                    story_reaction_source: story_src,
                    poll_vote_source: poll_src,
                    sound_id,
                    show_preview,
                }));
            }
        }
        Some("localizationTargetInfo") => {
            let mut packs = Vec::new();
            if let Some(arr) = val.get("language_packs").and_then(|v| v.as_array()) {
                for p in arr {
                    let id = p.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    if id.is_empty() {
                        continue;
                    }
                    let name = p.get("name").and_then(|v| v.as_str()).unwrap_or(&id).to_string();
                    let native_name = p
                        .get("native_name")
                        .and_then(|v| v.as_str())
                        .unwrap_or(&name)
                        .to_string();
                    let is_official = p.get("is_official").and_then(|v| v.as_bool()).unwrap_or(false);
                    let is_installed = p.get("is_installed").and_then(|v| v.as_bool()).unwrap_or(false);
                    packs.push(LanguagePackItem {
                        id,
                        name,
                        native_name,
                        is_official,
                        is_installed,
                    });
                }
            }
            events.push(TdEvent::LanguagePacksLoaded(packs));
        }
        Some("languagePackStrings") | Some("updateLanguagePackStrings") => {
            let mut entries = Vec::new();
            if let Some(arr) = val.get("strings").and_then(|v| v.as_array()) {
                for item in arr {
                    let Some(key) = item.get("key").and_then(|v| v.as_str()) else {
                        continue;
                    };
                    let val_obj = item.get("value").unwrap_or(&Value::Null);
                    let text = match val_obj.get("@type").and_then(|v| v.as_str()) {
                        Some("languagePackStringValueOrdinary") => val_obj
                            .get("value")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        Some("languagePackStringValuePluralized") => val_obj
                            .get("other_value")
                            .or_else(|| val_obj.get("one_value"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        _ => String::new(),
                    };
                    entries.push((key.to_string(), text));
                }
            }
            if !entries.is_empty() {
                events.push(TdEvent::LanguagePackStringsLoaded(entries));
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
                events.push(TdEvent::PrivacyExceptionsLoaded {
                    setting: kind.key().to_string(),
                    exceptions: PrivacyExceptions::from_rules(val),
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
        Some("autosaveSettings") => {
            if val.get("@extra").and_then(|v| v.as_str()) == Some("autosave") {
                let parse_scope = |v: &Value| ScopeAutosave {
                    autosave_photos: v
                        .get("autosave_photos")
                        .and_then(|x| x.as_bool())
                        .unwrap_or(false),
                    autosave_videos: v
                        .get("autosave_videos")
                        .and_then(|x| x.as_bool())
                        .unwrap_or(false),
                    max_video_file_size: v
                        .get("max_video_file_size")
                        .and_then(|x| x.as_i64())
                        .unwrap_or(0),
                };
                let exceptions_count = val
                    .get("exceptions")
                    .and_then(|v| v.as_array())
                    .map(|a| a.len())
                    .unwrap_or(0);
                events.push(TdEvent::AutosaveSettings(AutosaveSettings {
                    private_chat_settings: val
                        .get("private_chat_settings")
                        .map(parse_scope)
                        .unwrap_or_default(),
                    group_settings: val
                        .get("group_settings")
                        .map(parse_scope)
                        .unwrap_or_default(),
                    channel_settings: val
                        .get("channel_settings")
                        .map(parse_scope)
                        .unwrap_or_default(),
                    exceptions_count,
                }));
            }
        }
        Some("networkStatistics") => {
            if val.get("@extra").and_then(|v| v.as_str()) == Some("net_stats") {
                let since_date = val.get("since_date").and_then(|v| v.as_i64()).unwrap_or(0);
                let mut sent_bytes: i64 = 0;
                let mut received_bytes: i64 = 0;
                let mut call_duration_secs: f64 = 0.0;
                if let Some(entries) = val.get("entries").and_then(|v| v.as_array()) {
                    for e in entries {
                        sent_bytes += e.get("sent_bytes").and_then(|v| v.as_i64()).unwrap_or(0);
                        received_bytes += e
                            .get("received_bytes")
                            .and_then(|v| v.as_i64())
                            .unwrap_or(0);
                        if e.get("@type").and_then(|v| v.as_str())
                            == Some("networkStatisticsEntryCall")
                        {
                            call_duration_secs += e
                                .get("duration")
                                .and_then(|v| v.as_f64())
                                .unwrap_or(0.0);
                        }
                    }
                }
                events.push(TdEvent::NetworkStats(NetworkStats {
                    since_date,
                    sent_bytes,
                    received_bytes,
                    call_duration_secs,
                }));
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
        Some("proxies") => {
            if val.get("@extra").and_then(|v| v.as_str()) == Some("proxies") {
                let active_entry = val
                    .get("proxies")
                    .and_then(|p| p.as_array())
                    .and_then(|arr| {
                        arr.iter().find(|p| {
                            p.get("is_enabled")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false)
                        })
                    });
                let active_id = active_entry
                    .and_then(|p| p.get("id"))
                    .and_then(|v| v.as_i64())
                    .map(|v| v as i32);
                let active = active_entry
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
                events.push(TdEvent::ProxyActive {
                    label: active,
                    id: active_id,
                });
            }
        }
        Some("messageSenders") => {
            if val.get("@extra").and_then(|v| v.as_str()) == Some("blocked_senders") {
                let mut senders = Vec::new();
                if let Some(arr) = val.get("senders").and_then(|v| v.as_array()) {
                    for item in arr {
                        let ty = item.get("@type").and_then(|v| v.as_str());
                        let (is_user, id) = match ty {
                            Some("messageSenderUser") => (
                                true,
                                item.get("user_id").and_then(|v| v.as_i64()).unwrap_or(0),
                            ),
                            Some("messageSenderChat") => (
                                false,
                                item.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0),
                            ),
                            _ => continue,
                        };
                        if id != 0 {
                            senders.push(BlockedSenderInfo { is_user, id });
                        }
                    }
                }
                events.push(TdEvent::BlockedSendersLoaded(senders));
            }
        }
        Some("chatFolder") => {
            if let Some(id) = val
                .get("@extra")
                .and_then(|v| v.as_str())
                .and_then(|s| s.strip_prefix("folder_get:"))
                .and_then(|s| s.parse::<i32>().ok())
            {
                let title = val
                    .get("name")
                    .and_then(|n| n.get("text"))
                    .and_then(|t| t.get("text"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let ids = |k: &str| -> Vec<i64> {
                    val.get(k)
                        .and_then(|v| v.as_array())
                        .map(|a| a.iter().filter_map(|x| x.as_i64()).collect())
                        .unwrap_or_default()
                };
                events.push(TdEvent::ChatFolderLoaded(ChatFolderEdit {
                    id,
                    title,
                    include_contacts: val.get("include_contacts").and_then(|v| v.as_bool()).unwrap_or(false),
                    include_non_contacts: val.get("include_non_contacts").and_then(|v| v.as_bool()).unwrap_or(false),
                    include_groups: val.get("include_groups").and_then(|v| v.as_bool()).unwrap_or(false),
                    include_channels: val.get("include_channels").and_then(|v| v.as_bool()).unwrap_or(false),
                    include_bots: val.get("include_bots").and_then(|v| v.as_bool()).unwrap_or(false),
                    exclude_muted: val.get("exclude_muted").and_then(|v| v.as_bool()).unwrap_or(false),
                    exclude_read: val.get("exclude_read").and_then(|v| v.as_bool()).unwrap_or(false),
                    exclude_archived: val.get("exclude_archived").and_then(|v| v.as_bool()).unwrap_or(true),
                    is_shareable: val.get("is_shareable").and_then(|v| v.as_bool()).unwrap_or(false),
                    pinned_chat_ids: ids("pinned_chat_ids"),
                    included_chat_ids: ids("included_chat_ids"),
                    excluded_chat_ids: ids("excluded_chat_ids"),
                }));
            }
        }
        Some("chatFolderInviteLinks") => {
            if let Some(folder_id) = val
                .get("@extra")
                .and_then(|v| v.as_str())
                .and_then(|s| s.strip_prefix("folder_links:"))
                .and_then(|s| s.parse::<i32>().ok())
            {
                let links = val
                    .get("invite_links")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .map(|l| ChatFolderInviteLinkItem {
                                name: l.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                                invite_link: l.get("invite_link").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                                chat_count: l.get("chat_ids").and_then(|v| v.as_array()).map(|a| a.len()).unwrap_or(0),
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                events.push(TdEvent::ChatFolderInviteLinksLoaded { folder_id, links });
            }
        }
        Some("chatFolderInviteLink") => {
            if let Some(folder_id) = val
                .get("@extra")
                .and_then(|v| v.as_str())
                .and_then(|s| s.strip_prefix("folder_link_new:"))
                .and_then(|s| s.parse::<i32>().ok())
            {
                let link = ChatFolderInviteLinkItem {
                    name: val.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    invite_link: val.get("invite_link").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    chat_count: val.get("chat_ids").and_then(|v| v.as_array()).map(|a| a.len()).unwrap_or(0),
                };
                events.push(TdEvent::ChatFolderInviteLinkCreated { folder_id, link });
            }
        }
        Some("businessChatLinks") => {
            let links = val
                .get("links")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .map(|l| BusinessChatLinkItem {
                            link: l.get("link").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                            text: l
                                .get("text")
                                .and_then(|t| t.get("text"))
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            title: l.get("title").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                            view_count: l.get("view_count").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                        })
                        .collect()
                })
                .unwrap_or_default();
            events.push(TdEvent::BusinessChatLinksLoaded(links));
        }
        Some("connectedWebsites") => {
            if val.get("@extra").and_then(|v| v.as_str()) == Some("connected_websites") {
                let mut websites = Vec::new();
                if let Some(arr) = val.get("websites").and_then(|v| v.as_array()) {
                    for w in arr {
                        let Some(id) = w.get("id").and_then(|v| v.as_i64()) else {
                            continue;
                        };
                        websites.push(ConnectedWebsiteInfo {
                            id,
                            domain: w
                                .get("domain_name")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            browser: w
                                .get("browser")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            platform: w
                                .get("platform")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            ip_address: w
                                .get("ip_address")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            location: w
                                .get("location")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            log_in_date: w
                                .get("log_in_date")
                                .and_then(|v| v.as_i64())
                                .unwrap_or(0) as i32,
                            last_active_date: w
                                .get("last_active_date")
                                .and_then(|v| v.as_i64())
                                .unwrap_or(0) as i32,
                        });
                    }
                }
                events.push(TdEvent::ConnectedWebsitesLoaded(websites));
            }
        }
        Some("ok") => {
            let extra = val.get("@extra").and_then(|v| v.as_str());
            if matches!(extra, Some("website_disconnect" | "websites_disconnect_all")) {
                events.push(TdEvent::ChatSettingsStatus(
                    if extra == Some("websites_disconnect_all") {
                        "Все сайты отключены"
                    } else {
                        "Сайт отключён"
                    }
                    .into(),
                ));
                events.push(TdEvent::PrivacyRefresh);
            }
            if let Some(rest) = extra.and_then(|e| e.strip_prefix("attach_add:"))
                && let Some((b_s, c_s)) = rest.split_once(':')
                && let (Ok(bot_user_id), Ok(chat_id)) = (b_s.parse::<i64>(), c_s.parse::<i64>())
            {
                events.push(TdEvent::AttachBotAdded {
                    bot_user_id,
                    chat_id,
                });
            }
            if let Some(rest) = extra.and_then(|e| e.strip_prefix("uname_set:"))
                && let Some((sg_s, username)) = rest.split_once(':')
                && let Ok(supergroup_id) = sg_s.parse::<i64>()
            {
                events.push(TdEvent::UsernameSet {
                    supergroup_id,
                    username: username.to_string(),
                    ok: true,
                    message: "Имя пользователя сохранено".to_string(),
                });
            }
            if let Some(msg) = extra.and_then(proxy_action_message) {
                events.push(TdEvent::ProxyActionResult {
                    ok: true,
                    message: msg.into(),
                });
            }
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
            if extra == Some("notif_reset_all") {
                events.push(TdEvent::AccountStatus(
                    "Настройки уведомлений сброшены".into(),
                ));
            }
            if extra == Some("autosave_clear") {
                events.push(TdEvent::AccountStatus(
                    "Исключения автосохранения очищены".into(),
                ));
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
            let is_load_chats_end = code == 404
                && extra.is_some_and(|e| {
                    e == "loadChats"
                        || e == "load_chats_archive"
                        || e.starts_with("loadFolder:")
                        || e.starts_with("loadActiveStories:")
                });
            // `getChatPinnedMessage` returns 404 when a chat has no pinned message — expected.
            let is_no_pinned = code == 404
                && extra.is_some_and(|e| e.starts_with("pin:"));
            // Public channels hide their subscriber list from non-admins.
            let is_members_inaccessible = extra.is_some_and(|e| e.starts_with("members:"))
                && val
                    .get("message")
                    .and_then(|v| v.as_str())
                    .is_some_and(|m| m.to_lowercase().contains("member list is inaccessible"));
            if let Some(emoji) =
                extra.and_then(|s| s.strip_prefix("anim_emoji:"))
            {
                if code == 404 {
                    events.push(TdEvent::AnimatedEmojiMissing(emoji.to_string()));
                }
            } else if !is_load_chats_end && !is_no_pinned && !is_members_inaccessible {
                let is_account_save = extra.is_some_and(is_settings_save_extra);
                let is_proxy_action = extra.and_then(proxy_action_message).is_some();
                let raw_msg = val
                    .get("message")
                    .and_then(|v| v.as_str())
                    .unwrap_or("TDLib error")
                    .to_string();
                let msg = friendly_td_error(code, &raw_msg);
                // Revenue/affiliate requests are optional: channels without monetization or
                // admin rights reject them with PEER_ID_INVALID — don't spam the log/UI.
                let is_optional = extra.is_some_and(|e| {
                    e.starts_with("starrev:")
                        || e.starts_with("chatrev:")
                        || e.starts_with("chatrev_tx:")
                        || e.starts_with("chstar_tx:")
                        || e.starts_with("affil:")
                        || e.starts_with("star_withdraw:")
                });
                if is_optional {
                    crate::log::td(format!(
                        "optional request skipped: {raw_msg} (code={code}, extra={extra:?})"
                    ));
                    return true;
                }
                crate::log::td(format!(
                    "error: {raw_msg} (code={code}, extra={extra:?})"
                ));
                if let Some(rest) = extra.and_then(|e| e.strip_prefix("uname_check:"))
                    && let Some((cid_s, username)) = rest.split_once(':')
                    && let Ok(chat_id) = cid_s.parse::<i64>()
                {
                    events.push(TdEvent::UsernameChecked {
                        chat_id,
                        username: username.to_string(),
                        ok: false,
                        message: msg.clone(),
                    });
                    return true;
                }
                if let Some(rest) = extra.and_then(|e| e.strip_prefix("uname_set:"))
                    && let Some((sg_s, username)) = rest.split_once(':')
                    && let Ok(supergroup_id) = sg_s.parse::<i64>()
                {
                    events.push(TdEvent::UsernameSet {
                        supergroup_id,
                        username: username.to_string(),
                        ok: false,
                        message: msg.clone(),
                    });
                    return true;
                }
                if let Some(rest) = extra.and_then(|e| e.strip_prefix("fullrich:"))
                    && let Some((c_s, m_s)) = rest.split_once(':')
                    && let (Ok(chat_id), Ok(message_id)) = (c_s.parse::<i64>(), m_s.parse::<i64>())
                {
                    crate::log::td(format!("getFullRichMessage failed: {raw_msg}"));
                    events.push(TdEvent::RichMessageFailed {
                        chat_id,
                        message_id,
                    });
                    return true;
                }
                if extra.is_some_and(|e| e.starts_with("saved_search:")) {
                    let friendly = if raw_msg.to_lowercase().contains("premium") {
                        "Теги Избранного доступны только с Telegram Premium".to_string()
                    } else {
                        format!("Не удалось загрузить теги: {msg}")
                    };
                    events.push(TdEvent::SavedSearchError(friendly));
                    return true;
                }
                if extra == Some("openprofile") {
                    events.push(TdEvent::ProfileResolveFailed { message: msg.clone() });
                }
                if matches!(extra, Some("logout" | "delete_account")) {
                    events.push(TdEvent::AuthActionFailed);
                }
                if is_proxy_action {
                    events.push(TdEvent::ProxyActionResult {
                        ok: false,
                        message: format!("Не удалось применить прокси: {msg}"),
                    });
                } else if is_chat_manage_extra(extra)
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
        _ => return false,
    }
    true
}

fn proxy_action_message(extra: &str) -> Option<&'static str> {
    match extra {
        "proxy:add" | "proxy:enable" => Some("Прокси применён"),
        "proxy:disable" => Some("Прокси отключён"),
        _ => None,
    }
}

/// Human-readable Russian text for common TDLib error messages.
fn friendly_td_error(code: i64, msg: &str) -> String {
    let lower = msg.to_lowercase();
    match code {
        404 => "Не найдено".into(),
        401 => "Требуется авторизация".into(),
        403 => "Доступ запрещён".into(),
        420 | 429 => "Слишком много запросов — попробуйте позже".into(),
        500..=599 => "Ошибка сервера Telegram — попробуйте позже".into(),
        _ if lower.contains("not found") => "Не найдено".into(),
        _ if lower.contains("too many requests") => {
            "Слишком много запросов — попробуйте позже".into()
        }
        _ => msg.to_string(),
    }
}
