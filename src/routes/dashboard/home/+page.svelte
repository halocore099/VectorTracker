<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import Card from '$lib/components/Card.svelte';
  import StatCard from '$lib/components/StatCard.svelte';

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
  const winRate = $derived(matches.length > 0 ? Math.round((wins / matches.length) * 100) : 0);
  const avgKda = $derived(
    matches.length > 0
      ? (
          matches.reduce((sum, m) => sum + (m.kills + m.assists) / Math.max(m.deaths, 1), 0) /
          matches.length
        ).toFixed(2)
      : '—'
  );

  onMount(async () => {
    try {
      [config, matches] = await Promise.all([
        invoke<UserConfig>('get_config'),
        invoke<MatchRecord[]>('get_match_history', { limit: 20 }),
      ]);
    } catch (e) {
      console.error('Failed to load home data:', e);
    } finally {
      loading = false;
    }
  });
</script>

<div class="page">
  <h1>Home</h1>

  {#if loading}
    <p class="muted">Loading...</p>
  {:else}
    <Card padding="var(--vt-space-5)">
      <div class="profile">
        <div class="avatar">
          {(config?.riot_id?.[0] ?? '?').toUpperCase()}
        </div>
        <div class="identity">
          {#if config?.riot_id}
            <div class="name">{config.riot_id}<span class="tag">#{config.riot_tag}</span></div>
            <div class="region">{config.riot_region.toUpperCase()}</div>
          {:else}
            <div class="name muted">No Riot ID set</div>
            <a href="/dashboard/settings" class="setup-link">Set up in Settings →</a>
          {/if}
        </div>
      </div>
    </Card>

    {#if matches.length > 0}
      <div class="stats-row">
        <Card padding="var(--vt-space-4)">
          <StatCard value="{winRate}%" label="Win Rate (last {matches.length})" color="var(--vt-green)" />
        </Card>
        <Card padding="var(--vt-space-4)">
          <StatCard value="{wins}W {losses}L" label="Record" />
        </Card>
        <Card padding="var(--vt-space-4)">
          <StatCard value="{avgKda}" label="Avg KDA" color="var(--vt-yellow)" />
        </Card>
      </div>

      <h2>Recent Matches</h2>
      <div class="match-list">
        {#each matches.slice(0, 5) as m}
          <Card padding="var(--vt-space-3) var(--vt-space-4)">
            <div class="match-row">
              <span class="outcome" class:win={m.outcome === 'win'} class:loss={m.outcome === 'loss'}>
                {m.outcome.toUpperCase()}
              </span>
              <span class="map">{m.map}</span>
              <span class="agent muted">{m.agent}</span>
              <span class="kda">{m.kills}/{m.deaths}/{m.assists}</span>
            </div>
          </Card>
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
  .page { display: flex; flex-direction: column; gap: var(--vt-space-4); max-width: 800px; }
  h1 { font-size: 22px; font-weight: 800; margin-bottom: var(--vt-space-2); }
  h2 { font-size: 15px; font-weight: 700; margin-top: var(--vt-space-2); }
  .muted { color: var(--vt-text-muted); }
  .center { text-align: center; }

  .profile { display: flex; align-items: center; gap: var(--vt-space-4); }
  .avatar {
    width: 52px; height: 52px;
    background: var(--vt-bg-3);
    border-radius: 50%;
    display: flex; align-items: center; justify-content: center;
    font-size: 22px; font-weight: 800; color: var(--vt-accent);
    flex-shrink: 0;
  }
  .name { font-size: 18px; font-weight: 700; }
  .tag { font-size: 14px; color: var(--vt-text-muted); font-weight: 400; }
  .region { font-size: 11px; color: var(--vt-text-muted); text-transform: uppercase; letter-spacing: 0.06em; margin-top: 2px; }
  .setup-link { font-size: 13px; color: var(--vt-accent); text-decoration: none; }
  .setup-link:hover { text-decoration: underline; }

  .stats-row { display: grid; grid-template-columns: repeat(3, 1fr); gap: var(--vt-space-3); }

  .match-list { display: flex; flex-direction: column; gap: var(--vt-space-2); }
  .match-row { display: flex; align-items: center; gap: var(--vt-space-4); font-size: 13px; }
  .outcome { font-weight: 700; font-size: 11px; letter-spacing: 0.05em; min-width: 32px; }
  .outcome.win { color: var(--vt-green); }
  .outcome.loss { color: var(--vt-red); }
  .map { font-weight: 600; flex: 1; }
  .agent { font-size: 12px; }
  .kda { font-variant-numeric: tabular-nums; font-weight: 600; margin-left: auto; }
</style>
