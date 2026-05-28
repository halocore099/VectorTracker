# Phase 2A: Design System Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Establish a unified CSS token scale and Svelte 5 component library, then rebuild the existing overlay widgets using those components so everything shares a consistent visual language.

**Architecture:** Extend `app.css` with a full `--vt-*` token scale. Build six focused Svelte 5 components in `src/lib/components/`. Rebuild `EconomyAdvisor.svelte` and `GhostRound.svelte` using the new tokens. No Rust changes — frontend only.

**Tech Stack:** Svelte 5, SvelteKit, TypeScript, CSS custom properties. Verify with `pnpm check` after each task.

---

## File Map

```
src/
├── app.css                          MODIFY — add full token scale
└── lib/
    └── components/
        ├── Button.svelte            CREATE
        ├── Card.svelte              CREATE
        ├── Badge.svelte             CREATE — Valorant rank display
        ├── Toggle.svelte            CREATE — plugin on/off switch
        ├── StatCard.svelte          CREATE — single metric + label
        └── NavItem.svelte           CREATE — sidebar navigation item
src/plugins/
├── EconomyAdvisor.svelte            MODIFY — use new tokens
└── GhostRound.svelte                MODIFY — use new tokens
```

---

## Task 1: Extend CSS token scale

**Files:**
- Modify: `src/app.css`

- [ ] **Step 1: Replace `src/app.css` with the extended token set**

Full file content — replaces the current 5-token version:

```css
:root {
  /* Overlay widget background (semi-transparent — used by overlay widgets only) */
  --vt-bg: rgba(0, 0, 0, 0.75);

  /* Dashboard backgrounds (opaque — used by dashboard window) */
  --vt-bg-0: #0f0f17;
  --vt-bg-1: #14141f;
  --vt-bg-2: #1a1a2e;
  --vt-bg-3: #222236;

  /* Text */
  --vt-text: #ece8e1;
  --vt-text-muted: rgba(236, 232, 225, 0.55);

  /* Brand + status */
  --vt-accent: #ff4655;
  --vt-green: #4ade80;
  --vt-yellow: #facc15;
  --vt-orange: #fb923c;
  --vt-red: #f87171;

  /* Surface */
  --vt-border: rgba(255, 255, 255, 0.08);
  --vt-radius: 4px;
  --vt-radius-lg: 8px;

  /* Typography */
  --vt-font: 'Inter', system-ui, sans-serif;

  /* Spacing (4px grid) */
  --vt-space-1: 4px;
  --vt-space-2: 8px;
  --vt-space-3: 12px;
  --vt-space-4: 16px;
  --vt-space-5: 20px;
  --vt-space-6: 24px;

  /* Elevation */
  --vt-shadow-sm: 0 1px 3px rgba(0, 0, 0, 0.4);
  --vt-shadow-md: 0 4px 12px rgba(0, 0, 0, 0.5);
}

html { background: transparent; }

* { box-sizing: border-box; margin: 0; padding: 0; }

body {
  background: transparent;
  overflow: hidden;
  font-family: var(--vt-font);
  color: var(--vt-text);
  pointer-events: none;
}

/* Elements that need clicks re-enable pointer-events locally */
.interactive { pointer-events: auto; }
```

- [ ] **Step 2: Run TypeScript check**

```bash
cd /home/navitank/Documents/Code/VectorTracker && pnpm check
```

Expected: 0 errors (same 3 pre-existing warnings).

- [ ] **Step 3: Commit**

```bash
git add src/app.css
git commit -m "feat: extend CSS token scale for design system"
```

---

## Task 2: Button component

**Files:**
- Create: `src/lib/components/Button.svelte`

- [ ] **Step 1: Create `src/lib/components/Button.svelte`**

```svelte
<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    variant?: 'primary' | 'secondary' | 'ghost';
    size?: 'sm' | 'md';
    disabled?: boolean;
    type?: 'button' | 'submit';
    onclick?: (e: MouseEvent) => void;
    children?: Snippet;
  }

  let {
    variant = 'primary',
    size = 'md',
    disabled = false,
    type = 'button',
    onclick,
    children,
  }: Props = $props();
</script>

<button class="btn btn-{variant} btn-{size}" {type} {disabled} {onclick}>
  {@render children?.()}
</button>

<style>
  .btn {
    border: none;
    border-radius: var(--vt-radius);
    cursor: pointer;
    font-family: var(--vt-font);
    font-weight: 600;
    letter-spacing: 0.02em;
    transition: opacity 0.15s, background 0.15s, border-color 0.15s;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--vt-space-1);
    white-space: nowrap;
  }
  .btn:disabled { opacity: 0.4; cursor: not-allowed; }

  .btn-sm { padding: 4px 10px; font-size: 12px; }
  .btn-md { padding: 7px 16px; font-size: 13px; }

  .btn-primary { background: var(--vt-accent); color: #fff; }
  .btn-primary:hover:not(:disabled) { opacity: 0.85; }

  .btn-secondary {
    background: var(--vt-bg-3);
    color: var(--vt-text);
    border: 1px solid var(--vt-border);
  }
  .btn-secondary:hover:not(:disabled) { border-color: rgba(255, 255, 255, 0.2); }

  .btn-ghost { background: transparent; color: var(--vt-text); }
  .btn-ghost:hover:not(:disabled) { background: var(--vt-bg-3); }
</style>
```

- [ ] **Step 2: Run TypeScript check**

```bash
cd /home/navitank/Documents/Code/VectorTracker && pnpm check
```

Expected: 0 errors.

- [ ] **Step 3: Commit**

```bash
git add src/lib/components/Button.svelte
git commit -m "feat: Button component with primary/secondary/ghost variants"
```

---

## Task 3: Card component

**Files:**
- Create: `src/lib/components/Card.svelte`

- [ ] **Step 1: Create `src/lib/components/Card.svelte`**

```svelte
<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    padding?: string;
    class?: string;
    children?: Snippet;
  }

  let { padding = 'var(--vt-space-4)', class: cls = '', children }: Props = $props();
</script>

<div class="card {cls}" style="padding:{padding}">
  {@render children?.()}
</div>

<style>
  .card {
    background: var(--vt-bg-2);
    border: 1px solid var(--vt-border);
    border-radius: var(--vt-radius-lg);
    box-shadow: var(--vt-shadow-sm);
  }
</style>
```

- [ ] **Step 2: Run TypeScript check**

```bash
cd /home/navitank/Documents/Code/VectorTracker && pnpm check
```

Expected: 0 errors.

- [ ] **Step 3: Commit**

```bash
git add src/lib/components/Card.svelte
git commit -m "feat: Card surface component"
```

---

## Task 4: Badge component (Valorant rank)

**Files:**
- Create: `src/lib/components/Badge.svelte`

- [ ] **Step 1: Create `src/lib/components/Badge.svelte`**

```svelte
<script lang="ts">
  interface Props {
    rank: string;
  }

  let { rank }: Props = $props();

  const TIER_COLORS: Record<string, string> = {
    Iron: '#8b7355',
    Bronze: '#a0522d',
    Silver: '#9aa0b0',
    Gold: '#facc15',
    Platinum: '#4dd1e7',
    Diamond: '#b47fef',
    Ascendant: '#4ade80',
    Immortal: '#f87171',
    Radiant: '#ffe566',
    Unranked: '#555566',
  };

  const tier = $derived(
    Object.keys(TIER_COLORS).find((t) => rank.startsWith(t)) ?? 'Unranked'
  );
  const color = $derived(TIER_COLORS[tier]);
</script>

<span class="badge" style="color:{color}; border-color:{color}33">{rank || 'Unranked'}</span>

<style>
  .badge {
    display: inline-block;
    padding: 2px 7px;
    border: 1px solid;
    border-radius: 3px;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.03em;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
</style>
```

- [ ] **Step 2: Run TypeScript check**

```bash
cd /home/navitank/Documents/Code/VectorTracker && pnpm check
```

Expected: 0 errors.

- [ ] **Step 3: Commit**

```bash
git add src/lib/components/Badge.svelte
git commit -m "feat: Badge component for Valorant rank display"
```

---

## Task 5: Toggle component

**Files:**
- Create: `src/lib/components/Toggle.svelte`

- [ ] **Step 1: Create `src/lib/components/Toggle.svelte`**

```svelte
<script lang="ts">
  interface Props {
    checked?: boolean;
    label?: string;
    onchange?: (value: boolean) => void;
  }

  let { checked = $bindable(false), label, onchange }: Props = $props();

  function handle() {
    checked = !checked;
    onchange?.(checked);
  }
</script>

<label class="toggle-wrap interactive">
  <span
    class="track"
    class:on={checked}
    onclick={handle}
    onkeydown={(e) => e.key === 'Enter' && handle()}
    role="switch"
    aria-checked={checked}
    tabindex="0"
  >
    <span class="knob"></span>
  </span>
  {#if label}<span class="label">{label}</span>{/if}
</label>

<style>
  .toggle-wrap {
    display: inline-flex;
    align-items: center;
    gap: var(--vt-space-2);
    cursor: pointer;
    user-select: none;
  }

  .track {
    width: 36px;
    height: 20px;
    background: var(--vt-bg-3);
    border: 1px solid var(--vt-border);
    border-radius: 10px;
    position: relative;
    transition: background 0.2s, border-color 0.2s;
    flex-shrink: 0;
    outline: none;
  }
  .track:focus-visible { outline: 2px solid var(--vt-accent); outline-offset: 2px; }
  .track.on { background: var(--vt-accent); border-color: var(--vt-accent); }

  .knob {
    position: absolute;
    top: 2px;
    left: 2px;
    width: 14px;
    height: 14px;
    background: #fff;
    border-radius: 50%;
    transition: left 0.2s;
    box-shadow: var(--vt-shadow-sm);
  }
  .track.on .knob { left: 18px; }

  .label { font-size: 13px; color: var(--vt-text); }
</style>
```

- [ ] **Step 2: Run TypeScript check**

```bash
cd /home/navitank/Documents/Code/VectorTracker && pnpm check
```

Expected: 0 errors.

- [ ] **Step 3: Commit**

```bash
git add src/lib/components/Toggle.svelte
git commit -m "feat: Toggle component with accessible keyboard support"
```

---

## Task 6: StatCard + NavItem components

**Files:**
- Create: `src/lib/components/StatCard.svelte`
- Create: `src/lib/components/NavItem.svelte`

- [ ] **Step 1: Create `src/lib/components/StatCard.svelte`**

```svelte
<script lang="ts">
  interface Props {
    value: string;
    label: string;
    color?: string;
  }

  let { value, label, color = 'var(--vt-text)' }: Props = $props();
</script>

<div class="stat-card">
  <div class="value" style="color:{color}">{value}</div>
  <div class="label">{label}</div>
</div>

<style>
  .stat-card { display: flex; flex-direction: column; gap: 2px; }
  .value { font-size: 22px; font-weight: 700; font-variant-numeric: tabular-nums; line-height: 1; }
  .label {
    font-size: 11px;
    color: var(--vt-text-muted);
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
</style>
```

- [ ] **Step 2: Create `src/lib/components/NavItem.svelte`**

```svelte
<script lang="ts">
  interface Props {
    href: string;
    label: string;
    icon: string;
    active?: boolean;
    badge?: string;
    collapsed?: boolean;
  }

  let { href, label, icon, active = false, badge, collapsed = false }: Props = $props();
</script>

<a {href} class="nav-item interactive" class:active class:collapsed title={collapsed ? label : undefined}>
  <span class="icon">{icon}</span>
  {#if !collapsed}
    <span class="label">{label}</span>
    {#if badge}<span class="badge">{badge}</span>{/if}
  {/if}
</a>

<style>
  .nav-item {
    display: flex;
    align-items: center;
    gap: var(--vt-space-3);
    padding: var(--vt-space-2) var(--vt-space-3);
    border-radius: var(--vt-radius);
    text-decoration: none;
    color: var(--vt-text-muted);
    font-size: 13px;
    font-weight: 500;
    transition: background 0.15s, color 0.15s;
    position: relative;
  }
  .nav-item:hover { background: var(--vt-bg-3); color: var(--vt-text); }
  .nav-item.active { background: var(--vt-bg-3); color: var(--vt-text); }
  .nav-item.active::before {
    content: '';
    position: absolute;
    left: 0;
    top: 50%;
    transform: translateY(-50%);
    width: 3px;
    height: 18px;
    background: var(--vt-accent);
    border-radius: 0 2px 2px 0;
  }
  .nav-item.collapsed { justify-content: center; padding: var(--vt-space-2); }

  .icon { font-size: 16px; width: 20px; text-align: center; flex-shrink: 0; }
  .label { flex: 1; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }

  .badge {
    font-size: 10px;
    background: var(--vt-accent);
    color: #fff;
    padding: 1px 5px;
    border-radius: 10px;
    font-weight: 700;
  }
</style>
```

- [ ] **Step 3: Run TypeScript check**

```bash
cd /home/navitank/Documents/Code/VectorTracker && pnpm check
```

Expected: 0 errors.

- [ ] **Step 4: Commit**

```bash
git add src/lib/components/StatCard.svelte src/lib/components/NavItem.svelte
git commit -m "feat: StatCard and NavItem components"
```

---

## Task 7: Rebuild EconomyAdvisor with new design system

**Files:**
- Modify: `src/plugins/EconomyAdvisor.svelte`

- [ ] **Step 1: Replace `src/plugins/EconomyAdvisor.svelte`**

Full file (keeps all existing Tauri event logic, updates visual layer):

```svelte
<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { onMount, onDestroy } from 'svelte';

  interface EconState {
    recommendation: 'FullBuy' | 'HalfBuy' | 'Save' | 'Eco';
    can_full_buy_next: boolean;
    ally_credits: number[];
  }

  let state: EconState | null = $state(null);
  let visible = $state(false);
  let unlistenPhase: (() => void) | null = null;
  let unlistenData: (() => void) | null = null;

  const REC_COLORS: Record<string, string> = {
    FullBuy: 'var(--vt-green)',
    HalfBuy: 'var(--vt-yellow)',
    Save: 'var(--vt-orange)',
    Eco: 'var(--vt-red)',
  };

  const REC_LABELS: Record<string, string> = {
    FullBuy: 'Full Buy',
    HalfBuy: 'Half Buy',
    Save: 'Save',
    Eco: 'Eco',
  };

  function creditColor(c: number): string {
    return c >= 3900 ? 'var(--vt-green)' : c >= 2500 ? 'var(--vt-yellow)' : 'var(--vt-red)';
  }

  onMount(async () => {
    unlistenPhase = await listen<string>('phase_change', (e) => {
      visible = e.payload === 'buy_phase';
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
      const recommendation =
        avg >= 3900 ? 'FullBuy'
        : avg >= 2500 ? 'HalfBuy'
        : avg >= 1500 ? 'Save'
        : 'Eco';
      const myCredits: number = e.payload?.activePlayer?.remainingMoney ?? 0;

      state = {
        recommendation: recommendation as EconState['recommendation'],
        can_full_buy_next: myCredits + 3000 >= 3900,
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
  <div class="economy-advisor interactive">
    <div class="header">
      <span class="label">ECONOMY</span>
      <span class="rec" style="color:{REC_COLORS[state.recommendation]}">
        {REC_LABELS[state.recommendation]}
      </span>
    </div>

    {#if state.can_full_buy_next}
      <div class="hint">Full buy available next round</div>
    {/if}

    <div class="divider"></div>

    <div class="credits">
      {#each state.ally_credits as c}
        <span class="credit" style="color:{creditColor(c)}">{c.toLocaleString()}</span>
      {/each}
    </div>
  </div>
{/if}

<style>
  .economy-advisor {
    position: absolute;
    bottom: 120px;
    left: 20px;
    background: var(--vt-bg);
    border: 1px solid var(--vt-border);
    border-radius: var(--vt-radius-lg);
    padding: var(--vt-space-3) var(--vt-space-3);
    min-width: 170px;
    font-size: 13px;
    backdrop-filter: blur(4px);
    box-shadow: var(--vt-shadow-md);
  }

  .header {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    margin-bottom: var(--vt-space-1);
  }

  .label {
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.08em;
    color: var(--vt-text-muted);
    text-transform: uppercase;
  }

  .rec {
    font-size: 15px;
    font-weight: 800;
    letter-spacing: 0.02em;
  }

  .hint {
    font-size: 11px;
    color: var(--vt-text-muted);
    margin-bottom: var(--vt-space-1);
  }

  .divider {
    height: 1px;
    background: var(--vt-border);
    margin: var(--vt-space-2) 0;
  }

  .credits {
    display: flex;
    gap: var(--vt-space-2);
    flex-wrap: wrap;
    font-variant-numeric: tabular-nums;
    font-size: 12px;
    font-weight: 600;
  }
</style>
```

- [ ] **Step 2: Run TypeScript check**

```bash
cd /home/navitank/Documents/Code/VectorTracker && pnpm check
```

Expected: 0 errors.

- [ ] **Step 3: Commit**

```bash
git add src/plugins/EconomyAdvisor.svelte
git commit -m "refactor: EconomyAdvisor uses design system tokens"
```

---

## Task 8: Rebuild GhostRound with new design system

**Files:**
- Modify: `src/plugins/GhostRound.svelte`

- [ ] **Step 1: Replace `src/plugins/GhostRound.svelte`**

```svelte
<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { onMount, onDestroy } from 'svelte';

  let nudgeSite: string | null = $state(null);
  let timer: ReturnType<typeof setTimeout> | null = null;
  let unlistens: (() => void)[] = [];

  onMount(() => {
    listen<string>('ghost_round_nudge', (e) => {
      nudgeSite = e.payload;
      if (timer) clearTimeout(timer);
      timer = setTimeout(() => { nudgeSite = null; }, 8000);
    }).then((u) => unlistens.push(u));

    listen<string>('phase_change', (e) => {
      if (e.payload === 'live_round') nudgeSite = null;
    }).then((u) => unlistens.push(u));
  });

  onDestroy(() => {
    unlistens.forEach((u) => u());
    if (timer) clearTimeout(timer);
  });
</script>

{#if nudgeSite}
  <div class="ghost-nudge">
    <span class="icon">⚠</span>
    <span>3+ first deaths at <strong>{nudgeSite}</strong> — try a different approach</span>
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
    border-radius: var(--vt-radius-lg);
    padding: var(--vt-space-2) var(--vt-space-4);
    font-size: 13px;
    color: var(--vt-text);
    pointer-events: none;
    white-space: nowrap;
    display: flex;
    align-items: center;
    gap: var(--vt-space-2);
    backdrop-filter: blur(4px);
    box-shadow: var(--vt-shadow-md);
    animation: slideUp 0.25s ease;
  }

  .icon { color: var(--vt-accent); font-size: 14px; }
  strong { color: var(--vt-accent); }

  @keyframes slideUp {
    from { opacity: 0; transform: translateX(-50%) translateY(6px); }
    to   { opacity: 1; transform: translateX(-50%) translateY(0); }
  }
</style>
```

- [ ] **Step 2: Run TypeScript check**

```bash
cd /home/navitank/Documents/Code/VectorTracker && pnpm check
```

Expected: 0 errors.

- [ ] **Step 3: Run all Rust tests to confirm nothing regressed**

```bash
cd /home/navitank/Documents/Code/VectorTracker/src-tauri && cargo test
```

Expected: 32 tests pass.

- [ ] **Step 4: Commit**

```bash
git add src/plugins/GhostRound.svelte
git commit -m "refactor: GhostRound uses design system tokens"
```

---

Phase 2A complete. The design system is live, all overlay widgets use the new tokens, and the component library is ready for the dashboard (Phase 2B).
