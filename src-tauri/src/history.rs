use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const HISTORY_FILE: &str = "history.json";
const MAX_DAYS: i64 = 30;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct HistoryPoint {
    pub timestamp: i64,
    pub pct_5h: f64,
    pub pct_7d: f64,
}

pub fn history_path(app_data: &PathBuf) -> PathBuf {
    app_data.join(HISTORY_FILE)
}

pub fn load_history(app_data: &PathBuf) -> Vec<HistoryPoint> {
    let path = history_path(app_data);
    let content = match std::fs::read_to_string(&path) {
        Ok(c) => c,
        Err(_) => return vec![],
    };
    match serde_json::from_str::<Vec<HistoryPoint>>(&content) {
        Ok(v) => v,
        Err(_) => {
            // 破損時はバックアップして空を返す
            let _ = std::fs::rename(&path, path.with_extension("bak.json"));
            vec![]
        }
    }
}

pub fn save_history(app_data: &PathBuf, history: &[HistoryPoint]) -> anyhow::Result<()> {
    let path = history_path(app_data);
    std::fs::create_dir_all(app_data)?;
    std::fs::write(path, serde_json::to_string(history)?)?;
    Ok(())
}

pub fn append_point(history: &mut Vec<HistoryPoint>, point: HistoryPoint) {
    history.push(point);
    prune_old(history);
}

fn prune_old(history: &mut Vec<HistoryPoint>) {
    let cutoff = chrono::Utc::now().timestamp() - MAX_DAYS * 86400;
    history.retain(|p| p.timestamp >= cutoff);
}

/// チャート用: 指定秒数以内のデータを返す
pub fn filter_by_duration(history: &[HistoryPoint], seconds: i64) -> Vec<HistoryPoint> {
    let cutoff = chrono::Utc::now().timestamp() - seconds;
    history.iter().filter(|p| p.timestamp >= cutoff).cloned().collect()
}
