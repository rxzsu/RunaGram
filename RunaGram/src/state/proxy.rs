use super::*;
use crate::proxy::ProxySettings;

impl State {
    pub fn save_and_apply_proxy(&mut self) {
        let server = self.proxy.server.text.trim().to_string();
        if server.is_empty() {
            self.proxy.status = "Укажите адрес сервера прокси".into();
            self.proxy.status_is_error = true;
            return;
        }
        let port = match self.proxy.port.text.trim().parse::<u16>() {
            Ok(port) if port > 0 => port,
            _ => {
                self.proxy.status = "Укажите корректный порт прокси (1–65535)".into();
                self.proxy.status_is_error = true;
                return;
            }
        };
        let settings = ProxySettings {
            proxy_type: self.proxy.proxy_type,
            server,
            port,
            username: self.proxy.user.text.trim().to_string(),
            password: self.proxy.pass.text.clone(),
            secret: self.proxy.secret.text.trim().to_string(),
        };
        if let Err(err) = crate::proxy::save_proxy_settings(&settings) {
            self.proxy.status = err;
            self.proxy.status_is_error = true;
            return;
        }
        if let Some(td) = &self.td {
            td.add_proxy(&settings);
            self.proxy.status = "Применение прокси…".into();
        } else {
            self.proxy.status = "Сохранено. Прокси применится при входе.".into();
        }
        self.proxy.status_is_error = false;
    }
}
