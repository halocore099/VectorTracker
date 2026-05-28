pub mod data;
use tauri::Manager;

#[tauri::command]
pub fn get_callouts(map: String, app: tauri::AppHandle) -> Option<data::MapCallouts> {
    let asset_dir = app.path().resource_dir().ok()?.join("static/maps");
    data::callouts_for_map(&map, &asset_dir)
}
