# Phase 2B: Home Dashboard Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the placeholder settings window with a full home dashboard window — a Blitz.gg-style hub with sidebar navigation, SQLite-backed match history, overlay controls, and settings. No live match data yet (that's Phase 2C).

**Architecture:** New `dashboard` Tauri window opens at `/dashboard`. Rust gets `rusqlite` for local SQLite storage and the `tray-icon` feature for system tray. The dashboard is a SvelteKit sub-route tree (`/dashboard/*`) using the Phase 2A component library. The old `/settings` route redirects to `/dashboard/settings`.

**Dependencies:** Requires Phase 2A (design system) to be complete first.

**Tech Stack:** Tauri v2 (tray-icon feature), rusqlite 0.31 (bundled), Svelte 5, SvelteKit, TypeScript.

---

## File Map

```
src-tauri/
├── Cargo.toml                           MODIFY — add rusqlite, tray-icon feature
├── tauri.conf.json                      MODIFY — replace settings window with dashboard
├── capabilities/default.json           MODIFY — add dashboard to windows list
└── src/
    ├── lib.rs                           MODIFY — init db, tray, new commands
    ├── config.rs                        MODIFY — add riot_id, riot_tag, riot_region, riot_api_key, henrik_api_key
    └── db.rs                            CREATE — SQLite schema, match + cache queries

src/
├── routes/
│   ├── settings/+page.svelte           MODIFY — redirect to /dashboard/settings
│   └── dashboard/
│       ├── +layout.svelte              CREATE — sidebar nav shell
│       ├── +page.svelte                CREATE — redirects to /dashboard/home
│       ├── home/+page.svelte           CREATE — profile card + quick stats
│       ├── history/+page.svelte        CREATE — match history list
│       ├── overlay/+page.svelte        CREATE — plugin toggles + CSS marketplace stub
│       ├── settings/+page.svelte       CREATE — config form (replaces old /settings)
│       ├── live/+page.svelte           CREATE — stub ("Start a match to see live data")
│       └── shop/+page.svelte           CREATE — stub ("Shop coming soon")
```

---

## Task 1: Add rusqlite + tray-icon to Cargo.toml

**Files:**
- Modify: `src-tauri/Cargo.toml`

- [ ] **Step 1: Update `src-tauri/Cargo.toml`**

Change the `tauri` dependency to add `tray-icon` feature, and add `rusqlite`:

```toml
[package]
name = "vector-tracker"
version = "0.1.0"
edition = "2021"

[lib]
name = "vector_tracker_lib"
crate-type = ["staticlib", "cdylib", "rlib"]

[build-dependencies]
tauri-build = { version = "2", features = [] }

[dependencies]
tauri = { version = "2", features = ["devtools", "tray-icon"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["rt-multi-thread", "macros", "time", "sync"] }
reqwest = { version = "0.12", features = ["json", "rustls-tls"], default-features = false }
thiserror = "1"
log = "0.4"
tauri-plugin-log = "2"
rusqlite = { version = "0.31", features = ["bundled"] }

[dev-dependencies]
tokio-test = "0.4"
```

- [ ] **Step 2: Verify it compiles**

```bash
cd /home/navitank/Documents/Code/VectorTracker/src-tauri && cargo check
```

Expected: no errors. `rusqlite` with `bundled` compiles its own SQLite — first run takes ~30 seconds.

- [ ] **Step 3: Commit**

```bash
git add src-tauri/Cargo.toml src-tauri/Cargo.lock
git commit -m "chore: add rusqlite (bundled) and tray-icon feature"
```

---

## Task 2: SQLite database module

**Files:**
- Create: `src-tauri/src/db.rs`
- Modify: `src-tauri/src/lib.rs` (just `mod db;` for now)

- [ ] **Step 1: Write failing tests first**

Create `src-tauri/src/db.rs` with the test stubs and a `todo!()` implementation:

```rust
use rusqlite::{Connection, Result, params};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchRecord {
    pub match_id: String,
    pub map: String,
    pub agent: String,
    pub outcome: String,  // "win" | "loss" | "draw"
    pub kills: i32,
    pub deaths: i32,
    pub assists: i32,
    pub duration_secs: i32,
    pub played_at: i64,   // unix timestamp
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
    todo!()
}

pub fn insert_match(conn: &Connection, m: &MatchRecord) -> Result<()> {
    todo!()
}

pub fn get_recent_matches(conn: &Connection, limit: u32) -> Result<Vec<MatchRecord>> {
    todo!()
}

pub fn upsert_player_cache(conn: &Connection, p: &PlayerCache) -> Result<()> {
    todo!()
}

pub fn get_player_cache(conn: &Connection, riot_id: &str) -> Result<Option<PlayerCache>> {
    todo!()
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
        // If tables exist, this query returns rows without error
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('matches','player_cache')",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(count, 2, "both tables should exist after init");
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
```

- [ ] **Step 2: Add `mod db;` to `src-tauri/src/lib.rs`**

Add one line near the top of lib.rs, after the existing `mod` declarations:

```rust
mod db;
```

- [ ] **Step 3: Run tests — verify they fail**

```bash
cd /home/navitank/Documents/Code/VectorTracker/src-tauri && cargo test db
```

Expected: panics with `not yet implemented` from `todo!()`.

- [ ] **Step 4: Implement `db.rs`**

Replace the full `src-tauri/src/db.rs` with the working implementation:

```rust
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
```

- [ ] **Step 5: Run tests — verify they pass**

```bash
cd /home/navitank/Documents/Code/VectorTracker/src-tauri && cargo test db
```

Expected: 4 tests pass.

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/db.rs src-tauri/src/lib.rs
git commit -m "feat: SQLite database module with match history and player cache"
```

---

## Task 3: Extend UserConfig with Riot identity fields

**Files:**
- Modify: `src-tauri/src/config.rs`

- [ ] **Step 1: Add new fields to `UserConfig` in `src-tauri/src/config.rs`**

Replace the `UserConfig` struct and its `Default` impl (lines 6–35):

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserConfig {
    pub premium: bool,
    pub active_theme: String,
    pub plugins: PluginConfig,
    // Phase 2: Riot identity
    #[serde(default)]
    pub riot_id: String,
    #[serde(default)]
    pub riot_tag: String,
    #[serde(default = "default_region")]
    pub riot_region: String,
    #[serde(default)]
    pub riot_api_key: String,
    #[serde(default)]
    pub henrik_api_key: String,
}

fn default_region() -> String { "na".into() }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginConfig {
    pub economy_advisor: bool,
    pub map_callouts: bool,
    pub ghost_round: bool,
    pub callout_keybind: String,
    pub ghost_round_threshold: u32,
}

impl Default for UserConfig {
    fn default() -> Self {
        Self {
            premium: false,
            active_theme: "default".into(),
            plugins: PluginConfig {
                economy_advisor: true,
                map_callouts: true,
                ghost_round: true,
                callout_keybind: "Alt".into(),
                ghost_round_threshold: 3,
            },
            riot_id: String::new(),
            riot_tag: String::new(),
            riot_region: "na".into(),
            riot_api_key: String::new(),
            henrik_api_key: String::new(),
        }
    }
}
```

Keep all other functions in config.rs unchanged (`load_config`, `save_config`, `get_config`, `set_config`, tests).

- [ ] **Step 2: Run all Rust tests**

```bash
cd /home/navitank/Documents/Code/VectorTracker/src-tauri && cargo test
```

Expected: all 36 tests pass (32 original + 4 db tests). The new fields use `#[serde(default)]` so existing `config.json` files without them still load fine.

- [ ] **Step 3: Commit**

```bash
git add src-tauri/src/config.rs
git commit -m "feat: add Riot identity fields to UserConfig"
```

---

## Task 4: Dashboard Tauri window + system tray

**Files:**
- Modify: `src-tauri/tauri.conf.json`
- Modify: `src-tauri/capabilities/default.json`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: Replace settings window with dashboard in `src-tauri/tauri.conf.json`**

Change the `windows` array — replace the `settings` entry with `dashboard`:

```json
{
  "$schema": "https://schema.tauri.app/config/2",
  "productName": "VectorTracker",
  "version": "0.1.0",
  "identifier": "com.vectortracker.app",
  "build": {
    "beforeDevCommand": "pnpm dev",
    "devUrl": "http://localhost:1420",
    "beforeBuildCommand": "pnpm build",
    "frontendDist": "../build"
  },
  "app": {
    "windows": [
      {
        "label": "overlay",
        "title": "Vector Tracker",
        "width": 1920,
        "height": 1080,
        "x": 0,
        "y": 0,
        "transparent": true,
        "decorations": false,
        "alwaysOnTop": true,
        "skipTaskbar": true,
        "resizable": false,
        "focus": false,
        "visible": true,
        "url": "/"
      },
      {
        "label": "dashboard",
        "title": "Vector Tracker",
        "width": 1280,
        "height": 800,
        "minWidth": 960,
        "minHeight": 600,
        "decorations": true,
        "alwaysOnTop": false,
        "skipTaskbar": false,
        "visible": false,
        "url": "/dashboard"
      }
    ],
    "security": { "csp": null }
  },
  "bundle": {
    "active": true,
    "targets": "all",
    "icon": [
      "icons/32x32.png",
      "icons/128x128.png",
      "icons/128x128@2x.png",
      "icons/icon.icns",
      "icons/icon.ico"
    ]
  }
}
```

- [ ] **Step 2: Update `src-tauri/capabilities/default.json`**

```json
{
  "$schema": "../gen/schemas/desktop-schema.json",
  "identifier": "default",
  "description": "Capability for all VectorTracker windows",
  "windows": ["overlay", "dashboard"],
  "permissions": [
    "core:default"
  ]
}
```

- [ ] **Step 3: Add db init, tray, and match history command to `src-tauri/src/lib.rs`**

Full replacement:

```rust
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
```

- [ ] **Step 4: Verify it compiles**

```bash
cd /home/navitank/Documents/Code/VectorTracker/src-tauri && cargo check
```

Expected: no errors.

- [ ] **Step 5: Run all tests**

```bash
cd /home/navitank/Documents/Code/VectorTracker/src-tauri && cargo test
```

Expected: 36 tests pass.

- [ ] **Step 6: Commit**

```bash
git add src-tauri/tauri.conf.json src-tauri/capabilities/default.json src-tauri/src/lib.rs
git commit -m "feat: dashboard window, system tray, match history commands"
```

---

## Task 5: Dashboard shell + sidebar layout

**Files:**
- Create: `src/routes/dashboard/+layout.svelte`
- Create: `src/routes/dashboard/+page.svelte`

- [ ] **Step 1: Create `src/routes/dashboard/+layout.svelte`**

```svelte
<script lang="ts">
  import { page } from '$app/stores';
  import NavItem from '$lib/components/NavItem.svelte';
  import type { Snippet } from 'svelte';

  let { children }: { children: Snippet } = $props();
  let collapsed = $state(false);

  const path = $derived($page.url.pathname);
</script>

<svelte:head>
  <style>
    body {
      background: var(--vt-bg-1) !important;
      overflow: auto !important;
      pointer-events: auto !important;
    }
  </style>
</svelte:head>

<div class="shell" class:collapsed>
  <aside class="sidebar">
    <div class="logo">
      {#if !collapsed}<span class="logo-text">VT</span>{:else}<span>▶</span>{/if}
    </div>

    <nav class="nav">
      <NavItem href="/dashboard/home"    label="Home"       icon="⌂" active={path === '/dashboard/home'}    {collapsed} />
      <NavItem href="/dashboard/live"    label="Live Match" icon="◉" active={path === '/dashboard/live'}    {collapsed} />
      <NavItem href="/dashboard/history" label="History"    icon="≡" active={path === '/dashboard/history'} {collapsed} />
      <NavItem href="/dashboard/overlay" label="Overlay"    icon="⧉" active={path === '/dashboard/overlay'} {collapsed} />
      <NavItem href="/dashboard/shop"    label="Shop"       icon="⬡" active={path === '/dashboard/shop'}    {collapsed} />
      <NavItem href="/dashboard/settings" label="Settings"  icon="⚙" active={path === '/dashboard/settings'} {collapsed} />
    </nav>

    <button class="collapse-btn" onclick={() => (collapsed = !collapsed)}>
      {collapsed ? '›' : '‹'}
    </button>
  </aside>

  <main class="content">
    {@render children()}
  </main>
</div>

<style>
  :global(html) { height: 100%; }

  .shell {
    display: flex;
    height: 100vh;
    background: var(--vt-bg-1);
    color: var(--vt-text);
    font-family: var(--vt-font);
    overflow: hidden;
  }

  .sidebar {
    width: 200px;
    background: var(--vt-bg-0);
    border-right: 1px solid var(--vt-border);
    display: flex;
    flex-direction: column;
    padding: var(--vt-space-3);
    gap: var(--vt-space-1);
    flex-shrink: 0;
    transition: width 0.2s;
  }
  .shell.collapsed .sidebar { width: 56px; }

  .logo {
    padding: var(--vt-space-2) var(--vt-space-3);
    margin-bottom: var(--vt-space-3);
    font-size: 18px;
    font-weight: 900;
    color: var(--vt-accent);
    letter-spacing: 0.05em;
  }
  .logo-text { white-space: nowrap; }

  .nav { display: flex; flex-direction: column; gap: 2px; flex: 1; }

  .collapse-btn {
    background: transparent;
    border: 1px solid var(--vt-border);
    border-radius: var(--vt-radius);
    color: var(--vt-text-muted);
    cursor: pointer;
    padding: 4px;
    font-size: 14px;
    line-height: 1;
    align-self: flex-end;
    transition: color 0.15s;
    margin-top: var(--vt-space-2);
  }
  .collapse-btn:hover { color: var(--vt-text); }

  .content {
    flex: 1;
    overflow-y: auto;
    padding: var(--vt-space-6);
    background: var(--vt-bg-1);
  }
</style>
```

- [ ] **Step 2: Create `src/routes/dashboard/+page.svelte`**

```svelte
<script lang="ts">
  import { goto } from '$app/navigation';
  import { onMount } from 'svelte';
  onMount(() => goto('/dashboard/home', { replaceState: true }));
</script>
```

- [ ] **Step 3: Run TypeScript check**

```bash
cd /home/navitank/Documents/Code/VectorTracker && pnpm check
```

Expected: 0 errors.

- [ ] **Step 4: Commit**

```bash
git add src/routes/dashboard/
git commit -m "feat: dashboard shell with collapsible sidebar navigation"
```

---

## Task 6: Home tab

**Files:**
- Create: `src/routes/dashboard/home/+page.svelte`

- [ ] **Step 1: Create `src/routes/dashboard/home/+page.svelte`**

```svelte
<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import Card from '$lib/components/Card.svelte';
  import StatCard from '$lib/components/StatCard.svelte';
  import Badge from '$lib/components/Badge.svelte';

  interface MatchRecord {
    match_id: string;
    map: string;
    agent: string;
    outcome: string;
    kills: number;
    deaths: number;
    assists: number;
    duration_secs: number;
    played_at: number;
  }

  interface UserConfig {
    riot_id: string;
    riot_tag: string;
    riot_region: string;
  }

  let config: UserConfig | null = $state(null);
  let matches: MatchRecord[] = $state([]);
  let loading = $state(true);

  const wins = $derived(matches.filter((m) => m.outcome === 'win').length);
  const losses = $derived(matches.filter((m) => m.outcome === 'loss').length);
  const winRate = $derived(matches.length > 0 ? Math.round((wins / matches.length) * 100) : 0);
  const avgKda = $derived(
    matches.length > 0
      ? (
          matches.reduce((sum, m) => sum + (m.kills + m.assists) / Math.max(m.deaths, 1), 0) /
          matches.length
        ).toFixed(2)
      : '—'
  );

  onMount(async () => {
    try {
      [config, matches] = await Promise.all([
        invoke<UserConfig>('get_config'),
        invoke<MatchRecord[]>('get_match_history', { limit: 20 }),
      ]);
    } catch (e) {
      console.error('Failed to load home data:', e);
    } finally {
      loading = false;
    }
  });
</script>

<div class="page">
  <h1>Home</h1>

  {#if loading}
    <p class="muted">Loading...</p>
  {:else}
    <!-- Profile -->
    <Card padding="var(--vt-space-5)">
      <div class="profile">
        <div class="avatar">
          {(config?.riot_id?.[0] ?? '?').toUpperCase()}
        </div>
        <div class="identity">
          {#if config?.riot_id}
            <div class="name">{config.riot_id}<span class="tag">#{config.riot_tag}</span></div>
            <div class="region">{config.riot_region.toUpperCase()}</div>
          {:else}
            <div class="name muted">No Riot ID set</div>
            <a href="/dashboard/settings" class="setup-link">Set up in Settings →</a>
          {/if}
        </div>
      </div>
    </Card>

    <!-- Quick Stats -->
    {#if matches.length > 0}
      <div class="stats-row">
        <Card padding="var(--vt-space-4)">
          <StatCard value="{winRate}%" label="Win Rate (last {matches.length})" color="var(--vt-green)" />
        </Card>
        <Card padding="var(--vt-space-4)">
          <StatCard value="{wins}W {losses}L" label="Record" />
        </Card>
        <Card padding="var(--vt-space-4)">
          <StatCard value="{avgKda}" label="Avg KDA" color="var(--vt-yellow)" />
        </Card>
      </div>

      <!-- Recent 5 matches -->
      <h2>Recent Matches</h2>
      <div class="match-list">
        {#each matches.slice(0, 5) as m}
          <Card padding="var(--vt-space-3) var(--vt-space-4)">
            <div class="match-row">
              <span class="outcome" class:win={m.outcome === 'win'} class:loss={m.outcome === 'loss'}>
                {m.outcome.toUpperCase()}
              </span>
              <span class="map">{m.map}</span>
              <span class="agent muted">{m.agent}</span>
              <span class="kda">{m.kills}/{m.deaths}/{m.assists}</span>
            </div>
          </Card>
        {/each}
      </div>
    {:else}
      <Card padding="var(--vt-space-6)">
        <p class="muted center">No matches recorded yet. Play a game to see your stats here.</p>
      </Card>
    {/if}
  {/if}
</div>

<style>
  .page { display: flex; flex-direction: column; gap: var(--vt-space-4); max-width: 800px; }
  h1 { font-size: 22px; font-weight: 800; margin-bottom: var(--vt-space-2); }
  h2 { font-size: 15px; font-weight: 700; margin-top: var(--vt-space-2); }
  .muted { color: var(--vt-text-muted); }
  .center { text-align: center; }

  .profile { display: flex; align-items: center; gap: var(--vt-space-4); }
  .avatar {
    width: 52px; height: 52px;
    background: var(--vt-bg-3);
    border-radius: 50%;
    display: flex; align-items: center; justify-content: center;
    font-size: 22px; font-weight: 800; color: var(--vt-accent);
    flex-shrink: 0;
  }
  .name { font-size: 18px; font-weight: 700; }
  .tag { font-size: 14px; color: var(--vt-text-muted); font-weight: 400; }
  .region { font-size: 11px; color: var(--vt-text-muted); text-transform: uppercase; letter-spacing: 0.06em; margin-top: 2px; }
  .setup-link { font-size: 13px; color: var(--vt-accent); text-decoration: none; }
  .setup-link:hover { text-decoration: underline; }

  .stats-row { display: grid; grid-template-columns: repeat(3, 1fr); gap: var(--vt-space-3); }

  .match-list { display: flex; flex-direction: column; gap: var(--vt-space-2); }
  .match-row { display: flex; align-items: center; gap: var(--vt-space-4); font-size: 13px; }
  .outcome { font-weight: 700; font-size: 11px; letter-spacing: 0.05em; min-width: 32px; }
  .outcome.win { color: var(--vt-green); }
  .outcome.loss { color: var(--vt-red); }
  .map { font-weight: 600; flex: 1; }
  .agent { font-size: 12px; }
  .kda { font-variant-numeric: tabular-nums; font-weight: 600; margin-left: auto; }
</style>
```

- [ ] **Step 2: Run TypeScript check**

```bash
cd /home/navitank/Documents/Code/VectorTracker && pnpm check
```

Expected: 0 errors.

- [ ] **Step 3: Commit**

```bash
git add src/routes/dashboard/home/
git commit -m "feat: dashboard home tab with profile card and quick stats"
```

---

## Task 7: Match History tab

**Files:**
- Create: `src/routes/dashboard/history/+page.svelte`

- [ ] **Step 1: Create `src/routes/dashboard/history/+page.svelte`**

```svelte
<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import Card from '$lib/components/Card.svelte';

  interface MatchRecord {
    match_id: string;
    map: string;
    agent: string;
    outcome: string;
    kills: number;
    deaths: number;
    assists: number;
    duration_secs: number;
    played_at: number;
  }

  let matches: MatchRecord[] = $state([]);
  let loading = $state(true);

  function formatDate(ts: number) {
    return new Date(ts * 1000).toLocaleDateString(undefined, {
      month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit',
    });
  }

  function formatDuration(secs: number) {
    const m = Math.floor(secs / 60);
    const s = secs % 60;
    return `${m}:${String(s).padStart(2, '0')}`;
  }

  onMount(async () => {
    try {
      matches = await invoke<MatchRecord[]>('get_match_history', { limit: 50 });
    } catch (e) {
      console.error(e);
    } finally {
      loading = false;
    }
  });
</script>

<div class="page">
  <h1>Match History</h1>

  {#if loading}
    <p class="muted">Loading...</p>
  {:else if matches.length === 0}
    <Card padding="var(--vt-space-6)">
      <p class="muted center">No matches recorded yet. Play a game and your history will appear here.</p>
    </Card>
  {:else}
    <div class="table-wrap">
      <div class="table-header">
        <span>Result</span>
        <span>Map</span>
        <span>Agent</span>
        <span>KDA</span>
        <span>Duration</span>
        <span>Date</span>
      </div>
      {#each matches as m}
        <Card padding="var(--vt-space-3) var(--vt-space-4)">
          <div class="row">
            <span class="outcome" class:win={m.outcome === 'win'} class:loss={m.outcome === 'loss'}>
              {m.outcome.toUpperCase()}
            </span>
            <span class="map">{m.map}</span>
            <span class="agent">{m.agent}</span>
            <span class="kda">{m.kills}/{m.deaths}/{m.assists}</span>
            <span class="duration muted">{formatDuration(m.duration_secs)}</span>
            <span class="date muted">{formatDate(m.played_at)}</span>
          </div>
        </Card>
      {/each}
    </div>
  {/if}
</div>

<style>
  .page { display: flex; flex-direction: column; gap: var(--vt-space-4); }
  h1 { font-size: 22px; font-weight: 800; margin-bottom: var(--vt-space-2); }
  .muted { color: var(--vt-text-muted); }
  .center { text-align: center; }

  .table-wrap { display: flex; flex-direction: column; gap: var(--vt-space-2); }

  .table-header {
    display: grid;
    grid-template-columns: 56px 1fr 1fr 80px 72px 140px;
    gap: var(--vt-space-4);
    padding: 0 var(--vt-space-4);
    font-size: 11px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--vt-text-muted);
  }

  .row {
    display: grid;
    grid-template-columns: 56px 1fr 1fr 80px 72px 140px;
    gap: var(--vt-space-4);
    align-items: center;
    font-size: 13px;
  }

  .outcome { font-weight: 700; font-size: 11px; letter-spacing: 0.05em; }
  .outcome.win { color: var(--vt-green); }
  .outcome.loss { color: var(--vt-red); }
  .map { font-weight: 600; }
  .kda { font-variant-numeric: tabular-nums; font-weight: 600; }
</style>
```

- [ ] **Step 2: Run TypeScript check**

```bash
cd /home/navitank/Documents/Code/VectorTracker && pnpm check
```

Expected: 0 errors.

- [ ] **Step 3: Commit**

```bash
git add src/routes/dashboard/history/
git commit -m "feat: match history tab with sortable list"
```

---

## Task 8: Overlay controls tab

**Files:**
- Create: `src/routes/dashboard/overlay/+page.svelte`

- [ ] **Step 1: Create `src/routes/dashboard/overlay/+page.svelte`**

```svelte
<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import Card from '$lib/components/Card.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import Button from '$lib/components/Button.svelte';

  interface PluginConfig {
    economy_advisor: boolean;
    map_callouts: boolean;
    ghost_round: boolean;
    callout_keybind: string;
    ghost_round_threshold: number;
  }

  interface UserConfig {
    premium: boolean;
    active_theme: string;
    plugins: PluginConfig;
    riot_id: string;
    riot_tag: string;
    riot_region: string;
    riot_api_key: string;
    henrik_api_key: string;
  }

  let config: UserConfig | null = $state(null);
  let saved = $state(false);

  onMount(async () => {
    try {
      config = await invoke<UserConfig>('get_config');
    } catch (e) {
      console.error(e);
    }
  });

  async function save() {
    if (!config) return;
    try {
      await invoke('set_config', { config });
      saved = true;
      setTimeout(() => (saved = false), 2000);
    } catch (e) {
      console.error(e);
    }
  }
</script>

<div class="page">
  <h1>Overlay</h1>

  {#if config}
    <section>
      <h2>Plugins</h2>
      <Card>
        <div class="toggle-list">
          <div class="toggle-row">
            <div>
              <div class="toggle-label">Economy Advisor</div>
              <div class="toggle-desc">Shows buy recommendation during buy phase</div>
            </div>
            <Toggle bind:checked={config.plugins.economy_advisor} />
          </div>
          <div class="divider"></div>
          <div class="toggle-row">
            <div>
              <div class="toggle-label">Map Callouts</div>
              <div class="toggle-desc">Hold Alt to show callout labels on minimap</div>
            </div>
            <Toggle bind:checked={config.plugins.map_callouts} />
          </div>
          <div class="divider"></div>
          <div class="toggle-row">
            <div>
              <div class="toggle-label">Ghost Round Tracker</div>
              <div class="toggle-desc">Warns after {config.plugins.ghost_round_threshold} consecutive first deaths at the same site</div>
            </div>
            <Toggle bind:checked={config.plugins.ghost_round} />
          </div>
        </div>
      </Card>
    </section>

    <section>
      <h2>CSS Marketplace</h2>
      <Card padding="var(--vt-space-6)">
        <p class="muted center">Community themes coming soon. Install custom CSS themes to change the overlay look.</p>
      </Card>
    </section>

    <div class="save-row">
      <Button onclick={save}>{saved ? '✓ Saved' : 'Save Changes'}</Button>
    </div>
  {:else}
    <p class="muted">Loading...</p>
  {/if}
</div>

<style>
  .page { display: flex; flex-direction: column; gap: var(--vt-space-5); max-width: 640px; }
  h1 { font-size: 22px; font-weight: 800; margin-bottom: var(--vt-space-2); }
  h2 { font-size: 13px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.06em; color: var(--vt-text-muted); margin-bottom: var(--vt-space-3); }
  .muted { color: var(--vt-text-muted); font-size: 13px; }
  .center { text-align: center; }

  .toggle-list { display: flex; flex-direction: column; }
  .toggle-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--vt-space-4);
    padding: var(--vt-space-4);
  }
  .toggle-label { font-size: 14px; font-weight: 600; margin-bottom: 2px; }
  .toggle-desc { font-size: 12px; color: var(--vt-text-muted); }
  .divider { height: 1px; background: var(--vt-border); margin: 0 var(--vt-space-4); }

  .save-row { display: flex; }
</style>
```

- [ ] **Step 2: Run TypeScript check**

```bash
cd /home/navitank/Documents/Code/VectorTracker && pnpm check
```

Expected: 0 errors.

- [ ] **Step 3: Commit**

```bash
git add src/routes/dashboard/overlay/
git commit -m "feat: overlay controls tab with plugin toggles"
```

---

## Task 9: Settings tab + redirect old /settings

**Files:**
- Create: `src/routes/dashboard/settings/+page.svelte`
- Modify: `src/routes/settings/+page.svelte`

- [ ] **Step 1: Create `src/routes/dashboard/settings/+page.svelte`**

```svelte
<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import Card from '$lib/components/Card.svelte';
  import Button from '$lib/components/Button.svelte';

  interface UserConfig {
    premium: boolean;
    active_theme: string;
    plugins: { economy_advisor: boolean; map_callouts: boolean; ghost_round: boolean; callout_keybind: string; ghost_round_threshold: number; };
    riot_id: string;
    riot_tag: string;
    riot_region: string;
    riot_api_key: string;
    henrik_api_key: string;
  }

  const THEMES = ['default', 'dark', 'minimal'];
  const REGIONS = ['na', 'eu', 'ap', 'kr', 'latam', 'br'];

  let config: UserConfig | null = $state(null);
  let saved = $state(false);

  onMount(async () => {
    try {
      config = await invoke<UserConfig>('get_config');
    } catch {
      config = {
        premium: false, active_theme: 'default',
        plugins: { economy_advisor: true, map_callouts: true, ghost_round: true, callout_keybind: 'Alt', ghost_round_threshold: 3 },
        riot_id: '', riot_tag: '', riot_region: 'na', riot_api_key: '', henrik_api_key: '',
      };
    }
  });

  async function save() {
    if (!config) return;
    try {
      await invoke('set_config', { config });
      saved = true;
      setTimeout(() => (saved = false), 2000);
    } catch (e) {
      console.error(e);
    }
  }
</script>

<div class="page">
  <h1>Settings</h1>

  {#if config}
    <section>
      <h2>Riot Account</h2>
      <Card>
        <div class="form">
          <div class="field-row">
            <label for="riot-id">Riot ID</label>
            <input id="riot-id" bind:value={config.riot_id} placeholder="YourName" />
          </div>
          <div class="field-row">
            <label for="riot-tag">Tagline</label>
            <input id="riot-tag" bind:value={config.riot_tag} placeholder="NA1" />
          </div>
          <div class="field-row">
            <label for="region">Region</label>
            <select id="region" bind:value={config.riot_region}>
              {#each REGIONS as r}<option value={r}>{r.toUpperCase()}</option>{/each}
            </select>
          </div>
        </div>
      </Card>
    </section>

    <section>
      <h2>API Keys</h2>
      <Card>
        <div class="form">
          <div class="field-row">
            <label for="riot-key">Riot API Key</label>
            <input id="riot-key" type="password" bind:value={config.riot_api_key} placeholder="RGAPI-..." />
          </div>
          <div class="field-row">
            <label for="henrik-key">Henrik API Key <span class="optional">(optional)</span></label>
            <input id="henrik-key" type="password" bind:value={config.henrik_api_key} placeholder="HEN-..." />
          </div>
          <p class="hint">Get a Riot API key at <strong>developer.riotgames.com</strong>. Henrik key increases rate limits.</p>
        </div>
      </Card>
    </section>

    <section>
      <h2>Appearance</h2>
      <Card>
        <div class="form">
          <div class="field-row">
            <label for="theme">Theme</label>
            <select id="theme" bind:value={config.active_theme}>
              {#each THEMES as t}<option value={t}>{t.charAt(0).toUpperCase() + t.slice(1)}</option>{/each}
            </select>
          </div>
        </div>
      </Card>
    </section>

    <section>
      <h2>Keybinds</h2>
      <Card>
        <div class="form">
          <div class="field-row">
            <label for="callout-key">Callout overlay key</label>
            <input id="callout-key" bind:value={config.plugins.callout_keybind} style="width:80px" />
          </div>
          <div class="field-row">
            <label for="ghost-threshold">Ghost round threshold</label>
            <input id="ghost-threshold" type="number" min="2" max="10" bind:value={config.plugins.ghost_round_threshold} style="width:80px" />
          </div>
        </div>
      </Card>
    </section>

    <div class="save-row">
      <Button onclick={save}>{saved ? '✓ Saved' : 'Save Settings'}</Button>
    </div>
  {:else}
    <p class="muted">Loading...</p>
  {/if}
</div>

<style>
  .page { display: flex; flex-direction: column; gap: var(--vt-space-5); max-width: 560px; }
  h1 { font-size: 22px; font-weight: 800; margin-bottom: var(--vt-space-2); }
  h2 { font-size: 13px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.06em; color: var(--vt-text-muted); margin-bottom: var(--vt-space-3); }
  .muted { color: var(--vt-text-muted); font-size: 13px; }

  .form { display: flex; flex-direction: column; gap: var(--vt-space-3); padding: var(--vt-space-4); }
  .field-row { display: flex; align-items: center; gap: var(--vt-space-4); }
  label { font-size: 13px; font-weight: 600; width: 160px; flex-shrink: 0; }
  input, select {
    flex: 1;
    background: var(--vt-bg-3);
    border: 1px solid var(--vt-border);
    border-radius: var(--vt-radius);
    color: var(--vt-text);
    font-family: var(--vt-font);
    font-size: 13px;
    padding: 6px 10px;
    outline: none;
  }
  input:focus, select:focus { border-color: var(--vt-accent); }

  .optional { font-weight: 400; color: var(--vt-text-muted); }
  .hint { font-size: 12px; color: var(--vt-text-muted); line-height: 1.5; }
  .save-row { display: flex; }
</style>
```

- [ ] **Step 2: Redirect old `/settings` to `/dashboard/settings`**

Replace the full content of `src/routes/settings/+page.svelte`:

```svelte
<script lang="ts">
  import { goto } from '$app/navigation';
  import { onMount } from 'svelte';
  onMount(() => goto('/dashboard/settings', { replaceState: true }));
</script>
```

- [ ] **Step 3: Run TypeScript check**

```bash
cd /home/navitank/Documents/Code/VectorTracker && pnpm check
```

Expected: 0 errors.

- [ ] **Step 4: Commit**

```bash
git add src/routes/dashboard/settings/ src/routes/settings/+page.svelte
git commit -m "feat: dashboard settings tab with Riot account, API keys, appearance"
```

---

## Task 10: Live and Shop stub tabs

**Files:**
- Create: `src/routes/dashboard/live/+page.svelte`
- Create: `src/routes/dashboard/shop/+page.svelte`

- [ ] **Step 1: Create `src/routes/dashboard/live/+page.svelte`**

```svelte
<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { onMount, onDestroy } from 'svelte';
  import Card from '$lib/components/Card.svelte';

  let inGame = $state(false);
  let unlisten: (() => void) | null = null;

  onMount(async () => {
    try {
      unlisten = await listen<string>('phase_change', (e) => {
        inGame = e.payload === 'agent_select' || e.payload === 'live_round';
      });
    } catch {
      // not in Tauri context (dev browser)
    }
  });

  onDestroy(() => unlisten?.());
</script>

<div class="page">
  <h1>Live Match</h1>

  {#if inGame}
    <Card padding="var(--vt-space-6)">
      <p class="muted center">Live match data loading... (Phase 2C)</p>
    </Card>
  {:else}
    <Card padding="var(--vt-space-6)">
      <div class="idle">
        <div class="icon">◉</div>
        <p>Not in a match</p>
        <p class="small muted">Start a Valorant game and this tab will activate automatically.</p>
      </div>
    </Card>
  {/if}
</div>

<style>
  .page { display: flex; flex-direction: column; gap: var(--vt-space-4); max-width: 900px; }
  h1 { font-size: 22px; font-weight: 800; margin-bottom: var(--vt-space-2); }
  .muted { color: var(--vt-text-muted); }
  .center { text-align: center; }
  .idle { display: flex; flex-direction: column; align-items: center; gap: var(--vt-space-3); padding: var(--vt-space-4) 0; }
  .icon { font-size: 32px; color: var(--vt-text-muted); }
  .idle p { font-size: 16px; font-weight: 600; }
  .small { font-size: 13px; }
</style>
```

- [ ] **Step 2: Create `src/routes/dashboard/shop/+page.svelte`**

```svelte
<script lang="ts">
  import Card from '$lib/components/Card.svelte';
</script>

<div class="page">
  <h1>Shop</h1>
  <Card padding="var(--vt-space-6)">
    <div class="coming-soon">
      <div class="icon">⬡</div>
      <p>Shop coming soon</p>
      <p class="muted">Your Valorant daily store and bundles will appear here once API access is configured in Settings.</p>
    </div>
  </Card>
</div>

<style>
  .page { display: flex; flex-direction: column; gap: var(--vt-space-4); max-width: 900px; }
  h1 { font-size: 22px; font-weight: 800; margin-bottom: var(--vt-space-2); }
  .coming-soon { display: flex; flex-direction: column; align-items: center; gap: var(--vt-space-3); padding: var(--vt-space-4) 0; }
  .icon { font-size: 36px; color: var(--vt-text-muted); }
  .coming-soon p { font-size: 16px; font-weight: 600; }
  .muted { color: var(--vt-text-muted); font-size: 13px; max-width: 380px; text-align: center; }
</style>
```

- [ ] **Step 3: Run TypeScript check**

```bash
cd /home/navitank/Documents/Code/VectorTracker && pnpm check
```

Expected: 0 errors.

- [ ] **Step 4: Run all Rust tests**

```bash
cd /home/navitank/Documents/Code/VectorTracker/src-tauri && cargo test
```

Expected: 36 tests pass.

- [ ] **Step 5: Commit**

```bash
git add src/routes/dashboard/live/ src/routes/dashboard/shop/
git commit -m "feat: live match stub and shop stub tabs"
```

---

Phase 2B complete. The full dashboard is navigable with all tabs in place. Live match data (Phase 2C) will fill in the live tab.
