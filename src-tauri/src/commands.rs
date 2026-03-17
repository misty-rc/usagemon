use crate::{api, auth, history, settings, AppState};
use serde::Deserialize;
use tauri::State;
use tauri_plugin_autostart::ManagerExt;

#[tauri::command]
pub async fn get_auth_status(state: State<'_, AppState>) -> Result<bool, String> {
    let data = state.app_data.lock().unwrap().clone();
    Ok(auth::load_credentials(&data).is_some())
}

#[tauri::command]
pub async fn fetch_usage(state: State<'_, AppState>) -> Result<api::UsageData, String> {
    let data_dir = state.app_data.lock().unwrap().clone();
    let mut creds = auth::load_credentials(&data_dir)
        .ok_or("Claude Code credentials not found. Please log in to Claude Code.")?;

    // トークンが期限切れなら更新
    if chrono::Utc::now().timestamp() >= creds.expires_at - 60 {
        creds = auth::refresh_tokens(&creds.refresh_token)
            .await
            .map_err(|e| e.to_string())?;
        let _ = auth::save_credentials(&data_dir, &creds);
    }

    let usage = api::fetch_usage(&creds.access_token).await.map_err(|e| {
        e.to_string()
    })?;

    // 履歴に追記して保存
    let mut hist = history::load_history(&data_dir);
    history::append_point(
        &mut hist,
        history::HistoryPoint {
            timestamp: usage.fetched_at,
            pct_5h: usage.window_5h.percent,
            pct_7d: usage.window_7d.percent,
        },
    );
    let _ = history::save_history(&data_dir, &hist);

    Ok(usage)
}

#[derive(Debug, Deserialize)]
pub struct HistoryRequest {
    pub duration_secs: i64,
}

#[tauri::command]
pub async fn get_history(
    req: HistoryRequest,
    state: State<'_, AppState>,
) -> Result<Vec<history::HistoryPoint>, String> {
    let data_dir = state.app_data.lock().unwrap().clone();
    let hist = history::load_history(&data_dir);
    Ok(history::filter_by_duration(&hist, req.duration_secs))
}

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<settings::Settings, String> {
    let data_dir = state.app_data.lock().unwrap().clone();
    Ok(settings::load_settings(&data_dir))
}

#[tauri::command]
pub async fn save_settings_cmd(
    s: settings::Settings,
    state: State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<(), String> {
    let data_dir = state.app_data.lock().unwrap().clone();
    settings::save_settings(&data_dir, &s).map_err(|e| e.to_string())?;

    let autostart = app.autolaunch();
    if s.start_on_boot {
        autostart.enable().map_err(|e| e.to_string())?;
    } else {
        let _ = autostart.disable();
    }

    Ok(())
}

