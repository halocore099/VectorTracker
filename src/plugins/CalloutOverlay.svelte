<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, onDestroy } from 'svelte';

  interface Callout { name: string; x: number; y: number; }
  interface MapCallouts { map: string; callouts: Callout[]; }

  // Minimap position on screen (pixels). Defaults assume 1920x1080 with default minimap.
  // These will be calibrated during Windows testing.
  const MINIMAP = { left: 20, top: 20, size: 230 };

  let callouts: Callout[] = [];
  let visible = false;
  let deathTimer: ReturnType<typeof setTimeout> | null = null;
  let currentMap = '';
  let unlistens: (() => void)[] = [];

  async function showCalloutsForMap(mapName: string) {
    if (!mapName) return;
    try {
      const data = await invoke<MapCallouts | null>('get_callouts', { map: mapName });
      if (data) {
        callouts = data.callouts;
        visible = true;
      }
    } catch (e) {
      console.error('Failed to load callouts:', e);
    }
  }

  function onKeyDown(e: KeyboardEvent) {
    if (e.key === 'Alt' && !visible && currentMap) {
      e.preventDefault();
      showCalloutsForMap(currentMap);
    }
  }
  function onKeyUp(e: KeyboardEvent) {
    if (e.key === 'Alt' && !deathTimer) {
      visible = false;
    }
  }

  onMount(() => {
    // Show on keydown (Alt key by default — configurable later)
    window.addEventListener('keydown', onKeyDown);
    window.addEventListener('keyup', onKeyUp);

    // Track current map from game_data
    listen<any>('game_data', (e) => {
      const mapName: string = e.payload?.gameData?.mapName ?? '';
      if (mapName && mapName !== currentMap) {
        currentMap = mapName;
      }
    }).then(u => unlistens.push(u));

    // Auto-show on death for death-cam duration
    listen<string>('player_died', (_e) => {
      showCalloutsForMap(currentMap);
      if (deathTimer) clearTimeout(deathTimer);
      deathTimer = setTimeout(() => {
        visible = false;
        deathTimer = null;
      }, 8000);
    }).then(u => unlistens.push(u));
  });

  onDestroy(() => {
    window.removeEventListener('keydown', onKeyDown);
    window.removeEventListener('keyup', onKeyUp);
    unlistens.forEach(u => u());
    if (deathTimer) clearTimeout(deathTimer);
  });

  function screenX(callout: Callout): number {
    return MINIMAP.left + callout.x * MINIMAP.size;
  }
  function screenY(callout: Callout): number {
    return MINIMAP.top + callout.y * MINIMAP.size;
  }
</script>

{#if visible && callouts.length > 0}
  <div class="callout-layer">
    {#each callouts as callout}
      <span
        class="callout-label"
        style="left:{screenX(callout)}px; top:{screenY(callout)}px;"
      >{callout.name}</span>
    {/each}
  </div>
{/if}

<style>
  .callout-layer {
    position: absolute;
    top: 0; left: 0;
    width: 100%; height: 100%;
    pointer-events: none;
  }
  .callout-label {
    position: absolute;
    transform: translate(-50%, -50%);
    font-size: 11px;
    font-weight: 600;
    color: var(--vt-text);
    background: var(--vt-bg);
    padding: 2px 5px;
    border-radius: var(--vt-radius);
    white-space: nowrap;
    text-shadow: 0 1px 2px rgba(0,0,0,0.8);
  }
</style>
