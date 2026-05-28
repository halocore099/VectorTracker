# Vector Tracker — Full App Design Spec
**Date:** 2026-05-28  
**Status:** Approved

---

## Overview

Tauri v2 overlay app targeting Valorant (League of Legends later). External transparent windows (Vanguard-safe). Core differentiator: low-end device performance + deep CSS customization marketplace.

**Target hardware:** i3, 8GB RAM, integrated graphics (runs Valorant at 75–120fps).  
**Target OS:** Windows (developed on Linux, shipped for Windows).  
**RAM target:** <80MB total. Estimated 40–60MB in practice.

---

## Architecture

### Rust Core (Tauri v2 backend)

```
src-tauri/src/
├── poller.rs           → polls localhost:2999 every 500ms; drops to 5s when Valorant not focused
├── riot_api.rs         → Riven calls (match history, rank) — async, rate-limited
├── event_bus.rs        → emits typed Tauri events to webview
├── layout_store.rs     → persists draggable element positions to layout.json
├── plugin_registry.rs  → loads/unloads feature plugins from user config at runtime
└── plugins/
    ├── economy/
    ├── callouts/
    ├── ghost_round/
    ├── damage_report/
    ├── ability_report/
    ├── session_dashboard/
    ├── threat_card/
    ├── crosshair_lib/
    └── lineup_loader/
```

**Game phase detection** drives plugin activation. `poller.rs` emits a `phase_change` event on every phase transition (agent_select → buy_phase → live_round → post_game). Each plugin subscribes only to the phases it needs and idles otherwise.

### Webview (Svelte)

```
src/
├── App.svelte
├── overlay_shell/      → transparent Tauri window, Vanguard-safe external window
├── layout_engine/      → drag-and-drop canvas, reads/writes layout.json via layout_store
├── theme_engine/       → applies active theme CSS variables
├── ad_slot/            → AdSlot component — renders placeholder or nothing (premium)
└── plugins/            → one Svelte component per plugin, lazy-loaded
```

**Framework choice:** Svelte (compiled to vanilla JS, no reconciler overhead, minimal bundle). Not React — reconciler overhead is measurable at 60fps on low-end hardware.

### Data Flow

```
localhost:2999 ──► poller.rs ──► event_bus.rs ──► Svelte plugin components
Riot API        ──► riot_api.rs ──► event_bus.rs ──► match history / rank UI
Henrik Dev API  ──► lineup_loader plugin (degrades gracefully if unavailable)
Static JSON     ──► callouts plugin, threat_card knowledge base (no API calls)
SQLite          ──► crosshair_lib, lineup cache (offline support)
```

**Vanguard safety:** The overlay is a separate OS-level window. Custom CSS is scoped to the Tauri webview only. No DLL injection, no kernel-mode interaction, no game process hooks.

**Windows display mode:** No user setting change required. Windows 10/11 Fullscreen Optimizations (enabled by default) convert Valorant's full-screen mode to a DXGI flip model at the OS level, so DWM always composites. Tauri window configured as `always_on_top: true, transparent: true, decorations: false` sits above the game exactly like Discord overlay and Xbox Game Bar. Edge case: users who manually disabled Fullscreen Optimizations for Valorant — warn about this in setup docs only.

**Storage:** `layout.json` and user config stored in Tauri app data directory (`%APPDATA%\VectorTracker\` on Windows). SQLite database stored in same directory.

---

## Feature Modules

| Plugin | Phase | Active When | Data Source |
|---|---|---|---|
| Economy Advisor | 1 | Buy phase only (auto-hides) | Local API |
| Map Callout Overlay | 1 | Hold key / on death | Static JSON |
| Ghost Round Tracker | 1 | Buy phase (conditional nudge) | Local API |
| Post-Match Damage Report | 2 | Post-game tab | Local API |
| Ability Efficiency Report | 2 | Post-game tab | Local API |
| Session Dashboard | 2 | Agent select screen | Local API |
| Enemy Agent Threat Card | 2 | Agent select → round start | Local API + static KB |
| Crosshair Code Library | 3 | Outside game (companion) | None |
| Match History / Rank | 3 | Outside game (companion) | Riot API (Riven) |
| Lineup Loader | 3 | Agent select | Henrik Dev API + SQLite |

### Plugin Details

**Economy Advisor**  
Buy-phase-only widget. Shows team credits colour-coded (green/yellow/red), simple buy recommendation, next-round projection. Auto-hides when buy phase ends. Data: player credits and loadouts from local API.

**Map Callout Overlay**  
Two triggers: (1) hold key (configurable, default Alt) → callout labels appear over minimap as floating text; (2) on death → auto-displays for death cam duration then fades. Static JSON per map (zero latency, works offline). User-configurable keybind, font size, opacity.

**Ghost Round Tracker**  
Tracks consecutive rounds where the user dies first on the same site. After 3+ in a row, shows a one-line nudge at next buy phase start. Disappears after 8 seconds or on round start. Threshold configurable (default 3). Resets on any round without a first death.

**Post-Match Damage Report**  
Full damage dealt/received breakdown after match ends. Highlights 100–149 damage rounds (near-kills), worst/best rounds. Surfaces aim consistency patterns.

**Ability Efficiency Report**  
Tracks ability usage per round. Shows usage rate per slot, colour-coded (green >75%, yellow 50–75%, red <50%). Flags zero-util rounds. Signature ability tracked separately (free recharge = no excuse).

**Session Dashboard**  
Shows within-session stat trends (ACS, K/D, first deaths per site) on the agent select screen. Surfaces repeating patterns across games in the current session.

**Enemy Agent Threat Card**  
Displays enemy comp + 1–2 bullet threat notes per agent during agent select through round start. Content: hand-authored static JSON knowledge base in repo, community PRs accepted. Not AI-generated. Versioned per Valorant patch. Degrades to agent list if knowledge base entry is missing.

**Crosshair Code Library**  
Paste crosshair code → rendered pixel-accurate preview. Browse community registry (GitHub-hosted JSON + webp thumbnails). One-click copy to clipboard. Community registry: `crosshairs/registry.json` + `previews/`. Zero API calls.

**Match History / Rank**  
Post-game and companion view. Pulls via Riven (Riot official API). Requires user to link Riot account.

**Lineup Loader**  
Agent-select screen. Video thumbnail previews (WebM <2MB). Local SQLite cache for offline mid-game use. User can star/save lineups. Falls back to official API if Henrik Dev API is unavailable.

---

## CSS Marketplace & Theming

### Theme Structure

```
themes/
  registry.json          ← index: name, author, tags, preview URL
  <theme-name>/
    theme.css            ← writes only to --vt-* CSS variables
    theme.json           ← metadata (name, author, version, tags)
    preview.webp         ← 400x225 screenshot
```

Hosted on GitHub. App fetches `registry.json` on launch and caches locally. Install = download CSS + metadata. No backend required for v1.

### Customization Layers

1. **Theme** — pre-made `--vt-*` CSS variable set
2. **Per-element tweaks** — sliders/pickers in settings UI adjust individual `--vt-*` variables
3. **Custom CSS** — raw CSS input, scoped to overlay webview, sandboxed (no `position: fixed` abuse)
4. **Layout** — drag elements on preview canvas; positions saved to `layout.json` separately from CSS

### Safety Boundary

Custom CSS applies only to the Tauri webview window. Architecturally enforced — cannot touch the game process or anything outside the overlay OS window.

### Monetization

All themes free. No paywalled themes. Community submits via GitHub PR.

---

## Ads & Monetization

### In-App Ad Slots

Rendered via `<AdSlot />` Svelte component. Holds fixed dimensions whether filled or empty (no layout shift).

**Ad slots active:** Post-game tab, session dashboard, agent select screen (idle time).  
**Ad slots never active:** Buy phase, live round, death cam — anything time-sensitive.

### Website Ad Slots

`<AdSlot>` React components with fixed dimensions. Slots: header leaderboard, sidebar on `/themes` and `/docs`, below-fold on landing page.

### Premium Tier

Single flag: `premium: true` in user config. Effect: all `<AdSlot>` components render nothing. No feature gates — every feature is free. Auth/payment infrastructure deferred to Phase 3.

---

## Website (Next.js)

**Stack:** Next.js 15 App Router, shadcn/ui, Framer Motion (hero only, lazy loaded), Vercel deployment, Vercel Analytics.

| Route | Type | Notes |
|---|---|---|
| `/` | Static | Hero, features, download CTA |
| `/download` | Static | Version history, requirements, install guide |
| `/themes` | ISR 1hr | Marketplace, pulls from GitHub registry |
| `/docs` | Static MDX | Setup, usage, API |
| `/changelog` | ISR | Auto-generated from GitHub releases |
| `/legal` | Static | Privacy policy + ToS (required for Riot compliance) |
| `/account` | Dynamic | Premium management (Phase 3) |

### Riot Compliance

- Disclaimer on every page: "Not affiliated with or endorsed by Riot Games."
- "Vector Tracker" name does not imply Riot affiliation — compliant.
- Henrik Dev API usage disclosed in `/legal` and `/docs`.
- No scraping, no private API endpoints.
- Privacy policy and ToS required before public launch (Phase 3).

---

## Shipping Order

**Phase 1 — Core overlay MVP**
- Tauri v2 shell + transparent window setup
- `poller.rs` + `event_bus.rs` + phase detection
- Economy Advisor plugin
- Map Callout Overlay plugin
- Ghost Round Tracker plugin
- 2–3 bundled themes + CSS variable system
- `AdSlot` stubs (unpopulated)
- `premium` flag in config schema

**Phase 2 — Post-game coaching + companion**
- Post-Match Damage Report
- Ability Efficiency Report
- Session Dashboard
- Enemy Agent Threat Card (knowledge base seeded for all current agents)

**Phase 3 — Community + public launch**
- Crosshair Code Library
- Match History / Rank (Riot API)
- Lineup Loader (Henrik Dev API + SQLite)
- CSS Marketplace (GitHub registry + in-app browser)
- Website (Next.js) — full launch
- Premium auth + payment
- Ad network integration

**Phase 4 — Expansion**
- League of Legends port (~60% of shell reused)
- Tauri Mobile companion app (post-game / rank tracking only, no overlay)

---

## Performance Targets

| Metric | Target |
|---|---|
| Total RAM (overlay process) | <80MB |
| CPU during active polling | <1% |
| CPU when Valorant not focused | ~0% |
| Startup time to overlay visible | <2s |
| Poll interval (active) | 500ms |
| Poll interval (backgrounded) | 5s |

---

## Open Items (pre-launch)

- Enemy Agent Threat Card knowledge base needs a maintainer / contributor for patch updates
- Ad network selection deferred to Phase 3
- Payment processor for premium deferred to Phase 3
- Henrik Dev API terms of service review before Phase 3 launch
- Riot Developer portal application required before shipping Riot API features (Phase 3)
