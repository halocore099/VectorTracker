<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { onMount, onDestroy } from 'svelte';

  interface EconState {
    recommendation: 'FullBuy' | 'HalfBuy' | 'Save' | 'Eco';
    can_full_buy_next: boolean;
    ally_credits: number[];
  }

  let econ: EconState | null = $state(null);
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
      if (!visible) econ = null;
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

      econ = {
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

{#if visible && econ}
  <div class="economy-advisor interactive">
    <div class="header">
      <span class="label">ECONOMY</span>
      <span class="rec" style="color:{REC_COLORS[econ.recommendation]}">
        {REC_LABELS[econ.recommendation]}
      </span>
    </div>

    {#if econ.can_full_buy_next}
      <div class="hint">Full buy available next round</div>
    {/if}

    <div class="divider"></div>

    <div class="credits">
      {#each econ.ally_credits as c}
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
