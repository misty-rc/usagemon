use serde::{Deserialize, Serialize};

const USAGE_URL: &str = "https://api.anthropic.com/api/oauth/usage";

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UsageBucket {
    /// 利用率 (0.0 〜 100.0)
    pub percent: f64,
    /// リセット時刻 (Unix timestamp)
    pub reset_at: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ExtraUsage {
    /// 追加使用料 (USD)
    pub used_usd: f64,
    /// 月次上限 (USD)
    pub limit_usd: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UsageData {
    pub window_5h: UsageBucket,
    pub window_7d: UsageBucket,
    pub extra: Option<ExtraUsage>,
    /// 取得時刻 (Unix timestamp)
    pub fetched_at: i64,
}

/// API レスポンスの生形式
#[derive(Debug, Deserialize)]
struct RawUsageResponse {
    #[serde(rename = "5h")]
    five_hour: Option<RawBucket>,
    #[serde(rename = "7d")]
    seven_day: Option<RawBucket>,
    extra_usage: Option<RawExtraUsage>,
}

#[derive(Debug, Deserialize)]
struct RawBucket {
    percent: Option<f64>,
    reset_at: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawExtraUsage {
    used_cents: Option<f64>,
    limit_cents: Option<f64>,
}

pub async fn fetch_usage(access_token: &str) -> anyhow::Result<UsageData> {
    let client = reqwest::Client::new();
    let resp = client
        .get(USAGE_URL)
        .bearer_auth(access_token)
        .send()
        .await?;

    if resp.status() == reqwest::StatusCode::UNAUTHORIZED {
        return Err(anyhow::anyhow!("unauthorized"));
    }
    if resp.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
        return Err(anyhow::anyhow!("rate_limited"));
    }
    resp.error_for_status_ref()?;

    let raw = resp.json::<RawUsageResponse>().await?;

    let parse_bucket = |b: Option<RawBucket>| -> UsageBucket {
        let b = b.unwrap_or(RawBucket { percent: None, reset_at: None });
        let reset_at = b.reset_at.as_deref().and_then(|s| {
            chrono::DateTime::parse_from_rfc3339(s)
                .ok()
                .map(|dt| dt.timestamp())
        });
        UsageBucket {
            percent: b.percent.unwrap_or(0.0),
            reset_at,
        }
    };

    let extra = raw.extra_usage.map(|e| ExtraUsage {
        used_usd: e.used_cents.unwrap_or(0.0) / 100.0,
        limit_usd: e.limit_cents.map(|c| c / 100.0),
    });

    Ok(UsageData {
        window_5h: parse_bucket(raw.five_hour),
        window_7d: parse_bucket(raw.seven_day),
        extra,
        fetched_at: chrono::Utc::now().timestamp(),
    })
}
