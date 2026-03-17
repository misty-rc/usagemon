use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use rand::Rng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

// claude-usage-bar (https://github.com/Blimp-Labs/claude-usage-bar) と同じ値を使用
const AUTH_URL: &str = "https://claude.ai/oauth/authorize";
const TOKEN_URL: &str = "https://platform.claude.com/v1/oauth/token";
const CLIENT_ID: &str = "9d1c250a-e61b-44d9-88ed-5944d1962f5e";
const REDIRECT_URI: &str = "https://platform.claude.com/oauth/code/callback";
const SCOPES: &str = "user:profile user:inference";

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Credentials {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64,
}

/// PKCE セッション情報 (認証フロー中のみ保持)
#[derive(Debug)]
pub struct PkceSession {
    pub verifier: String,
    pub state: String,
    pub auth_url: String,
}

pub fn generate_pkce_session() -> PkceSession {
    let verifier: String = rand::thread_rng()
        .sample_iter(&rand::distributions::Alphanumeric)
        .take(64)
        .map(char::from)
        .collect();

    let hash = Sha256::digest(verifier.as_bytes());
    let challenge = URL_SAFE_NO_PAD.encode(hash);

    let state: String = rand::thread_rng()
        .sample_iter(&rand::distributions::Alphanumeric)
        .take(16)
        .map(char::from)
        .collect();

    let auth_url = format!(
        "{}?response_type=code&client_id={}&redirect_uri={}&code_challenge={}&code_challenge_method=S256&state={}&scope={}",
        AUTH_URL, CLIENT_ID, REDIRECT_URI, challenge, state,
        urlencoding::encode(SCOPES)
    );

    PkceSession { verifier, state, auth_url }
}

/// ユーザーが貼り付けるコードは "code#state" 形式の場合がある。
/// state が含まれていれば返し、検証は呼び出し側で行う。
pub fn parse_auth_code(raw: &str) -> (String, Option<String>) {
    let trimmed = raw.trim();
    if let Some((code, state)) = trimmed.split_once('#') {
        (code.to_string(), Some(state.to_string()))
    } else {
        (trimmed.to_string(), None)
    }
}

#[derive(Serialize)]
struct TokenExchangeBody<'a> {
    grant_type: &'a str,
    code: &'a str,
    state: &'a str,
    client_id: &'a str,
    redirect_uri: &'a str,
    code_verifier: &'a str,
}

pub async fn exchange_code(
    code: &str,
    verifier: &str,
    state: &str,
) -> anyhow::Result<Credentials> {
    let client = reqwest::Client::new();

    #[derive(Deserialize)]
    struct TokenResponse {
        access_token: String,
        refresh_token: String,
        expires_in: i64,
    }

    let body = TokenExchangeBody {
        grant_type: "authorization_code",
        code,
        state,
        client_id: CLIENT_ID,
        redirect_uri: REDIRECT_URI,
        code_verifier: verifier,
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
        refresh_token: resp.refresh_token,
        expires_at,
    })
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
        // サーバーが新しいトークンを返さない場合は既存を使い回す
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

pub fn credentials_path(app_data: &PathBuf) -> PathBuf {
    app_data.join("credentials.json")
}

pub fn load_credentials(app_data: &PathBuf) -> Option<Credentials> {
    let path = credentials_path(app_data);
    let content = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&content).ok()
}

pub fn save_credentials(app_data: &PathBuf, creds: &Credentials) -> anyhow::Result<()> {
    let path = credentials_path(app_data);
    std::fs::create_dir_all(app_data)?;
    std::fs::write(path, serde_json::to_string_pretty(creds)?)?;
    Ok(())
}

pub fn clear_credentials(app_data: &PathBuf) {
    let _ = std::fs::remove_file(credentials_path(app_data));
}
