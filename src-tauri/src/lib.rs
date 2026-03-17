mod api;
mod auth;
mod commands;
mod history;
mod settings;

use commands::PkceState;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager,
};

pub struct AppState {
    pub app_data: Mutex<PathBuf>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .setup(|app| {
            // アプリデータディレクトリを確定
            let data_dir = app
                .path()
                .app_data_dir()
                .expect("app_data_dir の取得に失敗");
            std::fs::create_dir_all(&data_dir)?;

            app.manage(AppState {
                app_data: Mutex::new(data_dir),
            });
            app.manage(PkceState(Mutex::new(None::<auth::PkceSession>)));

            // メインウィンドウを起動時は非表示にする
            if let Some(win) = app.get_webview_window("main") {
                win.hide()?;
            }

            // システムトレイを構築
            build_tray(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_auth_status,
            commands::start_auth,
            commands::complete_auth,
            commands::logout,
            commands::fetch_usage,
            commands::get_history,
            commands::get_settings,
            commands::save_settings_cmd,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn build_tray(app: &tauri::App) -> tauri::Result<()> {
    let refresh = MenuItem::with_id(app, "refresh", "今すぐ更新", true, None::<&str>)?;
    let separator = tauri::menu::PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "終了", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&refresh, &separator, &quit])?;

    TrayIconBuilder::new()
        .icon(app.default_window_icon().unwrap().clone())
        .tooltip("usagemon — Claude Usage Monitor")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, .. } = event {
                let app = tray.app_handle();
                if let Some(win) = app.get_webview_window("main") {
                    if win.is_visible().unwrap_or(false) {
                        let _ = win.hide();
                    } else {
                        let _ = win.show();
                        let _ = win.set_focus();
                    }
                }
            }
        })
        .on_menu_event(|app, event| match event.id.as_ref() {
            "refresh" => {
                // フロントエンドにリフレッシュイベントを送信
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.emit("refresh-requested", ());
                }
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;

    Ok(())
}
