use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Settings {
    /// ポーリング間隔 (分)
    pub poll_interval_min: u32,
    /// Windows スタートアップ起動
    pub start_on_boot: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            poll_interval_min: 15,
            start_on_boot: false,
        }
    }
}

pub fn settings_path(app_data: &PathBuf) -> PathBuf {
    app_data.join("settings.json")
}

pub fn load_settings(app_data: &PathBuf) -> Settings {
    let path = settings_path(app_data);
    let content = match std::fs::read_to_string(path) {
        Ok(c) => c,
        Err(_) => return Settings::default(),
    };
    serde_json::from_str(&content).unwrap_or_default()
}

pub fn save_settings(app_data: &PathBuf, settings: &Settings) -> anyhow::Result<()> {
    let path = settings_path(app_data);
    std::fs::create_dir_all(app_data)?;
    std::fs::write(path, serde_json::to_string_pretty(settings)?)?;
    Ok(())
}
