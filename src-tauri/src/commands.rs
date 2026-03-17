use crate::{api, auth, history, settings, AppState};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::State;
use tauri_plugin_autostart::ManagerExt;

#[derive(Debug, Serialize)]
pub struct AuthStatus {
    pub authenticated: bool,
}

#[derive(Debug, Serialize)]
pub struct StartAuthResult {
    pub auth_url: String,
}

/// PKCE フロー中の verifier・state・auth_url を一時保持
pub struct PkceState(pub Mutex<Option<auth::PkceSession>>);

#[tauri::command]
pub async fn get_auth_status(state: State<'_, AppState>) -> Result<AuthStatus, String> {
    let data = state.app_data.lock().unwrap().clone();
    let authenticated = auth::load_credentials(&data).is_some();
    Ok(AuthStatus { authenticated })
}

#[tauri::command]
pub async fn start_auth(pkce_state: State<'_, PkceState>) -> Result<StartAuthResult, String> {
    let session = auth::generate_pkce_session();
    let auth_url = session.auth_url.clone();
    *pkce_state.0.lock().unwrap() = Some(session);
    Ok(StartAuthResult { auth_url })
}

#[tauri::command]
pub async fn complete_auth(
    code: String,
    pkce_state: State<'_, PkceState>,
    app_state: State<'_, AppState>,
) -> Result<(), String> {
    let session = pkce_state
        .0
        .lock()
        .unwrap()
        .take()
        .ok_or("認証セッションが見つかりません。再度試してください。")?;

    // "code#state" 形式をパース
    let (auth_code, returned_state) = auth::parse_auth_code(&code);

    // state が含まれていた場合は検証する
    if let Some(returned) = returned_state {
        if returned != session.state {
            return Err("OAuth state が一致しません。再度認証してください。".to_string());
        }
    }

    let creds = auth::exchange_code(&auth_code, &session.verifier, &session.state)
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
    let mut creds = auth::load_credentials(&data_dir).ok_or("未認証")?;

    // トークンが期限切れなら更新
    if chrono::Utc::now().timestamp() >= creds.expires_at - 60 {
        creds = auth::refresh_tokens(&creds.refresh_token)
            .await
            .map_err(|e| e.to_string())?;
        auth::save_credentials(&data_dir, &creds).map_err(|e| e.to_string())?;
    }

    let usage = api::fetch_usage(&creds.access_token).await.map_err(|e| {
        // 401 が返ってきたらクレデンシャルをクリアして認証切れを通知
        if e.to_string().contains("unauthorized") {
            auth::clear_credentials(&data_dir);
        }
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

    // スタートアップ登録を設定値に同期
    let autostart = app.autolaunch();
    if s.start_on_boot {
        autostart.enable().map_err(|e| e.to_string())?;
    } else {
        autostart.disable().map_err(|e| e.to_string())?;
    }

    Ok(())
}
