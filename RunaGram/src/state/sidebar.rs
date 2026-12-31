use super::*;

impl State {
    pub fn rebuild_chat_order(&mut self) {
        let q = self.sidebar.search.text.trim().to_lowercase();
        let mut list: Vec<(bool, i64, i64, &str, i64)> = self
            .sidebar
            .chats
            .values()
            .filter_map(|c| {
                let (is_pinned, order) = match self.sidebar.chat_filter {
                    ChatFilter::All => {
                        if self.sidebar.show_archive {
                            if !c.is_archived {
                                return None;
                            }
                            (c.is_pinned, c.order)
                        } else {
                            if c.is_archived {
                                return None;
                            }
                            (c.is_pinned, c.order)
                        }
                    }
                    ChatFilter::Folder(fid) => {
                        let &(f_order, f_pinned) = c.folder_positions.get(&fid)?;
                        if f_order == 0 && !f_pinned {
                            return None;
                        }
                        (f_pinned, f_order)
                    }
                };
                if !q.is_empty() {
                    if !c.title.to_lowercase().contains(&q) {
                        return None;
                    }
                } else if self.sidebar.chat_filter == ChatFilter::All
                    && order == 0
                    && !is_pinned
                    && c.last_message.is_empty()
                {
                    return None;
                }
                Some((is_pinned, c.last_message_date, order, c.title.as_str(), c.id))
            })
            .collect();
        let manual_rank: HashMap<i64, usize> = self
            .sidebar
            .manual_order
            .iter()
            .enumerate()
            .map(|(i, &id)| (id, i))
            .collect();
        list.sort_by(|a, b| {
            // Pinned chats first; manual drag order applies only among pinned chats.
            // Unpinned chats always sort chronologically (newest message on top).
            b.0.cmp(&a.0)
                .then_with(|| {
                    if a.0 {
                        manual_rank
                            .get(&a.4)
                            .copied()
                            .unwrap_or(usize::MAX)
                            .cmp(&manual_rank.get(&b.4).copied().unwrap_or(usize::MAX))
                    } else {
                        std::cmp::Ordering::Equal
                    }
                })
                .then_with(|| {
                    if a.0 {
                        b.2.cmp(&a.2)
                    } else {
                        b.1.cmp(&a.1).then_with(|| b.2.cmp(&a.2))
                    }
                })
                .then_with(|| a.3.cmp(b.3))
        });
        self.sidebar.chat_order = list.into_iter().map(|t| t.4).collect();
    }

    /// Ensures the top visible chats in the current list/folder have their avatars
    /// requested from TDLib and decoded into `ImageCache`.
    pub fn ensure_visible_avatars(&mut self) {
        let mut to_dl = Vec::new();
        let mut to_decode = Vec::new();
        for &cid in self.sidebar.chat_order.iter().take(60) {
            if let Some(chat) = self.sidebar.chats.get(&cid) {
                if let Some(p) = &chat.photo_path {
                    if self.media.images.get(p, true).is_none() {
                        to_decode.push(p.clone());
                    }
                } else if let Some(fid) = chat.photo_file_id {
                    to_dl.push(fid);
                }
            }
        }
        for p in to_decode {
            self.media.images.request(p, true);
        }
        for fid in to_dl {
            self.request_file(fid, 24);
        }
    }

    /// Drag-to-reorder a chat row (Telegram-style). A plain press still selects the chat.
    pub fn drag_chat(&mut self, id: i64, d: &rune::Drag, tx: &mut rune::Tx) {
        let step = self.prefs.chat_row_height() + self.prefs.chat_row_gap();
        match d.phase {
            rune::Phase::Down => {
                let Some(start_idx) = self.sidebar.chat_order.iter().position(|&c| c == id) else {
                    return;
                };
                self.sidebar.chat_drag = Some(crate::state::ChatDrag {
                    id,
                    start_idx,
                    dy: 0.0,
                    did_drag: false,
                });
            }
            rune::Phase::Move => {
                let Some(mut drag) = self.sidebar.chat_drag.take() else {
                    return;
                };
                if drag.id != id {
                    self.sidebar.chat_drag = Some(drag);
                    return;
                }
                drag.dy = d.dy;
                if d.dy.abs() > 4.0 || d.dx.abs() > 8.0 {
                    drag.did_drag = true;
                }
                if drag.did_drag && self.sidebar.chat_order.len() > 1 {
                    let pinned = self.sidebar.chats.get(&id).is_some_and(|c| c.is_pinned);
                    let (lo, hi) = self.pinned_group_bounds(id, pinned);
                    let target = (drag.start_idx as f32 + d.dy / step)
                        .round()
                        .clamp(lo as f32, hi as f32) as usize;
                    if let Some(cur) = self.sidebar.chat_order.iter().position(|&c| c == id)
                        && cur != target
                    {
                        self.sidebar.chat_order.remove(cur);
                        self.sidebar.chat_order.insert(target, id);
                        tx.animated();
                    }
                }
                self.sidebar.chat_drag = Some(drag);
            }
            rune::Phase::Up => {
                let drag = self.sidebar.chat_drag.take();
                let did_drag = drag.as_ref().is_some_and(|s| s.did_drag);
                if !did_drag && !d.cancelled {
                    self.select_chat(id);
                } else if did_drag {
                    self.sidebar.manual_order = self.sidebar.chat_order.clone();
                    self.save_manual_chat_order();
                    tx.animated();
                }
            }
        }
    }

    /// Contiguous index range of pinned (or unpinned) chats around `id`, so dragging never
    /// moves a chat across the pinned divider.
    fn pinned_group_bounds(&self, id: i64, pinned: bool) -> (usize, usize) {
        let order = &self.sidebar.chat_order;
        let Some(center) = order.iter().position(|&c| c == id) else {
            return (0, order.len().saturating_sub(1));
        };
        let mut lo = center;
        while lo > 0 && self.sidebar.chats.get(&order[lo - 1]).is_some_and(|c| c.is_pinned == pinned) {
            lo -= 1;
        }
        let mut hi = center;
        while hi + 1 < order.len()
            && self.sidebar.chats.get(&order[hi + 1]).is_some_and(|c| c.is_pinned == pinned)
        {
            hi += 1;
        }
        (lo, hi)
    }

    pub fn set_chat_filter(&mut self, filter: ChatFilter) {
        self.sidebar.chat_filter = filter;
        if let ChatFilter::Folder(fid) = filter
            && let Some(td) = &self.td
        {
            td.load_folder_chats(fid, 50);
        }
        self.rebuild_chat_order();
    }
}

/// How many chats are persisted in the local startup cache.
const CHAT_CACHE_LIMIT: usize = 300;
/// Grace period before cached chats not confirmed by TDLib are pruned.
const CACHE_PRUNE_AFTER: std::time::Duration = std::time::Duration::from_secs(12);

fn chat_cache_path(account_id: u64) -> PathBuf {
    crate::paths::user_data_root().join(format!("chats_cache_{account_id}.json"))
}

fn manual_order_path(account_id: u64) -> PathBuf {
    crate::paths::user_data_root().join(format!("chat_order_{account_id}.json"))
}

impl State {
    /// Loads the user's manual chat ordering for the active account.
    pub fn load_manual_chat_order(&mut self) {
        self.sidebar.manual_order.clear();
        let Some(account_id) = self.accounts.get(self.active).map(|a| a.id) else {
            return;
        };
        if let Ok(raw) = std::fs::read_to_string(manual_order_path(account_id))
            && let Ok(order) = serde_json::from_str::<Vec<i64>>(&raw)
        {
            self.sidebar.manual_order = order;
        }
    }

    /// Persists the manual ordering off the UI thread.
    pub fn save_manual_chat_order(&self) {
        let Some(account_id) = self.accounts.get(self.active).map(|a| a.id) else {
            return;
        };
        let Ok(data) = serde_json::to_string(&self.sidebar.manual_order) else {
            return;
        };
        let path = manual_order_path(account_id);
        let _ = std::thread::spawn(move || {
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(&path, data);
        });
    }

    /// Loads the cached chat list for the active account so the sidebar is populated
    /// immediately while TDLib is still warming up its local database.
    pub fn load_chat_cache_for_active(&mut self) {
        self.load_manual_chat_order();
        if !self.sidebar.chats.is_empty() {
            return;
        }
        let Some(account_id) = self.accounts.get(self.active).map(|a| a.id) else {
            return;
        };
        let Ok(raw) = std::fs::read_to_string(chat_cache_path(account_id)) else {
            return;
        };
        let Ok(list) = serde_json::from_str::<Vec<ChatSummary>>(&raw) else {
            return;
        };
        if list.is_empty() {
            return;
        }
        let mut cached_ids = HashSet::new();
        for chat in list {
            cached_ids.insert(chat.id);
            if let Some(p) = &chat.photo_path {
                self.media.images.request(p.clone(), true);
            }
            self.sidebar.chats.insert(chat.id, chat);
        }
        self.sidebar.cached_ids = cached_ids;
        self.sidebar.cache_loaded_at = Some(std::time::Instant::now());
        self.sidebar.cache_dirty = false;
        self.rebuild_chat_order();
    }

    /// Marks a cached chat as confirmed by live TDLib data.
    pub fn confirm_cached_chat(&mut self, chat_id: i64) {
        if !self.sidebar.cached_ids.is_empty() {
            self.sidebar.cached_ids.remove(&chat_id);
        }
    }

    /// Periodically persists the chat list and prunes cached chats that TDLib never confirmed.
    /// Returns `(changed, wake)`.
    pub fn poll_chat_cache(&mut self) -> (bool, bool) {
        let mut changed = false;
        if let Some(at) = self.sidebar.cache_loaded_at {
            if self.sidebar.cached_ids.is_empty() {
                self.sidebar.cache_loaded_at = None;
            } else if at.elapsed() >= CACHE_PRUNE_AFTER
                && matches!(
                    self.sidebar.connection,
                    ConnectionStatus::Ready | ConnectionStatus::Updating
                )
            {
                let stale: Vec<i64> = self.sidebar.cached_ids.drain().collect();
                for id in stale {
                    self.sidebar.chats.remove(&id);
                }
                self.sidebar.cache_loaded_at = None;
                self.sidebar.cache_dirty = true;
                self.rebuild_chat_order();
                changed = true;
            }
        }
        let now = std::time::Instant::now();
        let can_flush = self
            .sidebar
            .cache_saved_at
            .is_none_or(|t| now.duration_since(t) >= std::time::Duration::from_secs(2));
        if self.sidebar.cache_dirty && can_flush {
            self.sidebar.cache_dirty = false;
            self.sidebar.cache_saved_at = Some(now);
            if let Some(account_id) = self.accounts.get(self.active).map(|a| a.id) {
                let mut chats: Vec<ChatSummary> = self.sidebar.chats.values().cloned().collect();
                let path = chat_cache_path(account_id);
                // Sort, serialize and write in the background so a big chat list or a slow disk
                // never stalls the UI thread.
                let _ = std::thread::spawn(move || {
                    chats.sort_by(|a, b| {
                        b.is_pinned
                            .cmp(&a.is_pinned)
                            .then_with(|| b.order.cmp(&a.order))
                            .then_with(|| b.last_message_date.cmp(&a.last_message_date))
                    });
                    chats.truncate(CHAT_CACHE_LIMIT);
                    if let Ok(data) = serde_json::to_string(&chats) {
                        if let Some(dir) = path.parent() {
                            let _ = std::fs::create_dir_all(dir);
                        }
                        let _ = std::fs::write(&path, data);
                    }
                });
            }
        }
        let wake = self.sidebar.cache_loaded_at.is_some() || self.sidebar.cache_dirty;
        (changed, wake)
    }
}
