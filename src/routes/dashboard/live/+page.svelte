<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, onDestroy } from 'svelte';
  import Card from '$lib/components/Card.svelte';
  import Badge from '$lib/components/Badge.svelte';
  import { agentPortraitUrl, agentColor } from '$lib/utils/agent';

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

  const REFETCH_INTERVAL = 60_000;

  let phase = $state<Phase>('none');
  let players = $state<PlayerStat[]>([]);
  let loading = $state(false);
  let lastFetchAt = 0;
  let latestGameData: unknown = null;
  const unlistens: (() => void)[] = [];

  async function fetchLiveMatch() {
    if (!latestGameData || loading) return;
    loading = true;
    try {
      const result = await invoke<{ players: PlayerStat[] }>('get_live_match', {
        gameData: latestGameData,
      });
      players = result.players;
      lastFetchAt = Date.now();
    } catch {
      // API unavailable
    } finally {
      loading = false;
    }
  }

  onMount(async () => {
    try {
      unlistens.push(
        await listen<Phase>('phase_change', (e) => {
          const prev = phase;
          phase = e.payload;
          if (phase === 'none' || phase === 'post_game') {
            players = [];
          } else if (prev !== phase) {
            fetchLiveMatch();
          }
        })
      );

      unlistens.push(
        await listen('game_data', (e) => {
          latestGameData = e.payload;
          if (phase !== 'none' && phase !== 'post_game') {
            if (players.length === 0 || Date.now() - lastFetchAt > REFETCH_INTERVAL) {
              fetchLiveMatch();
            }
          }
        })
      );
    } catch {
      // dev browser — no Tauri
    }
  });

  onDestroy(() => unlistens.forEach((u) => u()));

  const attackPlayers = $derived(players.filter((p) => p.team === 'attack'));
  const defensePlayers = $derived(players.filter((p) => p.team === 'defense'));
  const inGame = $derived(phase !== 'none' && phase !== 'post_game');

  function displayName(riotId: string) {
    return riotId.split('#')[0];
  }

  function pct(n: number) {
    return `${Math.round(n * 100)}%`;
  }
</script>

<div class="page">
  <div class="header">
    <h1>Live Match</h1>
    {#if inGame}
      <span class="live-pill">
        <span class="pulse"></span>LIVE
      </span>
    {/if}
    {#if loading}
      <span class="status-text">Fetching stats…</span>
    {/if}
  </div>

  {#if !inGame}
    <Card padding="var(--vt-space-6)">
      <div class="idle">
        <div class="icon">◉</div>
        <p>Not in a match</p>
        <p class="small muted">Start a Valorant game — this tab activates automatically.</p>
      </div>
    </Card>
  {:else if players.length === 0}
    <Card padding="var(--vt-space-6)">
      <p class="muted center">
        {loading ? 'Loading player stats…' : 'Waiting for player data…'}
      </p>
    </Card>
  {:else}
    <div class="grid">
      <!-- Attack -->
      <div class="team-col">
        <div class="team-label attack">ATTACK</div>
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
      </div>

      <div class="divider"></div>

      <!-- Defense -->
      <div class="team-col">
        <div class="team-label defense">DEFENSE</div>
        {#each defensePlayers as p (p.riot_id)}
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
      </div>
    </div>
  {/if}
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: var(--vt-space-4);
    max-width: 960px;
  }

  .header {
    display: flex;
    align-items: center;
    gap: var(--vt-space-3);
  }

  h1 {
    font-size: 22px;
    font-weight: 800;
  }

  .live-pill {
    display: flex;
    align-items: center;
    gap: 6px;
    background: rgba(239, 68, 68, 0.15);
    color: var(--vt-red);
    border: 1px solid var(--vt-red);
    border-radius: 999px;
    padding: 2px 10px;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.08em;
  }

  .pulse {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--vt-red);
    animation: blink 1.2s ease-in-out infinite;
  }

  @keyframes blink {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.2; }
  }

  .status-text {
    font-size: 13px;
    color: var(--vt-text-muted);
  }

  .grid {
    display: grid;
    grid-template-columns: 1fr 1px 1fr;
    gap: var(--vt-space-4);
  }

  .divider {
    background: var(--vt-border);
    align-self: stretch;
  }

  .team-col {
    display: flex;
    flex-direction: column;
    gap: var(--vt-space-2);
  }

  .team-label {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.1em;
    padding: var(--vt-space-1) var(--vt-space-2);
    border-radius: var(--vt-radius);
    width: fit-content;
  }

  .team-label.attack { background: rgba(255,70,85,0.12); color: var(--vt-attack); }
  .team-label.defense { background: rgba(79,195,247,0.12); color: var(--vt-defense); }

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

  .idle {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--vt-space-3);
    padding: var(--vt-space-4) 0;
  }

  .icon {
    font-size: 32px;
    color: var(--vt-text-muted);
  }

  .idle p {
    font-size: 16px;
    font-weight: 600;
  }

  .muted {
    color: var(--vt-text-muted);
  }

  .center {
    text-align: center;
  }

  .small {
    font-size: 13px;
  }
</style>
