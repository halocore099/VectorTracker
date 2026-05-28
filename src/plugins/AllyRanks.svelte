<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, onDestroy } from 'svelte';
  import Badge from '$lib/components/Badge.svelte';

  type Phase = 'none' | 'agent_select' | 'buy_phase' | 'live_round' | 'post_game';

  interface PlayerStat {
    riot_id: string;
    agent: string;
    team: string;
    rank: string;
    peak_rank: string;
    win_rate: number;
    avg_kda: number;
    top_agents: string[];
    is_self: boolean;
    stats_available: boolean;
  }

  let phase = $state<Phase>('none');
  let allies = $state<PlayerStat[]>([]);
  let fetched = $state(false);
  let latestGameData: unknown = null;
  const unlistens: (() => void)[] = [];

  const visible = $derived(phase === 'agent_select' && allies.length > 0);

  async function fetchAllies() {
    if (!latestGameData || fetched) return;
    try {
      const result = await invoke<{ players: PlayerStat[] }>('get_live_match', {
        gameData: latestGameData,
      });
      const self = result.players.find((p) => p.is_self);
      const team = self?.team ?? result.players[0]?.team;
      allies = result.players.filter((p) => p.team === team);
      fetched = true;
    } catch {
      // API unavailable
    }
  }

  onMount(async () => {
    try {
      unlistens.push(
        await listen<Phase>('phase_change', (e) => {
          phase = e.payload;
          if (phase !== 'agent_select') {
            allies = [];
            fetched = false;
          }
        })
      );

      unlistens.push(
        await listen('game_data', (e) => {
          latestGameData = e.payload;
          if (phase === 'agent_select' && !fetched) {
            fetchAllies();
          }
        })
      );
    } catch {
      // dev browser
    }
  });

  onDestroy(() => unlistens.forEach((u) => u()));

  function displayName(riotId: string) {
    return riotId.split('#')[0];
  }

  function pct(n: number) {
    return `${Math.round(n * 100)}%`;
  }
</script>

{#if visible}
  <div class="panel interactive">
    <div class="header">ALLIES</div>
    <div class="list">
      {#each allies as p (p.riot_id)}
        <div class="row {p.is_self ? 'self' : ''}">
          <span class="name">{displayName(p.riot_id)}</span>
          {#if p.stats_available}
            <Badge rank={p.rank} />
            <span class="kda">{p.avg_kda.toFixed(1)} KDA</span>
            <span class="wr">{pct(p.win_rate)} WR</span>
          {:else}
            <span class="unknown">—</span>
          {/if}
        </div>
      {/each}
    </div>
  </div>
{/if}

<style>
  .panel {
    background: rgba(13, 13, 18, 0.85);
    backdrop-filter: blur(6px);
    border: 1px solid var(--vt-border);
    border-radius: var(--vt-radius-lg);
    padding: var(--vt-space-2) var(--vt-space-3);
    min-width: 220px;
    box-shadow: var(--vt-shadow-md);
  }

  .header {
    font-size: 9px;
    font-weight: 800;
    letter-spacing: 0.12em;
    color: var(--vt-text-muted);
    padding-bottom: var(--vt-space-1);
    border-bottom: 1px solid var(--vt-border);
    margin-bottom: var(--vt-space-2);
  }

  .list {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .row {
    display: flex;
    align-items: center;
    gap: var(--vt-space-2);
    font-size: 12px;
  }

  .row.self .name {
    color: var(--vt-accent);
  }

  .name {
    flex: 1;
    color: var(--vt-text);
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 90px;
  }

  .kda,
  .wr {
    font-size: 10px;
    color: var(--vt-text-muted);
    white-space: nowrap;
  }

  .unknown {
    color: var(--vt-text-muted);
    font-size: 12px;
  }
</style>
