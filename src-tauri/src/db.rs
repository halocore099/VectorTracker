use rusqlite::{Connection, Result, params};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchRecord {
    pub match_id: String,
    pub map: String,
    pub agent: String,
    pub outcome: String,
    pub kills: i32,
    pub deaths: i32,
    pub assists: i32,
    pub duration_secs: i32,
    pub played_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerCache {
    pub riot_id: String,
    pub region: String,
    pub rank: String,
    pub peak_rank: String,
    pub win_rate: f64,
    pub avg_kda: f64,
    pub top_agents: Vec<String>,
    pub cached_at: i64,
}

pub fn init_db(path: &PathBuf) -> Result<Connection> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS matches (
            match_id      TEXT PRIMARY KEY,
            map           TEXT NOT NULL,
            agent         TEXT NOT NULL,
            outcome       TEXT NOT NULL,
            kills         INTEGER NOT NULL DEFAULT 0,
            deaths        INTEGER NOT NULL DEFAULT 1,
            assists       INTEGER NOT NULL DEFAULT 0,
            duration_secs INTEGER NOT NULL DEFAULT 0,
            played_at     INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS player_cache (
            riot_id    TEXT PRIMARY KEY,
            region     TEXT NOT NULL,
            rank       TEXT NOT NULL DEFAULT '',
            peak_rank  TEXT NOT NULL DEFAULT '',
            win_rate   REAL NOT NULL DEFAULT 0.0,
            avg_kda    REAL NOT NULL DEFAULT 0.0,
            top_agents TEXT NOT NULL DEFAULT '[]',
            cached_at  INTEGER NOT NULL
        );",
    )?;
    Ok(conn)
}

pub fn insert_match(conn: &Connection, m: &MatchRecord) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO matches
         (match_id, map, agent, outcome, kills, deaths, assists, duration_secs, played_at)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        params![
            m.match_id, m.map, m.agent, m.outcome,
            m.kills, m.deaths, m.assists, m.duration_secs, m.played_at
        ],
    )?;
    Ok(())
}

pub fn get_recent_matches(conn: &Connection, limit: u32) -> Result<Vec<MatchRecord>> {
    let mut stmt = conn.prepare(
        "SELECT match_id, map, agent, outcome, kills, deaths, assists, duration_secs, played_at
         FROM matches ORDER BY played_at DESC LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit], |r| {
        Ok(MatchRecord {
            match_id: r.get(0)?,
            map: r.get(1)?,
            agent: r.get(2)?,
            outcome: r.get(3)?,
            kills: r.get(4)?,
            deaths: r.get(5)?,
            assists: r.get(6)?,
            duration_secs: r.get(7)?,
            played_at: r.get(8)?,
        })
    })?;
    rows.collect()
}

pub fn upsert_player_cache(conn: &Connection, p: &PlayerCache) -> Result<()> {
    let top_agents_json = serde_json::to_string(&p.top_agents).unwrap_or_default();
    conn.execute(
        "INSERT OR REPLACE INTO player_cache
         (riot_id, region, rank, peak_rank, win_rate, avg_kda, top_agents, cached_at)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
        params![
            p.riot_id, p.region, p.rank, p.peak_rank,
            p.win_rate, p.avg_kda, top_agents_json, p.cached_at
        ],
    )?;
    Ok(())
}

pub fn get_player_cache(conn: &Connection, riot_id: &str) -> Result<Option<PlayerCache>> {
    let mut stmt = conn.prepare(
        "SELECT riot_id, region, rank, peak_rank, win_rate, avg_kda, top_agents, cached_at
         FROM player_cache WHERE riot_id = ?1",
    )?;
    let mut rows = stmt.query_map(params![riot_id], |r| {
        let top_agents_json: String = r.get(6)?;
        let top_agents: Vec<String> =
            serde_json::from_str(&top_agents_json).unwrap_or_default();
        Ok(PlayerCache {
            riot_id: r.get(0)?,
            region: r.get(1)?,
            rank: r.get(2)?,
            peak_rank: r.get(3)?,
            win_rate: r.get(4)?,
            avg_kda: r.get(5)?,
            top_agents,
            cached_at: r.get(7)?,
        })
    })?;
    rows.next().transpose()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_db() -> (Connection, PathBuf) {
        let path = std::env::temp_dir().join(format!(
            "vt_test_{}.db",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .subsec_nanos()
        ));
        let conn = init_db(&path).unwrap();
        (conn, path)
    }

    #[test]
    fn creates_schema_on_init() {
        let (conn, path) = temp_db();
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('matches','player_cache')",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(count, 2);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn inserts_and_retrieves_match() {
        let (conn, path) = temp_db();
        let m = MatchRecord {
            match_id: "test-match-1".into(),
            map: "Ascent".into(),
            agent: "Jett".into(),
            outcome: "win".into(),
            kills: 22,
            deaths: 14,
            assists: 5,
            duration_secs: 2100,
            played_at: 1_700_000_000,
        };
        insert_match(&conn, &m).unwrap();
        let rows = get_recent_matches(&conn, 10).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].match_id, "test-match-1");
        assert_eq!(rows[0].kills, 22);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn upserts_player_cache() {
        let (conn, path) = temp_db();
        let p = PlayerCache {
            riot_id: "TestPlayer#NA1".into(),
            region: "na".into(),
            rank: "Gold 3".into(),
            peak_rank: "Platinum 1".into(),
            win_rate: 0.54,
            avg_kda: 1.8,
            top_agents: vec!["Jett".into(), "Reyna".into()],
            cached_at: 1_700_000_000,
        };
        upsert_player_cache(&conn, &p).unwrap();
        let cached = get_player_cache(&conn, "TestPlayer#NA1").unwrap();
        assert!(cached.is_some());
        assert_eq!(cached.unwrap().rank, "Gold 3");
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn get_player_cache_returns_none_for_unknown() {
        let (conn, path) = temp_db();
        let result = get_player_cache(&conn, "Unknown#0000").unwrap();
        assert!(result.is_none());
        std::fs::remove_file(path).ok();
    }
}
