use super::client::TdClient;
use super::parse::parse_update;
use super::types::*;
use crate::paths::user_data_root;
use libloading::{Library, Symbol};
use serde_json::{Value, json};
use std::ffi::{CStr, CString, c_char, c_double, c_int};
use std::sync::{Arc, mpsc};
use std::thread;

type TdCreateClientIdFn = unsafe extern "C" fn() -> c_int;
type TdSendFn = unsafe extern "C" fn(c_int, *const c_char);
type TdReceiveFn = unsafe extern "C" fn(c_double) -> *const c_char;

impl TdClient {
    pub fn start(tx: mpsc::Sender<TdEvent>, waker: Option<rune::Waker>) -> Result<Arc<Self>, String> {
        let dll_path = Self::find_dll().ok_or_else(|| {
            format!(
                "Не найден libtdjson.dll (положи рядом с exe, в {} или задай TELEGGO_RESOURCE_DIR)",
                user_data_root().display()
            )
        })?;

        let lib = unsafe { Library::new(&dll_path) }
            .map_err(|e| format!("Ошибка загрузки {}: {e}", dll_path.display()))?;
        let lib = Arc::new(lib);

        let create_client_id: TdCreateClientIdFn = unsafe {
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

        let client_id = unsafe { create_client_id() };
        let client = Arc::new(Self {
            _lib: lib.clone(),
            client_id,
            send_fn,
        });

        client.send_json(json!({
            "@type": "setLogVerbosityLevel",
            "new_verbosity_level": 1
        }));

        let rx_lib = lib;
        let rx_send = send_fn;
        let rx_client_id = client_id;
        let cfg_for_loop = Self::load_config();
        thread::spawn(move || {
            let _keep_lib = rx_lib;
            let emit = |ev: TdEvent| { let _ = tx.send(ev); if let Some(w) = &waker { w(); } };
            loop {
                let raw = unsafe { receive_fn(0.5) };
                if raw.is_null() {
                    continue;
                }
                let text = unsafe { CStr::from_ptr(raw) }.to_string_lossy();
                let Ok(val) = serde_json::from_str::<Value>(&text) else {
                    continue;
                };
                match val.get("@type").and_then(|v| v.as_str()) {
                    Some("updateAuthorizationState") => {
                        if let Some(state) = val.get("authorization_state") {
                            let state_type =
                                state.get("@type").and_then(|v| v.as_str()).unwrap_or("");
                            eprintln!("[TDLib] auth state: {state_type}");
                            match state_type {
                                "authorizationStateWaitTdlibParameters" => {
                                    if let Some((cfg, cfg_path)) = &cfg_for_loop {
                                        let base = cfg_path
                                            .parent()
                                            .unwrap_or_else(|| std::path::Path::new("."));
                                        let db_dir = base
                                            .join(&cfg.database_directory)
                                            .to_string_lossy()
                                            .replace('/', "\\");
                                        let files_dir = base
                                            .join(&cfg.files_directory)
                                            .to_string_lossy()
                                            .replace('/', "\\");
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
                                            "application_version": "0.1.0"
                                        });
                                        if let Ok(s) = CString::new(params.to_string()) {
                                            unsafe { rx_send(rx_client_id, s.as_ptr()) };
                                        }
                                    } else {
                                        let _ = emit(TdEvent::Error(
                                            "Не найден tdlib.config.json".to_string(),
                                        ));
                                    }
                                }
                                "authorizationStateWaitPhoneNumber" => {
                                    let _ = emit(TdEvent::AuthState(AuthStateEvent::WaitPhoneNumber));
                                }
                                "authorizationStateWaitCode" => {
                                    let _ = emit(TdEvent::AuthState(AuthStateEvent::WaitCode));
                                }
                                "authorizationStateWaitPassword" => {
                                    let _ =
                                        emit(TdEvent::AuthState(AuthStateEvent::WaitPassword));
                                }
                                "authorizationStateWaitOtherDeviceConfirmation" => {
                                    let link = state
                                        .get("link")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("")
                                        .to_string();
                                    let _ = emit(TdEvent::AuthState(
                                        AuthStateEvent::WaitOtherDeviceConfirmation(link),
                                    ));
                                }
                                "authorizationStateReady" => {
                                    let _ = emit(TdEvent::AuthState(AuthStateEvent::Ready));
                                }
                                "authorizationStateClosed" => {
                                    let _ = emit(TdEvent::AuthState(AuthStateEvent::Closed));
                                    break;
                                }
                                _ => {}
                            }
                        }
                    }
                    Some("ok") => {
                        if val.get("@extra").and_then(|v| v.as_str()) == Some("loadChats") {
                            let req = json!({
                                "@type": "loadChats",
                                "@extra": "loadChats",
                                "chat_list": { "@type": "chatListMain" },
                                "limit": 100
                            });
                            if let Ok(c_req) = CString::new(req.to_string()) {
                                unsafe { rx_send(rx_client_id, c_req.as_ptr()) };
                            }
                        } else {
                            for ev in parse_update(&val) {
                                emit(ev);
                            }
                        }
                    }
                    _ => {
                        for ev in parse_update(&val) {
                            emit(ev);
                        }
                    }
                }
            }
        });

        client.send_json(json!({
            "@type": "getAuthorizationState"
        }));

        Ok(client)
    }
}
