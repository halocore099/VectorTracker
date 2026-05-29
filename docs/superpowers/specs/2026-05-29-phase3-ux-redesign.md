# Phase 3 — UX Redesign & Feature Expansion
**Date:** 2026-05-29
**Status:** Approved

---

## Overview

Full redesign of the VectorTracker dashboard from a generic sidebar app into a game-native HUD companion — visually and structurally modeled after Valorant Tracker, with VectorTracker's CSS marketplace and overlay customization as differentiators.

Primary user workflows:
1. **Agent select** — scout ally and enemy players (scouting grid, threat cards, lineup loader)
2. **Pre-queue** — review own performance (rank, stats, match history)

The sidebar is replaced by a bottom tab bar + persistent phase indicator bar at the top.

---

## Shell & Navigation

### Layout

```
┌────────────────────────────────────────────┐
│ ● AGENT SELECT  •  Ascent          [pin] [×]│  ← phase bar
├────────────────────────────────────────────┤
│                                            │
│              content area                  │
│              (full width)                  │
│                                            │
├────────────────────────────────────────────┤
│  Live   Match   Profile  Tools   Config    │  ← bottom tab bar
└────────────────────────────────────────────┘
```

### Phase Bar (top, always visible)
- Colored phase pill: IDLE / AGENT SELECT / BUY PHASE / LIVE / POST GAME
- Current map name when in game (from `map_detected` event)
- Pin button — suppresses auto-close; persists across phase changes
- Close button

### Bottom Tab Bar
Five tabs: **Live · Match · Profile · Tools · Config**
- SVG icon + label per tab
- Active tab: accent color (`#ff4655`)
- Inactive: muted text

### Auto-Surface Behavior
- Window auto-shows at `agent_select` phase → navigates to **Live** tab
- Window auto-shows at `post_game` phase → navigates to **Match** tab
- If pinned, window stays open and tabs still auto-navigate
- Auto-surface can be disabled entirely in Config
- Manual tab switch overrides auto-navigation for the current phase only

---

## Visual Language

### Color Tokens (full replacement of current `--vt-*` values)

| Token | Value | Usage |
|-------|-------|-------|
| `--vt-bg-0` | `#0a0b0d` | Window background |
| `--vt-bg-1` | `#111318` | Card fill |
| `--vt-bg-2` | `#1a1d24` | Elevated card / hover |
| `--vt-bg-3` | `#22262f` | Input background |
| `--vt-border` | `#ffffff14` | All borders (hairline) |
| `--vt-text` | `#ece8e1` | Primary text (Valorant cream) |
| `--vt-text-muted` | `#9ba3af` | Secondary text |
| `--vt-accent` | `#ff4655` | Valorant red — active states, CTAs |
| `--vt-attack` | `#ff4655` | Attack side |
| `--vt-defense` | `#4fc3f7` | Defense side |
| `--vt-green` | `#22c55e` | Win / positive |
| `--vt-red` | `#ef4444` | Loss / negative |

Rank tier colors (used by Badge component):
Iron `#7a7a8c` · Bronze `#c47b44` · Silver `#a8b5c0` · Gold `#ffd700` · Platinum `#25c8cf` · Diamond `#a78bfa` · Ascendant `#00c897` · Immortal `#ff4655` · Radiant `#fffde7`

### Cards
- Fill: `--vt-bg-1`
- Border: `1px solid var(--vt-border)`
- Radius: `8px`
- Shadow: `0 2px 12px rgba(0,0,0,0.6)`
- No raised/lifted appearance — cards sit *in* the background

### Icons
- Lucide SVG icons throughout — no unicode symbols
- Size: `20px`, stroke: `1.5px`
- Replace all existing unicode (⌂, ◉, ≡, ⧉, ⬡, ⚙)

### Typography
- Headings: `700–900` weight
- Data values: `font-variant-numeric: tabular-nums`
- Labels: `10–11px`, uppercase, `letter-spacing: 0.08em`

### Badge Component (rebuilt)
- SVG tier icon with official rank tier color
- Rank abbreviation (e.g. "D2", "IMM1")
- Replaces current text-only badge

### Agent Portraits
- 32px webp assets bundled in `/static/agents/<agent-slug>.webp`
- Graceful fallback to colored initial circle if asset missing
- Used in: scouting grid player cards, match history rows, Profile header

---

## Tab Content

### Live Tab
Auto-activates at `agent_select`. Three vertical sections:

**Scouting Grid** (always visible while in game)
- 5v5 attack/defense split, rebuilt with agent portraits + SVG rank badges
- Self row highlighted with accent border
- Shows: agent portrait, name, current rank, peak rank, win rate, avg KDA, top 3 agents

**Threat Cards** (visible during `agent_select` only, collapses otherwise)
- Enemy comp listed with 1–2 bullet threat notes per agent
- Source: static JSON knowledge base (`/static/threats/<agent-slug>.json`), versioned per Valorant patch
- Degrades to agent name list if KB entry missing for an agent

**Lineup Loader** (visible during `agent_select` only, collapses otherwise)
- Filtered to player's selected agent
- Video thumbnail previews (WebM, <2MB each)
- SQLite-cached for offline mid-game use
- Star/save lineups locally
- Source: Henrik Dev API with SQLite cache fallback

### Match Tab
Auto-activates at `post_game`. Three sections:

**Score Header**
- Map name + agent portrait + final score (e.g. 13–7) + WIN/LOSS badge

**Damage Report**
- Per-round dealt/received breakdown
- Highlights 100–149 near-kill rounds in amber
- Shows worst/best rounds, aim consistency pattern

**Ability Report**
- Usage rate per ability slot (Q/E/C/X), color-coded: green >75% · yellow 50–75% · red <50%
- Signature ability (E) tracked separately
- Flags zero-util rounds

Source: local Riot client post-game endpoint via new `get_post_match_data` Tauri command.

### Profile Tab
Replaces both Home and History tabs.

**Rank Card** (top)
- Current rank badge (SVG) + RR + rank history sparkline (last 10 games)

**Stat Row**
- Win rate · Avg KDA · Avg ACS · Headshot %

**Session Dashboard**
- Within-session trends: ACS, K/D, first deaths per site
- Surfaces repeating patterns across games in current session
- Source: `get_session_stats` command (aggregate current-session matches from SQLite)

**Match History Table**
- Agent portrait · Map · Outcome · KDA · ACS · Timestamp
- Paginated, full history (not capped at 20)

### Tools Tab
Two sections:

**Crosshair Library**
- Paste crosshair code → rendered pixel-accurate preview
- Browse community registry (GitHub-hosted `crosshairs/registry.json` + webp thumbnails)
- One-click copy to clipboard
- Zero API calls

### Config Tab
Two sections:

**Overlay**
- Plugin toggle cards: Economy Advisor · Ghost Round · Callouts · AllyRanks
- Each card: enable toggle + per-plugin settings (threshold, keybind, opacity)
- Auto-surface toggle: enable/disable window auto-show on phase change

**Appearance**
- Active theme selector
- CSS marketplace browser (themed cards, install/remove)

**Account & API Keys**
- Riot ID / tag / region fields
- Henrik API key field
- Moved to a `⚙` gear icon in the phase bar (accessed via popover) — rarely-touched config stays out of the main tab flow

---

## Backend Additions

| Command | Purpose |
|---------|---------|
| `get_post_match_data` | Fetch post-game damage + ability data from local Riot client |
| `get_session_stats` | Aggregate stats for matches played in current session (SQLite query) |

New event from poller:
- `map_detected` — emitted when map name is available from game data, used by phase bar

Agent portrait assets: `/static/agents/<agent-slug>.webp` (32px, bundled, ~50KB per agent)

---

## Implementation Decomposition

### Phase 3A — Shell + Visual Overhaul
- Replace sidebar with bottom tab bar + phase bar (new `+layout.svelte`)
- Apply new color tokens across all CSS
- Rebuild Badge component with SVG rank icons
- Add Lucide icons (replace all unicode)
- Bundle agent portrait assets
- Wire auto-surface: window show/hide + tab navigation from `phase_change` events
- Pin button implementation
- Restyle existing tab content (Live, Profile, Config) with new design language
- No new features — just the shell and visual polish

**Exit criteria:** App looks like a game companion, not a web dashboard.

### Phase 3B — Wire the Stubs
- `record_match` wired to post-game phase hook
- `get_post_match_data` command + Match tab (Damage Report + Ability Report)
- `get_session_stats` command + Session Dashboard on Profile tab
- Match history pagination (remove 20-record cap)
- Settings roundtrip verified end-to-end (set_config → reload → values persist)
- Account/API keys moved to phase bar gear popover

**Exit criteria:** All previously-stubbed features are functional.

### Phase 3C — New Features
- Threat Cards (static JSON KB, agent select gate)
- Lineup Loader (Henrik API + SQLite cache + video thumbnails + star/save)
- Crosshair Library (community registry + pixel-accurate preview + copy)

**Exit criteria:** Live tab and Tools tab fully populated with new features.
