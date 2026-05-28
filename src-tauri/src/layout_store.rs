use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::PathBuf};
use tauri::Manager;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ElementPosition {
    pub x: f32,
    pub y: f32,
}

pub type Layout = HashMap<String, ElementPosition>;

pub fn load_layout(path: &PathBuf) -> Layout {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_layout(path: &PathBuf, layout: &Layout) -> Result<(), std::io::Error> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(layout)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    std::fs::write(path, json)
}

#[tauri::command]
pub fn save_layout_cmd(app: tauri::AppHandle, layout: Layout) -> Result<(), String> {
    let path = app.path().app_data_dir()
        .map_err(|e| e.to_string())?
        .join("layout.json");
    save_layout(&path, &layout).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn load_layout_cmd(app: tauri::AppHandle) -> Layout {
    app.path().app_data_dir()
        .map(|p| load_layout(&p.join("layout.json")))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_layout_for_missing_file() {
        let layout = load_layout(&PathBuf::from("/nonexistent/path/layout.json"));
        assert!(layout.is_empty());
    }

    #[test]
    fn persists_and_reloads_positions() {
        let path = std::env::temp_dir().join("vt_test_layout.json");
        let mut layout = Layout::new();
        layout.insert("economy_advisor".into(), ElementPosition { x: 100.0, y: 200.0 });
        layout.insert("ghost_round".into(), ElementPosition { x: 50.0, y: 900.0 });
        save_layout(&path, &layout).unwrap();
        let loaded = load_layout(&path);
        assert_eq!(loaded["economy_advisor"], ElementPosition { x: 100.0, y: 200.0 });
        assert_eq!(loaded["ghost_round"], ElementPosition { x: 50.0, y: 900.0 });
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn load_returns_empty_for_malformed_json() {
        let path = std::env::temp_dir().join("vt_test_layout_bad.json");
        std::fs::write(&path, "not valid json").unwrap();
        let layout = load_layout(&path);
        assert!(layout.is_empty());
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn updated_positions_overwrite_previous() {
        let path = std::env::temp_dir().join("vt_test_layout_update.json");
        let mut layout = Layout::new();
        layout.insert("economy_advisor".into(), ElementPosition { x: 10.0, y: 20.0 });
        save_layout(&path, &layout).unwrap();

        layout.insert("economy_advisor".into(), ElementPosition { x: 999.0, y: 888.0 });
        save_layout(&path, &layout).unwrap();

        let loaded = load_layout(&path);
        assert_eq!(loaded["economy_advisor"], ElementPosition { x: 999.0, y: 888.0 });
        std::fs::remove_file(&path).ok();
    }
}
