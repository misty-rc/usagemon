use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use rand::Rng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

// TODO: Confirm these values from the actual claude-usage-bar source
const AUTH_URL: &str = "https://claude.ai/oauth/authorize";
const TOKEN_URL: &str = "https://claude.ai/oauth/token";
const CLIENT_ID: &str = "9d1c250a-e61b-44d9-88ed-5944d1962f5e";
const REDIRECT_URI: &str = "https://claude.ai/oauth/callback";

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Credentials {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64,
}

#[derive(Debug)]
pub struct PkceSession {
    pub verifier: String,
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
        "{}?response_type=code&client_id={}&redirect_uri={}&code_challenge={}&code_challenge_method=S256&state={}",
        AUTH_URL, CLIENT_ID, REDIRECT_URI, challenge, state
    );

    PkceSession { verifier, auth_url }
}

pub async fn exchange_code(code: &str, verifier: &str) -> anyhow::Result<Credentials> {
    let client = reqwest::Client::new();
    let params = [
        ("grant_type", "authorization_code"),
        ("code", code),
        ("client_id", CLIENT_ID),
        ("redirect_uri", REDIRECT_URI),
        ("code_verifier", verifier),
    ];

    #[derive(Deserialize)]
    struct TokenResponse {
        access_token: String,
        refresh_token: String,
        expires_in: i64,
    }

    let resp = client
        .post(TOKEN_URL)
        .form(&params)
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

pub async fn refresh_tokens(refresh_token: &str) -> anyhow::Result<Credentials> {
    let client = reqwest::Client::new();
    let params = [
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh_token),
        ("client_id", CLIENT_ID),
    ];

    #[derive(Deserialize)]
    struct TokenResponse {
        access_token: String,
        refresh_token: String,
        expires_in: i64,
    }

    let resp = client
        .post(TOKEN_URL)
        .form(&params)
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
