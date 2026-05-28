pub mod tracker;
use std::sync::Mutex;
use tauri::State;

pub struct GhostState(pub Mutex<tracker::GhostTracker>);

#[tauri::command]
pub fn record_ghost_round(
    site: Option<String>,
    state: State<GhostState>,
) -> Option<String> {
    let mut tracker = state.0.lock().unwrap();
    tracker.record_round(site.as_deref())
}
