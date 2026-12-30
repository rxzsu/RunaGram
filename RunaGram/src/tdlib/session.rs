use super::client::TdClient;
use super::parse::parse_update;
use super::types::*;
use crate::paths::user_data_root;
use libloading::{Library, Symbol};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::ffi::{CStr, CString, c_char, c_double, c_int};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, mpsc};
use std::thread;

type TdCreateClientIdFn = unsafe extern "C" fn() -> c_int;
type TdSendFn = unsafe extern "C" fn(c_int, *const c_char);
type TdReceiveFn = unsafe extern "C" fn(c_double) -> *const c_char;

struct Route {
    client_id: c_int,
    account_id: u64,
    slot: u32,
    tx: mpsc::Sender<(u64, TdEvent)>,
    waker: Option<rune::Waker>,
    cfg: Option<(TdConfig, PathBuf)>,
}

struct Runtime {
    lib: Arc<Library>,
    send_fn: TdSendFn,
    create_fn: TdCreateClientIdFn,
    routes: Arc<Mutex<HashMap<c_int, Arc<Route>>>>,
}

static RUNTIME: OnceLock<Result<Runtime, String>> = OnceLock::new();

fn runtime() -> Result<&'static Runtime, String> {
    RUNTIME
        .get_or_init(Runtime::init)
        .as_ref()
        .map_err(|e| e.clone())
}

fn account_dirs(_cfg: &TdConfig, cfg_path: &std::path::Path, slot: u32) -> (String, String) {
    let base = cfg_path
        .parent()
        .unwrap_or_else(|| std::path::Path::new("."));
    let acc_dir = base.join("data").join("accounts").join(format!("acc{slot}"));
    (
        acc_dir.join("db").to_string_lossy().replace('/', "\\"),
        acc_dir.join("files").to_string_lossy().replace('/', "\\"),
    )
}

fn emit(route: &Route, ev: TdEvent) {
    let _ = route.tx.send((route.account_id, ev));
    if let Some(w) = &route.waker {
        w();
    }
}

fn handle_message(
    route: &Route,
    val: &Value,
    send_fn: TdSendFn,
    routes: &Arc<Mutex<HashMap<c_int, Arc<Route>>>>,
) {
    match val.get("@type").and_then(|v| v.as_str()) {
        Some("updateAuthorizationState") => {
            if let Some(state) = val.get("authorization_state") {
                let state_type = state.get("@type").and_then(|v| v.as_str()).unwrap_or("");
                crate::log::td(format!("auth state: {state_type}"));
                match state_type {
                    "authorizationStateWaitTdlibParameters" => {
                        if let Some((cfg, cfg_path)) = &route.cfg {
                            let (db_dir, files_dir) = account_dirs(cfg, cfg_path, route.slot);
                            let params = json!({
                                "@type": "setTdlibParameters",
                                "use_test_dc": cfg.use_test_dc,
                                "database_directory": db_dir,
                                "files_directory": files_dir,
                                "use_file_database": true,
                                "use_chat_info_database": true,
                                "use_message_database": true,
                                "use_secret_chats": false,
                                "api_id": cfg.api_id,
                                "api_hash": cfg.api_hash,
                                "system_language_code": "ru",
                                "device_model": "RunaGram",
                                "system_version": "Windows",
                                "application_version": env!("CARGO_PKG_VERSION")
                            });
                            if let Ok(s) = CString::new(params.to_string()) {
                                unsafe { send_fn(route.client_id, s.as_ptr()) };
                            }
                        } else {
                            emit(
                                route,
                                TdEvent::Error(
                                    "Не найден tdlib.config.json — поместите его рядом с runagram.exe или в %APPDATA%\\RunaGram\\"
                                        .to_string(),
                                ),
                            );
                        }
                    }
                    "authorizationStateWaitPhoneNumber" => {
                        emit(route, TdEvent::AuthState(AuthStateEvent::WaitPhoneNumber));
                    }
                    "authorizationStateWaitCode" => {
                        let code_type = state
                            .get("code_info")
                            .and_then(|ci| ci.get("type"))
                            .and_then(|t| t.get("@type"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("unknown");
                        let len = state
                            .get("code_info")
                            .and_then(|ci| ci.get("type"))
                            .and_then(|t| t.get("length"))
                            .and_then(|v| v.as_u64())
                            .map(|n| (n as usize).clamp(4, 8))
                            .unwrap_or(5);
                        crate::log::td(format!("auth wait code: type={code_type} len={len}"));
                        emit(route, TdEvent::AuthState(AuthStateEvent::WaitCode(len)));
                    }
                    "authorizationStateWaitPassword" => {
                        emit(route, TdEvent::AuthState(AuthStateEvent::WaitPassword));
                    }
                    "authorizationStateWaitOtherDeviceConfirmation" => {
                        let link = state
                            .get("link")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        emit(
                            route,
                            TdEvent::AuthState(AuthStateEvent::WaitOtherDeviceConfirmation(link)),
                        );
                    }
                    "authorizationStateReady" => {
                        emit(route, TdEvent::AuthState(AuthStateEvent::Ready));
                    }
                    "authorizationStateClosed" => {
                        emit(route, TdEvent::AuthState(AuthStateEvent::Closed));
                        routes
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .remove(&route.client_id);
                    }
                    _ => {}
                }
            }
        }
        Some("ok") if val.get("@extra").and_then(|v| v.as_str()) == Some("loadChats") => {
            let req = json!({
                "@type": "loadChats",
                "@extra": "loadChats",
                "chat_list": { "@type": "chatListMain" },
                "limit": 100
            });
            if let Ok(c_req) = CString::new(req.to_string()) {
                unsafe { send_fn(route.client_id, c_req.as_ptr()) };
            }
        }
        _ => {
            for ev in parse_update(val) {
                emit(route, ev);
            }
        }
    }
}

impl Runtime {
    fn init() -> Result<Self, String> {
        let dll_path = TdClient::find_dll().ok_or_else(|| {
            format!(
                "Не найден libtdjson.dll (положи рядом с exe, в {} или задай RUNAGRAM_RESOURCE_DIR)",
                user_data_root().display()
            )
        })?;

        let lib = unsafe { Library::new(&dll_path) }
            .map_err(|e| format!("Ошибка загрузки {}: {e}", dll_path.display()))?;
        let lib = Arc::new(lib);

        let create_fn: TdCreateClientIdFn = unsafe {
            let sym: Symbol<TdCreateClientIdFn> = lib
                .get(b"td_create_client_id\0")
                .map_err(|e| format!("Нет td_create_client_id: {e}"))?;
            *sym
        };
        let send_fn: TdSendFn = unsafe {
            let sym: Symbol<TdSendFn> = lib
                .get(b"td_send\0")
                .map_err(|e| format!("Нет td_send: {e}"))?;
            *sym
        };
        let receive_fn: TdReceiveFn = unsafe {
            let sym: Symbol<TdReceiveFn> = lib
                .get(b"td_receive\0")
                .map_err(|e| format!("Нет td_receive: {e}"))?;
            *sym
        };

        let routes: Arc<Mutex<HashMap<c_int, Arc<Route>>>> =
            Arc::new(Mutex::new(HashMap::new()));
        let routes_thread = routes.clone();
        let lib_thread = lib.clone();
        thread::spawn(move || {
            let _keep_lib = lib_thread;
            loop {
                let raw = unsafe { receive_fn(0.5) };
                if raw.is_null() {
                    continue;
                }
                let text = unsafe { CStr::from_ptr(raw) }.to_string_lossy();
                let Ok(val) = serde_json::from_str::<Value>(&text) else {
                    continue;
                };
                let client_id = val
                    .get("@client_id")
                    .and_then(|v| v.as_i64())
                    .map(|v| v as c_int);
                let route = {
                    let map = routes_thread.lock().unwrap_or_else(|e| e.into_inner());
                    match client_id {
                        // Never route a message from a detached/closed client_id into another account!
                        Some(cid) => map.get(&cid).cloned(),
                        None if map.len() == 1 => map.values().next().cloned(),
                        None => None,
                    }
                };
                let Some(route) = route else {
                    continue;
                };
                handle_message(&route, &val, send_fn, &routes_thread);
            }
        });

        Ok(Self {
            lib,
            send_fn,
            create_fn,
            routes,
        })
    }
}

impl TdClient {
    pub fn start_account(
        account_id: u64,
        slot: u32,
        tx: mpsc::Sender<(u64, TdEvent)>,
        waker: Option<rune::Waker>,
    ) -> Result<Arc<Self>, String> {
        let rt = runtime()?;
        let client_id = unsafe { (rt.create_fn)() };
        let route = Arc::new(Route {
            client_id,
            account_id,
            slot,
            tx,
            waker,
            cfg: Self::load_config(),
        });
        rt.routes
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(client_id, route);

        let client = Arc::new(Self {
            _lib: rt.lib.clone(),
            client_id,
            send_fn: rt.send_fn,
        });

        client.send_json(json!({
            "@type": "setLogVerbosityLevel",
            "new_verbosity_level": 1
        }));
        client.send_json(json!({
            "@type": "getAuthorizationState"
        }));

        Ok(client)
    }

    /// Removes the client route from the shared receiver without sending anything.
    pub fn detach_client(&self) {
        if let Ok(rt) = runtime() {
            rt.routes
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .remove(&self.client_id);
        }
    }

    /// Asks TDLib to flush and close this client (used when cancelling a new login).
    pub fn close_client(&self) {
        self.send_json(json!({
            "@type": "close"
        }));
        self.detach_client();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multi_client_routes_events_by_account() {
        let Some((cfg, _)) = TdClient::load_config() else {
            return;
        };
        if TdClient::find_dll().is_none() {
            return;
        }
        let tmp = std::env::temp_dir().join(format!("runagram_multi_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let Ok(()) = std::fs::create_dir_all(&tmp) else {
            return;
        };
        let raw = json!({
            "api_id": cfg.api_id,
            "api_hash": cfg.api_hash,
            "use_test_dc": cfg.use_test_dc,
            "database_directory": "db",
            "files_directory": "files"
        });
        let cfg_path = tmp.join("tdlib.config.json");
        if std::fs::write(&cfg_path, raw.to_string()).is_err() {
            return;
        }
        // SAFETY: only this test reads RUNAGRAM_CONFIG.
        unsafe { std::env::set_var("RUNAGRAM_CONFIG", &cfg_path) };

        let (tx, rx) = mpsc::channel();
        let c1 = TdClient::start_account(101, 0, tx.clone(), None).expect("client 1");
        let c2 = TdClient::start_account(102, 1, tx, None).expect("client 2");

        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
        let mut got1 = false;
        let mut got2 = false;
        while std::time::Instant::now() < deadline && !(got1 && got2) {
            if let Ok((account_id, ev)) = rx.recv_timeout(std::time::Duration::from_millis(200))
                && matches!(ev, TdEvent::AuthState(_))
            {
                if account_id == 101 {
                    got1 = true;
                }
                if account_id == 102 {
                    got2 = true;
                }
            }
        }
        c1.detach_client();
        c2.detach_client();
        // SAFETY: only this test reads RUNAGRAM_CONFIG.
        unsafe { std::env::remove_var("RUNAGRAM_CONFIG") };
        let _ = std::fs::remove_dir_all(&tmp);
        assert!(got1, "account 101 got no auth event");
        assert!(got2, "account 102 got no auth event");
    }
}
