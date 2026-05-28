use std::time::Duration;
use reqwest::Client;
use tauri::AppHandle;
use tauri::Emitter;
use crate::phase::{detect_phase, Phase};

// NOTE: Port 2999 is the League of Legends Live Client Data API.
// Valorant may use a different port discovered via the Riot Client lockfile at:
//   %LOCALAPPDATA%\Riot Games\Riot Client\Config\lockfile (format: name:PID:port:password:protocol)
// This MUST be verified on Windows with Valorant running before Phase 1 ships.
// If 2999 is wrong, replace BASE_URL with lockfile discovery.
const BASE_URL: &str = "https://127.0.0.1:2999";

// Require 3 consecutive failures before declaring game inactive.
// Prevents a single network hiccup or slow API response from resetting overlay state mid-round.
const FAILURE_THRESHOLD: u8 = 3;

pub async fn start_poller(app: AppHandle) {
    let client = Client::builder()
        .danger_accept_invalid_certs(true) // Riot uses self-signed cert on localhost
        .timeout(Duration::from_millis(400))
        .build()
        .expect("failed to build HTTP client");

    let mut last_phase = Phase::None;
    let mut game_active = false;
    let mut consecutive_failures: u8 = 0;

    loop {
        let delay = if game_active { 500 } else { 2000 };
        tokio::time::sleep(Duration::from_millis(delay)).await;

        match fetch_game_data(&client).await {
            Ok(data) => {
                game_active = true;
                consecutive_failures = 0;
                let phase = detect_phase(&data);

                if phase != last_phase {
                    let _ = app.emit("phase_change", &phase);
                    last_phase = phase;
                }
                let _ = app.emit("game_data", &data);
            }
            Err(_) => {
                consecutive_failures += 1;
                if game_active && consecutive_failures >= FAILURE_THRESHOLD {
                    game_active = false;
                    consecutive_failures = 0;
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
