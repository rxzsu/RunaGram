use super::*;

pub(super) fn handle(val: &Value, events: &mut Vec<TdEvent>) -> bool {
    match val.get("@type").and_then(|v| v.as_str()) {
        Some("availableGifts") => {
            let mut gifts = Vec::new();
            if let Some(arr) = val.get("gifts").and_then(|v| v.as_array()) {
                for ag in arr {
                    let g = ag.get("gift").unwrap_or(&Value::Null);
                    let id = g
                        .get("id")
                        .and_then(|v| {
                            v.as_i64()
                                .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                        })
                        .unwrap_or(0);
                    let star_count = g.get("star_count").and_then(|v| v.as_i64()).unwrap_or(0);
                    let resale_count = ag
                        .get("resale_count")
                        .and_then(|v| v.as_i64())
                        .unwrap_or(0) as i32;
                    let title = ag
                        .get("title")
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.is_empty())
                        .unwrap_or("Подарок")
                        .to_string();
                    if id != 0 {
                        gifts.push(AvailableGiftItem {
                            id,
                            title,
                            star_count,
                            resale_count,
                        });
                    }
                }
            }
            events.push(TdEvent::AvailableGiftsLoaded(gifts));
        }
        Some("updateChatActiveStories") | Some("chatActiveStories") => {
            let src = val.get("active_stories").unwrap_or(val);
            let chat_id = src.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
            if chat_id != 0 {
                let max_read_story_id = src
                    .get("max_read_story_id")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32;
                let stories = src.get("stories").and_then(|v| v.as_array());
                let story_count = stories.map_or(0, Vec::len);
                let story_ids: Vec<i32> = stories
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|st| {
                                st.get("story_id")
                                    .and_then(|v| v.as_i64())
                                    .map(|n| n as i32)
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                let has_unread = story_ids.iter().any(|&sid| sid > max_read_story_id);
                events.push(TdEvent::ChatActiveStoriesUpdated(ActiveStoryInfo {
                    chat_id,
                    max_read_story_id,
                    story_count,
                    has_unread,
                    story_ids,
                }));
            }
        }
        Some("inlineQueryResults") => {
            if let Some(chat_id) = val
                .get("@extra")
                .and_then(|v| v.as_str())
                .and_then(|s| s.strip_prefix("inlineq:"))
                .and_then(|s| s.parse::<i64>().ok())
            {
                let query_id = val
                    .get("inline_query_id")
                    .and_then(|v| {
                        v.as_i64()
                            .or_else(|| v.as_str().and_then(|x| x.parse().ok()))
                    })
                    .unwrap_or(0);
                let results = val
                    .get("results")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|r| {
                                let id = r.get("id").and_then(|v| v.as_str())?.to_string();
                                let kind = r
                                    .get("@type")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                let title = r
                                    .get("title")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                let description = r
                                    .get("description")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                let (thumb_file_id, thumb_path) = match kind.as_str() {
                                    "inlineQueryResultPhoto" => r
                                        .get("photo")
                                        .and_then(|p| p.get("sizes"))
                                        .and_then(|s| s.as_array())
                                        .and_then(|sizes| {
                                            sizes.get(1).or_else(|| sizes.first())
                                        })
                                        .and_then(|sz| sz.get("photo"))
                                        .map(|f| {
                                            let (fid, path, _) = extract_td_file(f);
                                            (fid, path)
                                        })
                                        .unwrap_or((None, None)),
                                    "inlineQueryResultAnimation" => r
                                        .get("animation")
                                        .and_then(|a| a.get("thumbnail"))
                                        .and_then(|t| t.get("file"))
                                        .map(|f| {
                                            let (fid, path, _) = extract_td_file(f);
                                            (fid, path)
                                        })
                                        .unwrap_or((None, None)),
                                    _ => r
                                        .get("thumbnail")
                                        .and_then(|t| t.get("file"))
                                        .map(|f| {
                                            let (fid, path, _) = extract_td_file(f);
                                            (fid, path)
                                        })
                                        .unwrap_or((None, None)),
                                };
                                Some(InlineQueryItem {
                                    id,
                                    title,
                                    description,
                                    kind,
                                    thumb_file_id,
                                    thumb_path,
                                })
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                events.push(TdEvent::InlineQueryResultsLoaded {
                    chat_id,
                    query_id,
                    results,
                });
            }
        }
        Some("webPageInstantView") => {
            let url = val
                .get("@extra")
                .and_then(|v| v.as_str())
                .and_then(|s| s.strip_prefix("iv:"))
                .unwrap_or("")
                .to_string();
            let mut iv_blocks = Vec::new();
            if let Some(blocks) = val.get("blocks").and_then(|b| b.as_array()) {
                for blk in blocks {
                    collect_instant_view_blocks(blk, &mut iv_blocks);
                }
            }
            if !iv_blocks.is_empty() {
                events.push(TdEvent::InstantViewLoaded(InstantViewData {
                    url,
                    blocks: iv_blocks,
                }));
            }
        }
        Some("messageViewers") => {
            let mut items = Vec::new();
            if let Some(arr) = val.get("viewers").and_then(|v| v.as_array()) {
                for v in arr {
                    let user_id = v.get("user_id").and_then(|x| x.as_i64()).unwrap_or(0);
                    let date = v.get("view_date").and_then(|x| x.as_i64()).unwrap_or(0);
                    if user_id != 0 {
                        items.push(ReactionUserItem {
                            user_id,
                            emoji: "👁".into(),
                            date,
                        });
                    }
                }
            }
            events.push(TdEvent::ReactionsModalLoaded(ReactionsModalData {
                title: format!("Прочитали ({})", items.len()),
                items,
            }));
        }
        Some("addedReactions") => {
            let mut items = Vec::new();
            if let Some(arr) = val.get("reactions").and_then(|v| v.as_array()) {
                for r in arr {
                    let user_id = r
                        .get("sender_id")
                        .and_then(|s| s.get("user_id"))
                        .and_then(|x| x.as_i64())
                        .unwrap_or(0);
                    let emoji = r
                        .get("type")
                        .and_then(|t| t.get("emoji"))
                        .and_then(|x| x.as_str())
                        .unwrap_or("❤")
                        .to_string();
                    let date = r.get("date").and_then(|x| x.as_i64()).unwrap_or(0);
                    if user_id != 0 {
                        items.push(ReactionUserItem {
                            user_id,
                            emoji,
                            date,
                        });
                    }
                }
            }
            let total = val
                .get("total_count")
                .and_then(|v| v.as_i64())
                .unwrap_or(items.len() as i64);
            events.push(TdEvent::ReactionsModalLoaded(ReactionsModalData {
                title: format!("Реакции ({total})"),
                items,
            }));
        }
        Some("chatInviteLinks") => {
            let chat_id = val
                .get("@extra")
                .and_then(|v| v.as_str())
                .and_then(|s| s.strip_prefix("inv_list:"))
                .and_then(|s| s.parse::<i64>().ok())
                .unwrap_or(0);
            let mut links = Vec::new();
            if let Some(arr) = val.get("invite_links").and_then(|v| v.as_array()) {
                for l in arr {
                    let invite_link = l
                        .get("invite_link")
                        .and_then(|x| x.as_str())
                        .unwrap_or("")
                        .to_string();
                    if invite_link.is_empty() {
                        continue;
                    }
                    links.push(InviteLinkItem {
                        invite_link,
                        name: l.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                        member_count: l.get("member_count").and_then(|x| x.as_i64()).unwrap_or(0) as i32,
                        is_revoked: l.get("is_revoked").and_then(|x| x.as_bool()).unwrap_or(false),
                        creates_join_request: l
                            .get("creates_join_request")
                            .and_then(|x| x.as_bool())
                            .unwrap_or(false),
                    });
                }
            }
            if chat_id != 0 {
                events.push(TdEvent::InviteLinksLoaded { chat_id, links });
            }
        }
        Some("chatJoinRequests") => {
            let chat_id = val
                .get("@extra")
                .and_then(|v| v.as_str())
                .and_then(|s| s.strip_prefix("jreq:"))
                .and_then(|s| s.parse::<i64>().ok())
                .unwrap_or(0);
            let mut requests = Vec::new();
            if let Some(arr) = val.get("requests").and_then(|v| v.as_array()) {
                for r in arr {
                    let user_id = r.get("user_id").and_then(|x| x.as_i64()).unwrap_or(0);
                    if user_id != 0 {
                        requests.push(JoinRequestItem {
                            user_id,
                            bio: r.get("bio").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                            date: r.get("date").and_then(|x| x.as_i64()).unwrap_or(0),
                        });
                    }
                }
            }
            if chat_id != 0 {
                events.push(TdEvent::JoinRequestsLoaded { chat_id, requests });
            }
        }
        Some("foundMessages") => {
            if val.get("@extra").and_then(|v| v.as_str()) == Some("global_search_msgs") {
                let mut msgs = Vec::new();
                if let Some(arr) = val.get("messages").and_then(|v| v.as_array()) {
                    for m in arr {
                        if let Some(parsed) = parse_message(m) {
                            msgs.push(parsed);
                        }
                    }
                }
                events.push(TdEvent::GlobalSearchMessagesLoaded(msgs));
            }
        }
        Some("passwordState") => {
            events.push(TdEvent::PasswordStateLoaded(PasswordStateInfo {
                has_password: val
                    .get("has_password")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
                password_hint: val
                    .get("password_hint")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                has_recovery_email: val
                    .get("has_recovery_email_address")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
            }));
        }
        Some("seconds") => {
            if let Some(pid) = val
                .get("@extra")
                .and_then(|v| v.as_str())
                .and_then(|s| s.strip_prefix("ping_proxy:"))
                .and_then(|s| s.parse::<i32>().ok())
            {
                let sec = val.get("seconds").and_then(|v| v.as_f64()).unwrap_or(0.0);
                let ms = (sec * 1000.0).round() as i32;
                events.push(TdEvent::ProxyPingResult { proxy_id: pid, ms });
            }
        }
        Some("callbackQueryAnswer") => {
            let text = val
                .get("text")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let show_alert = val
                .get("show_alert")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let url = val
                .get("url")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            events.push(TdEvent::CallbackQueryAnswer {
                text,
                show_alert,
                url,
            });
        }
        Some("story") => {
            let id = val.get("id").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let poster_chat_id = val
                .get("poster_chat_id")
                .and_then(|v| v.as_i64())
                .unwrap_or(0);
            let date = val.get("date").and_then(|v| v.as_i64()).unwrap_or(0);
            let caption = val
                .get("caption")
                .and_then(|c| c.get("text"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let content = val.get("content");
            let ctype = content
                .and_then(|c| c.get("@type"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let is_video = ctype == "storyContentVideo";
            let (photo_file_id, photo_path) = if ctype == "storyContentPhoto" {
                content
                    .and_then(|c| c.get("photo"))
                    .and_then(|p| p.get("sizes"))
                    .and_then(|s| s.as_array())
                    .and_then(|arr| arr.last())
                    .and_then(|sz| sz.get("photo"))
                    .map(|f| {
                        let fid = f.get("id").and_then(|v| v.as_i64()).map(|n| n as i32);
                        let path = f
                            .get("local")
                            .filter(|l| {
                                l.get("is_downloading_completed")
                                    .and_then(|v| v.as_bool())
                                    .unwrap_or(false)
                            })
                            .and_then(|l| l.get("path"))
                            .and_then(|v| v.as_str())
                            .filter(|s| !s.is_empty())
                            .map(PathBuf::from);
                        (fid, path)
                    })
                    .unwrap_or((None, None))
            } else if ctype == "storyContentVideo" {
                content
                    .and_then(|c| c.get("video").or_else(|| c.get("alternative_video")))
                    .and_then(|v| v.get("thumbnail"))
                    .and_then(|t| t.get("file"))
                    .map(|f| {
                        let fid = f.get("id").and_then(|v| v.as_i64()).map(|n| n as i32);
                        let path = f
                            .get("local")
                            .filter(|l| {
                                l.get("is_downloading_completed")
                                    .and_then(|v| v.as_bool())
                                    .unwrap_or(false)
                            })
                            .and_then(|l| l.get("path"))
                            .and_then(|v| v.as_str())
                            .filter(|s| !s.is_empty())
                            .map(PathBuf::from);
                        (fid, path)
                    })
                    .unwrap_or((None, None))
            } else {
                (None, None)
            };
            let (video_file_id, video_path) = if is_video {
                content
                    .and_then(|c| c.get("video").or_else(|| c.get("alternative_video")))
                    .and_then(|v| v.get("video"))
                    .map(|f| {
                        let fid = f.get("id").and_then(|v| v.as_i64()).map(|n| n as i32);
                        let path = f
                            .get("local")
                            .filter(|l| {
                                l.get("is_downloading_completed")
                                    .and_then(|v| v.as_bool())
                                    .unwrap_or(false)
                            })
                            .and_then(|l| l.get("path"))
                            .and_then(|v| v.as_str())
                            .filter(|s| !s.is_empty())
                            .map(PathBuf::from);
                        (fid, path)
                    })
                    .unwrap_or((None, None))
            } else {
                (None, None)
            };
            if id != 0 && poster_chat_id != 0 {
                events.push(TdEvent::StoryLoaded(StoryViewItem {
                    id,
                    poster_chat_id,
                    date,
                    caption,
                    photo_file_id,
                    photo_path,
                    video_file_id,
                    video_path,
                    is_video,
                }));
            }
        }
        Some("users") => {
            if val.get("@extra").and_then(|v| v.as_str()) == Some("contacts") {
                let ids: Vec<i64> = val
                    .get("user_ids")
                    .and_then(|v| v.as_array())
                    .map(|arr| arr.iter().filter_map(|v| v.as_i64()).collect())
                    .unwrap_or_default();
                events.push(TdEvent::ContactsLoaded(ids));
            }
        }
        Some("updateProfileAccentColors") => {
            let mut swatches = Vec::new();
            if let Some(arr) = val.get("colors").and_then(|v| v.as_array()) {
                for c in arr {
                    let id = c.get("id").and_then(|v| v.as_i64()).unwrap_or(-1) as i32;
                    let rgb = c
                        .get("dark_theme_colors")
                        .and_then(|d| d.get("palette_colors"))
                        .and_then(|p| p.as_array())
                        .and_then(|a| a.first())
                        .and_then(|v| v.as_i64())
                        .unwrap_or(0) as u32;
                    if id >= 0 && rgb != 0 {
                        swatches.push(AccentSwatch {
                            id,
                            rgb: rgb & 0x00FF_FFFF,
                        });
                    }
                }
            }
            if !swatches.is_empty() {
                events.push(TdEvent::ProfileAccentColors(swatches));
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
                let note = val
                    .get("note")
                    .and_then(|n| n.get("text"))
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
                        note,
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
        _ => return false,
    }
    true
}
