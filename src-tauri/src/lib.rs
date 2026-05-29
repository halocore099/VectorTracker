mod phase;
mod poller;
mod config;
mod layout_store;
mod plugin_registry;
mod db;
mod api;
mod live_match;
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

#[tauri::command]
async fn get_live_match(
    app: tauri::AppHandle,
    db_state: tauri::State<'_, DbConn>,
    game_data: serde_json::Value,
) -> Result<live_match::LiveMatchData, String> {
    let cfg = config::get_config(app);
    let region = cfg.riot_region.clone();
    let henrik_key = if cfg.henrik_api_key.is_empty() { None } else { Some(cfg.henrik_api_key.clone()) };
    let _riot_key = cfg.riot_api_key.clone();
    let self_id = if cfg.riot_id.is_empty() {
        None
    } else {
        Some(format!("{}#{}", cfg.riot_id, cfg.riot_tag))
    };

    let players_json = game_data["allPlayers"].as_array()
        .cloned()
        .unwrap_or_default();
    let active_name = game_data["activePlayer"]["gameName"].as_str().unwrap_or("").to_string();
    let active_tag = game_data["activePlayer"]["tagLine"].as_str().unwrap_or("").to_string();
    let self_riot_id = format!("{active_name}#{active_tag}");

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .build()
        .map_err(|e| e.to_string())?;

    // Parse all player entries from game data JSON: (riot_id, name, tag, agent, team, is_self)
    let mut entries: Vec<(String, String, String, String, String, bool)> = vec![];
    for p in &players_json {
        let name = p["gameName"].as_str().unwrap_or("").to_string();
        let tag = p["tagLine"].as_str().unwrap_or("").to_string();
        let agent = p["characterName"].as_str().unwrap_or("").to_string();
        let team = p["team"].as_str().unwrap_or("").to_lowercase();
        let riot_id = format!("{name}#{tag}");
        let is_self = riot_id == self_riot_id
            || self_id.as_deref().map(|s| s == riot_id).unwrap_or(false);
        entries.push((riot_id, name, tag, agent, team, is_self));
    }

    // Phase 1: read all caches (sync, lock held briefly, then released)
    let cached: Vec<Option<db::PlayerCache>> = {
        let conn = db_state.0.lock().map_err(|e| e.to_string())?;
        entries.iter()
            .map(|(riot_id, ..)| live_match::read_cache(&conn, riot_id))
            .collect()
    };

    // Phase 2: async fetch for stale/missing players (no DB lock held)
    let henrik_key_ref = henrik_key.as_deref();
    let mut fetched: Vec<Option<(String, String, f64, f64, Vec<String>, bool)>> = vec![];
    for (i, (_, name, tag, _, _, _)) in entries.iter().enumerate() {
        if cached[i].is_some() {
            fetched.push(None);
        } else {
            let result = live_match::fetch_from_api(
                &client, name, tag, &region, henrik_key_ref,
            ).await;
            fetched.push(Some(result));
        }
    }

    // Phase 3: write new cache entries (sync, lock held briefly)
    {
        let conn = db_state.0.lock().map_err(|e| e.to_string())?;
        for (i, (riot_id, _, _, _, _, _)) in entries.iter().enumerate() {
            if let Some(Some((rank, peak_rank, win_rate, avg_kda, ref top_agents, _))) = fetched.get(i) {
                live_match::write_cache(&conn, riot_id, &region, rank, peak_rank, *win_rate, *avg_kda, top_agents);
            }
        }
    }

    // Build final player list
    let mut players = vec![];
    for (i, (riot_id, _, _, agent, team, is_self)) in entries.into_iter().enumerate() {
        let (rank, peak_rank, win_rate, avg_kda, top_agents, stats_available) =
            if let Some(c) = &cached[i] {
                (c.rank.clone(), c.peak_rank.clone(), c.win_rate, c.avg_kda, c.top_agents.clone(), true)
            } else if let Some(Some((rank, peak_rank, win_rate, avg_kda, top_agents, avail))) = fetched.get(i) {
                (rank.clone(), peak_rank.clone(), *win_rate, *avg_kda, top_agents.clone(), *avail)
            } else {
                ("Unranked".into(), "Unranked".into(), 0.0, 0.0, vec![], false)
            };

        players.push(live_match::PlayerStat {
            riot_id,
            agent,
            team,
            rank,
            peak_rank,
            win_rate,
            avg_kda,
            top_agents,
            is_self,
            stats_available,
        });
    }

    players.sort_by(|a, b| a.team.cmp(&b.team));

    Ok(live_match::LiveMatchData { players })
}

#[tauri::command]
fn show_dashboard(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("dashboard") {
        win.show().map_err(|e| e.to_string())?;
        win.set_focus().map_err(|e| e.to_string())?;
    }
    Ok(())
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

            // Overlay must ignore all cursor events so clicks pass through to
            // whatever is beneath it (games, dashboard, other apps).
            // CSS pointer-events:none only affects the web layer, not the OS.
            if let Some(overlay) = app.get_webview_window("overlay") {
                let _ = overlay.set_ignore_cursor_events(true);
            }

            // In dev: open dashboard immediately so there's something to look at
            #[cfg(dev)]
            if let Some(win) = app.get_webview_window("dashboard") {
                let _ = win.show();
                let _ = win.set_focus();
            }

            // Start game poller
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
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
            get_live_match,
            show_dashboard,
        ])
        .run(tauri::generate_context!())
        .expect("error while running vector tracker");
}
