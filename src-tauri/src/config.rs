use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::Manager;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserConfig {
    pub premium: bool,
    pub active_theme: String,
    pub plugins: PluginConfig,
    #[serde(default)]
    pub riot_id: String,
    #[serde(default)]
    pub riot_tag: String,
    #[serde(default = "default_region")]
    pub riot_region: String,
    #[serde(default)]
    pub riot_api_key: String,
    #[serde(default)]
    pub henrik_api_key: String,
}

fn default_region() -> String { "na".into() }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginConfig {
    pub economy_advisor: bool,
    pub map_callouts: bool,
    pub ghost_round: bool,
    pub callout_keybind: String,
    pub ghost_round_threshold: u32,
}

impl Default for UserConfig {
    fn default() -> Self {
        Self {
            premium: false,
            active_theme: "default".into(),
            plugins: PluginConfig {
                economy_advisor: true,
                map_callouts: true,
                ghost_round: true,
                callout_keybind: "Alt".into(),
                ghost_round_threshold: 3,
            },
            riot_id: String::new(),
            riot_tag: String::new(),
            riot_region: "na".into(),
            riot_api_key: String::new(),
            henrik_api_key: String::new(),
        }
    }
}

pub fn load_config(path: &PathBuf) -> UserConfig {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_config(path: &PathBuf, config: &UserConfig) -> Result<(), std::io::Error> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(config)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    std::fs::write(path, json)
}

#[tauri::command]
pub fn get_config(app: tauri::AppHandle) -> UserConfig {
    app.path().app_data_dir()
        .map(|p| load_config(&p.join("config.json")))
        .unwrap_or_default()
}

#[tauri::command]
pub fn set_config(app: tauri::AppHandle, config: UserConfig) -> Result<(), String> {
    let path = app.path().app_data_dir()
        .map_err(|e| e.to_string())?
        .join("config.json");
    save_config(&path, &config).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_has_all_plugins_enabled() {
        let config = UserConfig::default();
        assert!(config.plugins.economy_advisor);
        assert!(config.plugins.map_callouts);
        assert!(config.plugins.ghost_round);
    }

    #[test]
    fn default_config_is_not_premium() {
        let config = UserConfig::default();
        assert!(!config.premium);
    }

    #[test]
    fn round_trips_through_json() {
        let path = std::env::temp_dir().join("vt_test_config.json");
        let config = UserConfig::default();
        save_config(&path, &config).unwrap();
        let loaded = load_config(&path);
        assert_eq!(loaded.premium, config.premium);
        assert_eq!(loaded.active_theme, config.active_theme);
        assert_eq!(loaded.plugins.ghost_round_threshold, config.plugins.ghost_round_threshold);
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn load_returns_default_for_missing_file() {
        let config = load_config(&PathBuf::from("/nonexistent/path/config.json"));
        assert_eq!(config.active_theme, "default");
    }
}
