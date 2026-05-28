mod phase;
mod poller;
mod config;
mod layout_store;
mod plugin_registry;
mod db;
pub mod plugins;

use std::sync::Mutex;
use tauri::{Manager, menu::{Menu, MenuItem}, tray::TrayIconBuilder};

pub struct DbConn(pub Mutex<rusqlite::Connection>);

#[tauri::command]
fn get_match_history(
    state: tauri::State<DbConn>,
    limit: Option<u32>,
) -> Result<Vec<db::MatchRecord>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::get_recent_matches(&conn, limit.unwrap_or(50)).map_err(|e| e.to_string())
}

#[tauri::command]
fn record_match(
    state: tauri::State<DbConn>,
    record: db::MatchRecord,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::insert_match(&conn, &record).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::default().build())
        .setup(|app| {
            // Init SQLite
            let db_path = app.path().app_data_dir()
                .map(|p| p.join("vt.db"))
                .unwrap_or_else(|_| std::path::PathBuf::from("vt.db"));
            let conn = db::init_db(&db_path)
                .expect("failed to open database");
            app.manage(DbConn(Mutex::new(conn)));

            // Ghost round state
            app.manage(plugins::ghost_round::GhostState(
                Mutex::new(plugin_registry::default_ghost_tracker())
            ));

            // System tray
            let open = MenuItem::with_id(app, "open", "Open Dashboard", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit Vector Tracker", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &quit])?;

            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => {
                        if let Some(win) = app.get_webview_window("dashboard") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;

            // Start game poller
            let handle = app.handle().clone();
            tokio::spawn(async move {
                poller::start_poller(handle).await;
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            layout_store::save_layout_cmd,
            layout_store::load_layout_cmd,
            config::get_config,
            config::set_config,
            plugins::callouts::get_callouts,
            plugins::ghost_round::record_ghost_round,
            get_match_history,
            record_match,
        ])
        .run(tauri::generate_context!())
        .expect("error while running vector tracker");
}
