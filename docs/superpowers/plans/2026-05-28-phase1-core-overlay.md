# Vector Tracker Phase 1 — Core Overlay MVP

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Deliver a Vanguard-safe Tauri v2 overlay for Valorant with Economy Advisor, Map Callout Overlay, and Ghost Round Tracker — running on low-end hardware (<80MB RAM, <1% CPU active).

**Architecture:** Rust backend polls Valorant's local game API every 500ms and emits typed events to a Svelte webview via Tauri's event bridge. Each feature is a Tauri plugin loaded/unloaded from user config. The overlay is a transparent `always_on_top` OS window — no DLL injection, Vanguard-safe.

**Tech Stack:** Tauri v2, Rust (tokio + reqwest), Svelte 5, TypeScript, pnpm, Vitest, cargo test

---

## File Map

```
VectorTracker/
├── src-tauri/
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   └── src/
│       ├── lib.rs                  entry point, registers plugins + starts poller
│       ├── config.rs               UserConfig struct, read/write to app data dir
│       ├── poller.rs               polls localhost:2999 every 500ms, emits game_data + phase_change
│       ├── phase.rs                Phase enum + detection logic from raw game data
│       ├── layout_store.rs         read/write layout.json (element positions)
│       ├── plugin_registry.rs      enable/disable plugins at runtime from config
│       └── plugins/
│           ├── mod.rs
│           ├── economy/
│           │   ├── mod.rs          Tauri commands + event emission for Economy Advisor
│           │   └── logic.rs        buy recommendation logic (pure functions, unit tested)
│           ├── callouts/
│           │   ├── mod.rs          Tauri commands, keybind listener, death event handler
│           │   └── data.rs         load static callout JSON from bundled assets
│           └── ghost_round/
│               ├── mod.rs          Tauri commands + event emission
│               └── tracker.rs      first-death streak tracking (pure functions, unit tested)
├── src/
│   ├── app.css                     global CSS + all --vt-* variable definitions
│   ├── App.svelte                  overlay shell, routes plugin components by phase
│   ├── main.ts
│   ├── lib/
│   │   ├── ThemeEngine.svelte      loads + applies active theme CSS file
│   │   ├── LayoutEngine.svelte     drag-and-drop canvas, persists positions
│   │   └── AdSlot.svelte           fixed-size ad placeholder, hidden when premium
│   └── plugins/
│       ├── EconomyAdvisor.svelte
│       ├── CalloutOverlay.svelte
│       └── GhostRound.svelte
├── static/
│   └── maps/                       one JSON per map with callout name + [x,y] screen coords
│       ├── ascent.json
│       ├── bind.json
│       ├── haven.json
│       ├── split.json
│       ├── icebox.json
│       ├── breeze.json
│       ├── fracture.json
│       ├── pearl.json
│       ├── lotus.json
│       ├── sunset.json
│       └── abyss.json
└── themes/
    ├── default/
    │   ├── theme.css
    │   └── theme.json
    ├── dark/
    │   ├── theme.css
    │   └── theme.json
    └── minimal/
        ├── theme.css
        └── theme.json
```

---

## Task 1: Scaffold Tauri v2 + Svelte project

**Files:**
- Create: `src-tauri/Cargo.toml`
- Create: `src-tauri/tauri.conf.json`
- Create: `package.json`

- [ ] **Step 1: Scaffold project**

```bash
cd /home/navitank/Documents/Code/VectorTracker
pnpm create tauri-app . --template svelte-ts --manager pnpm --yes
```

Expected: project files generated, `src-tauri/` and `src/` exist.

- [ ] **Step 2: Replace Cargo.toml dependencies**

```toml
[package]
name = "vector-tracker"
version = "0.1.0"
edition = "2021"

[lib]
name = "vector_tracker_lib"
crate-type = ["staticlib", "cdylib", "rlib"]

[dependencies]
tauri = { version = "2", features = ["devtools"] }
tauri-plugin-shell = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["full"] }
reqwest = { version = "0.12", features = ["json", "rustls-tls"], default-features = false }
thiserror = "1"
log = "0.4"
tauri-plugin-log = "2"

[dev-dependencies]
tokio-test = "0.4"
```

- [ ] **Step 3: Verify dev build runs**

```bash
pnpm tauri dev
```

Expected: Tauri window opens with default Svelte content, no compile errors.

- [ ] **Step 4: Commit**

```bash
git init
git add .
git commit -m "chore: scaffold Tauri v2 + Svelte project"
```

---

## Task 2: Transparent always-on-top overlay window

**Files:**
- Modify: `src-tauri/tauri.conf.json`
- Modify: `src/app.css`
- Modify: `src/App.svelte`

- [ ] **Step 1: Update tauri.conf.json for transparent overlay**

Replace the `app.windows` array:

```json
{
  "productName": "VectorTracker",
  "version": "0.1.0",
  "identifier": "com.vectortracker.app",
  "build": {
    "beforeDevCommand": "pnpm dev",
    "devUrl": "http://localhost:1420",
    "beforeBuildCommand": "pnpm build",
    "frontendDist": "../dist"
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
        "visible": true
      },
      {
        "label": "settings",
        "title": "Vector Tracker Settings",
        "width": 900,
        "height": 700,
        "decorations": true,
        "alwaysOnTop": false,
        "skipTaskbar": false,
        "visible": false
      }
    ],
    "security": { "csp": null }
  }
}
```

- [ ] **Step 2: Make webview background transparent**

`src/app.css`:
```css
:root {
  /* All --vt-* variables defined here — themes only override these */
  --vt-accent: #ff4655;
  --vt-bg: rgba(0, 0, 0, 0.75);
  --vt-text: #ece8e1;
  --vt-radius: 4px;
  --vt-font: 'Inter', system-ui, sans-serif;
}

* { box-sizing: border-box; margin: 0; padding: 0; }

body {
  background: transparent !important;
  overflow: hidden;
  font-family: var(--vt-font);
  color: var(--vt-text);
  width: 1920px;
  height: 1080px;
  pointer-events: none; /* overlay passes clicks through by default */
}

/* Elements that need clicks re-enable pointer-events locally */
.interactive { pointer-events: auto; }
```

- [ ] **Step 3: Minimal App.svelte overlay shell**

```svelte
<script lang="ts">
  // Overlay root — plugin components mount here
</script>

<main>
  <!-- Plugin components render here in Task 8+ -->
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

- [ ] **Step 4: Test transparent window on Windows**

> NOTE: This step requires Windows. On Linux dev machine, verify the window opens without crash. On Windows, verify:
> - Window background is transparent
> - Window sits above a maximised test app
> - Clicks pass through to windows underneath

```bash
pnpm tauri dev
```

Expected on Linux: white/grey background (transparency requires Windows WebView2 or macOS WKWebView). Expected on Windows: fully transparent background.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/tauri.conf.json src/app.css src/App.svelte
git commit -m "feat: configure transparent always-on-top overlay window"
```

---

## Task 3: Local game API client + poller

**Files:**
- Create: `src-tauri/src/poller.rs`
- Create: `src-tauri/src/phase.rs`
- Modify: `src-tauri/src/lib.rs`

> **VERIFY before implementing:** The Valorant local game API port may differ from 2999 (which is the League of Legends Live Client Data API port). Check: does Valorant expose a local REST API at `https://127.0.0.1:2999/liveclientdata/allgamedata` when a match is active? If not, use lockfile discovery: `%LOCALAPPDATA%\Riot Games\Riot Client\Config\lockfile` (format: `name:PID:port:password:protocol`). Adjust `BASE_URL` in poller.rs accordingly.

- [ ] **Step 1: Write failing test for phase detection**

`src-tauri/src/phase.rs`:
```rust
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
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn detects_buy_phase() {
        let data = json!({
            "gameData": { "gameTime": 5.0, "gameMode": "CLASSIC" },
            "events": { "Events": [] }
        });
        assert_eq!(detect_phase(&data), Phase::BuyPhase);
    }

    #[test]
    fn detects_live_round() {
        let data = json!({
            "gameData": { "gameTime": 35.0, "gameMode": "CLASSIC" },
            "events": { "Events": [
                { "EventName": "RoundStarted", "EventTime": 30.0 }
            ]}
        });
        assert_eq!(detect_phase(&data), Phase::LiveRound);
    }

    #[test]
    fn returns_none_when_no_data() {
        assert_eq!(detect_phase(&serde_json::Value::Null), Phase::None);
    }
}
```

- [ ] **Step 2: Run tests — verify they fail**

```bash
cd src-tauri && cargo test phase
```

Expected: compile error `todo!()` — `detect_phase` not implemented.

- [ ] **Step 3: Implement phase detection**

```rust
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

    // Buy phase: round just started, game time in first 30s of round
    // Live round: buy phase over (>30s from round start)
    // This is approximate — refine after testing against real API data
    if has_round_started && game_time % 100.0 < 30.0 {
        Phase::BuyPhase
    } else if has_round_started {
        Phase::LiveRound
    } else {
        Phase::AgentSelect
    }
}
```

- [ ] **Step 4: Run tests — verify they pass**

```bash
cd src-tauri && cargo test phase
```

Expected: 3 tests pass.

- [ ] **Step 5: Write poller**

`src-tauri/src/poller.rs`:
```rust
use std::time::Duration;
use reqwest::Client;
use tauri::AppHandle;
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
```

- [ ] **Step 6: Create plugins/mod.rs**

`src-tauri/src/plugins/mod.rs`:
```rust
pub mod economy;
pub mod callouts;
pub mod ghost_round;
```

`src-tauri/src/plugins/economy/mod.rs`:
```rust
pub mod logic;
// Tauri commands for economy plugin (none needed in Phase 1 — processing happens in Svelte)
```

`src-tauri/src/plugins/callouts/mod.rs`:
```rust
pub mod data;
// Tauri command to fetch callouts for the current map
use tauri::AppHandle;

#[tauri::command]
pub fn get_callouts(map: String, app: AppHandle) -> Option<data::MapCallouts> {
    let asset_dir = app.path().resource_dir()
        .map(|p| p.join("static/maps"))
        .unwrap_or_default();
    data::callouts_for_map(&map, &asset_dir)
}
```

`src-tauri/src/plugins/ghost_round/mod.rs`:
```rust
pub mod tracker;
use std::sync::Mutex;
use tauri::State;

pub struct GhostState(pub Mutex<tracker::GhostTracker>);

#[tauri::command]
pub fn record_ghost_round(
    site: Option<String>,
    state: State<GhostState>,
) -> Option<String> {
    let mut tracker = state.0.lock().unwrap();
    tracker.record_round(site.as_deref())
}
```

- [ ] **Step 7: Register poller in lib.rs**

`src-tauri/src/lib.rs`:
```rust
mod phase;
mod poller;
mod config;
mod layout_store;
mod plugin_registry;
pub mod plugins;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::new().build())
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
```

Also add `default_ghost_tracker` to `src-tauri/src/plugin_registry.rs`:
```rust
pub fn default_ghost_tracker() -> crate::plugins::ghost_round::tracker::GhostTracker {
    crate::plugins::ghost_round::tracker::GhostTracker::new(3)
}
```

- [ ] **Step 7: Compile check**

```bash
cd src-tauri && cargo check
```

Expected: compiles without errors.

- [ ] **Step 8: Commit**

```bash
git add src-tauri/src/
git commit -m "feat: add local game API poller, phase detection, and plugin module stubs"
```

---

## Task 4: User config + plugin registry

**Files:**
- Create: `src-tauri/src/config.rs`
- Create: `src-tauri/src/plugin_registry.rs`

- [ ] **Step 1: Write failing test for config load/save**

`src-tauri/src/config.rs`:
```rust
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserConfig {
    pub premium: bool,
    pub active_theme: String,
    pub plugins: PluginConfig,
}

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
        }
    }
}

pub fn load_config(path: &PathBuf) -> UserConfig {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_config(path: &PathBuf, config: &UserConfig) -> Result<(), std::io::Error> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(config).unwrap();
    std::fs::write(path, json)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn default_config_has_all_plugins_enabled() {
        let config = UserConfig::default();
        assert!(config.plugins.economy_advisor);
        assert!(config.plugins.map_callouts);
        assert!(config.plugins.ghost_round);
    }

    #[test]
    fn round_trips_through_json() {
        let dir = std::env::temp_dir().join("vt_test_config.json");
        let config = UserConfig::default();
        save_config(&dir, &config).unwrap();
        let loaded = load_config(&dir);
        assert_eq!(loaded.premium, config.premium);
        assert_eq!(loaded.active_theme, config.active_theme);
        std::fs::remove_file(&dir).ok();
    }
}
```

- [ ] **Step 2: Run tests — verify they fail**

```bash
cd src-tauri && cargo test config
```

Expected: `todo!()` or compile error (no impl yet).

- [ ] **Step 3: Run tests after implementation**

Implementation is already in Step 1 (config.rs is complete). Run:

```bash
cd src-tauri && cargo test config
```

Expected: 2 tests pass.

- [ ] **Step 4: Add plugin_registry.rs**

`src-tauri/src/plugin_registry.rs`:
```rust
use std::collections::HashSet;
use crate::config::UserConfig;

pub struct PluginRegistry {
    enabled: HashSet<String>,
}

impl PluginRegistry {
    pub fn from_config(config: &UserConfig) -> Self {
        let mut enabled = HashSet::new();
        if config.plugins.economy_advisor { enabled.insert("economy_advisor".into()); }
        if config.plugins.map_callouts { enabled.insert("map_callouts".into()); }
        if config.plugins.ghost_round { enabled.insert("ghost_round".into()); }
        Self { enabled }
    }

    pub fn is_enabled(&self, plugin: &str) -> bool {
        self.enabled.contains(plugin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_enabled_plugins_from_config() {
        let config = crate::config::UserConfig::default();
        let registry = PluginRegistry::from_config(&config);
        assert!(registry.is_enabled("economy_advisor"));
        assert!(registry.is_enabled("map_callouts"));
        assert!(registry.is_enabled("ghost_round"));
    }

    #[test]
    fn respects_disabled_plugin() {
        let mut config = crate::config::UserConfig::default();
        config.plugins.economy_advisor = false;
        let registry = PluginRegistry::from_config(&config);
        assert!(!registry.is_enabled("economy_advisor"));
        assert!(registry.is_enabled("map_callouts"));
    }
}
```

- [ ] **Step 5: Run all registry tests**

```bash
cd src-tauri && cargo test
```

Expected: all tests pass.

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/config.rs src-tauri/src/plugin_registry.rs
git commit -m "feat: add user config schema and plugin registry"
```

---

## Task 5: Layout store (drag-and-drop persistence)

**Files:**
- Create: `src-tauri/src/layout_store.rs`

- [ ] **Step 1: Write failing tests**

`src-tauri/src/layout_store.rs`:
```rust
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ElementPosition {
    pub x: f32,
    pub y: f32,
}

pub type Layout = HashMap<String, ElementPosition>;

pub fn load_layout(path: &PathBuf) -> Layout {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_layout(path: &PathBuf, layout: &Layout) -> Result<(), std::io::Error> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, serde_json::to_string_pretty(layout).unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_layout_for_missing_file() {
        let layout = load_layout(&PathBuf::from("/nonexistent/path/layout.json"));
        assert!(layout.is_empty());
    }

    #[test]
    fn persists_and_reloads_positions() {
        let path = std::env::temp_dir().join("vt_test_layout.json");
        let mut layout = Layout::new();
        layout.insert("economy_advisor".into(), ElementPosition { x: 100.0, y: 200.0 });
        save_layout(&path, &layout).unwrap();
        let loaded = load_layout(&path);
        assert_eq!(loaded["economy_advisor"], ElementPosition { x: 100.0, y: 200.0 });
        std::fs::remove_file(&path).ok();
    }
}
```

- [ ] **Step 2: Run tests**

```bash
cd src-tauri && cargo test layout_store
```

Expected: 2 tests pass (implementation is complete in Step 1).

- [ ] **Step 3: Add Tauri command to save layout from frontend**

In `src-tauri/src/layout_store.rs` add:
```rust
#[tauri::command]
pub fn save_layout_cmd(
    app: tauri::AppHandle,
    layout: Layout,
) -> Result<(), String> {
    let path = app.path().app_data_dir()
        .map_err(|e| e.to_string())?
        .join("layout.json");
    save_layout(&path, &layout).map_err(|e| e.to_string())
}
```

- [ ] **Step 4: Register command in lib.rs**

```rust
// in lib.rs invoke_handler:
.invoke_handler(tauri::generate_handler![
    layout_store::save_layout_cmd,
])
```

- [ ] **Step 5: Compile check**

```bash
cd src-tauri && cargo check
```

Expected: no errors.

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/layout_store.rs src-tauri/src/lib.rs
git commit -m "feat: add layout store with Tauri command"
```

---

## Task 6: Theme engine + AdSlot

**Files:**
- Create: `src/lib/ThemeEngine.svelte`
- Create: `src/lib/AdSlot.svelte`
- Create: `themes/default/theme.css`, `themes/dark/theme.css`, `themes/minimal/theme.css`
- Create: `themes/default/theme.json`, `themes/dark/theme.json`, `themes/minimal/theme.json`

- [ ] **Step 1: Create ThemeEngine.svelte**

```svelte
<script lang="ts">
  import { onMount } from 'svelte';

  export let theme: string = 'default';

  let styleEl: HTMLStyleElement;

  async function loadTheme(name: string) {
    try {
      const res = await fetch(`/themes/${name}/theme.css`);
      const css = await res.text();
      styleEl.textContent = css;
    } catch {
      console.error(`Theme "${name}" not found, using default vars`);
    }
  }

  onMount(() => {
    styleEl = document.createElement('style');
    styleEl.id = 'vt-theme';
    document.head.appendChild(styleEl);
    loadTheme(theme);
  });

  $: if (styleEl) loadTheme(theme);
</script>
```

- [ ] **Step 2: Create AdSlot.svelte**

```svelte
<script lang="ts">
  export let width: number = 300;
  export let height: number = 60;
  export let premium: boolean = false;
  export let slot: string = '';
</script>

{#if !premium}
  <div
    class="ad-slot interactive"
    style="width:{width}px; height:{height}px;"
    data-slot={slot}
  >
    <!-- Ad network script mounts here in Phase 3 -->
  </div>
{/if}

<style>
  .ad-slot {
    background: rgba(0,0,0,0.2);
    border: 1px dashed rgba(255,255,255,0.1);
    border-radius: var(--vt-radius);
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
  }
</style>
```

- [ ] **Step 3: Create bundled themes**

`themes/default/theme.css`:
```css
:root {
  --vt-accent: #ff4655;
  --vt-bg: rgba(15, 15, 15, 0.82);
  --vt-text: #ece8e1;
  --vt-radius: 4px;
  --vt-font: 'Inter', system-ui, sans-serif;
  --vt-border: rgba(255, 70, 85, 0.3);
}
```

`themes/default/theme.json`:
```json
{ "name": "Default", "author": "VectorTracker", "version": "1.0.0", "tags": ["default", "official"] }
```

`themes/dark/theme.css`:
```css
:root {
  --vt-accent: #7b68ee;
  --vt-bg: rgba(8, 8, 12, 0.90);
  --vt-text: #e0e0f0;
  --vt-radius: 6px;
  --vt-font: 'Inter', system-ui, sans-serif;
  --vt-border: rgba(123, 104, 238, 0.4);
}
```

`themes/dark/theme.json`:
```json
{ "name": "Dark Purple", "author": "VectorTracker", "version": "1.0.0", "tags": ["dark", "official"] }
```

`themes/minimal/theme.css`:
```css
:root {
  --vt-accent: #ffffff;
  --vt-bg: rgba(0, 0, 0, 0.65);
  --vt-text: #ffffff;
  --vt-radius: 2px;
  --vt-font: 'Inter', system-ui, sans-serif;
  --vt-border: rgba(255, 255, 255, 0.2);
}
```

`themes/minimal/theme.json`:
```json
{ "name": "Minimal", "author": "VectorTracker", "version": "1.0.0", "tags": ["minimal", "official"] }
```

- [ ] **Step 4: Wire ThemeEngine into App.svelte**

```svelte
<script lang="ts">
  import ThemeEngine from './lib/ThemeEngine.svelte';
  let activeTheme = 'default'; // will come from config in Task 11
</script>

<ThemeEngine theme={activeTheme} />

<main>
  <!-- plugins mount here -->
</main>
```

- [ ] **Step 5: Commit**

```bash
git add src/lib/ themes/ src/App.svelte
git commit -m "feat: add theme engine, AdSlot, and 3 bundled themes"
```

---

## Task 7: Economy Advisor plugin

**Files:**
- Create: `src-tauri/src/plugins/economy/logic.rs`
- Create: `src-tauri/src/plugins/economy/mod.rs`
- Create: `src/plugins/EconomyAdvisor.svelte`

- [ ] **Step 1: Write failing tests for buy logic**

`src-tauri/src/plugins/economy/logic.rs`:
```rust
#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub enum BuyRecommendation {
    FullBuy,
    HalfBuy,
    Save,
    Eco,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct TeamEconState {
    pub recommendation: BuyRecommendation,
    pub can_full_buy_next: bool,
    pub ally_credits: Vec<u32>,
}

pub fn compute_economy(game_data: &serde_json::Value) -> Option<TeamEconState> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn recommends_save_on_low_credits() {
        let data = json!({
            "allPlayers": [
                { "team": "ORDER", "position": "self", "scores": {}, 
                  "playerStatus": { "remainingUltPoints": 0 },
                  "items": [], "stats": {} }
            ],
            "player": { "team": "ORDER", "championStats": {} }
        });
        // With no credits data resolves to None (not enough info)
        // This test verifies graceful None on missing data
        let result = compute_economy(&data);
        assert!(result.is_none());
    }

    #[test]
    fn recommends_full_buy_on_high_credits() {
        // credits > 3900 for majority = full buy
        let credits = vec![4000u32, 4200, 3950, 3800, 4100];
        let rec = buy_recommendation_from_credits(&credits);
        assert_eq!(rec, BuyRecommendation::FullBuy);
    }

    #[test]
    fn recommends_eco_on_low_credits() {
        let credits = vec![800u32, 900, 750, 1200, 600];
        let rec = buy_recommendation_from_credits(&credits);
        assert_eq!(rec, BuyRecommendation::Eco);
    }

    #[test]
    fn can_full_buy_next_after_save() {
        // saving 4000, losing round = +3000 loss bonus = 7000 → can full buy
        let current = 4000u32;
        assert!(will_afford_full_buy_next(current, false));
    }
}
```

- [ ] **Step 2: Run tests — verify they fail**

```bash
cd src-tauri && cargo test economy
```

Expected: `todo!()` panic and compile errors for missing functions.

- [ ] **Step 3: Implement economy logic**

```rust
pub fn buy_recommendation_from_credits(credits: &[u32]) -> BuyRecommendation {
    let avg = credits.iter().sum::<u32>() / credits.len() as u32;
    match avg {
        3900.. => BuyRecommendation::FullBuy,
        2500..=3899 => BuyRecommendation::HalfBuy,
        1500..=2499 => BuyRecommendation::Save,
        _ => BuyRecommendation::Eco,
    }
}

pub fn will_afford_full_buy_next(current_credits: u32, won_round: bool) -> bool {
    let loss_bonus = if won_round { 0 } else { 3000 };
    let income = if won_round { 3000 } else { 1900 }; // approximate
    current_credits + income + loss_bonus >= 3900
}

pub fn compute_economy(game_data: &serde_json::Value) -> Option<TeamEconState> {
    let players = game_data["allPlayers"].as_array()?;
    let local_team = game_data["activePlayer"]["team"].as_str()?;

    let ally_credits: Vec<u32> = players
        .iter()
        .filter(|p| p["team"].as_str() == Some(local_team))
        .filter_map(|p| p["remainingMoney"].as_u64().map(|c| c as u32))
        .collect();

    if ally_credits.is_empty() { return None; }

    let recommendation = buy_recommendation_from_credits(&ally_credits);
    let my_credits = game_data["activePlayer"]["remainingMoney"]
        .as_u64().unwrap_or(0) as u32;
    let can_full_buy_next = will_afford_full_buy_next(my_credits, false);

    Some(TeamEconState { recommendation, can_full_buy_next, ally_credits })
}
```

- [ ] **Step 4: Run tests — verify they pass**

```bash
cd src-tauri && cargo test economy
```

Expected: 4 tests pass.

- [ ] **Step 5: Create Economy Advisor Svelte component**

`src/plugins/EconomyAdvisor.svelte`:
```svelte
<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { onMount, onDestroy } from 'svelte';

  interface EconState {
    recommendation: 'FullBuy' | 'HalfBuy' | 'Save' | 'Eco';
    can_full_buy_next: boolean;
    ally_credits: number[];
  }

  let state: EconState | null = null;
  let visible = false;
  let unlistenPhase: (() => void) | null = null;
  let unlistenData: (() => void) | null = null;

  const COLORS = {
    FullBuy: '#4ade80',
    HalfBuy: '#facc15',
    Save: '#fb923c',
    Eco: '#f87171',
  };

  onMount(async () => {
    unlistenPhase = await listen<string>('phase_change', (e) => {
      visible = e.payload === 'BuyPhase';
      if (!visible) state = null;
    });
    unlistenData = await listen<any>('game_data', (e) => {
      if (!visible) return;
      const players: any[] = e.payload?.allPlayers ?? [];
      const localTeam = e.payload?.activePlayer?.team as string | undefined;
      if (!localTeam) return;

      const allies = players.filter((p) => p.team === localTeam);
      const credits: number[] = allies.map((p) => p.remainingMoney ?? 0);
      if (credits.length === 0) return;

      const avg = credits.reduce((a, b) => a + b, 0) / credits.length;
      const recommendation = avg >= 3900 ? 'FullBuy' as const
        : avg >= 2500 ? 'HalfBuy' as const
        : avg >= 1500 ? 'Save' as const
        : 'Eco' as const;
      const myCredits: number = e.payload?.activePlayer?.remainingMoney ?? 0;

      state = {
        recommendation,
        can_full_buy_next: myCredits + 4900 >= 3900,
        ally_credits: credits,
      };
    });
  });

  onDestroy(() => {
    unlistenPhase?.();
    unlistenData?.();
  });
</script>

{#if visible && state}
  <div class="economy-advisor interactive" style="position:absolute; bottom:120px; left:20px;">
    <div class="rec" style="color:{COLORS[state.recommendation]}">
      {state.recommendation.replace(/([A-Z])/g, ' $1').trim()}
    </div>
    {#if state.can_full_buy_next}
      <div class="hint">Full buy available next round</div>
    {/if}
    <div class="credits">
      {#each state.ally_credits as c}
        <span style="color:{c >= 3900 ? '#4ade80' : c >= 2500 ? '#facc15' : '#f87171'}">
          {c}
        </span>
      {/each}
    </div>
  </div>
{/if}

<style>
  .economy-advisor {
    background: var(--vt-bg);
    border: 1px solid var(--vt-border);
    border-radius: var(--vt-radius);
    padding: 8px 12px;
    min-width: 160px;
    font-size: 13px;
  }
  .rec { font-weight: 700; font-size: 15px; margin-bottom: 4px; }
  .hint { color: var(--vt-text); opacity: 0.7; font-size: 11px; margin-bottom: 4px; }
  .credits { display: flex; gap: 6px; font-variant-numeric: tabular-nums; }
</style>
```

- [ ] **Step 6: Mount in App.svelte**

```svelte
<script lang="ts">
  import ThemeEngine from './lib/ThemeEngine.svelte';
  import EconomyAdvisor from './plugins/EconomyAdvisor.svelte';
  let activeTheme = 'default';
</script>

<ThemeEngine theme={activeTheme} />
<main>
  <EconomyAdvisor />
</main>
```

- [ ] **Step 7: Compile + smoke test**

```bash
pnpm tauri dev
```

Expected: app starts, no console errors. To test visually on Windows with Valorant running, start a match and verify Economy Advisor appears during buy phase and disappears on round start.

- [ ] **Step 8: Commit**

```bash
git add src-tauri/src/plugins/ src/plugins/EconomyAdvisor.svelte src/App.svelte
git commit -m "feat: economy advisor plugin (buy phase overlay)"
```

---

## Task 8: Map Callout Overlay plugin

**Files:**
- Create: `static/maps/*.json` (all 11 current maps)
- Create: `src-tauri/src/plugins/callouts/data.rs`
- Create: `src-tauri/src/plugins/callouts/mod.rs`
- Create: `src/plugins/CalloutOverlay.svelte`

- [ ] **Step 1: Create callout data for one map (Ascent) as template**

`static/maps/ascent.json`:
```json
{
  "map": "Ascent",
  "callouts": [
    { "name": "A Main", "x": 0.72, "y": 0.38 },
    { "name": "A Site", "x": 0.78, "y": 0.28 },
    { "name": "A Short", "x": 0.68, "y": 0.25 },
    { "name": "CT Spawn", "x": 0.62, "y": 0.55 },
    { "name": "Mid", "x": 0.50, "y": 0.50 },
    { "name": "Market", "x": 0.45, "y": 0.42 },
    { "name": "B Main", "x": 0.28, "y": 0.38 },
    { "name": "B Site", "x": 0.22, "y": 0.28 },
    { "name": "B Short", "x": 0.32, "y": 0.25 },
    { "name": "Attacker Spawn", "x": 0.50, "y": 0.82 },
    { "name": "Mid Catwalk", "x": 0.58, "y": 0.48 },
    { "name": "Defender Spawn", "x": 0.50, "y": 0.15 }
  ]
}
```

> NOTE: x/y are fractional minimap coordinates (0.0–1.0). These are approximate — calibrate against actual game minimap positions during Windows testing. Repeat this JSON structure for all remaining maps: bind.json, haven.json, split.json, icebox.json, breeze.json, fracture.json, pearl.json, lotus.json, sunset.json, abyss.json. Each needs its own callout names and approximate coordinates.

- [ ] **Step 2: Write failing test for callout data loading**

`src-tauri/src/plugins/callouts/data.rs`:
```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Callout {
    pub name: String,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapCallouts {
    pub map: String,
    pub callouts: Vec<Callout>,
}

pub fn callouts_for_map(map_name: &str, asset_dir: &std::path::Path) -> Option<MapCallouts> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_none_for_unknown_map() {
        let result = callouts_for_map("NotAMap", &std::path::Path::new("/nonexistent"));
        assert!(result.is_none());
    }

    #[test]
    fn loads_ascent_callouts() {
        // Points to the static/maps directory relative to project root
        let maps_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent().unwrap()
            .join("static/maps");
        let result = callouts_for_map("Ascent", &maps_dir);
        assert!(result.is_some());
        assert!(!result.unwrap().callouts.is_empty());
    }
}
```

- [ ] **Step 3: Run tests — verify they fail**

```bash
cd src-tauri && cargo test callouts
```

Expected: `todo!()` panic.

- [ ] **Step 4: Implement callout loading**

```rust
pub fn callouts_for_map(map_name: &str, asset_dir: &std::path::Path) -> Option<MapCallouts> {
    let filename = format!("{}.json", map_name.to_lowercase());
    let path = asset_dir.join(&filename);
    let contents = std::fs::read_to_string(&path).ok()?;
    serde_json::from_str(&contents).ok()
}
```

- [ ] **Step 5: Run tests — verify they pass**

```bash
cd src-tauri && cargo test callouts
```

Expected: 2 tests pass.

- [ ] **Step 6: Create CalloutOverlay Svelte component**

`src/plugins/CalloutOverlay.svelte`:
```svelte
<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { onMount, onDestroy } from 'svelte';

  interface Callout { name: string; x: number; y: number; }
  interface MapCallouts { map: string; callouts: Callout[]; }

  // Minimap position on screen (approximate, user-adjustable via layout engine)
  // These defaults assume 1080p with default minimap size/position
  const MINIMAP = { left: 20, top: 20, size: 230 }; // px

  let callouts: Callout[] = [];
  let visible = false;
  let deathTimer: ReturnType<typeof setTimeout> | null = null;
  let unlistens: (() => void)[] = [];

  onMount(async () => {
    unlistens.push(await listen<MapCallouts>('callouts_show', (e) => {
      callouts = e.payload.callouts;
      visible = true;
    }));
    unlistens.push(await listen<void>('callouts_hide', () => {
      visible = false;
    }));
    unlistens.push(await listen<MapCallouts>('player_died', (e) => {
      callouts = e.payload.callouts;
      visible = true;
      if (deathTimer) clearTimeout(deathTimer);
      deathTimer = setTimeout(() => { visible = false; }, 8000);
    }));
  });

  onDestroy(() => {
    unlistens.forEach(u => u());
    if (deathTimer) clearTimeout(deathTimer);
  });

  function screenPos(callout: Callout) {
    return {
      left: MINIMAP.left + callout.x * MINIMAP.size,
      top: MINIMAP.top + callout.y * MINIMAP.size,
    };
  }
</script>

{#if visible}
  <div class="callout-layer">
    {#each callouts as callout}
      {@const pos = screenPos(callout)}
      <span
        class="callout-label"
        style="left:{pos.left}px; top:{pos.top}px;"
      >{callout.name}</span>
    {/each}
  </div>
{/if}

<style>
  .callout-layer {
    position: absolute;
    top: 0; left: 0;
    width: 100%; height: 100%;
    pointer-events: none;
  }
  .callout-label {
    position: absolute;
    transform: translate(-50%, -50%);
    font-size: 11px;
    font-weight: 600;
    color: var(--vt-text);
    background: var(--vt-bg);
    padding: 2px 5px;
    border-radius: var(--vt-radius);
    white-space: nowrap;
    text-shadow: 0 1px 2px rgba(0,0,0,0.8);
  }
</style>
```

- [ ] **Step 7: Mount in App.svelte**

```svelte
import CalloutOverlay from './plugins/CalloutOverlay.svelte';
// Add inside <main>:
<CalloutOverlay />
```

- [ ] **Step 8: Commit**

```bash
git add static/maps/ src-tauri/src/plugins/callouts/ src/plugins/CalloutOverlay.svelte src/App.svelte
git commit -m "feat: map callout overlay plugin with static callout data"
```

---

## Task 9: Ghost Round Tracker plugin

**Files:**
- Create: `src-tauri/src/plugins/ghost_round/tracker.rs`
- Create: `src-tauri/src/plugins/ghost_round/mod.rs`
- Create: `src/plugins/GhostRound.svelte`

- [ ] **Step 1: Write failing tests for streak tracking**

`src-tauri/src/plugins/ghost_round/tracker.rs`:
```rust
#[derive(Debug, Default)]
pub struct GhostTracker {
    pub streak_site: Option<String>,
    pub streak_count: u32,
    pub threshold: u32,
}

impl GhostTracker {
    pub fn new(threshold: u32) -> Self {
        Self { threshold, ..Default::default() }
    }

    /// Call each round with the site where the player died first, or None if they didn't.
    /// Returns Some(site) if threshold reached, None otherwise.
    pub fn record_round(&mut self, first_death_site: Option<&str>) -> Option<String> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_nudge_below_threshold() {
        let mut tracker = GhostTracker::new(3);
        assert!(tracker.record_round(Some("A Main")).is_none());
        assert!(tracker.record_round(Some("A Main")).is_none());
    }

    #[test]
    fn nudge_fires_at_threshold() {
        let mut tracker = GhostTracker::new(3);
        tracker.record_round(Some("A Main"));
        tracker.record_round(Some("A Main"));
        let result = tracker.record_round(Some("A Main"));
        assert_eq!(result, Some("A Main".to_string()));
    }

    #[test]
    fn resets_on_different_site() {
        let mut tracker = GhostTracker::new(3);
        tracker.record_round(Some("A Main"));
        tracker.record_round(Some("A Main"));
        tracker.record_round(Some("B Main")); // different site, resets
        let result = tracker.record_round(Some("A Main"));
        assert!(result.is_none()); // count reset to 1
    }

    #[test]
    fn resets_when_not_first_death() {
        let mut tracker = GhostTracker::new(3);
        tracker.record_round(Some("A Main"));
        tracker.record_round(Some("A Main"));
        tracker.record_round(None); // survived or not first death
        let result = tracker.record_round(Some("A Main"));
        assert!(result.is_none());
    }
}
```

- [ ] **Step 2: Run tests — verify they fail**

```bash
cd src-tauri && cargo test ghost_round
```

Expected: `todo!()` panic.

- [ ] **Step 3: Implement tracker**

```rust
pub fn record_round(&mut self, first_death_site: Option<&str>) -> Option<String> {
    match first_death_site {
        None => {
            self.streak_site = None;
            self.streak_count = 0;
            None
        }
        Some(site) => {
            if self.streak_site.as_deref() == Some(site) {
                self.streak_count += 1;
            } else {
                self.streak_site = Some(site.to_string());
                self.streak_count = 1;
            }
            if self.streak_count >= self.threshold {
                Some(site.to_string())
            } else {
                None
            }
        }
    }
}
```

- [ ] **Step 4: Run tests — verify they pass**

```bash
cd src-tauri && cargo test ghost_round
```

Expected: 4 tests pass.

- [ ] **Step 5: Create GhostRound Svelte component**

`src/plugins/GhostRound.svelte`:
```svelte
<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { onMount, onDestroy } from 'svelte';

  let nudgeSite: string | null = null;
  let timer: ReturnType<typeof setTimeout> | null = null;
  let unlistens: (() => void)[] = [];

  onMount(async () => {
    unlistens.push(await listen<string>('ghost_round_nudge', (e) => {
      nudgeSite = e.payload;
      if (timer) clearTimeout(timer);
      timer = setTimeout(() => { nudgeSite = null; }, 8000);
    }));
    unlistens.push(await listen<string>('phase_change', (e) => {
      if (e.payload === 'LiveRound') nudgeSite = null;
    }));
  });

  onDestroy(() => {
    unlistens.forEach(u => u());
    if (timer) clearTimeout(timer);
  });
</script>

{#if nudgeSite}
  <div class="ghost-nudge">
    ⚠ 3+ first deaths on {nudgeSite} — consider a different approach
  </div>
{/if}

<style>
  .ghost-nudge {
    position: absolute;
    bottom: 80px;
    left: 50%;
    transform: translateX(-50%);
    background: var(--vt-bg);
    border: 1px solid var(--vt-accent);
    border-radius: var(--vt-radius);
    padding: 6px 14px;
    font-size: 13px;
    color: var(--vt-accent);
    pointer-events: none;
    white-space: nowrap;
    animation: fadeIn 0.3s ease;
  }

  @keyframes fadeIn {
    from { opacity: 0; transform: translateX(-50%) translateY(8px); }
    to { opacity: 1; transform: translateX(-50%) translateY(0); }
  }
</style>
```

- [ ] **Step 6: Mount in App.svelte**

```svelte
import GhostRound from './plugins/GhostRound.svelte';
// Add inside <main>:
<GhostRound />
```

- [ ] **Step 7: Run all tests**

```bash
cd src-tauri && cargo test
```

Expected: all unit tests pass.

- [ ] **Step 8: Commit**

```bash
git add src-tauri/src/plugins/ghost_round/ src/plugins/GhostRound.svelte src/App.svelte
git commit -m "feat: ghost round first-death tracker plugin"
```

---

## Task 10: Layout engine (drag-and-drop)

**Files:**
- Create: `src/lib/LayoutEngine.svelte`
- Modify: `src/App.svelte`

- [ ] **Step 1: Create LayoutEngine.svelte**

```svelte
<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';

  interface Position { x: number; y: number; }
  type Layout = Record<string, Position>;

  export let previewMode: boolean = false;

  let layout: Layout = {};
  let dragging: string | null = null;
  let dragOffset = { x: 0, y: 0 };

  onMount(async () => {
    // Load persisted layout — Tauri command added in Task 5
    try {
      layout = await invoke('load_layout_cmd');
    } catch {
      layout = {};
    }
  });

  export function getPosition(id: string): Position {
    return layout[id] ?? { x: 0, y: 0 };
  }

  function startDrag(id: string, e: MouseEvent) {
    if (!previewMode) return;
    dragging = id;
    const pos = layout[id] ?? { x: 0, y: 0 };
    dragOffset = { x: e.clientX - pos.x, y: e.clientY - pos.y };
  }

  function onMouseMove(e: MouseEvent) {
    if (!dragging) return;
    layout[dragging] = { x: e.clientX - dragOffset.x, y: e.clientY - dragOffset.y };
    layout = { ...layout };
  }

  async function stopDrag() {
    if (!dragging) return;
    dragging = null;
    await invoke('save_layout_cmd', { layout });
  }
</script>

<svelte:window on:mousemove={onMouseMove} on:mouseup={stopDrag} />

<slot {getPosition} {startDrag} {previewMode} />
```

- [ ] **Step 2: Add load_layout_cmd Tauri command**

In `src-tauri/src/layout_store.rs` add:
```rust
#[tauri::command]
pub fn load_layout_cmd(app: tauri::AppHandle) -> Layout {
    let path = app.path().app_data_dir()
        .map(|p| p.join("layout.json"))
        .unwrap_or_default();
    load_layout(&path)
}
```

Register in `lib.rs`:
```rust
.invoke_handler(tauri::generate_handler![
    layout_store::save_layout_cmd,
    layout_store::load_layout_cmd,
])
```

- [ ] **Step 3: Wire LayoutEngine into App.svelte with positioned plugin slots**

```svelte
<script lang="ts">
  import ThemeEngine from './lib/ThemeEngine.svelte';
  import LayoutEngine from './lib/LayoutEngine.svelte';
  import EconomyAdvisor from './plugins/EconomyAdvisor.svelte';
  import CalloutOverlay from './plugins/CalloutOverlay.svelte';
  import GhostRound from './plugins/GhostRound.svelte';

  let activeTheme = 'default';
  let previewMode = false;
</script>

<ThemeEngine theme={activeTheme} />

<main>
  <LayoutEngine {previewMode} let:getPosition let:startDrag>
    <div
      style="position:absolute; left:{getPosition('economy').x}px; top:{getPosition('economy').y}px;"
      on:mousedown={(e) => startDrag('economy', e)}
    >
      <EconomyAdvisor />
    </div>

    <div
      style="position:absolute; left:{getPosition('ghost').x}px; top:{getPosition('ghost').y}px;"
      on:mousedown={(e) => startDrag('ghost', e)}
    >
      <GhostRound />
    </div>

    <CalloutOverlay />
  </LayoutEngine>
</main>
```

- [ ] **Step 4: Compile check**

```bash
cd src-tauri && cargo check
pnpm build
```

Expected: no errors.

- [ ] **Step 5: Commit**

```bash
git add src/lib/LayoutEngine.svelte src/App.svelte src-tauri/src/layout_store.rs
git commit -m "feat: drag-and-drop layout engine with persistence"
```

---

## Task 11: Settings window + config wiring

**Files:**
- Create: `src/Settings.svelte`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: Add Tauri commands for config read/write**

In `src-tauri/src/config.rs` add:
```rust
#[tauri::command]
pub fn get_config(app: tauri::AppHandle) -> UserConfig {
    let path = config_path(&app);
    load_config(&path)
}

#[tauri::command]
pub fn set_config(app: tauri::AppHandle, config: UserConfig) -> Result<(), String> {
    let path = config_path(&app);
    save_config(&path, &config).map_err(|e| e.to_string())
}

fn config_path(app: &tauri::AppHandle) -> std::path::PathBuf {
    app.path().app_data_dir()
        .map(|p| p.join("config.json"))
        .unwrap_or_default()
}
```

Register in `lib.rs`:
```rust
.invoke_handler(tauri::generate_handler![
    layout_store::save_layout_cmd,
    layout_store::load_layout_cmd,
    config::get_config,
    config::set_config,
])
```

- [ ] **Step 2: Create minimal Settings.svelte**

`src/Settings.svelte`:
```svelte
<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';

  let config: any = null;
  let themes = ['default', 'dark', 'minimal'];

  onMount(async () => {
    config = await invoke('get_config');
  });

  async function save() {
    await invoke('set_config', { config });
  }
</script>

{#if config}
  <div class="settings">
    <h2>Vector Tracker Settings</h2>

    <section>
      <h3>Theme</h3>
      <select bind:value={config.active_theme}>
        {#each themes as t}<option value={t}>{t}</option>{/each}
      </select>
    </section>

    <section>
      <h3>Plugins</h3>
      <label><input type="checkbox" bind:checked={config.plugins.economy_advisor}> Economy Advisor</label>
      <label><input type="checkbox" bind:checked={config.plugins.map_callouts}> Map Callouts</label>
      <label><input type="checkbox" bind:checked={config.plugins.ghost_round}> Ghost Round Tracker</label>
    </section>

    <section>
      <h3>Keybinds</h3>
      <label>Callout overlay key: <input bind:value={config.plugins.callout_keybind}></label>
    </section>

    <section>
      <h3>Ghost Round Threshold</h3>
      <input type="number" min="2" max="10" bind:value={config.plugins.ghost_round_threshold}>
    </section>

    <button on:click={save} class="interactive">Save</button>
  </div>
{/if}

<style>
  .settings { padding: 24px; max-width: 500px; font-family: var(--vt-font); }
  h2 { margin-bottom: 16px; }
  section { margin-bottom: 16px; }
  h3 { margin-bottom: 8px; font-size: 13px; opacity: 0.7; text-transform: uppercase; }
  label { display: block; margin-bottom: 6px; }
  button { margin-top: 8px; padding: 8px 20px; background: var(--vt-accent); border: none; border-radius: var(--vt-radius); color: #fff; cursor: pointer; }
</style>
```

- [ ] **Step 3: Wire active theme from config into App.svelte**

```svelte
<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import ThemeEngine from './lib/ThemeEngine.svelte';
  import LayoutEngine from './lib/LayoutEngine.svelte';
  import EconomyAdvisor from './plugins/EconomyAdvisor.svelte';
  import CalloutOverlay from './plugins/CalloutOverlay.svelte';
  import GhostRound from './plugins/GhostRound.svelte';

  let activeTheme = 'default';
  let premium = false;
  let previewMode = false;

  onMount(async () => {
    const cfg = await invoke<any>('get_config');
    activeTheme = cfg.active_theme;
    premium = cfg.premium;
  });
</script>

<ThemeEngine theme={activeTheme} />
<main>
  <LayoutEngine {previewMode} let:getPosition let:startDrag>
    <!-- plugin slots as in Task 10 -->
  </LayoutEngine>
</main>
```

- [ ] **Step 4: Run all tests**

```bash
cd src-tauri && cargo test
pnpm build
```

Expected: all pass, no compile errors.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/config.rs src-tauri/src/lib.rs src/Settings.svelte src/App.svelte
git commit -m "feat: settings window with config read/write commands"
```

---

## Task 12: Phase 1 integration smoke test

**Files:**
- No new files — this task is verification only.

- [ ] **Step 1: Run full test suite**

```bash
cd src-tauri && cargo test
pnpm test
```

Expected: all tests pass.

- [ ] **Step 2: Windows smoke test checklist**

Boot the app on Windows with Valorant installed. Verify each item:

```
[ ] App launches without crash
[ ] Overlay window is transparent and sits above Valorant
[ ] Clicks pass through the overlay to the game
[ ] Economy Advisor appears during buy phase, disappears on round start
[ ] Economy Advisor shows correct credit totals
[ ] Map Callout Overlay appears when holding Alt key
[ ] Callout Overlay appears on death and fades after 8 seconds
[ ] Ghost Round nudge appears after 3 consecutive first-deaths on same site
[ ] Ghost Round nudge disappears on round start
[ ] Drag-and-drop moves Economy Advisor widget in preview mode
[ ] Position persists after app restart
[ ] Theme change applies immediately
[ ] Plugin toggle in settings enables/disables the correct component
[ ] RAM usage stays under 80MB (check Task Manager → VectorTracker process)
[ ] CPU usage stays under 1% during active polling
```

- [ ] **Step 3: Tag Phase 1 release**

```bash
git tag v0.1.0-phase1
git push origin main --tags
```

---

## Notes for Phase 2 Plan

Phase 2 plan (Post-Match Damage Report, Ability Report, Session Dashboard, Enemy Agent Threat Card) should be written once Phase 1 ships and the event data format from the local API is confirmed against real Valorant match data. The Phase 2 features depend on understanding exactly what fields the Valorant local API exposes during active matches.
