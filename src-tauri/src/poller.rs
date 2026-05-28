use std::time::Duration;
use reqwest::Client;
use tauri::{AppHandle, Emitter};
use crate::phase::{detect_phase, Phase};

const BASE_URL: &str = "https://127.0.0.1:2999";

pub async fn start_poller(app: AppHandle) {
    let client = Client::builder()
        .danger_accept_invalid_certs(true) // Riot self-signed cert on localhost
        .timeout(Duration::from_millis(400))
        .build()
        .expect("failed to build HTTP client");

    let mut last_phase = Phase::None;
    let mut game_active = false;

    loop {
        let delay = if game_active { 500 } else { 2000 };
        tokio::time::sleep(Duration::from_millis(delay)).await;

        match fetch_game_data(&client).await {
            Ok(data) => {
                game_active = true;
                let phase = detect_phase(&data);

                if phase != last_phase {
                    let _ = app.emit("phase_change", &phase);
                    last_phase = phase;
                }
                let _ = app.emit("game_data", &data);
            }
            Err(_) => {
                if game_active {
                    game_active = false;
                    last_phase = Phase::None;
                    let _ = app.emit("phase_change", Phase::None);
                }
            }
        }
    }
}

async fn fetch_game_data(client: &Client) -> Result<serde_json::Value, reqwest::Error> {
    client
        .get(format!("{}/liveclientdata/allgamedata", BASE_URL))
        .send()
        .await?
        .json()
        .await
}
