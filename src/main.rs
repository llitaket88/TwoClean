#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod models;
mod platform;

use app::TwoCleanApp;
use gpui_kit::component::{Theme, TitleBar};
use gpui_kit::*;
use gpui_kit_native_http::ReqwestClient;
use std::sync::Arc;

fn main() {
    let Some(_instance) = platform::SingleInstance::new("TwoClean_UniqueMutex") else {
        platform::show_already_running_message();
        return;
    };

    application().with_assets(assets::AllAssets).run(|cx| {
        init(cx);

        let http_agent = format!("TwoClean/{}", env!("CARGO_PKG_VERSION"));
        let http_client = Arc::new(ReqwestClient::user_agent(&http_agent).unwrap());
        cx.set_http_client(http_client);

        let window_options = WindowOptions {
            titlebar: Some(TitleBar::title_bar_options()),
            window_bounds: Some(WindowBounds::centered(None, size(px(1024.), px(640.)), cx)),
            window_min_size: Some(size(px(1024.), px(640.))),
            ..Default::default()
        };

        open_window(window_options, cx, |window, cx| {
            Theme::sync_system_appearance(Some(window), cx);
            window.set_window_title("TwoClean - Очистка кэша 1С");
            window.activate_window();

            cx.new(|cx| TwoCleanApp::new(window, cx))
        })
        .detach_and_log_err(cx);
    });
}
