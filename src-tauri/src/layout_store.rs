// Layout store — implemented in Task 5
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tauri::Manager;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ElementPosition { pub x: f32, pub y: f32 }
pub type Layout = HashMap<String, ElementPosition>;

pub fn load_layout(_path: &std::path::PathBuf) -> Layout { Layout::new() }
pub fn save_layout(_path: &std::path::PathBuf, _layout: &Layout) -> Result<(), std::io::Error> { Ok(()) }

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
