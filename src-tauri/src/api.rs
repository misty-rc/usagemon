use serde::{Deserialize, Serialize};

const USAGE_URL: &str = "https://api.anthropic.com/api/oauth/usage";
const ANTHROPIC_BETA: &str = "oauth-2025-04-20";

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
    pub window_7d_opus: Option<UsageBucket>,
    pub window_7d_sonnet: Option<UsageBucket>,
    pub extra: Option<ExtraUsage>,
    /// 取得時刻 (Unix timestamp)
    pub fetched_at: i64,
}

/// API レスポンスの生形式 (参考: UsageModel.swift)
#[derive(Debug, Deserialize)]
struct RawUsageResponse {
    five_hour: Option<RawBucket>,
    seven_day: Option<RawBucket>,
    seven_day_opus: Option<RawBucket>,
    seven_day_sonnet: Option<RawBucket>,
    extra_usage: Option<RawExtraUsage>,
}

#[derive(Debug, Deserialize)]
struct RawBucket {
    utilization: Option<f64>,
    resets_at: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawExtraUsage {
    is_enabled: Option<bool>,
    used_credits: Option<f64>,
    monthly_limit: Option<f64>,
}

pub async fn fetch_usage(access_token: &str) -> anyhow::Result<UsageData> {
    let client = reqwest::Client::new();
    let resp = client
        .get(USAGE_URL)
        .bearer_auth(access_token)
        .header("anthropic-beta", ANTHROPIC_BETA)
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
        let b = b.unwrap_or(RawBucket { utilization: None, resets_at: None });
        let reset_at = b.resets_at.as_deref().and_then(|s| {
            chrono::DateTime::parse_from_rfc3339(s)
                .ok()
                .map(|dt| dt.timestamp())
        });
        UsageBucket {
            percent: b.utilization.unwrap_or(0.0),
            reset_at,
        }
    };

    // is_enabled が false の場合は追加使用料欄を表示しない
    let extra = raw.extra_usage.and_then(|e| {
        if e.is_enabled.unwrap_or(false) {
            Some(ExtraUsage {
                used_usd: e.used_credits.unwrap_or(0.0) / 100.0,
                limit_usd: e.monthly_limit.map(|c| c / 100.0),
            })
        } else {
            None
        }
    });

    Ok(UsageData {
        window_5h: parse_bucket(raw.five_hour),
        window_7d: parse_bucket(raw.seven_day),
        window_7d_opus: raw.seven_day_opus.map(|b| parse_bucket(Some(b))),
        window_7d_sonnet: raw.seven_day_sonnet.map(|b| parse_bucket(Some(b))),
        extra,
        fetched_at: chrono::Utc::now().timestamp(),
    })
}
