// UserConfig — implemented in Task 4
use serde::{Deserialize, Serialize};
use tauri::Manager;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserConfig {
    pub premium: bool,
    pub active_theme: String,
    pub plugins: PluginConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginConfig {
    pub economy_advisor: bool,
    pub map_callouts: bool,
    pub ghost_round: bool,
    pub callout_keybind: String,
    pub ghost_round_threshold: u32,
}

impl Default for PluginConfig {
    fn default() -> Self {
        Self {
            economy_advisor: true,
            map_callouts: true,
            ghost_round: true,
            callout_keybind: "Alt".into(),
            ghost_round_threshold: 3,
        }
    }
}

pub fn load_config(_path: &std::path::PathBuf) -> UserConfig { UserConfig::default() }
pub fn save_config(_path: &std::path::PathBuf, _config: &UserConfig) -> Result<(), std::io::Error> { Ok(()) }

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
