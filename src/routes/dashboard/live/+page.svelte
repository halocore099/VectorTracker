<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { onMount, onDestroy } from 'svelte';
  import Card from '$lib/components/Card.svelte';

  let inGame = $state(false);
  let unlisten: (() => void) | null = null;

  onMount(async () => {
    try {
      unlisten = await listen<string>('phase_change', (e) => {
        inGame = e.payload === 'agent_select' || e.payload === 'live_round';
      });
    } catch {
      // not in Tauri context (dev browser)
    }
  });

  onDestroy(() => unlisten?.());
</script>

<div class="page">
  <h1>Live Match</h1>

  {#if inGame}
    <Card padding="var(--vt-space-6)">
      <p class="muted center">Live match data loading... (Phase 2C)</p>
    </Card>
  {:else}
    <Card padding="var(--vt-space-6)">
      <div class="idle">
        <div class="icon">◉</div>
        <p>Not in a match</p>
        <p class="small muted">Start a Valorant game and this tab will activate automatically.</p>
      </div>
    </Card>
  {/if}
</div>

<style>
  .page { display: flex; flex-direction: column; gap: var(--vt-space-4); max-width: 900px; }
  h1 { font-size: 22px; font-weight: 800; margin-bottom: var(--vt-space-2); }
  .muted { color: var(--vt-text-muted); }
  .center { text-align: center; }
  .idle { display: flex; flex-direction: column; align-items: center; gap: var(--vt-space-3); padding: var(--vt-space-4) 0; }
  .icon { font-size: 32px; color: var(--vt-text-muted); }
  .idle p { font-size: 16px; font-weight: 600; }
  .small { font-size: 13px; }
</style>
