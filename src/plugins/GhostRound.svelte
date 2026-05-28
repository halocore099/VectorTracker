<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { onMount, onDestroy } from 'svelte';

  let nudgeSite: string | null = null;
  let timer: ReturnType<typeof setTimeout> | null = null;
  let unlistens: (() => void)[] = [];

  onMount(() => {
    listen<string>('ghost_round_nudge', (e) => {
      nudgeSite = e.payload;
      if (timer) clearTimeout(timer);
      timer = setTimeout(() => { nudgeSite = null; }, 8000);
    }).then(u => unlistens.push(u));

    listen<string>('phase_change', (e) => {
      if (e.payload === 'live_round') nudgeSite = null;
    }).then(u => unlistens.push(u));
  });

  onDestroy(() => {
    unlistens.forEach(u => u());
    if (timer) clearTimeout(timer);
  });
</script>

{#if nudgeSite}
  <div class="ghost-nudge">
    ⚠ 3+ first deaths on {nudgeSite} — consider a different approach
  </div>
{/if}

<style>
  .ghost-nudge {
    position: absolute;
    bottom: 80px;
    left: 50%;
    transform: translateX(-50%);
    background: var(--vt-bg);
    border: 1px solid var(--vt-accent);
    border-radius: var(--vt-radius);
    padding: 6px 14px;
    font-size: 13px;
    color: var(--vt-accent);
    pointer-events: none;
    white-space: nowrap;
    animation: fadeIn 0.3s ease;
  }

  @keyframes fadeIn {
    from { opacity: 0; transform: translateX(-50%) translateY(8px); }
    to { opacity: 1; transform: translateX(-50%) translateY(0); }
  }
</style>
