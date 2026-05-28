<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import ThemeEngine from '$lib/ThemeEngine.svelte';
  import LayoutEngine from '$lib/LayoutEngine.svelte';
  import EconomyAdvisor from '../plugins/EconomyAdvisor.svelte';
  import CalloutOverlay from '../plugins/CalloutOverlay.svelte';
  import GhostRound from '../plugins/GhostRound.svelte';
  import AllyRanks from '../plugins/AllyRanks.svelte';

  let activeTheme = $state('default');
  let previewMode = $state(false);

  onMount(async () => {
    try {
      const cfg = await invoke<{ active_theme: string; premium: boolean }>('get_config');
      activeTheme = cfg.active_theme;
    } catch {
      // keep default theme on error
    }
  });
</script>

<ThemeEngine theme={activeTheme} />

<main>
  <LayoutEngine {previewMode}>
    {#snippet children({ getPosition, startDrag })}
      <div
        style="position:absolute; left:{getPosition('economy').x}px; top:{getPosition('economy').y}px;"
        onmousedown={(e) => startDrag('economy', e)}
      >
        <EconomyAdvisor />
      </div>

      <div
        style="position:absolute; left:{getPosition('ghost').x}px; top:{getPosition('ghost').y}px;"
        onmousedown={(e) => startDrag('ghost', e)}
      >
        <GhostRound />
      </div>

      <div
        style="position:absolute; left:{getPosition('ally_ranks').x}px; top:{getPosition('ally_ranks').y}px;"
        onmousedown={(e) => startDrag('ally_ranks', e)}
      >
        <AllyRanks />
      </div>

      <CalloutOverlay />
    {/snippet}
  </LayoutEngine>
</main>

<style>
  main {
    width: 100vw;
    height: 100vh;
    position: relative;
    background: transparent;
  }
</style>
