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

  const COLORS: Record<string, string> = {
    FullBuy: '#4ade80',
    HalfBuy: '#facc15',
    Save: '#fb923c',
    Eco: '#f87171',
  };

  function creditColor(c: number): string {
    return c >= 3900 ? '#4ade80' : c >= 2500 ? '#facc15' : '#f87171';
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
      const recommendation: EconState['recommendation'] =
        avg >= 3900 ? 'FullBuy'
        : avg >= 2500 ? 'HalfBuy'
        : avg >= 1500 ? 'Save'
        : 'Eco';
      const myCredits: number = e.payload?.activePlayer?.remainingMoney ?? 0;

      state = {
        recommendation,
        can_full_buy_next: myCredits + 3000 >= 3900, // save now + win next round income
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
    <div class="rec" style="color:{COLORS[state.recommendation]}">
      {state.recommendation.replace(/([A-Z])/g, ' $1').trim()}
    </div>
    {#if state.can_full_buy_next}
      <div class="hint">Full buy available next round</div>
    {/if}
    <div class="credits">
      {#each state.ally_credits as c}
        <span style="color:{creditColor(c)}">{c}</span>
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
    border-radius: var(--vt-radius);
    padding: 8px 12px;
    min-width: 160px;
    font-size: 13px;
  }
  .rec { font-weight: 700; font-size: 15px; margin-bottom: 4px; }
  .hint { color: var(--vt-text); opacity: 0.7; font-size: 11px; margin-bottom: 4px; }
  .credits { display: flex; gap: 6px; font-variant-numeric: tabular-nums; }
</style>
