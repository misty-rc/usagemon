use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const TOKEN_URL: &str = "https://platform.claude.com/v1/oauth/token";
const CLIENT_ID: &str = "9d1c250a-e61b-44d9-88ed-5944d1962f5e";

/// ~/.claude/.credentials.json のフォーマット
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ClaudeAiOauth {
    access_token: String,
    refresh_token: String,
    expires_at: i64, // ミリ秒
}

#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ClaudeCredentialsFile {
    claude_ai_oauth: ClaudeAiOauth,
}

/// アプリ内部で使う認証情報
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Credentials {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64, // 秒
}

fn claude_credentials_path() -> Option<PathBuf> {
    let home = std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .ok()?;
    Some(PathBuf::from(home).join(".claude").join(".credentials.json"))
}

pub fn load_credentials(_app_data: &PathBuf) -> Option<Credentials> {
    let path = claude_credentials_path()?;
    let content = std::fs::read_to_string(&path).ok()?;
    let file: ClaudeCredentialsFile = serde_json::from_str(&content).ok()?;
    Some(Credentials {
        access_token: file.claude_ai_oauth.access_token,
        refresh_token: file.claude_ai_oauth.refresh_token,
        expires_at: file.claude_ai_oauth.expires_at / 1000, // ms → s
    })
}

/// リフレッシュ後は ~/.claude/.credentials.json に書き戻す
pub fn save_credentials(_app_data: &PathBuf, creds: &Credentials) -> anyhow::Result<()> {
    let path = claude_credentials_path()
        .ok_or_else(|| anyhow::anyhow!("Home directory not found"))?;

    // 既存ファイルを読んで claude_ai_oauth だけ更新
    let raw = std::fs::read_to_string(&path)?;
    let mut json: serde_json::Value = serde_json::from_str(&raw)?;
    if let Some(oauth) = json.get_mut("claudeAiOauth") {
        oauth["accessToken"] = serde_json::Value::String(creds.access_token.clone());
        oauth["refreshToken"] = serde_json::Value::String(creds.refresh_token.clone());
        oauth["expiresAt"] = serde_json::Value::Number(
            serde_json::Number::from(creds.expires_at * 1000),
        );
    }
    std::fs::write(&path, serde_json::to_string_pretty(&json)?)?;
    Ok(())
}


#[derive(Serialize)]
struct RefreshBody<'a> {
    grant_type: &'a str,
    refresh_token: &'a str,
    client_id: &'a str,
}

pub async fn refresh_tokens(current_refresh_token: &str) -> anyhow::Result<Credentials> {
    let client = reqwest::Client::new();

    #[derive(Deserialize)]
    struct TokenResponse {
        access_token: String,
        refresh_token: Option<String>,
        expires_in: i64,
    }

    let body = RefreshBody {
        grant_type: "refresh_token",
        refresh_token: current_refresh_token,
        client_id: CLIENT_ID,
    };

    let resp = client
        .post(TOKEN_URL)
        .json(&body)
        .send()
        .await?
        .error_for_status()?
        .json::<TokenResponse>()
        .await?;

    let expires_at = chrono::Utc::now().timestamp() + resp.expires_in;

    Ok(Credentials {
        access_token: resp.access_token,
        refresh_token: resp.refresh_token
            .unwrap_or_else(|| current_refresh_token.to_string()),
        expires_at,
    })
}
