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
