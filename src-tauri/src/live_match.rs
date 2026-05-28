use crate::api::henrik;
use crate::db::{self, PlayerCache};
use serde::{Deserialize, Serialize};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const CACHE_TTL_SECS: i64 = 600; // 10 minutes

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerStat {
    pub riot_id: String,
    pub agent: String,
    pub team: String,
    pub rank: String,
    pub peak_rank: String,
    pub win_rate: f64,
    pub avg_kda: f64,
    pub top_agents: Vec<String>,
    pub is_self: bool,
    pub stats_available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveMatchData {
    pub players: Vec<PlayerStat>,
}

pub fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

pub fn is_cache_fresh(cached_at: i64) -> bool {
    now_secs() - cached_at < CACHE_TTL_SECS
}

/// Fetch rank + match stats for a single player via Henrik API.
/// Returns (rank, peak_rank, win_rate, avg_kda, top_agents, stats_available).
/// Does NOT touch the database — callers handle cache read/write.
pub async fn fetch_from_api(
    client: &reqwest::Client,
    name: &str,
    tag: &str,
    region: &str,
    henrik_key: Option<&str>,
) -> (String, String, f64, f64, Vec<String>, bool) {
    let rank_fut = tokio::time::timeout(
        Duration::from_secs(3),
        henrik::get_rank(client, region, name, tag, henrik_key),
    );
    let stats_fut = tokio::time::timeout(
        Duration::from_secs(3),
        henrik::get_match_stats(client, region, name, tag, henrik_key),
    );

    let (rank_res, stats_res) = tokio::join!(rank_fut, stats_fut);

    let rank_data = rank_res.ok().and_then(|r| r.ok());
    let stats_data = stats_res.ok().and_then(|r| r.ok());
    let stats_available = rank_data.is_some();

    let rank = rank_data.as_ref().map(|r| r.rank.clone()).unwrap_or_else(|| "Unranked".into());
    let peak_rank = rank_data.as_ref().map(|r| r.peak_rank.clone()).unwrap_or_else(|| rank.clone());
    let win_rate = stats_data.as_ref().map(|s| s.win_rate).unwrap_or(0.0);
    let avg_kda = stats_data.as_ref().map(|s| s.avg_kda).unwrap_or(0.0);
    let top_agents = stats_data.as_ref().map(|s| s.top_agents.clone()).unwrap_or_default();

    (rank, peak_rank, win_rate, avg_kda, top_agents, stats_available)
}

/// Read cached player data from the DB. Returns None if not found or stale.
pub fn read_cache(conn: &rusqlite::Connection, riot_id: &str) -> Option<PlayerCache> {
    db::get_player_cache(conn, riot_id)
        .ok()
        .flatten()
        .filter(|c| is_cache_fresh(c.cached_at))
}

/// Write player stats to cache.
pub fn write_cache(
    conn: &rusqlite::Connection,
    riot_id: &str,
    region: &str,
    rank: &str,
    peak_rank: &str,
    win_rate: f64,
    avg_kda: f64,
    top_agents: &[String],
) {
    let _ = db::upsert_player_cache(conn, &PlayerCache {
        riot_id: riot_id.to_string(),
        region: region.to_string(),
        rank: rank.to_string(),
        peak_rank: peak_rank.to_string(),
        win_rate,
        avg_kda,
        top_agents: top_agents.to_vec(),
        cached_at: now_secs(),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_freshness_check() {
        let fresh = now_secs() - 100;
        let stale = now_secs() - 700;
        assert!(is_cache_fresh(fresh));
        assert!(!is_cache_fresh(stale));
    }

    #[test]
    fn player_stat_serializes() {
        let p = PlayerStat {
            riot_id: "Test#NA1".into(),
            agent: "Jett".into(),
            team: "attack".into(),
            rank: "Gold 3".into(),
            peak_rank: "Plat 1".into(),
            win_rate: 0.55,
            avg_kda: 1.9,
            top_agents: vec!["Jett".into()],
            is_self: true,
            stats_available: true,
        };
        let json = serde_json::to_string(&p).unwrap();
        let back: PlayerStat = serde_json::from_str(&json).unwrap();
        assert!(back.is_self);
        assert_eq!(back.rank, "Gold 3");
    }
}
