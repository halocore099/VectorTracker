<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { onMount, onDestroy } from 'svelte';

  let nudgeSite: string | null = $state(null);
  let timer: ReturnType<typeof setTimeout> | null = null;
  let unlistens: (() => void)[] = [];

  onMount(() => {
    listen<string>('ghost_round_nudge', (e) => {
      nudgeSite = e.payload;
      if (timer) clearTimeout(timer);
      timer = setTimeout(() => { nudgeSite = null; }, 8000);
    }).then((u) => unlistens.push(u));

    listen<string>('phase_change', (e) => {
      if (e.payload === 'live_round') nudgeSite = null;
    }).then((u) => unlistens.push(u));
  });

  onDestroy(() => {
    unlistens.forEach((u) => u());
    if (timer) clearTimeout(timer);
  });
</script>

{#if nudgeSite}
  <div class="ghost-nudge">
    <span class="icon">⚠</span>
    <span>3+ first deaths at <strong>{nudgeSite}</strong> — try a different approach</span>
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
    border-radius: var(--vt-radius-lg);
    padding: var(--vt-space-2) var(--vt-space-4);
    font-size: 13px;
    color: var(--vt-text);
    pointer-events: none;
    white-space: nowrap;
    display: flex;
    align-items: center;
    gap: var(--vt-space-2);
    backdrop-filter: blur(4px);
    box-shadow: var(--vt-shadow-md);
    animation: slideUp 0.25s ease;
  }

  .icon { color: var(--vt-accent); font-size: 14px; }
  strong { color: var(--vt-accent); }

  @keyframes slideUp {
    from { opacity: 0; transform: translateX(-50%) translateY(6px); }
    to   { opacity: 1; transform: translateX(-50%) translateY(0); }
  }
</style>
