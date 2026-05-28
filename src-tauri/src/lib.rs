mod phase;
mod poller;
mod config;
mod layout_store;
mod plugin_registry;
pub mod plugins;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::default().build())
        .manage(plugins::ghost_round::GhostState(
            std::sync::Mutex::new(plugin_registry::default_ghost_tracker())
        ))
        .setup(|app| {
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
        ])
        .run(tauri::generate_context!())
        .expect("error while running vector tracker");
}
