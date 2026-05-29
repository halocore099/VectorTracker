# Phase 3A — HUD Shell & Visual Overhaul Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the sidebar dashboard with a game-native HUD shell (bottom tab bar + phase indicator bar), restyle all existing content with a premium dark aesthetic, and wire auto-surface window behavior.

**Architecture:** New `+layout.svelte` owns phase state and auto-surface logic; PhaseBar and BottomNav are presentational components receiving props. Routing shifts from `/home`, `/history`, `/overlay`, `/settings` to `/profile`, `/config`, plus stubs for `/match` and `/tools`. Rust gains a single `show_dashboard` command for the frontend to trigger window visibility.

**Tech Stack:** Svelte 5, TypeScript, Tauri v2, lucide-svelte icons, Vitest for utility unit tests

---

## File Map

**Created:**
- `vitest.config.ts` — Vitest config (node environment, no Svelte plugin needed — utilities only)
- `src/lib/utils/rank.ts` — tier color map + tier detection from rank string
- `src/lib/utils/rank.test.ts` — Vitest tests for rank utilities
- `src/lib/utils/agent.ts` — agent name → CDN portrait URL + deterministic color
- `src/lib/utils/agent.test.ts` — Vitest tests for agent utilities
- `src/lib/components/PhaseBar.svelte` — top phase indicator bar (presentational, props only)
- `src/lib/components/BottomNav.svelte` — bottom 5-tab bar
- `src/routes/dashboard/profile/+page.svelte` — merged Home + History
- `src/routes/dashboard/match/+page.svelte` — post-match stub (Phase 3B fills this)
- `src/routes/dashboard/tools/+page.svelte` — tools stub (Phase 3C fills this)
- `src/routes/dashboard/config/+page.svelte` — plugin toggles + auto-surface + account

**Modified:**
- `package.json` — add `"test"` script, `lucide-svelte`, `vitest` devDep
- `src/app.css` — full color token replacement, add `--vt-attack`, `--vt-defense`, `--vt-phasebar-h`, `--vt-bottomnav-h`
- `src/lib/components/Badge.svelte` — tier dot + colored pill using rank.ts
- `src/routes/dashboard/+layout.svelte` — replace sidebar with PhaseBar + content + BottomNav
- `src/routes/dashboard/+page.svelte` — redirect to `/dashboard/live`
- `src/routes/dashboard/live/+page.svelte` — agent portraits + new card styles
- `src/routes/dashboard/home/+page.svelte` — redirect to `/dashboard/profile`
- `src/routes/dashboard/history/+page.svelte` — redirect to `/dashboard/profile`
- `src/routes/dashboard/overlay/+page.svelte` — redirect to `/dashboard/config`
- `src/routes/dashboard/settings/+page.svelte` — redirect to `/dashboard/config`
- `src/routes/dashboard/shop/+page.svelte` — redirect to `/dashboard/tools`
- `src-tauri/src/lib.rs` — add `show_dashboard` command

---

### Task 1: Foundation — color tokens, Lucide, Vitest

**Files:** `src/app.css`, `package.json`, `vitest.config.ts`

- [ ] **Step 1: Install dependencies**

```bash
pnpm add lucide-svelte
pnpm add -D vitest
```

Expected: packages added, `pnpm-lock.yaml` updated.

- [ ] **Step 2: Add test script and update package.json**

In `package.json`, add to `"scripts"`:
```json
"test": "vitest run"
```

- [ ] **Step 3: Create vitest.config.ts**

```ts
import { defineConfig } from 'vitest/config';

export default defineConfig({
  test: {
    environment: 'node',
  },
});
```

- [ ] **Step 4: Update color tokens in src/app.css**

Replace the entire `:root { ... }` block (lines 1–41):

```css
:root {
  /* Overlay widget background */
  --vt-bg: rgba(0, 0, 0, 0.75);

  /* Dashboard backgrounds */
  --vt-bg-0: #0a0b0d;
  --vt-bg-1: #111318;
  --vt-bg-2: #1a1d24;
  --vt-bg-3: #22262f;

  /* Text */
  --vt-text: #ece8e1;
  --vt-text-muted: #9ba3af;

  /* Brand + status */
  --vt-accent: #ff4655;
  --vt-attack: #ff4655;
  --vt-defense: #4fc3f7;
  --vt-green: #22c55e;
  --vt-yellow: #facc15;
  --vt-orange: #fb923c;
  --vt-red: #ef4444;

  /* Surface */
  --vt-border: #ffffff14;
  --vt-radius: 4px;
  --vt-radius-lg: 8px;
  --vt-shadow-sm: 0 1px 3px rgba(0, 0, 0, 0.4);
  --vt-shadow-md: 0 2px 12px rgba(0, 0, 0, 0.6);

  /* Typography */
  --vt-font: 'Inter', system-ui, sans-serif;

  /* Spacing (4px grid) */
  --vt-space-1: 4px;
  --vt-space-2: 8px;
  --vt-space-3: 12px;
  --vt-space-4: 16px;
  --vt-space-5: 20px;
  --vt-space-6: 24px;

  /* Layout constants */
  --vt-phasebar-h: 40px;
  --vt-bottomnav-h: 52px;
}
```

- [ ] **Step 5: Verify — no svelte-check errors**

```bash
pnpm check
```

Expected: 0 errors.

- [ ] **Step 6: Verify — vitest exits clean**

```bash
pnpm test
```

Expected: "No test files found, exiting with code 0" (no failures).

- [ ] **Step 7: Commit**

```bash
git add src/app.css package.json pnpm-lock.yaml vitest.config.ts
git commit -m "feat(3a): new color tokens, lucide-svelte, vitest setup"
```

---

### Task 2: Rank utility + Badge rebuild

**Files:** `src/lib/utils/rank.ts`, `src/lib/utils/rank.test.ts`, `src/lib/components/Badge.svelte`

- [ ] **Step 1: Write the failing test**

Create `src/lib/utils/rank.test.ts`:

```ts
import { describe, it, expect } from 'vitest';
import { tierFromRank, colorFromRank, TIER_COLORS } from './rank';

describe('tierFromRank', () => {
  it('detects Gold 2', () => expect(tierFromRank('Gold 2')).toBe('Gold'));
  it('detects Immortal 1', () => expect(tierFromRank('Immortal 1')).toBe('Immortal'));
  it('detects Radiant', () => expect(tierFromRank('Radiant')).toBe('Radiant'));
  it('does not confuse Diamond with other tiers', () => expect(tierFromRank('Diamond 3')).toBe('Diamond'));
  it('falls back to Unranked for unknown', () => expect(tierFromRank('???')).toBe('Unranked'));
  it('falls back to Unranked for empty string', () => expect(tierFromRank('')).toBe('Unranked'));
});

describe('colorFromRank', () => {
  it('returns correct hex color for Gold', () => expect(colorFromRank('Gold 1')).toBe(TIER_COLORS.Gold));
  it('returns Unranked color for empty string', () => expect(colorFromRank('')).toBe(TIER_COLORS.Unranked));
});
```

- [ ] **Step 2: Run test — verify it fails**

```bash
pnpm test
```

Expected: FAIL — `Cannot find module './rank'`.

- [ ] **Step 3: Create src/lib/utils/rank.ts**

```ts
export type Tier =
  | 'Iron' | 'Bronze' | 'Silver' | 'Gold' | 'Platinum'
  | 'Diamond' | 'Ascendant' | 'Immortal' | 'Radiant' | 'Unranked';

export const TIER_COLORS: Record<Tier, string> = {
  Iron:      '#7a7a8c',
  Bronze:    '#c47b44',
  Silver:    '#a8b5c0',
  Gold:      '#ffd700',
  Platinum:  '#25c8cf',
  Diamond:   '#a78bfa',
  Ascendant: '#00c897',
  Immortal:  '#ff4655',
  Radiant:   '#fffde7',
  Unranked:  '#555566',
};

const TIER_ORDER: Tier[] = [
  'Radiant', 'Immortal', 'Ascendant', 'Diamond',
  'Platinum', 'Gold', 'Silver', 'Bronze', 'Iron', 'Unranked',
];

export function tierFromRank(rank: string): Tier {
  return TIER_ORDER.find((t) => rank.startsWith(t)) ?? 'Unranked';
}

export function colorFromRank(rank: string): string {
  return TIER_COLORS[tierFromRank(rank)];
}
```

- [ ] **Step 4: Run tests — verify they pass**

```bash
pnpm test
```

Expected: 8 tests pass.

- [ ] **Step 5: Rebuild Badge.svelte**

Replace `src/lib/components/Badge.svelte` entirely:

```svelte
<script lang="ts">
  import { colorFromRank } from '$lib/utils/rank';

  interface Props {
    rank: string;
  }

  let { rank = 'Unranked' }: Props = $props();

  const color = $derived(colorFromRank(rank));

  function abbrev(r: string): string {
    if (r === 'Radiant') return 'RR';
    if (r === 'Unranked') return '—';
    const parts = r.split(' ');
    return parts.length >= 2
      ? parts[0].slice(0, 2).toUpperCase() + parts[1]
      : r.slice(0, 3).toUpperCase();
  }

  function hexAlpha(hex: string, a: number): string {
    const r = parseInt(hex.slice(1, 3), 16);
    const g = parseInt(hex.slice(3, 5), 16);
    const b = parseInt(hex.slice(5, 7), 16);
    return `rgba(${r},${g},${b},${a})`;
  }

  const bg = $derived(hexAlpha(color, 0.12));
  const border = $derived(hexAlpha(color, 0.35));
</script>

<span class="badge" style="color:{color}; background:{bg}; border-color:{border}">
  <span class="dot" style="background:{color}"></span>
  {abbrev(rank)}
</span>

<style>
  .badge {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 2px 8px;
    border: 1px solid;
    border-radius: 4px;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.04em;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    flex-shrink: 0;
  }
</style>
```

- [ ] **Step 6: Verify svelte-check**

```bash
pnpm check
```

Expected: 0 errors.

- [ ] **Step 7: Commit**

```bash
git add src/lib/utils/rank.ts src/lib/utils/rank.test.ts src/lib/components/Badge.svelte
git commit -m "feat(3a): rank utility + rebuilt Badge with tier dot"
```

---

### Task 3: Agent portrait utility

**Files:** `src/lib/utils/agent.ts`, `src/lib/utils/agent.test.ts`

- [ ] **Step 1: Write the failing test**

Create `src/lib/utils/agent.test.ts`:

```ts
import { describe, it, expect } from 'vitest';
import { agentSlug, agentPortraitUrl, agentColor } from './agent';

describe('agentSlug', () => {
  it('lowercases and strips non-alphanumeric', () => expect(agentSlug('KAY/O')).toBe('kayo'));
  it('handles normal name', () => expect(agentSlug('Jett')).toBe('jett'));
  it('handles empty string', () => expect(agentSlug('')).toBe(''));
});

describe('agentPortraitUrl', () => {
  it('returns CDN URL for known agent', () =>
    expect(agentPortraitUrl('Jett')).toMatch(/^https:\/\/media\.valorant-api\.com/));
  it('returns null for unknown agent', () =>
    expect(agentPortraitUrl('Unknown')).toBeNull());
});

describe('agentColor', () => {
  it('returns a hex color string', () =>
    expect(agentColor('Jett')).toMatch(/^#[0-9a-f]{6}$/i));
  it('is deterministic — same input gives same output', () =>
    expect(agentColor('Sage')).toBe(agentColor('Sage')));
  it('different agents get different colors (Jett vs Sage)', () =>
    expect(agentColor('Jett')).not.toBe(agentColor('Sage')));
});
```

- [ ] **Step 2: Run test — verify it fails**

```bash
pnpm test
```

Expected: FAIL — `Cannot find module './agent'`.

- [ ] **Step 3: Create src/lib/utils/agent.ts**

```ts
// UUIDs from https://valorant-api.com/v1/agents — add new agents when they release.
const AGENT_UUIDS: Record<string, string> = {
  'Brimstone':  '9f0d8ba9-4140-b941-57d3-a7ad57c6b417',
  'Viper':      '707eab51-4836-f488-046a-cda6bf494859',
  'Omen':       '8e253930-4c05-31dd-1b6c-968525494517',
  'Killjoy':    '1e58de9c-4950-5125-93e9-a0aee9f98746',
  'Cypher':     '117ed9e3-49f3-6512-3ccf-0cada7e3823b',
  'Sova':       '320b2a48-4d9b-a075-30f1-1f93a9b638fa',
  'Sage':       '569fdd95-4d10-43ab-ca70-79becc718b46',
  'Phoenix':    'eb93336a-449b-9c1b-0a54-a891f7921d69',
  'Jett':       'add6443a-41bd-e414-f6ad-e58d267f4e95',
  'Reyna':      'a3bfb853-43b2-7238-a4f1-ad90e9e46bcc',
  'Raze':       'f94c3b30-42be-e959-889c-5aa313dba261',
  'Breach':     '5f8d3a7f-467b-97f3-062c-13acf203c006',
  'Skye':       '6f2a04ca-43e0-be17-7f36-b3908627744d',
  'Yoru':       '7f94d92c-4234-0a36-9646-3a87eb8b5c89',
  'Astra':      '41fb69c1-4189-7b37-f117-bcaf1e96f1bf',
  'KAY/O':      '601ddf7d-4e66-d7f1-f2b4-3f94e87fba67',
  'Chamber':    '22697054-9ac4-d8ad-9ee9-e99e0f5a0ffe',
  'Neon':       'bb2a4828-46eb-8cd1-e765-15848195d751',
  'Fade':       'dade69b4-4f5a-8528-247b-219e5a1facd6',
  'Harbor':     '95b78ed7-4637-86d9-7e41-71ba8c293152',
  'Gekko':      'e370fa57-4757-3604-3648-499e1f642d3f',
  'Deadlock':   'cc8b64c8-4b25-4ff9-6e7f-37b4da43d235',
  'Iso':        '0e38b510-41a8-5780-5e8f-568b2a4f2d6c',
  'Clove':      '1dbf2edd-4729-0984-3115-daa5eed44993',
  'Vyse':       'efba5359-4016-a1e5-7626-b1ae036396d7',
};

const PALETTE = [
  '#ff4655', '#4fc3f7', '#a78bfa', '#22c55e', '#ffd700',
  '#25c8cf', '#fb923c', '#f472b6', '#00c897', '#c47b44',
];

export function agentSlug(name: string): string {
  return name.toLowerCase().replace(/[^a-z0-9]/g, '');
}

export function agentPortraitUrl(name: string): string | null {
  const uuid = AGENT_UUIDS[name];
  if (!uuid) return null;
  return `https://media.valorant-api.com/agents/${uuid}/displayiconsmall.png`;
}

export function agentColor(name: string): string {
  let hash = 0;
  for (let i = 0; i < name.length; i++) {
    hash = (hash * 31 + name.charCodeAt(i)) >>> 0;
  }
  return PALETTE[hash % PALETTE.length];
}
```

- [ ] **Step 4: Run tests — verify all pass**

```bash
pnpm test
```

Expected: 15 tests pass (rank + agent).

- [ ] **Step 5: Commit**

```bash
git add src/lib/utils/agent.ts src/lib/utils/agent.test.ts
git commit -m "feat(3a): agent portrait utility — CDN URLs + deterministic color fallback"
```

---

### Task 4: `show_dashboard` Tauri command

**Files:** `src-tauri/src/lib.rs`

- [ ] **Step 1: Add the command function**

In `src-tauri/src/lib.rs`, add this function immediately before `pub fn run()`:

```rust
#[tauri::command]
fn show_dashboard(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("dashboard") {
        win.show().map_err(|e| e.to_string())?;
        win.set_focus().map_err(|e| e.to_string())?;
    }
    Ok(())
}
```

- [ ] **Step 2: Register in invoke_handler**

In `src-tauri/src/lib.rs`, update the `generate_handler!` call:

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
    show_dashboard,
])
```

- [ ] **Step 3: Verify compilation**

```bash
cargo build --manifest-path src-tauri/Cargo.toml
```

Expected: compiles without errors or warnings on the new function.

- [ ] **Step 4: Run existing Rust tests — no regressions**

```bash
cargo test --manifest-path src-tauri/Cargo.toml
```

Expected: 42 tests pass.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/lib.rs
git commit -m "feat(3a): add show_dashboard Tauri command"
```

---

### Task 5: PhaseBar component

**Files:** `src/lib/components/PhaseBar.svelte`

- [ ] **Step 1: Create PhaseBar.svelte**

```svelte
<script lang="ts">
  import { Pin, PinOff, Settings, X } from 'lucide-svelte';
  import { invoke } from '@tauri-apps/api/core';

  type Phase = 'none' | 'agent_select' | 'buy_phase' | 'live_round' | 'post_game';

  interface Props {
    phase: Phase;
    map: string;
    pinned: boolean;
    ontogglepin: () => void;
    onopensettings: () => void;
  }

  let { phase, map, pinned, ontogglepin, onopensettings }: Props = $props();

  const PHASE_LABELS: Record<Phase, string> = {
    none:         'IDLE',
    agent_select: 'AGENT SELECT',
    buy_phase:    'BUY PHASE',
    live_round:   'LIVE',
    post_game:    'POST GAME',
  };

  const PHASE_COLORS: Record<Phase, string> = {
    none:         '#555566',
    agent_select: '#4fc3f7',
    buy_phase:    '#facc15',
    live_round:   '#ff4655',
    post_game:    '#22c55e',
  };

  const label = $derived(PHASE_LABELS[phase]);
  const color = $derived(PHASE_COLORS[phase]);
  const inGame = $derived(phase !== 'none');

  function hexAlpha(hex: string, a: number): string {
    const r = parseInt(hex.slice(1, 3), 16);
    const g = parseInt(hex.slice(3, 5), 16);
    const b = parseInt(hex.slice(5, 7), 16);
    return `rgba(${r},${g},${b},${a})`;
  }

  const pillBg = $derived(hexAlpha(color, 0.12));
  const pillBorder = $derived(hexAlpha(color, 0.3));

  async function close() {
    try {
      // close_dashboard command added in Phase 3B; silent no-op until then
      await invoke('close_dashboard');
    } catch { /* dev or command not yet registered */ }
  }
</script>

<div class="phasebar">
  <div class="left">
    <span class="pill" style="color:{color}; background:{pillBg}; border-color:{pillBorder}">
      {#if phase === 'live_round'}<span class="pulse" style="background:{color}"></span>{/if}
      {label}
    </span>
    {#if inGame && map}
      <span class="map">{map}</span>
    {/if}
  </div>

  <div class="right">
    <button class="icon-btn" onclick={onopensettings} title="Account & API settings">
      <Settings size={15} />
    </button>
    <button class="icon-btn" class:active={pinned} onclick={ontogglepin}
      title={pinned ? 'Unpin window' : 'Pin window open'}>
      {#if pinned}<Pin size={15} />{:else}<PinOff size={15} />{/if}
    </button>
    <button class="icon-btn close" onclick={close} title="Close">
      <X size={15} />
    </button>
  </div>
</div>

<style>
  .phasebar {
    height: var(--vt-phasebar-h);
    background: var(--vt-bg-0);
    border-bottom: 1px solid var(--vt-border);
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 var(--vt-space-4);
    flex-shrink: 0;
    user-select: none;
    -webkit-app-region: drag;
  }

  .left { display: flex; align-items: center; gap: var(--vt-space-3); }
  .right { display: flex; align-items: center; gap: var(--vt-space-1); -webkit-app-region: no-drag; }

  .pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 0.12em;
    padding: 3px 10px;
    border: 1px solid;
    border-radius: 999px;
  }

  .pulse {
    width: 6px; height: 6px;
    border-radius: 50%;
    animation: blink 1.2s ease-in-out infinite;
  }

  @keyframes blink { 0%, 100% { opacity: 1; } 50% { opacity: 0.2; } }

  .map { font-size: 12px; color: var(--vt-text-muted); font-weight: 500; }

  .icon-btn {
    background: transparent;
    border: none;
    color: var(--vt-text-muted);
    cursor: pointer;
    padding: 6px;
    border-radius: var(--vt-radius);
    display: flex;
    align-items: center;
    transition: color 0.15s, background 0.15s;
    -webkit-app-region: no-drag;
  }
  .icon-btn:hover { color: var(--vt-text); background: var(--vt-bg-2); }
  .icon-btn.active { color: var(--vt-accent); }
  .icon-btn.close:hover { color: var(--vt-red); }
</style>
```

- [ ] **Step 2: Verify svelte-check**

```bash
pnpm check
```

Expected: 0 errors.

- [ ] **Step 3: Commit**

```bash
git add src/lib/components/PhaseBar.svelte
git commit -m "feat(3a): PhaseBar component — phase pill, map label, pin + gear buttons"
```

---

### Task 6: BottomNav component

**Files:** `src/lib/components/BottomNav.svelte`

- [ ] **Step 1: Create BottomNav.svelte**

```svelte
<script lang="ts">
  import { Radio, BarChart2, User, Wrench, Settings2 } from 'lucide-svelte';
  import type { Component } from 'svelte';

  interface Tab {
    path: string;
    label: string;
    Icon: Component<{ size?: number }>;
  }

  const TABS: Tab[] = [
    { path: '/dashboard/live',    label: 'Live',    Icon: Radio },
    { path: '/dashboard/match',   label: 'Match',   Icon: BarChart2 },
    { path: '/dashboard/profile', label: 'Profile', Icon: User },
    { path: '/dashboard/tools',   label: 'Tools',   Icon: Wrench },
    { path: '/dashboard/config',  label: 'Config',  Icon: Settings2 },
  ];

  interface Props {
    currentPath: string;
  }

  let { currentPath }: Props = $props();
</script>

<nav class="bottomnav">
  {#each TABS as tab (tab.path)}
    <a href={tab.path} class="tab" class:active={currentPath.startsWith(tab.path)}>
      <tab.Icon size={18} />
      <span class="label">{tab.label}</span>
    </a>
  {/each}
</nav>

<style>
  .bottomnav {
    height: var(--vt-bottomnav-h);
    background: var(--vt-bg-0);
    border-top: 1px solid var(--vt-border);
    display: flex;
    align-items: stretch;
    flex-shrink: 0;
  }

  .tab {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 3px;
    text-decoration: none;
    color: var(--vt-text-muted);
    font-size: 10px;
    font-weight: 600;
    letter-spacing: 0.04em;
    border-top: 2px solid transparent;
    transition: color 0.15s, background 0.15s;
  }

  .tab:hover { color: var(--vt-text); background: var(--vt-bg-2); }

  .tab.active {
    color: var(--vt-accent);
    border-top-color: var(--vt-accent);
    background: rgba(255, 70, 85, 0.06);
  }

  .label { line-height: 1; }
</style>
```

- [ ] **Step 2: Verify svelte-check**

```bash
pnpm check
```

Expected: 0 errors.

- [ ] **Step 3: Commit**

```bash
git add src/lib/components/BottomNav.svelte
git commit -m "feat(3a): BottomNav — 5-tab bottom bar with active indicator"
```

---

### Task 7: Dashboard layout overhaul

**Files:** `src/routes/dashboard/+layout.svelte`

- [ ] **Step 1: Replace the layout entirely**

Replace all contents of `src/routes/dashboard/+layout.svelte`:

```svelte
<script lang="ts">
  import { page } from '$app/stores';
  import { goto } from '$app/navigation';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount, onDestroy } from 'svelte';
  import type { Snippet } from 'svelte';
  import PhaseBar from '$lib/components/PhaseBar.svelte';
  import BottomNav from '$lib/components/BottomNav.svelte';

  let { children }: { children: Snippet } = $props();

  type Phase = 'none' | 'agent_select' | 'buy_phase' | 'live_round' | 'post_game';

  let phase = $state<Phase>('none');
  let map = $state('');
  let pinned = $state(false);
  let autoSurface = $state(true);

  const currentPath = $derived($page.url.pathname);

  async function handlePhaseChange(newPhase: Phase) {
    phase = newPhase;
    if (!autoSurface) return;
    if (newPhase === 'agent_select') {
      try { await invoke('show_dashboard'); } catch { /* dev */ }
      if (!pinned) goto('/dashboard/live');
    } else if (newPhase === 'post_game') {
      try { await invoke('show_dashboard'); } catch { /* dev */ }
      if (!pinned) goto('/dashboard/match');
    }
  }

  const unlistens: (() => void)[] = [];

  onMount(async () => {
    pinned = localStorage.getItem('vt-pinned') === 'true';
    autoSurface = localStorage.getItem('vt-auto-surface') !== 'false';

    try {
      unlistens.push(await listen<Phase>('phase_change', (e) => {
        handlePhaseChange(e.payload);
      }));
      // map_detected is emitted by the poller in Phase 3B; no-op until then
      unlistens.push(await listen<string>('map_detected', (e) => {
        map = e.payload;
      }));
    } catch { /* dev browser — no Tauri */ }
  });

  onDestroy(() => unlistens.forEach((u) => u()));

  function togglePin() {
    pinned = !pinned;
    localStorage.setItem('vt-pinned', String(pinned));
  }
</script>

<svelte:head>
  <style>
    body {
      background: var(--vt-bg-0) !important;
      overflow: hidden !important;
      pointer-events: auto !important;
    }
  </style>
</svelte:head>

<div class="shell">
  <PhaseBar
    {phase}
    {map}
    {pinned}
    ontogglepin={togglePin}
    onopensettings={() => goto('/dashboard/config')}
  />

  <main class="content">
    {@render children()}
  </main>

  <BottomNav {currentPath} />
</div>

<style>
  :global(html) { height: 100%; }

  .shell {
    display: flex;
    flex-direction: column;
    height: 100vh;
    background: var(--vt-bg-0);
    color: var(--vt-text);
    font-family: var(--vt-font);
    overflow: hidden;
  }

  .content {
    flex: 1;
    overflow-y: auto;
    padding: var(--vt-space-5) var(--vt-space-6);
    background: var(--vt-bg-0);
  }
</style>
```

- [ ] **Step 2: Verify svelte-check**

```bash
pnpm check
```

Expected: 0 errors.

- [ ] **Step 3: Visual verification**

```bash
pnpm tauri dev
```

Verify:
- Phase bar at top shows "IDLE" pill
- Bottom nav shows 5 tabs (Live, Match, Profile, Tools, Config)
- Clicking a tab navigates to the route (404s are fine — routes don't exist yet)
- Pin button toggles and persists (check localStorage in devtools)
- Gear button navigates to `/dashboard/config` (404 fine)

- [ ] **Step 4: Commit**

```bash
git add src/routes/dashboard/+layout.svelte
git commit -m "feat(3a): dashboard layout — replace sidebar with HUD shell (phase bar + bottom nav)"
```

---

### Task 8: Profile tab

**Files:** `src/routes/dashboard/profile/+page.svelte`

- [ ] **Step 1: Create the Profile page**

Create `src/routes/dashboard/profile/+page.svelte`:

```svelte
<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import Card from '$lib/components/Card.svelte';
  import StatCard from '$lib/components/StatCard.svelte';
  import { agentPortraitUrl, agentColor } from '$lib/utils/agent';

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
  const winRate = $derived(
    matches.length > 0 ? Math.round((wins / matches.length) * 100) : 0
  );
  const avgKda = $derived(
    matches.length > 0
      ? (
          matches.reduce(
            (sum, m) => sum + (m.kills + m.assists) / Math.max(m.deaths, 1),
            0
          ) / matches.length
        ).toFixed(2)
      : '—'
  );

  function formatDate(ts: number): string {
    return new Date(ts * 1000).toLocaleDateString(undefined, {
      month: 'short', day: 'numeric',
    });
  }

  onMount(async () => {
    try {
      [config, matches] = await Promise.all([
        invoke<UserConfig>('get_config'),
        invoke<MatchRecord[]>('get_match_history', { limit: 200 }),
      ]);
    } catch (e) {
      console.error('Failed to load profile:', e);
    } finally {
      loading = false;
    }
  });
</script>

<div class="page">
  {#if loading}
    <p class="muted">Loading…</p>
  {:else}
    <Card padding="var(--vt-space-4) var(--vt-space-5)">
      <div class="identity">
        <div class="avatar" style="border-color:var(--vt-accent); color:var(--vt-accent)">
          {(config?.riot_id?.[0] ?? '?').toUpperCase()}
        </div>
        <div>
          {#if config?.riot_id}
            <div class="name">{config.riot_id}<span class="tag">#{config.riot_tag}</span></div>
            <div class="region">{config.riot_region.toUpperCase()}</div>
          {:else}
            <div class="name muted">No Riot ID set</div>
            <a href="/dashboard/config" class="setup-link">Set up in Config →</a>
          {/if}
        </div>
      </div>
    </Card>

    {#if matches.length > 0}
      <div class="stats-row">
        <Card padding="var(--vt-space-4)">
          <StatCard value="{winRate}%" label="Win Rate ({matches.length} games)" color="var(--vt-green)" />
        </Card>
        <Card padding="var(--vt-space-4)">
          <StatCard value="{wins}W {losses}L" label="Record" />
        </Card>
        <Card padding="var(--vt-space-4)">
          <StatCard value="{avgKda}" label="Avg KDA" color="var(--vt-yellow)" />
        </Card>
        <Card padding="var(--vt-space-4)">
          <StatCard value="—" label="HS% (3B)" color="var(--vt-accent)" />
        </Card>
      </div>

      <div class="history-header">
        <h2>Match History</h2>
        <span class="count">{matches.length} games</span>
      </div>

      <div class="match-list">
        {#each matches as m (m.match_id)}
          {@const portrait = agentPortraitUrl(m.agent)}
          {@const color = agentColor(m.agent)}
          <div class="match-row" class:win={m.outcome === 'win'} class:loss={m.outcome === 'loss'}>
            <div class="agent-icon" style="background:{color}22">
              {#if portrait}
                <img src={portrait} alt={m.agent} width="24" height="24" loading="lazy" />
              {:else}
                <span style="color:{color}">{m.agent.slice(0, 2).toUpperCase()}</span>
              {/if}
            </div>
            <span class="outcome-dot" class:win-dot={m.outcome === 'win'} class:loss-dot={m.outcome === 'loss'}></span>
            <span class="map">{m.map}</span>
            <span class="agent-name muted">{m.agent}</span>
            <span class="kda">{m.kills}/{m.deaths}/{m.assists}</span>
            <span class="date muted">{formatDate(m.played_at)}</span>
          </div>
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
  .page { display: flex; flex-direction: column; gap: var(--vt-space-4); max-width: 960px; }

  .identity { display: flex; align-items: center; gap: var(--vt-space-4); }
  .avatar {
    width: 48px; height: 48px;
    border-radius: 50%;
    border: 2px solid;
    background: rgba(255,70,85,0.08);
    display: flex; align-items: center; justify-content: center;
    font-size: 20px; font-weight: 800;
    flex-shrink: 0;
  }
  .name { font-size: 18px; font-weight: 700; }
  .tag { font-size: 14px; color: var(--vt-text-muted); font-weight: 400; }
  .region { font-size: 11px; color: var(--vt-text-muted); text-transform: uppercase; letter-spacing: 0.06em; margin-top: 2px; }
  .setup-link { font-size: 13px; color: var(--vt-accent); text-decoration: none; }
  .setup-link:hover { text-decoration: underline; }

  .stats-row { display: grid; grid-template-columns: repeat(4, 1fr); gap: var(--vt-space-3); }

  .history-header { display: flex; align-items: baseline; gap: var(--vt-space-3); margin-top: var(--vt-space-2); }
  h2 { font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.1em; color: var(--vt-text-muted); }
  .count { font-size: 12px; color: var(--vt-text-muted); }

  .match-list { display: flex; flex-direction: column; gap: 2px; }

  .match-row {
    display: flex;
    align-items: center;
    gap: var(--vt-space-3);
    padding: var(--vt-space-2) var(--vt-space-3);
    border-radius: var(--vt-radius);
    background: var(--vt-bg-1);
    border: 1px solid var(--vt-border);
    border-left: 3px solid transparent;
    font-size: 13px;
    transition: background 0.1s;
  }
  .match-row:hover { background: var(--vt-bg-2); }
  .match-row.win { border-left-color: var(--vt-green); }
  .match-row.loss { border-left-color: var(--vt-red); }

  .agent-icon {
    width: 30px; height: 30px;
    border-radius: 50%;
    display: flex; align-items: center; justify-content: center;
    font-size: 10px; font-weight: 700;
    flex-shrink: 0; overflow: hidden;
  }
  .agent-icon img { width: 100%; height: 100%; object-fit: cover; border-radius: 50%; }

  .outcome-dot {
    width: 8px; height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
  }
  .win-dot { background: var(--vt-green); }
  .loss-dot { background: var(--vt-red); }

  .map { font-weight: 600; flex: 1; }
  .agent-name { font-size: 12px; min-width: 80px; }
  .kda { font-variant-numeric: tabular-nums; font-weight: 600; min-width: 80px; text-align: right; }
  .date { font-size: 12px; min-width: 60px; text-align: right; }
  .muted { color: var(--vt-text-muted); }
  .center { text-align: center; }
</style>
```

- [ ] **Step 2: Verify svelte-check**

```bash
pnpm check
```

Expected: 0 errors.

- [ ] **Step 3: Visual verification**

```bash
pnpm tauri dev
```

Navigate to Profile tab. Verify: identity card, 4-column stat row, match history list with agent icons and colored left border.

- [ ] **Step 4: Commit**

```bash
git add src/routes/dashboard/profile/+page.svelte
git commit -m "feat(3a): Profile tab — identity, stats, full match history with agent portraits"
```

---

### Task 9: Config tab

**Files:** `src/routes/dashboard/config/+page.svelte`

- [ ] **Step 1: Create Config/+page.svelte**

Create `src/routes/dashboard/config/+page.svelte`:

```svelte
<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import Card from '$lib/components/Card.svelte';
  import Toggle from '$lib/components/Toggle.svelte';

  interface UserConfig {
    riot_id: string;
    riot_tag: string;
    riot_region: string;
    henrik_api_key: string;
    riot_api_key: string;
  }

  let config: UserConfig | null = $state(null);
  let saving = $state(false);
  let saved = $state(false);
  let autoSurface = $state(true);

  const PLUGINS = [
    { key: 'economy',    label: 'Economy Advisor', desc: 'Team buy recommendations at buy phase' },
    { key: 'ghost',      label: 'Ghost Round',      desc: 'Nudge after 3+ first deaths on same site' },
    { key: 'callouts',   label: 'Map Callouts',     desc: 'Hold Alt to show callout labels' },
    { key: 'ally_ranks', label: 'Ally Ranks',       desc: 'Show ally ranks during agent select' },
  ];

  let pluginEnabled: Record<string, boolean> = $state(
    Object.fromEntries(PLUGINS.map((p) => [p.key, true]))
  );

  onMount(async () => {
    try {
      config = await invoke<UserConfig>('get_config');
    } catch (e) {
      console.error('Failed to load config:', e);
    }
    autoSurface = localStorage.getItem('vt-auto-surface') !== 'false';
  });

  async function save() {
    if (!config) return;
    saving = true;
    try {
      await invoke('set_config', { config });
      saved = true;
      setTimeout(() => (saved = false), 2000);
    } catch (e) {
      console.error('Failed to save config:', e);
    } finally {
      saving = false;
    }
  }

  function setAutoSurface(v: boolean) {
    autoSurface = v;
    localStorage.setItem('vt-auto-surface', String(v));
  }
</script>

<div class="page">
  <section>
    <h2>Account</h2>
    {#if config}
      <Card padding="var(--vt-space-4) var(--vt-space-5)">
        <div class="form">
          <div class="field-row">
            <div class="field">
              <label for="riot-id">Riot ID</label>
              <input id="riot-id" type="text" bind:value={config.riot_id} placeholder="YourName" />
            </div>
            <div class="field field-sm">
              <label for="riot-tag">Tag</label>
              <input id="riot-tag" type="text" bind:value={config.riot_tag} placeholder="NA1" />
            </div>
          </div>
          <div class="field">
            <label for="region">Region</label>
            <select id="region" bind:value={config.riot_region}>
              <option value="na">NA</option>
              <option value="eu">EU</option>
              <option value="ap">AP</option>
              <option value="kr">KR</option>
              <option value="latam">LATAM</option>
              <option value="br">BR</option>
            </select>
          </div>
          <div class="field">
            <label for="henrik-key">
              Henrik API Key <span class="muted">(optional — raises rate limits)</span>
            </label>
            <input id="henrik-key" type="password" bind:value={config.henrik_api_key} placeholder="hdev-…" />
          </div>
          <div class="save-row">
            <button class="save-btn" onclick={save} disabled={saving}>
              {saving ? 'Saving…' : saved ? 'Saved ✓' : 'Save'}
            </button>
          </div>
        </div>
      </Card>
    {:else}
      <p class="muted">Loading…</p>
    {/if}
  </section>

  <section>
    <h2>Overlay Plugins</h2>
    <div class="plugin-list">
      {#each PLUGINS as plugin (plugin.key)}
        <Card padding="var(--vt-space-3) var(--vt-space-4)">
          <div class="plugin-row">
            <div>
              <div class="plugin-name">{plugin.label}</div>
              <div class="plugin-desc muted">{plugin.desc}</div>
            </div>
            <Toggle
              checked={pluginEnabled[plugin.key]}
              onchange={(v) => (pluginEnabled[plugin.key] = v)}
            />
          </div>
        </Card>
      {/each}
    </div>
  </section>

  <section>
    <h2>Behavior</h2>
    <Card padding="var(--vt-space-3) var(--vt-space-4)">
      <div class="plugin-row">
        <div>
          <div class="plugin-name">Auto-surface</div>
          <div class="plugin-desc muted">Show window automatically at agent select and post-game</div>
        </div>
        <Toggle checked={autoSurface} onchange={setAutoSurface} />
      </div>
    </Card>
  </section>
</div>

<style>
  .page { display: flex; flex-direction: column; gap: var(--vt-space-5); max-width: 720px; }

  h2 {
    font-size: 11px; font-weight: 700;
    text-transform: uppercase; letter-spacing: 0.1em;
    color: var(--vt-text-muted);
    margin-bottom: var(--vt-space-3);
  }

  .form { display: flex; flex-direction: column; gap: var(--vt-space-3); }
  .field-row { display: grid; grid-template-columns: 1fr 120px; gap: var(--vt-space-3); }
  .field { display: flex; flex-direction: column; gap: var(--vt-space-1); }

  label { font-size: 12px; font-weight: 600; color: var(--vt-text-muted); }

  input, select {
    background: var(--vt-bg-3);
    border: 1px solid var(--vt-border);
    border-radius: var(--vt-radius);
    color: var(--vt-text);
    font-family: var(--vt-font);
    font-size: 13px;
    padding: var(--vt-space-2) var(--vt-space-3);
    outline: none;
    transition: border-color 0.15s;
  }
  input:focus, select:focus { border-color: var(--vt-accent); }

  .save-row { display: flex; justify-content: flex-end; }
  .save-btn {
    background: var(--vt-accent); color: white;
    border: none; border-radius: var(--vt-radius);
    font-size: 13px; font-weight: 700;
    padding: var(--vt-space-2) var(--vt-space-5);
    cursor: pointer; transition: opacity 0.15s;
  }
  .save-btn:hover:not(:disabled) { opacity: 0.85; }
  .save-btn:disabled { opacity: 0.6; cursor: default; }

  .plugin-list { display: flex; flex-direction: column; gap: var(--vt-space-2); }
  .plugin-row { display: flex; align-items: center; justify-content: space-between; gap: var(--vt-space-4); }
  .plugin-name { font-size: 14px; font-weight: 600; }
  .plugin-desc { font-size: 12px; margin-top: 2px; }

  .muted { color: var(--vt-text-muted); }
</style>
```

- [ ] **Step 2: Verify svelte-check**

```bash
pnpm check
```

Expected: 0 errors.

- [ ] **Step 3: Commit**

```bash
git add src/routes/dashboard/config/+page.svelte
git commit -m "feat(3a): Config tab — account, plugin toggles, auto-surface toggle"
```

---

### Task 10: Restyle Live tab

**Files:** `src/routes/dashboard/live/+page.svelte`

- [ ] **Step 1: Add agent utility import to script block**

In `src/routes/dashboard/live/+page.svelte`, add to the top of the `<script>` block:

```ts
import { agentPortraitUrl, agentColor } from '$lib/utils/agent';
```

- [ ] **Step 2: Replace player card template — attack side**

In `src/routes/dashboard/live/+page.svelte`, replace the attack player loop (the `{#each attackPlayers ...}` block) with:

```svelte
{#each attackPlayers as p (p.riot_id)}
  {@const portrait = agentPortraitUrl(p.agent)}
  {@const color = agentColor(p.agent)}
  <div class="player-card {p.is_self ? 'self' : ''}">
    <div class="card-top">
      <div class="agent-icon" style="background:{color}22">
        {#if portrait}
          <img src={portrait} alt={p.agent} width="32" height="32" loading="lazy" />
        {:else}
          <span style="color:{color}">{p.agent.slice(0, 2).toUpperCase()}</span>
        {/if}
      </div>
      <div class="card-identity">
        <div class="cname">{displayName(p.riot_id)}</div>
        <div class="agent-label">{p.agent || '—'}</div>
      </div>
    </div>
    {#if p.stats_available}
      <div class="rank-row">
        <Badge rank={p.rank} />
        {#if p.peak_rank !== p.rank}<span class="peak">↑ {p.peak_rank}</span>{/if}
      </div>
      <div class="stats-row">
        <span class="stat">WR <b>{pct(p.win_rate)}</b></span>
        <span class="sep">·</span>
        <span class="stat">KDA <b>{p.avg_kda.toFixed(2)}</b></span>
      </div>
      {#if p.top_agents.length > 0}
        <div class="agents-row">
          {#each p.top_agents as a}<span class="agent-chip">{a}</span>{/each}
        </div>
      {/if}
    {:else}
      <span class="unavail">Stats unavailable</span>
    {/if}
  </div>
{/each}
```

Apply the identical template for the defense loop (change `attackPlayers` to `defensePlayers`).

- [ ] **Step 3: Replace player-card styles in the `<style>` block**

In the `<style>` block, keep everything from `.page` through `.team-label { ... }` (inclusive). Remove every rule from `.team-label.attack` to the end of the file, then append:

```css
.player-card {
  background: var(--vt-bg-1);
  border: 1px solid var(--vt-border);
  border-radius: var(--vt-radius-lg);
  padding: var(--vt-space-3);
  display: flex; flex-direction: column; gap: var(--vt-space-2);
  transition: border-color 0.15s;
}
.player-card.self { border-color: var(--vt-accent); box-shadow: 0 0 0 1px var(--vt-accent); }

.card-top { display: flex; align-items: center; gap: var(--vt-space-2); }

.agent-icon {
  width: 36px; height: 36px;
  border-radius: 50%;
  display: flex; align-items: center; justify-content: center;
  font-size: 11px; font-weight: 700;
  flex-shrink: 0; overflow: hidden;
}
.agent-icon img { width: 100%; height: 100%; object-fit: cover; border-radius: 50%; }

.card-identity { min-width: 0; }
.cname { font-size: 14px; font-weight: 700; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.agent-label { font-size: 10px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.08em; color: var(--vt-text-muted); margin-top: 1px; }

.rank-row { display: flex; align-items: center; gap: var(--vt-space-2); }
.peak { font-size: 11px; color: var(--vt-text-muted); }

.stats-row { display: flex; align-items: center; gap: var(--vt-space-2); font-size: 12px; color: var(--vt-text-muted); }
.stat b { color: var(--vt-text); font-weight: 600; }
.sep { color: var(--vt-border); }

.agents-row { display: flex; flex-wrap: wrap; gap: 4px; }
.agent-chip { font-size: 10px; padding: 2px 6px; background: var(--vt-bg-3); border-radius: 999px; color: var(--vt-text-muted); }
.unavail { font-size: 12px; color: var(--vt-text-muted); font-style: italic; }

.team-label.attack { background: rgba(255,70,85,0.12); color: var(--vt-attack); }
.team-label.defense { background: rgba(79,195,247,0.12); color: var(--vt-defense); }
```

- [ ] **Step 4: Verify svelte-check**

```bash
pnpm check
```

Expected: 0 errors.

- [ ] **Step 5: Commit**

```bash
git add src/routes/dashboard/live/+page.svelte
git commit -m "feat(3a): restyle Live tab with agent portraits and updated token colors"
```

---

### Task 11: Stub tabs + route cleanup

**Files:** `src/routes/dashboard/match/+page.svelte`, `src/routes/dashboard/tools/+page.svelte`, and five redirect pages.

- [ ] **Step 1: Create Match tab stub**

Create `src/routes/dashboard/match/+page.svelte`:

```svelte
<div class="stub">
  <p class="icon">◈</p>
  <h2>Post-Match Stats</h2>
  <p>Damage report and ability efficiency arrive in Phase 3B.</p>
  <p class="small muted">Stats will appear here automatically after your next game.</p>
</div>

<style>
  .stub {
    display: flex; flex-direction: column; align-items: center;
    justify-content: center; gap: var(--vt-space-3);
    min-height: 300px; text-align: center;
  }
  .icon { font-size: 36px; color: var(--vt-text-muted); }
  h2 { font-size: 18px; font-weight: 700; }
  p { font-size: 14px; color: var(--vt-text-muted); }
  .small { font-size: 12px; }
  .muted { color: var(--vt-text-muted); }
</style>
```

- [ ] **Step 2: Create Tools tab stub**

Create `src/routes/dashboard/tools/+page.svelte`:

```svelte
<div class="stub">
  <p class="icon">⬡</p>
  <h2>Tools</h2>
  <p>Crosshair library and lineup loader arrive in Phase 3C.</p>
</div>

<style>
  .stub {
    display: flex; flex-direction: column; align-items: center;
    justify-content: center; gap: var(--vt-space-3);
    min-height: 300px; text-align: center;
  }
  .icon { font-size: 36px; color: var(--vt-text-muted); }
  h2 { font-size: 18px; font-weight: 700; }
  p { font-size: 14px; color: var(--vt-text-muted); }
</style>
```

- [ ] **Step 3: Update dashboard index to redirect to /dashboard/live**

Replace `src/routes/dashboard/+page.svelte`:

```svelte
<script lang="ts">
  import { goto } from '$app/navigation';
  import { onMount } from 'svelte';
  onMount(() => goto('/dashboard/live', { replaceState: true }));
</script>
```

- [ ] **Step 4: Add redirects for all old routes**

Replace `src/routes/dashboard/home/+page.svelte`:

```svelte
<script lang="ts">
  import { goto } from '$app/navigation';
  import { onMount } from 'svelte';
  onMount(() => goto('/dashboard/profile', { replaceState: true }));
</script>
```

Replace `src/routes/dashboard/history/+page.svelte`:

```svelte
<script lang="ts">
  import { goto } from '$app/navigation';
  import { onMount } from 'svelte';
  onMount(() => goto('/dashboard/profile', { replaceState: true }));
</script>
```

Replace `src/routes/dashboard/overlay/+page.svelte`:

```svelte
<script lang="ts">
  import { goto } from '$app/navigation';
  import { onMount } from 'svelte';
  onMount(() => goto('/dashboard/config', { replaceState: true }));
</script>
```

Replace `src/routes/dashboard/settings/+page.svelte`:

```svelte
<script lang="ts">
  import { goto } from '$app/navigation';
  import { onMount } from 'svelte';
  onMount(() => goto('/dashboard/config', { replaceState: true }));
</script>
```

Replace `src/routes/dashboard/shop/+page.svelte`:

```svelte
<script lang="ts">
  import { goto } from '$app/navigation';
  import { onMount } from 'svelte';
  onMount(() => goto('/dashboard/tools', { replaceState: true }));
</script>
```

- [ ] **Step 5: Final check — all three test suites pass**

```bash
pnpm check
```

Expected: 0 errors.

```bash
pnpm test
```

Expected: 15 Vitest tests pass.

```bash
cargo test --manifest-path src-tauri/Cargo.toml
```

Expected: 42 Rust tests pass.

- [ ] **Step 6: End-to-end visual verification**

```bash
pnpm tauri dev
```

Verify all of the following:
1. Dashboard opens to Live tab (not Home)
2. Phase bar shows "IDLE" with correct styling
3. Bottom nav: all 5 tabs clickable, correct active state per route
4. Live tab: player cards styled with agent icons, new Badge, attack/defense colors
5. Match tab: stub with correct styling
6. Profile tab: identity card, 4-stat row, match history with agent icons
7. Tools tab: stub
8. Config tab: account form + plugin toggles + auto-surface toggle
9. Old routes (`/dashboard/home`, `/dashboard/overlay`, etc.) redirect correctly
10. Pin button persists across page reloads (check localStorage)

- [ ] **Step 7: Commit**

```bash
git add src/routes/dashboard/match/+page.svelte src/routes/dashboard/tools/+page.svelte src/routes/dashboard/+page.svelte src/routes/dashboard/home/+page.svelte src/routes/dashboard/history/+page.svelte src/routes/dashboard/overlay/+page.svelte src/routes/dashboard/settings/+page.svelte src/routes/dashboard/shop/+page.svelte
git commit -m "feat(3a): stub Match/Tools tabs, redirect old routes, Phase 3A complete"
```

---

## Phase 3B and 3C

Plans for Phase 3B (post-match data, `record_match` wiring, `get_session_stats`, settings roundtrip verification) and Phase 3C (threat cards, lineup loader, crosshair library) are written after Phase 3A ships.

**Phase 3B prerequisites:** `map_detected` event added to `poller.rs` (emitted when map name is available in game data), `get_post_match_data` Rust command, `get_session_stats` Rust command.
