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
