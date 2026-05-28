// Layout store — implemented in Task 5
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tauri::Manager;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ElementPosition { pub x: f32, pub y: f32 }
pub type Layout = HashMap<String, ElementPosition>;

pub fn load_layout(_path: &std::path::PathBuf) -> Layout { Layout::new() }
pub fn save_layout(_path: &std::path::PathBuf, _layout: &Layout) -> Result<(), std::io::Error> { Ok(()) }

fn layout_path(app: &tauri::AppHandle) -> std::path::PathBuf {
    app.path().app_data_dir()
        .map(|p| p.join("layout.json"))
        .unwrap_or_default()
}

#[tauri::command]
pub fn save_layout_cmd(app: tauri::AppHandle, layout: Layout) -> Result<(), String> {
    save_layout(&layout_path(&app), &layout).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn load_layout_cmd(app: tauri::AppHandle) -> Layout {
    load_layout(&layout_path(&app))
}
