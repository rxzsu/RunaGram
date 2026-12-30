use super::*;
use crate::accounts::save_accounts;

impl State {
    pub(super) fn start_client_for_slot(&mut self, idx: usize) {
        let Some(tx) = self.td_tx.clone() else {
            return;
        };
        let Some(slot) = self.accounts.get(idx) else {
            return;
        };
        let account_id = slot.id;
        let slot_num = slot.slot;
        match TdClient::start_account(account_id, slot_num, tx, self.td_waker.clone()) {
            Ok(client) => {
                let p = proxy_settings::load_proxy_settings();
                if !p.server.trim().is_empty() && p.port > 0 {
                    client.add_proxy(&p);
                }
                if let Some(slot) = self.accounts.get_mut(idx) {
                    slot.td = Some(client.clone());
                }
                if idx == self.active {
                    self.td = Some(client);
                }
            }
            Err(err) => {
                if idx == self.active {
                    self.screen = Screen::Error(err.clone());
                    self.status_hint = err;
                } else if let Some(slot) = self.accounts.get_mut(idx) {
                    slot.ui.screen = Screen::Error(err.clone());
                    slot.ui.status_hint = err;
                }
            }
        }
    }

    fn take_active_ui(&mut self) -> AccountUi {
        AccountUi {
            screen: std::mem::replace(&mut self.screen, Screen::Connecting),
            status_hint: std::mem::take(&mut self.status_hint),
            auth: std::mem::take(&mut self.auth),
            sidebar: std::mem::take(&mut self.sidebar),
            chat: std::mem::take(&mut self.chat),
            profile: std::mem::take(&mut self.profile),
            settings: std::mem::take(&mut self.settings),
        }
    }

    fn restore_active_ui(&mut self, ui: AccountUi) {
        self.screen = ui.screen;
        self.status_hint = ui.status_hint;
        self.auth = ui.auth;
        self.sidebar = ui.sidebar;
        self.chat = ui.chat;
        self.profile = ui.profile;
        self.settings = ui.settings;
    }

    pub(super) fn sync_meta_to_file(&mut self, idx: usize) {
        let Some(slot) = self.accounts.get(idx) else {
            return;
        };
        let id = slot.id;
        let meta = slot.meta.clone();
        if let Some(rec) = self
            .accounts_file
            .accounts
            .iter_mut()
            .find(|r| r.id == id)
        {
            rec.first_name = meta.first_name;
            rec.last_name = meta.last_name;
            rec.username = meta.username;
            rec.phone = meta.phone;
        }
        self.persist_accounts();
    }

    pub(super) fn persist_accounts(&mut self) {
        if let Err(err) = save_accounts(&self.accounts_file) {
            self.status_hint = err;
        }
    }

    pub(super) fn sync_active_meta_from_me(&mut self) {
        let Some(me) = self.settings.me.as_ref() else {
            return;
        };
        let meta = AccountMeta {
            first_name: me.first_name.clone(),
            last_name: me.last_name.clone(),
            username: me.username.clone(),
            phone: me.phone.clone(),
            photo_file_id: me.photo_file_id,
            photo_path: me.photo_path.clone(),
        };
        let Some(slot) = self.accounts.get_mut(self.active) else {
            return;
        };
        slot.meta = meta;
        self.sync_meta_to_file(self.active);
    }

    pub fn switch_account(&mut self, id: u64) {
        let Some(idx) = self.accounts.iter().position(|a| a.id == id) else {
            return;
        };
        self.accounts_open = false;
        if idx == self.active {
            return;
        }
        self.close_video();
        let prev = self.active;
        let ui = self.take_active_ui();
        self.accounts[prev].ui = ui;
        let prev_td = self.td.clone();
        if prev_td.is_some() {
            self.accounts[prev].td = prev_td;
        }

        self.td = self.accounts[idx].td.clone();
        self.active = idx;
        let target_ui = std::mem::take(&mut self.accounts[idx].ui);
        self.restore_active_ui(target_ui);
        self.media.lightbox_path = None;
        self.load_chat_cache_for_active();

        if self.td.is_none() {
            self.start_client_for_slot(idx);
        }

        let pending = std::mem::take(&mut self.accounts[idx].pending);
        for ev in pending {
            self.apply_event(ev);
        }
        self.rebuild_chat_order();

        self.accounts_file.active_id = id;
        self.persist_accounts();
    }

    /// Reorders accounts in the switcher (`dir`: `-1` up, `+1` down) and persists the order.
    /// The first account in the list is opened on app startup.
    pub fn move_account(&mut self, id: u64, dir: isize) {
        let Some(idx) = self.accounts.iter().position(|a| a.id == id) else {
            return;
        };
        let target = idx as isize + dir;
        if target < 0 || target >= self.accounts.len() as isize {
            return;
        }
        let target = target as usize;
        let active_id = self.accounts.get(self.active).map(|a| a.id);
        self.accounts.swap(idx, target);
        if let Some(aid) = active_id
            && let Some(new_active) = self.accounts.iter().position(|a| a.id == aid)
        {
            self.active = new_active;
        }
        self.accounts_file.accounts = self
            .accounts
            .iter()
            .map(|slot| AccountRecord {
                id: slot.id,
                slot: slot.slot,
                first_name: slot.meta.first_name.clone(),
                last_name: slot.meta.last_name.clone(),
                username: slot.meta.username.clone(),
                phone: slot.meta.phone.clone(),
            })
            .collect();
        self.accounts_file.active_id = self.accounts.first().map(|a| a.id).unwrap_or(0);
        self.persist_accounts();
    }

    /// Handles jelly drag-and-drop reordering on an account row (or clicks to switch if not dragged).
    pub fn drag_account(&mut self, id: u64, d: &rune::Drag, tx: &mut rune::Tx) {
        const ROW_STEP: f32 = 66.0; // 62px row height + 4px gap
        match d.phase {
            rune::Phase::Down => {
                let Some(start_idx) = self.accounts.iter().position(|a| a.id == id) else {
                    return;
                };
                self.account_drag = Some(AccountDrag {
                    id,
                    start_idx,
                    dy: 0.0,
                    vy: 0.0,
                    did_drag: false,
                });
            }
            rune::Phase::Move => {
                let Some(mut drag) = self.account_drag.take() else {
                    return;
                };
                if drag.id != id {
                    self.account_drag = Some(drag);
                    return;
                }
                drag.dy = d.dy;
                drag.vy = d.velocity[1];
                if d.dy.abs() > 4.0 {
                    drag.did_drag = true;
                }
                if drag.did_drag && self.accounts.len() > 1 {
                    let target_idx = (drag.start_idx as f32 + d.dy / ROW_STEP)
                        .round()
                        .clamp(0.0, (self.accounts.len() - 1) as f32)
                        as usize;
                    if let Some(cur_idx) = self.accounts.iter().position(|a| a.id == id)
                        && cur_idx != target_idx {
                            let step: isize = if target_idx > cur_idx { 1 } else { -1 };
                            let steps = target_idx.abs_diff(cur_idx);
                            for _ in 0..steps {
                                self.move_account(id, step);
                            }
                            tx.animated();
                        }
                }
                self.account_drag = Some(drag);
            }
            rune::Phase::Up => {
                let drag = self.account_drag.take();
                let did_drag = drag.as_ref().is_some_and(|st| st.did_drag);
                if !did_drag && !d.cancelled {
                    self.switch_account(id);
                } else {
                    tx.animated();
                }
            }
        }
    }

    pub fn add_account(&mut self) {
        self.accounts_open = false;
        // If there is already an account waiting on login/code/2FA, resume it instead of creating a duplicate.
        if let Some(existing_id) = self
            .accounts
            .iter()
            .enumerate()
            .find(|(i, a)| {
                *i != self.active
                    && !a.ready
                    && matches!(
                        a.ui.screen,
                        Screen::AuthCode | Screen::AuthPassword | Screen::AuthQr(_) | Screen::AuthPhone
                    )
            })
            .map(|(_, a)| a.id)
        {
            self.switch_account(existing_id);
            return;
        }
        let next_id = self
            .accounts_file
            .accounts
            .iter()
            .map(|r| r.id)
            .max()
            .unwrap_or(0)
            .max(self.accounts.iter().map(|a| a.id).max().unwrap_or(0))
            + 1;
        let slot_num = self.accounts_file.next_slot.max(1);
        self.accounts_file.next_slot = slot_num + 1;
        let rec = AccountRecord {
            id: next_id,
            slot: slot_num,
            ..Default::default()
        };
        self.accounts_file.accounts.push(rec);
        self.accounts.push(AccountSlot {
            id: next_id,
            slot: slot_num,
            td: None,
            ui: AccountUi::default(),
            pending: VecDeque::new(),
            meta: AccountMeta::default(),
            connection: ConnectionStatus::Connecting,
            ready: false,
            pending_remove: false,
        });
        self.persist_accounts();
        let new_idx = self.accounts.len() - 1;
        self.start_client_for_slot(new_idx);
        self.switch_account(next_id);
    }

    pub fn can_cancel_auth(&self) -> bool {
        self.accounts.len() > 1
            && matches!(
                self.screen,
                Screen::Connecting
                    | Screen::AuthPhone
                    | Screen::AuthCode
                    | Screen::AuthPassword
                    | Screen::AuthQr(_)
            )
    }

    pub fn recover_from_error(&mut self) {
        if self.accounts.is_empty() {
            let slot_num = self.accounts_file.next_slot.max(1);
            self.accounts_file.next_slot = slot_num + 1;
            let rec = AccountRecord {
                id: 1,
                slot: slot_num,
                ..Default::default()
            };
            self.accounts_file.active_id = rec.id;
            self.accounts_file.accounts.push(rec);
            self.persist_accounts();
            self.accounts.push(AccountSlot {
                id: 1,
                slot: slot_num,
                td: None,
                ui: AccountUi::default(),
                pending: VecDeque::new(),
                meta: AccountMeta::default(),
                connection: ConnectionStatus::Connecting,
                ready: false,
                pending_remove: false,
            });
            self.active = 0;
            self.restore_active_ui(AccountUi::default());
            self.start_client_for_slot(0);
        } else {
            self.remove_active_account();
        }
    }

    /// Switches back to another logged-in account while keeping the current auth session
    /// (phone / code / 2FA screen and TDLib client) alive so the user can check the login code.
    pub fn switch_back_from_auth(&mut self) {
        if !self.can_cancel_auth() {
            return;
        }
        let target_id = self
            .accounts
            .iter()
            .enumerate()
            .find(|(i, a)| *i != self.active && a.ready)
            .or_else(|| self.accounts.iter().enumerate().find(|(i, _)| *i != self.active))
            .map(|(_, a)| a.id);
        if let Some(id) = target_id {
            self.switch_account(id);
        }
    }

    pub fn cancel_add_account(&mut self) {
        if !self.can_cancel_auth() {
            return;
        }
        if let Some(td) = &self.td {
            td.close_client();
        }
        self.remove_active_account();
    }

    /// Removes an unauthenticated secondary slot directly from the account switcher.
    pub fn remove_unready_account(&mut self, slot_id: u64) {
        if self.accounts.len() <= 1 {
            return;
        }
        let Some(idx) = self.accounts.iter().position(|a| a.id == slot_id && !a.ready) else {
            return;
        };
        if idx == self.active {
            self.cancel_add_account();
            return;
        }
        let slot = self.accounts.remove(idx);
        if let Some(td) = &slot.td {
            td.detach_client();
        }
        if self.active > idx {
            self.active -= 1;
        }
        self.accounts_file.accounts.retain(|r| r.id != slot_id);
        self.persist_accounts();
    }

    pub(super) fn remove_active_account(&mut self) {
        if self.accounts.is_empty() {
            return;
        }
        let idx = self.active.min(self.accounts.len() - 1);
        let slot = self.accounts.remove(idx);
        if let Some(td) = &slot.td {
            td.detach_client();
        }
        self.accounts_file.accounts.retain(|r| r.id != slot.id);

        self.close_video();
        self.td = None;
        self.restore_active_ui(AccountUi::default());
        self.media.lightbox_path = None;

        if self.accounts.is_empty() {
            let slot_num = self.accounts_file.next_slot.max(1);
            self.accounts_file.next_slot = slot_num + 1;
            let id = slot.id.max(1) + 1;
            let rec = AccountRecord {
                id,
                slot: slot_num,
                ..Default::default()
            };
            self.accounts_file.accounts.push(rec);
            self.accounts.push(AccountSlot {
                id,
                slot: slot_num,
                td: None,
                ui: AccountUi::default(),
                pending: VecDeque::new(),
                meta: AccountMeta::default(),
                connection: ConnectionStatus::Connecting,
                ready: false,
                pending_remove: false,
            });
            self.active = 0;
            self.accounts_file.active_id = id;
            self.persist_accounts();
            self.start_client_for_slot(0);
        } else {
            let target = self
                .accounts
                .iter()
                .position(|a| a.ready)
                .unwrap_or_else(|| idx.min(self.accounts.len() - 1));
            self.active = target;
            self.td = self.accounts[target].td.clone();
            let ui = std::mem::take(&mut self.accounts[target].ui);
            self.restore_active_ui(ui);
            if self.td.is_none() {
                self.start_client_for_slot(target);
            }
            let pending = std::mem::take(&mut self.accounts[target].pending);
            for ev in pending {
                self.apply_event(ev);
            }
            self.rebuild_chat_order();
            self.accounts_file.active_id = self.accounts[target].id;
            self.persist_accounts();
        }
    }

    pub(super) fn route_event(&mut self, account_id: u64, ev: TdEvent) {
        if self
            .accounts
            .get(self.active)
            .is_some_and(|a| a.id == account_id)
        {
            self.apply_event(ev);
            return;
        }
        let Some(idx) = self.accounts.iter().position(|a| a.id == account_id) else {
            return;
        };
        match &ev {
            TdEvent::ConnectionState(st) => {
                self.accounts[idx].connection = *st;
            }
            TdEvent::AuthState(auth) => match auth {
                AuthStateEvent::Ready => {
                    self.accounts[idx].ready = true;
                }
                AuthStateEvent::Closed => {
                    if self.accounts[idx].pending_remove {
                        let slot = self.accounts.remove(idx);
                        if let Some(td) = &slot.td {
                            td.detach_client();
                        }
                        self.accounts_file.accounts.retain(|r| r.id != slot.id);
                        if idx < self.active && self.active > 0 {
                            self.active -= 1;
                        }
                        self.persist_accounts();
                        return;
                    }
                    self.accounts[idx].ready = false;
                    self.accounts[idx].td = None;
                    self.accounts[idx].ui.screen = Screen::Connecting;
                    self.accounts[idx].ui.status_hint =
                        "Сессия завершена. Войдите снова.".into();
                    return;
                }
                AuthStateEvent::WaitPhoneNumber
                | AuthStateEvent::WaitCode(_)
                | AuthStateEvent::WaitPassword
                | AuthStateEvent::WaitOtherDeviceConfirmation(_) => {
                    self.accounts[idx].ready = false;
                }
            },
            TdEvent::Me(me) => {
                let mut path_to_request = None;
                {
                    let slot = &mut self.accounts[idx];
                    slot.meta.first_name = me.first_name.clone();
                    slot.meta.last_name = me.last_name.clone();
                    slot.meta.username = me.username.clone();
                    slot.meta.phone = me.phone.clone();
                    slot.meta.photo_file_id = me.photo_file_id;
                    slot.meta.photo_path = me.photo_path.clone();
                    if let Some(p) = &me.photo_path {
                        path_to_request = Some(p.clone());
                    }
                }
                if let Some(p) = path_to_request {
                    self.media.images.request(p, true);
                }
                self.sync_meta_to_file(idx);
            }
            TdEvent::FileDownloaded { file_id, path } => {
                let mut matched = false;
                {
                    let slot = &mut self.accounts[idx];
                    if slot.meta.photo_file_id == Some(*file_id) {
                        slot.meta.photo_path = Some(path.clone());
                        matched = true;
                    }
                }
                if matched {
                    self.media.images.request(path.clone(), true);
                    self.sync_meta_to_file(idx);
                }
            }
            _ => {}
        }
        self.accounts[idx].pending.push_back(ev);
    }
}
