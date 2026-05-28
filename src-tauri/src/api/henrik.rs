use super::ApiError;
use serde::{Deserialize, Serialize};

const BASE: &str = "https://api.henrikdev.gg";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RankData {
    pub riot_id: String,
    pub rank: String,
    pub peak_rank: String,
    pub rr: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchStats {
    pub win_rate: f64,
    pub avg_kda: f64,
    pub top_agents: Vec<String>,
}

// Henrik v2/mmr response shape (only fields we use)
#[derive(Deserialize)]
struct MmrResponse {
    data: Option<MmrData>,
}
#[derive(Deserialize)]
struct MmrData {
    current_data: Option<CurrentData>,
    highest_rank: Option<HighestRank>,
}
#[derive(Deserialize)]
struct CurrentData {
    currenttier_patched: Option<String>,
    ranking_in_tier: Option<i32>,
}
#[derive(Deserialize)]
struct HighestRank {
    patched_tier: Option<String>,
}

// Henrik v3/matches response shape
#[derive(Deserialize)]
struct MatchesResponse {
    data: Option<Vec<MatchData>>,
}
#[derive(Deserialize)]
struct MatchData {
    players: Option<MatchPlayers>,
    teams: Option<Vec<TeamData>>,
}
#[derive(Deserialize)]
struct MatchPlayers {
    all_players: Option<Vec<PlayerData>>,
}
#[derive(Deserialize)]
struct PlayerData {
    name: Option<String>,
    tag: Option<String>,
    character: Option<String>,
    stats: Option<PlayerStats>,
    team: Option<String>,
}
#[derive(Deserialize)]
struct PlayerStats {
    kills: Option<i32>,
    deaths: Option<i32>,
    assists: Option<i32>,
}
#[derive(Deserialize)]
struct TeamData {
    team_id: Option<String>,
    won: Option<bool>,
}

fn headers(api_key: Option<&str>) -> reqwest::header::HeaderMap {
    let mut h = reqwest::header::HeaderMap::new();
    if let Some(key) = api_key {
        if !key.is_empty() {
            h.insert("Authorization", key.parse().unwrap());
        }
    }
    h
}

pub async fn get_rank(
    client: &reqwest::Client,
    region: &str,
    name: &str,
    tag: &str,
    api_key: Option<&str>,
) -> Result<RankData, ApiError> {
    let url = format!("{BASE}/valorant/v2/mmr/{region}/{name}/{tag}");
    let resp = client.get(&url).headers(headers(api_key)).send().await?;

    if resp.status() == 404 { return Err(ApiError::NotFound(format!("{name}#{tag}"))); }
    if resp.status() == 429 { return Err(ApiError::RateLimited); }
    if !resp.status().is_success() { return Err(ApiError::Unavailable); }

    let body: MmrResponse = resp.json().await?;
    let data = body.data.ok_or(ApiError::Unavailable)?;

    let rank = data.current_data
        .as_ref()
        .and_then(|d| d.currenttier_patched.clone())
        .unwrap_or_else(|| "Unranked".into());
    let peak_rank = data.highest_rank
        .and_then(|h| h.patched_tier)
        .unwrap_or_else(|| rank.clone());
    let rr = data.current_data
        .and_then(|d| d.ranking_in_tier)
        .unwrap_or(0);

    Ok(RankData { riot_id: format!("{name}#{tag}"), rank, peak_rank, rr })
}

pub async fn get_match_stats(
    client: &reqwest::Client,
    region: &str,
    name: &str,
    tag: &str,
    api_key: Option<&str>,
) -> Result<MatchStats, ApiError> {
    let url = format!("{BASE}/valorant/v3/matches/{region}/{name}/{tag}?size=20");
    let resp = client.get(&url).headers(headers(api_key)).send().await?;

    if resp.status() == 404 { return Err(ApiError::NotFound(format!("{name}#{tag}"))); }
    if resp.status() == 429 { return Err(ApiError::RateLimited); }
    if !resp.status().is_success() { return Err(ApiError::Unavailable); }

    let body: MatchesResponse = resp.json().await?;
    let matches = body.data.unwrap_or_default();

    if matches.is_empty() {
        return Ok(MatchStats { win_rate: 0.0, avg_kda: 0.0, top_agents: vec![] });
    }

    let name_lower = name.to_lowercase();
    let tag_lower = tag.to_lowercase();

    let mut wins = 0usize;
    let mut total_kda = 0.0f64;
    let mut agent_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();

    for m in &matches {
        let players = m.players.as_ref()
            .and_then(|p| p.all_players.as_ref())
            .map(|v| v.as_slice())
            .unwrap_or(&[]);

        let me = players.iter().find(|p| {
            p.name.as_deref().map(|n| n.to_lowercase()) == Some(name_lower.clone())
            && p.tag.as_deref().map(|t| t.to_lowercase()) == Some(tag_lower.clone())
        });

        if let Some(player) = me {
            let my_team = player.team.as_deref().unwrap_or("");
            let won = m.teams.as_ref()
                .and_then(|teams| teams.iter().find(|t| t.team_id.as_deref() == Some(my_team)))
                .and_then(|t| t.won)
                .unwrap_or(false);
            if won { wins += 1; }

            if let Some(stats) = &player.stats {
                let k = stats.kills.unwrap_or(0) as f64;
                let d = stats.deaths.unwrap_or(1).max(1) as f64;
                let a = stats.assists.unwrap_or(0) as f64;
                total_kda += (k + a) / d;
            }

            if let Some(agent) = &player.character {
                *agent_counts.entry(agent.clone()).or_insert(0) += 1;
            }
        }
    }

    let count = matches.len() as f64;
    let win_rate = wins as f64 / count;
    let avg_kda = if count > 0.0 { total_kda / count } else { 0.0 };

    let mut agents: Vec<(String, usize)> = agent_counts.into_iter().collect();
    agents.sort_by(|a, b| b.1.cmp(&a.1));
    let top_agents = agents.into_iter().take(3).map(|(a, _)| a).collect();

    Ok(MatchStats { win_rate, avg_kda, top_agents })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rank_data_serializes() {
        let r = RankData {
            riot_id: "Test#NA1".into(),
            rank: "Gold 3".into(),
            peak_rank: "Platinum 1".into(),
            rr: 75,
        };
        let json = serde_json::to_string(&r).unwrap();
        let back: RankData = serde_json::from_str(&json).unwrap();
        assert_eq!(back.rank, "Gold 3");
    }

    #[test]
    fn match_stats_serializes() {
        let m = MatchStats {
            win_rate: 0.54,
            avg_kda: 1.8,
            top_agents: vec!["Jett".into()],
        };
        let json = serde_json::to_string(&m).unwrap();
        let back: MatchStats = serde_json::from_str(&json).unwrap();
        assert!((back.win_rate - 0.54).abs() < 0.001);
    }
}
