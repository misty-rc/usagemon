use crate::{api, auth, history, settings, AppState};
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Debug, Serialize)]
pub struct AuthStatus {
    pub authenticated: bool,
}

#[derive(Debug, Serialize)]
pub struct StartAuthResult {
    pub auth_url: String,
}

// PKCE セッションを一時保持するためのスレッドセーフな状態
use std::sync::Mutex;
pub struct PkceState(pub Mutex<Option<String>>); // verifier を保持

#[tauri::command]
pub async fn get_auth_status(state: State<'_, AppState>) -> Result<AuthStatus, String> {
    let data = state.app_data.lock().unwrap().clone();
    let authenticated = auth::load_credentials(&data).is_some();
    Ok(AuthStatus { authenticated })
}

#[tauri::command]
pub async fn start_auth(pkce_state: State<'_, PkceState>) -> Result<StartAuthResult, String> {
    let session = auth::generate_pkce_session();
    *pkce_state.0.lock().unwrap() = Some(session.verifier);
    Ok(StartAuthResult { auth_url: session.auth_url })
}

#[tauri::command]
pub async fn complete_auth(
    code: String,
    pkce_state: State<'_, PkceState>,
    app_state: State<'_, AppState>,
) -> Result<(), String> {
    let verifier = pkce_state
        .0
        .lock()
        .unwrap()
        .take()
        .ok_or("認証セッションが見つかりません。再度試してください。")?;

    let creds = auth::exchange_code(&code, &verifier)
        .await
        .map_err(|e| e.to_string())?;

    let data = app_state.app_data.lock().unwrap().clone();
    auth::save_credentials(&data, &creds).map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub async fn logout(state: State<'_, AppState>) -> Result<(), String> {
    let data = state.app_data.lock().unwrap().clone();
    auth::clear_credentials(&data);
    Ok(())
}

#[tauri::command]
pub async fn fetch_usage(state: State<'_, AppState>) -> Result<api::UsageData, String> {
    let data_dir = state.app_data.lock().unwrap().clone();
    let mut creds = auth::load_credentials(&data_dir)
        .ok_or("未認証")?;

    // トークンが期限切れなら更新
    if chrono::Utc::now().timestamp() >= creds.expires_at - 60 {
        creds = auth::refresh_tokens(&creds.refresh_token)
            .await
            .map_err(|e| e.to_string())?;
        auth::save_credentials(&data_dir, &creds).map_err(|e| e.to_string())?;
    }

    let usage = api::fetch_usage(&creds.access_token)
        .await
        .map_err(|e| e.to_string())?;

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
    /// 取得する期間 (秒)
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
) -> Result<(), String> {
    let data_dir = state.app_data.lock().unwrap().clone();
    settings::save_settings(&data_dir, &s).map_err(|e| e.to_string())
}
