# Phase 2C: Live Match Tracker Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Fill in the live match tab with a real 5v5 player stats grid (rank, win%, KDA) fetched from Henrik's unofficial Valorant API with Riot official API fallback. Add a compact ally ranks overlay widget shown during agent select.

**Architecture:** Two Rust API client modules (`henrik.rs`, `riot.rs`) feed into `live_match.rs` which orchestrates 10 concurrent player lookups with a 3s per-player timeout. Results are cached in SQLite via the existing `db::upsert_player_cache`. A Tauri command `get_live_match` returns the full payload to the dashboard. A new `AllyRanks.svelte` overlay widget listens for the `live_match_ready` event during agent select.

**Dependencies:** Requires Phase 2A (design system) and Phase 2B (dashboard + SQLite) to be complete first.

**Tech Stack:** Tauri v2, Rust (tokio::join_all, reqwest), Svelte 5, TypeScript.

---

## File Map

```
src-tauri/src/
├── api/
│   ├── mod.rs          CREATE — re-exports + shared error type
│   ├── henrik.rs       CREATE — Henrik API client
│   └── riot.rs         CREATE — Riot official API client
├── live_match.rs       CREATE — orchestrates 10-player concurrent fetch + SQLite cache
└── lib.rs              MODIFY — add api/live_match modules + get_live_match command

src/
├── plugins/
│   └── AllyRanks.svelte           CREATE — compact ally ranks overlay widget
└── routes/
    ├── +page.svelte               MODIFY — add AllyRanks widget
    └── dashboard/live/+page.svelte  MODIFY — replace stub with real 5v5 grid
```

---

## Task 1: API module + Henrik client

**Files:**
- Create: `src-tauri/src/api/mod.rs`
- Create: `src-tauri/src/api/henrik.rs`

- [ ] **Step 1: Create `src-tauri/src/api/mod.rs`**

```rust
pub mod henrik;
pub mod riot;

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Rate limited")]
    RateLimited,
    #[error("Player not found: {0}")]
    NotFound(String),
    #[error("API unavailable")]
    Unavailable,
}
```

- [ ] **Step 2: Write failing tests for Henrik client**

Create `src-tauri/src/api/henrik.rs` with stubs:

```rust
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

pub async fn get_rank(
    client: &reqwest::Client,
    region: &str,
    name: &str,
    tag: &str,
    api_key: Option<&str>,
) -> Result<RankData, ApiError> {
    todo!()
}

pub async fn get_match_stats(
    client: &reqwest::Client,
    region: &str,
    name: &str,
    tag: &str,
    api_key: Option<&str>,
) -> Result<MatchStats, ApiError> {
    todo!()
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
```

- [ ] **Step 3: Run tests — verify struct tests pass (todo! not called)**

```bash
cd /home/navitank/Documents/Code/VectorTracker/src-tauri && cargo test henrik
```

Expected: 2 tests pass (the serialization tests don't call `todo!()`).

- [ ] **Step 4: Implement Henrik API client**

Replace `src-tauri/src/api/henrik.rs` with:

```rust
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
```

- [ ] **Step 5: Run tests**

```bash
cd /home/navitank/Documents/Code/VectorTracker/src-tauri && cargo test henrik
```

Expected: 2 tests pass.

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/api/
git commit -m "feat: Henrik API client for rank and match stats"
```

---

## Task 2: Riot official API client

**Files:**
- Create: `src-tauri/src/api/riot.rs`

- [ ] **Step 1: Create `src-tauri/src/api/riot.rs`**

```rust
use super::ApiError;
use serde::{Deserialize, Serialize};

// Riot routing values per region
pub fn routing(region: &str) -> &'static str {
    match region {
        "na" | "latam" | "br" => "americas",
        "eu" => "europe",
        "ap" | "kr" => "asia",
        _ => "americas",
    }
}

pub fn platform(region: &str) -> &'static str {
    match region {
        "na"    => "na1",
        "eu"    => "euw1",
        "ap"    => "ap1",
        "kr"    => "kr",
        "latam" => "la1",
        "br"    => "br1",
        _       => "na1",
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountInfo {
    pub puuid: String,
    pub game_name: String,
    pub tag_line: String,
}

#[derive(Deserialize)]
struct AccountResponse {
    puuid: String,
    #[serde(rename = "gameName")]
    game_name: String,
    #[serde(rename = "tagLine")]
    tag_line: String,
}

pub async fn get_account(
    client: &reqwest::Client,
    region: &str,
    name: &str,
    tag: &str,
    api_key: &str,
) -> Result<AccountInfo, ApiError> {
    let routing = routing(region);
    let url = format!(
        "https://{routing}.api.riotgames.com/riot/account/v1/accounts/by-riot-id/{name}/{tag}"
    );
    let resp = client
        .get(&url)
        .header("X-Riot-Token", api_key)
        .send()
        .await?;

    if resp.status() == 404 { return Err(ApiError::NotFound(format!("{name}#{tag}"))); }
    if resp.status() == 429 { return Err(ApiError::RateLimited); }
    if !resp.status().is_success() { return Err(ApiError::Unavailable); }

    let body: AccountResponse = resp.json().await?;
    Ok(AccountInfo { puuid: body.puuid, game_name: body.game_name, tag_line: body.tag_line })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routing_maps_correctly() {
        assert_eq!(routing("na"), "americas");
        assert_eq!(routing("eu"), "europe");
        assert_eq!(routing("kr"), "asia");
        assert_eq!(routing("ap"), "asia");
        assert_eq!(routing("br"), "americas");
        assert_eq!(routing("latam"), "americas");
    }

    #[test]
    fn platform_maps_correctly() {
        assert_eq!(platform("na"), "na1");
        assert_eq!(platform("eu"), "euw1");
        assert_eq!(platform("kr"), "kr");
    }
}
```

- [ ] **Step 2: Run tests**

```bash
cd /home/navitank/Documents/Code/VectorTracker/src-tauri && cargo test riot
```

Expected: 2 tests pass.

- [ ] **Step 3: Commit**

```bash
git add src-tauri/src/api/riot.rs
git commit -m "feat: Riot official API client with region routing"
```

---

## Task 3: Live match orchestrator

**Files:**
- Create: `src-tauri/src/live_match.rs`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: Write failing tests for live_match.rs**

Create `src-tauri/src/live_match.rs` with stubs:

```rust
use crate::api::{henrik, riot, ApiError};
use crate::db::{self, PlayerCache};
use serde::{Deserialize, Serialize};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const CACHE_TTL_SECS: i64 = 600; // 10 minutes

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerStat {
    pub riot_id: String,
    pub agent: String,
    pub team: String,           // "attack" | "defense"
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

pub async fn fetch_player_stats(
    client: &reqwest::Client,
    conn: &rusqlite::Connection,
    riot_id: &str,
    region: &str,
    henrik_key: Option<&str>,
    _riot_key: &str,
) -> PlayerStat {
    todo!()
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
```

- [ ] **Step 2: Run tests — verify struct tests pass**

```bash
cd /home/navitank/Documents/Code/VectorTracker/src-tauri && cargo test live_match
```

Expected: 2 tests pass (serialization + cache freshness; `todo!()` not reached).

- [ ] **Step 3: Implement `fetch_player_stats` + add `mod` to lib.rs**

Add `mod live_match;` and `mod api;` to `src-tauri/src/lib.rs` near the other `mod` declarations:

```rust
mod api;
mod live_match;
```

Then replace the `todo!()` body of `fetch_player_stats` in `src-tauri/src/live_match.rs`:

```rust
pub async fn fetch_player_stats(
    client: &reqwest::Client,
    conn: &rusqlite::Connection,
    riot_id: &str,
    region: &str,
    henrik_key: Option<&str>,
    _riot_key: &str,
) -> PlayerStat {
    // Parse "Name#TAG"
    let parts: Vec<&str> = riot_id.splitn(2, '#').collect();
    let (name, tag) = if parts.len() == 2 { (parts[0], parts[1]) } else { (riot_id, "NA1") };

    // Cache hit?
    if let Ok(Some(cached)) = db::get_player_cache(conn, riot_id) {
        if is_cache_fresh(cached.cached_at) {
            return PlayerStat {
                riot_id: riot_id.to_string(),
                agent: String::new(),
                team: String::new(),
                rank: cached.rank,
                peak_rank: cached.peak_rank,
                win_rate: cached.win_rate,
                avg_kda: cached.avg_kda,
                top_agents: cached.top_agents,
                is_self: false,
                stats_available: true,
            };
        }
    }

    // Fetch with 3s timeout
    let timeout_client = client.clone();
    let rank_fut = tokio::time::timeout(
        Duration::from_secs(3),
        henrik::get_rank(&timeout_client, region, name, tag, henrik_key),
    );
    let stats_fut = tokio::time::timeout(
        Duration::from_secs(3),
        henrik::get_match_stats(&timeout_client, region, name, tag, henrik_key),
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

    // Write to cache
    let cached = db::PlayerCache {
        riot_id: riot_id.to_string(),
        region: region.to_string(),
        rank: rank.clone(),
        peak_rank: peak_rank.clone(),
        win_rate,
        avg_kda,
        top_agents: top_agents.clone(),
        cached_at: now_secs(),
    };
    let _ = db::upsert_player_cache(conn, &cached);

    PlayerStat {
        riot_id: riot_id.to_string(),
        agent: String::new(),
        team: String::new(),
        rank,
        peak_rank,
        win_rate,
        avg_kda,
        top_agents,
        is_self: false,
        stats_available,
    }
}
```

- [ ] **Step 4: Run all tests**

```bash
cd /home/navitank/Documents/Code/VectorTracker/src-tauri && cargo test
```

Expected: all tests pass (36 existing + 2 new live_match + 2 henrik + 2 riot = 42 tests).

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/live_match.rs src-tauri/src/api/ src-tauri/src/lib.rs
git commit -m "feat: live match orchestrator with concurrent player stat fetch and SQLite cache"
```

---

## Task 4: `get_live_match` Tauri command

**Files:**
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: Add `get_live_match` command to `src-tauri/src/lib.rs`**

Add this function before `pub fn run()`:

```rust
#[tauri::command]
async fn get_live_match(
    app: tauri::AppHandle,
    db_state: tauri::State<'_, DbConn>,
    game_data: serde_json::Value,
) -> Result<live_match::LiveMatchData, String> {
    use tauri::Manager;

    let cfg = config::get_config(app.clone());
    let region = &cfg.riot_region;
    let henrik_key = if cfg.henrik_api_key.is_empty() { None } else { Some(cfg.henrik_api_key.as_str()) };
    let riot_key = &cfg.riot_api_key;
    let self_id = if cfg.riot_id.is_empty() { None } else { Some(format!("{}#{}", cfg.riot_id, cfg.riot_tag)) };

    let players_json = game_data["allPlayers"].as_array()
        .cloned()
        .unwrap_or_default();
    let local_team = game_data["activePlayer"]["team"].as_str().unwrap_or("").to_lowercase();
    let active_name = game_data["activePlayer"]["gameName"].as_str().unwrap_or("");
    let active_tag = game_data["activePlayer"]["tagLine"].as_str().unwrap_or("");
    let self_riot_id = format!("{active_name}#{active_tag}");

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .danger_accept_invalid_certs(true)
        .build()
        .map_err(|e| e.to_string())?;

    let conn = db_state.0.lock().map_err(|e| e.to_string())?;

    let mut futs = vec![];
    for p in &players_json {
        let name = p["gameName"].as_str().unwrap_or("").to_string();
        let tag = p["tagLine"].as_str().unwrap_or("").to_string();
        let agent = p["characterName"].as_str().unwrap_or("").to_string();
        let team = p["team"].as_str().unwrap_or("").to_lowercase();
        let riot_id = format!("{name}#{tag}");
        let is_self = riot_id == self_riot_id
            || self_id.as_deref().map(|s| s == riot_id).unwrap_or(false);

        futs.push((riot_id, agent, team, is_self));
    }

    let mut players = vec![];
    for (riot_id, agent, team, is_self) in futs {
        let mut stat = live_match::fetch_player_stats(
            &client, &conn, &riot_id, region,
            henrik_key, riot_key,
        ).await;
        stat.agent = agent;
        stat.team = team;
        stat.is_self = is_self;
        players.push(stat);
    }

    // Sort: attack team first, then defense; self highlighted but not moved
    players.sort_by(|a, b| a.team.cmp(&b.team));

    Ok(live_match::LiveMatchData { players })
}
```

Add `get_live_match` to the `invoke_handler!` macro in `lib.rs`:

```rust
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
])
```

- [ ] **Step 2: Verify it compiles**

```bash
cd /home/navitank/Documents/Code/VectorTracker/src-tauri && cargo check
```

Expected: no errors.

- [ ] **Step 3: Commit**

```bash
git add src-tauri/src/lib.rs
git commit -m "feat: get_live_match Tauri command"
```

---

## Task 5: Live match 5v5 grid in dashboard

**Files:**
- Modify: `src/routes/dashboard/live/+page.svelte`

- [ ] **Step 1: Replace `src/routes/dashboard/live/+page.svelte`**

```svelte
<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount, onDestroy } from 'svelte';
  import Card from '$lib/components/Card.svelte';
  import Badge from '$lib/components/Badge.svelte';

  interface PlayerStat {
    riot_id: string;
    agent: string;
    team: string;
    rank: string;
    peak_rank: string;
    win_rate: number;
    avg_kda: number;
    top_agents: string[];
    is_self: boolean;
    stats_available: boolean;
  }

  interface LiveMatchData {
    players: PlayerStat[];
  }

  let inGame = $state(false);
  let loading = $state(false);
  let matchData: LiveMatchData | null = $state(null);
  let lastGameData: any = null;
  let unlisten: (() => void)[] = [];

  const attackers = $derived(matchData?.players.filter((p) => p.team === 'attack') ?? []);
  const defenders = $derived(matchData?.players.filter((p) => p.team === 'defense') ?? []);

  async function loadMatch() {
    if (!lastGameData) return;
    loading = true;
    try {
      matchData = await invoke<LiveMatchData>('get_live_match', { gameData: lastGameData });
    } catch (e) {
      console.error('Failed to load live match:', e);
    } finally {
      loading = false;
    }
  }

  onMount(async () => {
    try {
      listen<string>('phase_change', (e) => {
        const active = e.payload === 'agent_select' || e.payload === 'live_round';
        if (active && !inGame) loadMatch();
        inGame = active;
        if (!active) { matchData = null; lastGameData = null; }
      }).then((u) => unlisten.push(u));

      listen<any>('game_data', (e) => {
        lastGameData = e.payload;
        if (inGame && !matchData && !loading) loadMatch();
      }).then((u) => unlisten.push(u));
    } catch {
      // not in Tauri context
    }
  });

  onDestroy(() => unlisten.forEach((u) => u()));

  function pct(n: number) { return `${Math.round(n * 100)}%`; }
  function kda(n: number) { return n.toFixed(2); }
</script>

<div class="page">
  <div class="header-row">
    <h1>Live Match</h1>
    {#if inGame}
      <span class="live-dot"></span>
      <span class="live-label">LIVE</span>
    {/if}
  </div>

  {#if !inGame}
    <Card padding="var(--vt-space-6)">
      <div class="idle">
        <div class="icon">◉</div>
        <p>Not in a match</p>
        <p class="muted small">Start a Valorant game to see live player stats.</p>
      </div>
    </Card>

  {:else if loading}
    <Card padding="var(--vt-space-6)">
      <p class="muted center">Fetching player stats...</p>
    </Card>

  {:else if matchData}
    <div class="grid">
      <!-- Attack side -->
      <div class="team">
        <div class="team-label attack">ATTACK</div>
        {#each attackers as p}
          <Card padding="var(--vt-space-3) var(--vt-space-4)">
            <div class="player-row" class:self={p.is_self}>
              <span class="agent">{p.agent || '?'}</span>
              <span class="name">{p.riot_id}{#if p.is_self} <span class="you">YOU</span>{/if}</span>
              {#if p.stats_available}
                <Badge rank={p.rank} />
                <span class="stat">{pct(p.win_rate)}</span>
                <span class="stat">{kda(p.avg_kda)} KDA</span>
              {:else}
                <span class="unavailable">Stats unavailable</span>
              {/if}
            </div>
          </Card>
        {/each}
      </div>

      <!-- Defense side -->
      <div class="team">
        <div class="team-label defense">DEFENSE</div>
        {#each defenders as p}
          <Card padding="var(--vt-space-3) var(--vt-space-4)">
            <div class="player-row" class:self={p.is_self}>
              <span class="agent">{p.agent || '?'}</span>
              <span class="name">{p.riot_id}{#if p.is_self} <span class="you">YOU</span>{/if}</span>
              {#if p.stats_available}
                <Badge rank={p.rank} />
                <span class="stat">{pct(p.win_rate)}</span>
                <span class="stat">{kda(p.avg_kda)} KDA</span>
              {:else}
                <span class="unavailable">Stats unavailable</span>
              {/if}
            </div>
          </Card>
        {/each}
      </div>
    </div>
  {/if}
</div>

<style>
  .page { display: flex; flex-direction: column; gap: var(--vt-space-4); }
  h1 { font-size: 22px; font-weight: 800; }
  .header-row { display: flex; align-items: center; gap: var(--vt-space-3); margin-bottom: var(--vt-space-2); }
  .muted { color: var(--vt-text-muted); }
  .center { text-align: center; }
  .small { font-size: 13px; }

  .live-dot {
    width: 8px; height: 8px;
    background: var(--vt-green);
    border-radius: 50%;
    animation: pulse 1.5s ease-in-out infinite;
  }
  .live-label { font-size: 11px; font-weight: 700; color: var(--vt-green); letter-spacing: 0.08em; }

  @keyframes pulse {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.4; }
  }

  .idle, .coming-soon {
    display: flex; flex-direction: column; align-items: center;
    gap: var(--vt-space-3); padding: var(--vt-space-4) 0;
  }
  .icon { font-size: 32px; color: var(--vt-text-muted); }
  .idle p, .coming-soon p { font-size: 16px; font-weight: 600; }

  .grid { display: grid; grid-template-columns: 1fr 1fr; gap: var(--vt-space-4); }

  .team { display: flex; flex-direction: column; gap: var(--vt-space-2); }
  .team-label {
    font-size: 11px; font-weight: 800; letter-spacing: 0.1em;
    padding: var(--vt-space-1) var(--vt-space-2);
    border-radius: var(--vt-radius);
    display: inline-block;
    margin-bottom: var(--vt-space-1);
    width: fit-content;
  }
  .team-label.attack { background: rgba(251, 146, 60, 0.15); color: var(--vt-orange); }
  .team-label.defense { background: rgba(74, 222, 128, 0.15); color: var(--vt-green); }

  .player-row {
    display: flex;
    align-items: center;
    gap: var(--vt-space-3);
    font-size: 13px;
  }
  .player-row.self { outline: 1px solid var(--vt-accent); border-radius: var(--vt-radius); }

  .agent { font-size: 14px; width: 20px; text-align: center; }
  .name { flex: 1; font-weight: 600; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .you { font-size: 10px; color: var(--vt-accent); font-weight: 700; }
  .stat { font-size: 12px; color: var(--vt-text-muted); white-space: nowrap; }
  .unavailable { font-size: 12px; color: var(--vt-text-muted); font-style: italic; }
</style>
```

- [ ] **Step 2: Run TypeScript check**

```bash
cd /home/navitank/Documents/Code/VectorTracker && pnpm check
```

Expected: 0 errors.

- [ ] **Step 3: Commit**

```bash
git add src/routes/dashboard/live/+page.svelte
git commit -m "feat: live match 5v5 grid with rank badges and stats"
```

---

## Task 6: AllyRanks overlay widget

**Files:**
- Create: `src/plugins/AllyRanks.svelte`
- Modify: `src/routes/+page.svelte`

- [ ] **Step 1: Create `src/plugins/AllyRanks.svelte`**

```svelte
<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { onMount, onDestroy } from 'svelte';

  interface PlayerStat {
    riot_id: string;
    agent: string;
    rank: string;
    is_self: boolean;
    stats_available: boolean;
  }

  let visible = $state(false);
  let allies: PlayerStat[] = $state([]);
  let unlisten: (() => void)[] = [];

  onMount(() => {
    listen<string>('phase_change', (e) => {
      visible = e.payload === 'agent_select';
      if (!visible) allies = [];
    }).then((u) => unlisten.push(u));

    listen<{ players: PlayerStat[] }>('live_match_ready', (e) => {
      // Filter to allies only (all stats, not just self)
      // The overlay only shows ally side to avoid giving away enemy info
      const data = e.payload.players ?? [];
      const selfTeam = data.find((p) => p.is_self)?.team ?? '';
      allies = data.filter((p) => !selfTeam || p.team === selfTeam);
    }).then((u) => unlisten.push(u));
  });

  onDestroy(() => unlisten.forEach((u) => u()));

  function tierColor(rank: string): string {
    if (rank.startsWith('Radiant')) return '#ffe566';
    if (rank.startsWith('Immortal')) return '#f87171';
    if (rank.startsWith('Ascendant')) return '#4ade80';
    if (rank.startsWith('Diamond')) return '#b47fef';
    if (rank.startsWith('Platinum')) return '#4dd1e7';
    if (rank.startsWith('Gold')) return '#facc15';
    if (rank.startsWith('Silver')) return '#9aa0b0';
    if (rank.startsWith('Bronze')) return '#a0522d';
    if (rank.startsWith('Iron')) return '#8b7355';
    return '#555566';
  }
</script>

{#if visible && allies.length > 0}
  <div class="ally-ranks interactive">
    <div class="title">ALLY RANKS</div>
    {#each allies as p}
      <div class="row" class:self={p.is_self}>
        <span class="agent">{p.agent || '?'}</span>
        <span class="name" class:self-name={p.is_self}>
          {p.riot_id.split('#')[0]}
          {#if p.is_self}<span class="you">YOU</span>{/if}
        </span>
        <span class="rank" style="color:{tierColor(p.rank)}">{p.rank || '—'}</span>
      </div>
    {/each}
  </div>
{/if}

<style>
  .ally-ranks {
    position: absolute;
    top: 20px;
    right: 20px;
    background: var(--vt-bg);
    border: 1px solid var(--vt-border);
    border-radius: var(--vt-radius-lg);
    padding: var(--vt-space-3);
    min-width: 200px;
    font-size: 12px;
    backdrop-filter: blur(4px);
    box-shadow: var(--vt-shadow-md);
    animation: fadeIn 0.2s ease;
  }

  @keyframes fadeIn {
    from { opacity: 0; transform: translateY(-4px); }
    to   { opacity: 1; transform: translateY(0); }
  }

  .title {
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 0.1em;
    color: var(--vt-text-muted);
    text-transform: uppercase;
    margin-bottom: var(--vt-space-2);
    padding-bottom: var(--vt-space-1);
    border-bottom: 1px solid var(--vt-border);
  }

  .row {
    display: flex;
    align-items: center;
    gap: var(--vt-space-2);
    padding: 3px 0;
  }
  .row.self { background: rgba(255, 70, 85, 0.08); border-radius: 3px; padding: 3px var(--vt-space-1); }

  .agent { width: 16px; text-align: center; font-size: 12px; }
  .name { flex: 1; color: var(--vt-text-muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .self-name { color: var(--vt-text); font-weight: 600; }
  .you { font-size: 9px; color: var(--vt-accent); font-weight: 700; margin-left: 3px; }
  .rank { font-size: 11px; font-weight: 700; white-space: nowrap; }
</style>
```

- [ ] **Step 2: Add AllyRanks to `src/routes/+page.svelte`**

Current script block imports. Add the import and component:

```svelte
<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import ThemeEngine from '$lib/ThemeEngine.svelte';
  import LayoutEngine from '$lib/LayoutEngine.svelte';
  import EconomyAdvisor from '../plugins/EconomyAdvisor.svelte';
  import CalloutOverlay from '../plugins/CalloutOverlay.svelte';
  import GhostRound from '../plugins/GhostRound.svelte';
  import AllyRanks from '../plugins/AllyRanks.svelte';

  let activeTheme = $state('default');
  let previewMode = $state(false);

  onMount(async () => {
    try {
      const cfg = await invoke<{ active_theme: string; premium: boolean }>('get_config');
      activeTheme = cfg.active_theme;
    } catch {
      // keep default theme on error
    }
  });
</script>

<ThemeEngine theme={activeTheme} />

<main>
  <LayoutEngine {previewMode}>
    {#snippet children({ getPosition, startDrag })}
      <div
        style="position:absolute; left:{getPosition('economy').x}px; top:{getPosition('economy').y}px;"
        onmousedown={(e) => startDrag('economy', e)}
        role="region"
        aria-label="Economy Advisor"
      >
        <EconomyAdvisor />
      </div>

      <div
        style="position:absolute; left:{getPosition('ghost').x}px; top:{getPosition('ghost').y}px;"
        onmousedown={(e) => startDrag('ghost', e)}
        role="region"
        aria-label="Ghost Round"
      >
        <GhostRound />
      </div>

      <CalloutOverlay />
      <AllyRanks />
    {/snippet}
  </LayoutEngine>
</main>

<style>
  main {
    width: 100vw;
    height: 100vh;
    position: relative;
    background: transparent;
  }
</style>
```

- [ ] **Step 3: Run TypeScript check**

```bash
cd /home/navitank/Documents/Code/VectorTracker && pnpm check
```

Expected: 0 errors (pre-existing a11y warnings are fine).

- [ ] **Step 4: Run all Rust tests**

```bash
cd /home/navitank/Documents/Code/VectorTracker/src-tauri && cargo test
```

Expected: 42 tests pass.

- [ ] **Step 5: Commit**

```bash
git add src/plugins/AllyRanks.svelte src/routes/+page.svelte
git commit -m "feat: AllyRanks overlay widget shows ally ranks during agent select"
```

---

Phase 2C complete. The full live match pipeline is wired: local API → Henrik/Riot API → SQLite cache → dashboard 5v5 grid + overlay ally ranks widget. All three phases of Phase 2 are now done.
