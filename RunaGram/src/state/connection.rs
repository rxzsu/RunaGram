use super::*;

/// Delay before the first automatic reconnect attempt after the connection drops.
const FIRST_RETRY_DELAY: std::time::Duration = std::time::Duration::from_secs(10);
/// Interval between automatic reconnect attempts while the connection is down.
const RETRY_INTERVAL: std::time::Duration = std::time::Duration::from_secs(15);

impl State {
    /// Records a new connection state from TDLib and resets retry timers when it changes.
    pub fn note_connection(&mut self, st: ConnectionStatus) {
        if self.sidebar.connection != st {
            let now = std::time::Instant::now();
            self.sidebar.connection = st;
            self.connection_since = now;
            if matches!(st, ConnectionStatus::Ready | ConnectionStatus::Updating) {
                self.connection_attempts = 0;
                self.connection_retry_at = now;
            } else {
                self.connection_retry_at = now + FIRST_RETRY_DELAY;
            }
        }
        if let Some(a) = self.accounts.get_mut(self.active) {
            a.connection = st;
        }
    }

    /// Forces a fresh connection attempt without restarting the app: re-enables the saved
    /// proxy (or re-applies it when its id is unknown), otherwise nudges TDLib's network state.
    pub fn retry_connection(&mut self) {
        let Some(td) = &self.td else {
            return;
        };
        let proxy = crate::proxy::load_proxy_settings();
        let has_proxy = !proxy.server.trim().is_empty() && proxy.port > 0;
        if has_proxy {
            if let Some(id) = self.proxy.active_id {
                td.disable_proxy();
                td.enable_proxy(id);
            } else {
                td.disable_proxy();
                td.add_proxy(&proxy);
            }
            self.proxy.status = "Переподключение через прокси…".into();
            self.proxy.status_is_error = false;
        } else {
            td.reconnect_network();
        }
        self.connection_attempts = self.connection_attempts.saturating_add(1);
        self.connection_retry_at = std::time::Instant::now() + RETRY_INTERVAL;
    }

    /// Watchdog poll: retries automatically while disconnected. Returns `(changed, wake)`.
    pub fn poll_connection(&mut self) -> (bool, bool) {
        let st = self.sidebar.connection;
        if matches!(st, ConnectionStatus::Ready | ConnectionStatus::Updating) {
            return (false, false);
        }
        if std::time::Instant::now() >= self.connection_retry_at {
            self.retry_connection();
            return (true, true);
        }
        (false, true)
    }
}
