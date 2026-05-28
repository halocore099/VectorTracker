pub mod tracker;
use std::sync::Mutex;
use tauri::State;

pub struct GhostState(pub Mutex<tracker::GhostTracker>);

#[tauri::command]
pub fn record_ghost_round(
    site: Option<String>,
    state: State<GhostState>,
) -> Result<Option<String>, String> {
    let mut tracker = state.0.lock().map_err(|e| e.to_string())?;
    Ok(tracker.record_round(site.as_deref()))
}
