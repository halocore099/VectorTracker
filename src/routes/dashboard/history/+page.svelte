<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import Card from '$lib/components/Card.svelte';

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

  let matches: MatchRecord[] = $state([]);
  let loading = $state(true);

  function formatDate(ts: number) {
    return new Date(ts * 1000).toLocaleDateString(undefined, {
      month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit',
    });
  }

  function formatDuration(secs: number) {
    const m = Math.floor(secs / 60);
    const s = secs % 60;
    return `${m}:${String(s).padStart(2, '0')}`;
  }

  onMount(async () => {
    try {
      matches = await invoke<MatchRecord[]>('get_match_history', { limit: 50 });
    } catch (e) {
      console.error(e);
    } finally {
      loading = false;
    }
  });
</script>

<div class="page">
  <h1>Match History</h1>

  {#if loading}
    <p class="muted">Loading...</p>
  {:else if matches.length === 0}
    <Card padding="var(--vt-space-6)">
      <p class="muted center">No matches recorded yet. Play a game and your history will appear here.</p>
    </Card>
  {:else}
    <div class="table-wrap">
      <div class="table-header">
        <span>Result</span>
        <span>Map</span>
        <span>Agent</span>
        <span>KDA</span>
        <span>Duration</span>
        <span>Date</span>
      </div>
      {#each matches as m}
        <Card padding="var(--vt-space-3) var(--vt-space-4)">
          <div class="row">
            <span class="outcome" class:win={m.outcome === 'win'} class:loss={m.outcome === 'loss'}>
              {m.outcome.toUpperCase()}
            </span>
            <span class="map">{m.map}</span>
            <span class="agent">{m.agent}</span>
            <span class="kda">{m.kills}/{m.deaths}/{m.assists}</span>
            <span class="duration muted">{formatDuration(m.duration_secs)}</span>
            <span class="date muted">{formatDate(m.played_at)}</span>
          </div>
        </Card>
      {/each}
    </div>
  {/if}
</div>

<style>
  .page { display: flex; flex-direction: column; gap: var(--vt-space-4); }
  h1 { font-size: 22px; font-weight: 800; margin-bottom: var(--vt-space-2); }
  .muted { color: var(--vt-text-muted); }
  .center { text-align: center; }

  .table-wrap { display: flex; flex-direction: column; gap: var(--vt-space-2); }

  .table-header {
    display: grid;
    grid-template-columns: 56px 1fr 1fr 80px 72px 140px;
    gap: var(--vt-space-4);
    padding: 0 var(--vt-space-4);
    font-size: 11px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--vt-text-muted);
  }

  .row {
    display: grid;
    grid-template-columns: 56px 1fr 1fr 80px 72px 140px;
    gap: var(--vt-space-4);
    align-items: center;
    font-size: 13px;
  }

  .outcome { font-weight: 700; font-size: 11px; letter-spacing: 0.05em; }
  .outcome.win { color: var(--vt-green); }
  .outcome.loss { color: var(--vt-red); }
  .map { font-weight: 600; }
  .kda { font-variant-numeric: tabular-nums; font-weight: 600; }
</style>
