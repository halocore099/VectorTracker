#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    None,
    AgentSelect,
    BuyPhase,
    LiveRound,
    PostGame,
}

pub fn detect_phase(game_data: &serde_json::Value) -> Phase {
    let game_time = game_data["gameData"]["gameTime"].as_f64().unwrap_or(-1.0);
    if game_time < 0.0 { return Phase::None; }

    let events = game_data["events"]["Events"]
        .as_array()
        .map(|v| v.as_slice())
        .unwrap_or(&[]);

    let has_round_started = events.iter().any(|e| {
        e["EventName"].as_str() == Some("RoundStarted")
    });
    let has_game_ended = events.iter().any(|e| {
        e["EventName"].as_str() == Some("GameEnd")
    });

    if has_game_ended { return Phase::PostGame; }

    if has_round_started && game_time % 100.0 < 30.0 {
        Phase::BuyPhase
    } else if has_round_started {
        Phase::LiveRound
    } else {
        Phase::AgentSelect
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn detects_agent_select() {
        let data = json!({
            "gameData": { "gameTime": 5.0, "gameMode": "CLASSIC" },
            "events": { "Events": [] }
        });
        assert_eq!(detect_phase(&data), Phase::AgentSelect);
    }

    #[test]
    fn detects_buy_phase() {
        let data = json!({
            "gameData": { "gameTime": 105.0, "gameMode": "CLASSIC" },
            "events": { "Events": [
                { "EventName": "RoundStarted", "EventTime": 100.0 }
            ]}
        });
        assert_eq!(detect_phase(&data), Phase::BuyPhase);
    }

    #[test]
    fn detects_live_round() {
        let data = json!({
            "gameData": { "gameTime": 135.0, "gameMode": "CLASSIC" },
            "events": { "Events": [
                { "EventName": "RoundStarted", "EventTime": 100.0 }
            ]}
        });
        assert_eq!(detect_phase(&data), Phase::LiveRound);
    }

    #[test]
    fn returns_none_when_no_data() {
        assert_eq!(detect_phase(&serde_json::Value::Null), Phase::None);
    }

    #[test]
    fn detects_post_game() {
        let data = json!({
            "gameData": { "gameTime": 200.0, "gameMode": "CLASSIC" },
            "events": { "Events": [
                { "EventName": "GameEnd", "EventTime": 195.0 }
            ]}
        });
        assert_eq!(detect_phase(&data), Phase::PostGame);
    }
}
