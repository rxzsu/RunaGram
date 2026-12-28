use super::*;

impl State {
    pub fn rebuild_chat_order(&mut self) {
        let q = self.sidebar.search.text.trim().to_lowercase();
        let mut list: Vec<(bool, i64, &str, i64)> = self
            .sidebar
            .chats
            .values()
            .filter_map(|c| {
                let (is_pinned, order) = match self.sidebar.chat_filter {
                    ChatFilter::All => (c.is_pinned, c.order),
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
                Some((is_pinned, order, c.title.as_str(), c.id))
            })
            .collect();
        list.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| b.1.cmp(&a.1))
                .then_with(|| a.2.cmp(b.2))
        });
        self.sidebar.chat_order = list.into_iter().map(|t| t.3).collect();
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

impl State {
    /// Loads the cached chat list for the active account so the sidebar is populated
    /// immediately while TDLib is still warming up its local database.
    pub fn load_chat_cache_for_active(&mut self) {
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
                chats.sort_by(|a, b| {
                    b.is_pinned
                        .cmp(&a.is_pinned)
                        .then_with(|| b.order.cmp(&a.order))
                        .then_with(|| b.last_message_date.cmp(&a.last_message_date))
                });
                chats.truncate(CHAT_CACHE_LIMIT);
                if let Ok(data) = serde_json::to_string(&chats) {
                    let path = chat_cache_path(account_id);
                    // Serialize above, write in the background so a slow disk never stalls the UI.
                    let _ = std::thread::spawn(move || {
                        if let Some(dir) = path.parent() {
                            let _ = std::fs::create_dir_all(dir);
                        }
                        let _ = std::fs::write(&path, data);
                    });
                }
            }
        }
        let wake = self.sidebar.cache_loaded_at.is_some() || self.sidebar.cache_dirty;
        (changed, wake)
    }
}
