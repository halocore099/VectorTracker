# Phase 2: Design System + Home Dashboard + Live Match Tracker

## Goal

Replace the placeholder settings window with a full home dashboard (like Blitz.gg), establish a unified design system used by both the dashboard and overlay, and add a live match tracker that shows 5v5 player stats during agent select and live rounds.

## Architecture

Three sub-projects built in order:

1. **Design System** — CSS token scale + Svelte component library. Everything else builds on this.
2. **Home Dashboard** — new `dashboard` Tauri window replacing the `settings` window. SQLite-backed data layer with cloud sync stub.
3. **Live Match Tracker** — 5v5 stat grid in dashboard + compact overlay widget. Powered by Henrik's unofficial API with Riot official API fallback.

**Data flow:**
- Rust backend (poller) → emits Tauri events → both overlay and dashboard windows receive them
- Rust backend → writes match summaries to local SQLite after each game
- Dashboard → reads SQLite for history; calls Henrik/Riot APIs for live lookups
- Cloud sync: a single HTTP POST stub in Rust, disabled until Phase 4 backend exists

**Data source strategy:** Henrik's unofficial Valorant API (`api.henrikdev.gg`) for all match/rank data. Riot official API (`api.riotgames.com`) as fallback for missing data. Local game API (`localhost:2999`) for live match player roster. Riot API key stored in app config, never hardcoded.

**Auth:** No login required for MVP. User enters Riot ID + region once in Settings; stored in `config.json`. Cloud sync account deferred to Phase 4.

---

## Sub-project 1: Design System

### CSS Tokens (`src/app.css`)

Extend existing `--vt-*` system with a full scale. Themes override only these variables.

```css
/* Backgrounds */
--vt-bg-0: #0f0f17;       /* darkest — sidebar, titlebar */
--vt-bg-1: #14141f;       /* page background */
--vt-bg-2: #1a1a2e;       /* card surface */
--vt-bg-3: #222236;       /* elevated / hover */

/* Keep existing */
--vt-bg: rgba(0,0,0,0.75);  /* overlay widget background (semi-transparent) */
--vt-accent: #ff4655;
--vt-text: #ece8e1;
--vt-text-muted: rgba(236,232,225,0.55);
--vt-border: rgba(255,255,255,0.08);
--vt-radius: 4px;
--vt-font: 'Inter', system-ui, sans-serif;

/* Status colors */
--vt-green: #4ade80;
--vt-yellow: #facc15;
--vt-orange: #fb923c;
--vt-red: #f87171;

/* Spacing (4px grid) */
--vt-space-1: 4px;
--vt-space-2: 8px;
--vt-space-3: 12px;
--vt-space-4: 16px;
--vt-space-5: 20px;
--vt-space-6: 24px;

/* Shadows */
--vt-shadow-sm: 0 1px 3px rgba(0,0,0,0.4);
--vt-shadow-md: 0 4px 12px rgba(0,0,0,0.5);
```

### Component Library (`src/lib/components/`)

| File | Props | Purpose |
|---|---|---|
| `Button.svelte` | `variant: 'primary'\|'secondary'\|'ghost'`, `size: 'sm'\|'md'` | All buttons across dashboard + overlay |
| `Card.svelte` | `padding?: string` | Surface container with `--vt-bg-2` background + border |
| `Badge.svelte` | `rank: string`, `tier: string` | Valorant rank display (Iron → Radiant) with color coding |
| `Toggle.svelte` | `checked: boolean`, `label: string` | Plugin on/off switch |
| `StatCard.svelte` | `value: string`, `label: string`, `color?: string` | Single metric display (KDA, win%, etc.) |
| `NavItem.svelte` | `icon: string`, `label: string`, `active: boolean`, `badge?: string` | Sidebar navigation item |

### Overlay Widgets Rebuilt

`EconomyAdvisor.svelte` and `GhostRound.svelte` rebuilt using `Card` and `Badge` components. Visual parity maintained, just cleaner markup.

---

## Sub-project 2: Home Dashboard

### Tauri Window

Replace `settings` window in `tauri.conf.json`:
- Label: `dashboard`
- Size: 1280×800, minimum 960×600, resizable
- Decorations: true, `alwaysOnTop: false`, `skipTaskbar: false`
- Initially hidden (`visible: false`), opened via system tray

System tray: right-click → "Open Dashboard" (Ctrl+Shift+V hotkey). Closing the window hides it (does not quit the app). Quitting via tray "Exit" kills both windows.

### Layout

```
┌──────────┬────────────────────────────────┐
│  Sidebar │  Main content area             │
│  64px    │                                │
│  (icons) │                                │
│          │                                │
│  expanded│                                │
│  200px   │                                │
└──────────┴────────────────────────────────┘
```

Sidebar collapses to icon-only (64px) via a toggle button. State persisted to `layout.json`.

### Navigation Tabs

**Home**
- Profile card: Riot ID, tagline, region, current rank badge (pulled from Henrik API on load)
- Recent W/L streak (last 10 matches from SQLite)
- Quick stats: avg KDA, win%, most-played agent (last 20 matches)

**Live Match** (grayed out when no active match; pulsing green dot when active)
- 5v5 grid — see Sub-project 3

**Match History**
- Scrollable list of past matches from SQLite
- Per row: map thumbnail, agent icon, outcome (W/L), KDA, duration, date
- Click to expand: full scoreboard for that match

**Overlay**
- Plugin toggles (Economy Advisor, Map Callouts, Ghost Round Tracker) — calls `set_config`
- Widget position reset buttons
- CSS Marketplace: grid of community themes with preview + install

**Shop**
- Valorant store items via Henrik's API (`/v2/storefront/{region}/{name}/{tag}`)
- Night Market support when active (Henrik endpoint)
- Shows bundle + daily offers
- Riot official API has no storefront endpoint — Henrik's API is the only programmatic source

**Settings**
- Riot ID + region input (saved to `config.json`)
- Riot API key input — user's own developer key from developer.riotgames.com (saved to `config.json`, never logged)
- Theme selector (default / dark / minimal + any installed CSS themes)
- Keybind editor (callout overlay key)
- Ghost round threshold
- Cloud sync toggle (stub for Phase 4)

### Data Layer

**SQLite schema** (via `rusqlite` crate in Rust):

```sql
CREATE TABLE matches (
  match_id TEXT PRIMARY KEY,
  map TEXT NOT NULL,
  agent TEXT NOT NULL,
  outcome TEXT NOT NULL,  -- 'win' | 'loss' | 'draw'
  kills INTEGER, deaths INTEGER, assists INTEGER,
  duration_secs INTEGER,
  played_at INTEGER        -- unix timestamp
);

CREATE TABLE player_cache (
  riot_id TEXT PRIMARY KEY,   -- "Name#TAG"
  region TEXT NOT NULL,
  rank TEXT,
  peak_rank TEXT,
  win_rate REAL,
  avg_kda REAL,
  top_agents TEXT,            -- JSON array
  cached_at INTEGER           -- unix timestamp
);
```

Cache TTL: `player_cache` entries older than 10 minutes are re-fetched on next lookup.

**Cloud sync stub:**
```rust
// POST /api/sync — disabled until Phase 4 backend
pub async fn sync_to_cloud(matches: &[Match]) -> Result<(), SyncError> {
    if !config.cloud_sync_enabled { return Ok(()); }
    // ... HTTP call
}
```

---

## Sub-project 3: Live Match Tracker

### Trigger

Poller detects `AgentSelect` phase → emits `phase_change: "agent_select"` event → dashboard Live Match tab activates (pulsing green dot in sidebar).

### Data Fetch (per player, concurrent)

```
1. Local API (localhost:2999) → all 10 players: Riot ID, agent, team side
2. For each player (parallel, 3s timeout):
   a. Henrik API: GET /v2/mmr/{region}/{name}/{tag}      → rank, RR, peak
   b. Henrik API: GET /v3/matches/{region}/{name}/{tag}?size=20 → last 20 matches
   c. Compute: win%, avg KDA, top 3 agents from match list
3. Missing data fallback → Riot official API
4. Write results to player_cache table
5. Emit `live_match_ready` event with full payload
```

Cache hit: if `player_cache` entry exists and is < 10 min old, skip API calls and use cache.

### 5v5 Grid (Live Match tab)

```
ATTACK SIDE                          DEFENSE SIDE
──────────────────────────────────────────────────────
[Agent]  Name#TAG      [Rank]  Win%  KDA   Top Agents
[Agent]  Name#TAG  ●  [Rank]  Win%  KDA   Top Agents  ← you (highlighted)
[Agent]  Name#TAG      [Rank]  Win%  KDA   Top Agents
[Agent]  Name#TAG      [Rank]  Win%  KDA   Top Agents
[Agent]  Name#TAG      [Rank]  Win%  KDA   Top Agents
```

"Stats unavailable" shown per-row if that player's fetch failed — does not block the rest.

### Overlay Widget (agent select phase only)

Compact widget on the overlay window showing ally ranks:

```
┌─────────────────────┐
│ ALLY RANKS          │
│ [Agent] Name  Gold3 │
│ [Agent] Name  Plat1 │
│ [Agent] You   Gold2 │
│ [Agent] Name  Gold3 │
│ [Agent] Name  Silv2 │
└─────────────────────┘
```

- Position: top-right of overlay (draggable via layout engine)
- Controlled by toggle in Overlay tab ("Show ally ranks during agent select")
- Dismisses automatically when `live_round` phase starts

### Error Handling

- Henrik API down → fall back to Riot API for rank data; omit win%/KDA (no history endpoint in official API)
- Riot API rate-limited → show cached data with "outdated" indicator
- Local API no players returned → show "Waiting for match data..." loading state
- All fetches have 3s individual timeout + 8s total deadline

---

## File Map

```
src/
├── app.css                           extended token scale
├── lib/
│   └── components/
│       ├── Button.svelte
│       ├── Card.svelte
│       ├── Badge.svelte
│       ├── Toggle.svelte
│       ├── StatCard.svelte
│       └── NavItem.svelte
├── routes/
│   ├── +layout.svelte                unchanged
│   ├── +page.svelte                  overlay shell (unchanged)
│   ├── dashboard/
│   │   ├── +page.svelte              dashboard shell + sidebar nav
│   │   ├── home/
│   │   │   └── +page.svelte          profile + quick stats
│   │   ├── live/
│   │   │   └── +page.svelte          5v5 grid
│   │   ├── history/
│   │   │   └── +page.svelte          match history list
│   │   ├── overlay/
│   │   │   └── +page.svelte          plugin toggles + CSS marketplace
│   │   ├── shop/
│   │   │   └── +page.svelte          Valorant store
│   │   └── settings/
│   │       └── +page.svelte          config + account
│   ├── settings/
│   │   └── +page.svelte              redirects to /dashboard/settings
│   └── demo/                         dev-only preview (existing)
└── plugins/
    └── AllyRanks.svelte              new overlay widget

src-tauri/src/
├── db.rs                             SQLite setup + queries (rusqlite)
├── api/
│   mod.rs
│   henrik.rs                         Henrik API client
│   riot.rs                           Riot official API client
├── live_match.rs                     orchestrates 10-player concurrent fetch
├── plugins/
│   └── ally_ranks/
│       mod.rs                        emits ally_ranks event during agent_select
└── lib.rs                            registers new commands + tray
```

---

## Tech additions

| Addition | Why |
|---|---|
| `rusqlite` + `rusqlite_bundled` | Local SQLite database |
| `tauri-plugin-tray` | System tray icon + menu (Tauri v2) |
| `tokio::join!` / `futures::join_all` | Concurrent per-player API fetches |
| `reqwest` (already present) | Henrik + Riot API calls |

No new frontend dependencies — everything built on existing Svelte 5 + Tauri event bridge.
