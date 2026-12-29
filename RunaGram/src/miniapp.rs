//! Lazy Mini Apps launcher.
//!
//! By default (`miniapps` feature disabled) no WebView runtime is compiled or
//! spawned — Mini Apps open in the system browser via `rune::open_path`.
//! When built with `--features miniapps` (`wry` + `tao`), the WebView2 window
//! is created lazily on a dedicated thread only when `open()` is actually
//! called; while idle, zero threads and zero WebView processes exist.

pub fn open(url: &str) {
    if url.trim().is_empty() {
        return;
    }
    #[cfg(feature = "miniapps")]
    {
        open_webview_lazy(url.to_string());
    }
    #[cfg(not(feature = "miniapps"))]
    {
        #[cfg(target_os = "windows")]
        {
            // `ShellExecuteExW` (used by `rune::open_path`) fails with os error 2 on long
            // Telegram Mini App URLs containing `#tgWebAppData=...` fragments.
            // `rundll32 url.dll,FileProtocolHandler` handles them cleanly.
            let _ = std::process::Command::new("rundll32.exe")
                .args(["url.dll,FileProtocolHandler", url])
                .spawn();
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = rune::open_path(url);
        }
    }
}

pub fn status_message() -> &'static str {
    #[cfg(feature = "miniapps")]
    {
        "Мини-приложение открыто в окне WebView"
    }
    #[cfg(not(feature = "miniapps"))]
    {
        "Мини-приложение открыто в браузере (для WebView: --features miniapps)"
    }
}

#[cfg(feature = "miniapps")]
fn open_webview_lazy(url: String) {
    std::thread::Builder::new()
        .name("runagram-miniapp".into())
        .spawn(move || {
            use tao::{
                event::{Event, WindowEvent},
                event_loop::{ControlFlow, EventLoopBuilder},
                platform::run_return::EventLoopExtRunReturn,
                platform::windows::EventLoopBuilderExtWindows,
                window::WindowBuilder,
            };
            use wry::WebViewBuilder;

            let mut event_loop = EventLoopBuilder::new()
                .with_any_thread(true)
                .build();
            let Ok(window) = WindowBuilder::new()
                .with_title("RunaGram Mini App")
                .with_inner_size(tao::dpi::LogicalSize::new(420.0, 720.0))
                .build(&event_loop)
            else {
                return;
            };
            let Ok(_webview) = WebViewBuilder::new()
                .with_url(&url)
                .build(&window)
            else {
                return;
            };
            event_loop.run_return(move |event, _, control_flow| {
                *control_flow = ControlFlow::Wait;
                if let Event::WindowEvent {
                    event: WindowEvent::CloseRequested,
                    ..
                } = event
                {
                    *control_flow = ControlFlow::Exit;
                }
            });
        })
        .ok();
}
