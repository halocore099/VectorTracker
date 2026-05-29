# VectorTracker — CLAUDE.md

Tauri v2 + Svelte 5 Valorant overlay app. See full spec/plan in `docs/superpowers/`.

---

## Phase Status

| Phase | Status | Notes |
|-------|--------|-------|
| 1 — Core overlay + plugins | ✅ Complete | Economy, GhostRound, Callouts |
| 2A — Design system | ✅ Complete | CSS tokens, Button/Card/Badge/Toggle/StatCard/NavItem |
| 2B — Dashboard shell | ✅ Complete | SQLite, config, tray, sidebar, all 6 tabs |
| 2C — Live match tracker | ✅ Complete | Henrik API, Riot API, 5v5 grid, AllyRanks widget |
| 3 — (TBD) | ⏳ Not started | UX redesign needed first — see Next Steps |

---

## Key Decisions

| Decision | Choice | Why |
|----------|--------|-----|
| DB mutex across await | Split into `read_cache` / `fetch_from_api` / `write_cache` | `MutexGuard` is not `Send`; can't hold across `.await` |
| Tokio spawn in setup | `tauri::async_runtime::spawn` not `tokio::spawn` | Tauri owns the runtime; `tokio::spawn` panics with "no reactor running" |
| Overlay click-through | `window.set_ignore_cursor_events(true)` in setup | CSS `pointer-events:none` doesn't reach OS level on Linux/Wayland |
| Svelte rune naming | Never `let state = $state(...)` | Conflicts with `$state` rune — use descriptive names like `econ`, `matchData` |
| Henrik API concurrency | `tokio::join!` on rank + stats with 3s timeout each | Two independent endpoints; parallel saves ~3s per player |
| Dashboard window | `visible: false`, opened from tray | Hidden by default; dev auto-shows via `#[cfg(dev)]` block |

---

## File Structure

```
src-tauri/src/
  lib.rs              — Tauri setup, commands, DbConn state
  db.rs               — SQLite (MatchRecord, PlayerCache, init_db, upsert_player_cache)
  config.rs           — UserConfig with riot_id/tag/region/api keys
  live_match.rs       — read_cache / fetch_from_api / write_cache (no async DB locks)
  api/
    mod.rs            — ApiError enum
    henrik.rs         — get_rank, get_match_stats (henrikdev.gg)
    riot.rs           — get_account, routing/platform helpers
  poller.rs           — 500ms/2s game data polling → phase_change + game_data events
  phase.rs            — Phase enum, detect_phase()
  plugins/
    economy/          — EconomyAdvisor logic + Tauri command
    ghost_round/      — GhostRound tracker + Tauri command
    callouts/         — Callout data + command

src/
  app.css             — Full --vt-* token scale (colors, spacing, radius, shadow)
  routes/
    +page.svelte      — Overlay root: LayoutEngine + draggable plugin widgets
    dashboard/
      +layout.svelte  — Collapsible sidebar (200px↔56px), body CSS override
      home/           — Profile card + stats + recent matches
      history/        — Match history table
      live/           — 5v5 attack/defense grid (real, not stub)
      overlay/        — Plugin toggles + CSS marketplace stub
      settings/       — Riot account, API keys, appearance
      shop/           — Coming soon stub
  plugins/
    EconomyAdvisor.svelte
    GhostRound.svelte
    CalloutOverlay.svelte
    AllyRanks.svelte  — Agent select phase only; shows ally team ranks
  lib/components/
    Button.svelte, Card.svelte, Badge.svelte
    Toggle.svelte, StatCard.svelte, NavItem.svelte
```

---

## Patterns

**DB + async commands:** Always release the mutex before any `.await`. Pattern:
```rust
let cached = { let conn = state.0.lock()?; read_cache(&conn, id) }; // drop lock
let fresh = fetch_from_api(...).await;                                 // no lock
{ let conn = state.0.lock()?; write_cache(&conn, ...); }             // re-lock
```

**Svelte 5 event listeners:** Always use `.then((u) => unlistens.push(u))` inside `onMount` try/catch. Clean up with `onDestroy(() => unlistens.forEach(u => u()))`.

**Phase events:** Poller emits `phase_change` (snake_case: `none`, `agent_select`, `buy_phase`, `live_round`, `post_game`) and `game_data` (raw Riot client JSON) every 500ms in-game.

**Riot client port:** `https://127.0.0.1:2999` — uses self-signed cert, `danger_accept_invalid_certs(true)` required. **Valorant on Windows may use a different port** (lockfile discovery needed — see `poller.rs` comment).

---

## Blockers / Warnings

- **UX redesign needed**: User flagged that current dashboard layout doesn't consider workflow. Phase 3 should start with a full UX brainstorm before any implementation.
- **Overlay on Linux dev**: Transparent 1920×1080 overlay window appears as blank Wayland window — looks broken but is intentional. Fixed click-through with `set_ignore_cursor_events(true)`.
- **Riot API port (Windows)**: Port 2999 is League of Legends. Valorant's actual port is in `%LOCALAPPDATA%\Riot Games\Riot Client\Config\lockfile`. Must verify before shipping.
- **Henrik API rate limits**: Free tier is heavily rate-limited. `henrik_api_key` in config unlocks higher limits. No key = stats may fail silently (`stats_available: false`).
- **Svelte rune naming conflict**: `let state = $state(...)` crashes svelte-check. Affects any variable named `state`, `derived`, `props`, etc.

---

## Next Steps

1. **UX redesign** — Brainstorm with user before touching any UI. Dashboard layout, workflow, nav structure all need rethinking.
2. **Wayland overlay testing** — Verify `set_ignore_cursor_events` actually enables click-through on compositor (tested on X11?).
3. **Windows port** — Lockfile-based port discovery for `poller.rs` before Phase 4.
4. **Match recording** — `record_match` command exists but nothing calls it yet. Needs post-game hook.
5. **Settings persistence** — Settings page UI exists but verify `set_config` roundtrip works end-to-end.

---

## Commands

```bash
pnpm tauri dev          # dev server (dashboard auto-opens)
cargo test              # 42 tests — run from src-tauri/
pnpm check              # svelte-check (0 errors expected)
```
