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
