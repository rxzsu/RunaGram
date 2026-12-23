use super::*;
use crate::proxy::ProxySettings;

impl State {
    pub fn save_and_apply_proxy(&mut self) {
        let port = self.proxy.port.text.trim().parse::<u16>().unwrap_or(0);
        let settings = ProxySettings {
            proxy_type: self.proxy.proxy_type,
            server: self.proxy.server.text.trim().to_string(),
            port,
            username: self.proxy.user.text.trim().to_string(),
            password: self.proxy.pass.text.clone(),
            secret: self.proxy.secret.text.trim().to_string(),
        };
        if let Err(err) = crate::proxy::save_proxy_settings(&settings) {
            self.proxy.status = err;
            return;
        }
        if let Some(td) = &self.td {
            td.add_proxy(&settings);
        }
        self.proxy.status = "Сохранено и применено".into();
        self.proxy.open = false;
    }
}
