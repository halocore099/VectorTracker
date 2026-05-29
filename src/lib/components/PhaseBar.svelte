<script lang="ts">
  import { Pin, PinOff, Settings, X } from '@lucide/svelte';
  import { invoke } from '@tauri-apps/api/core';

  type Phase = 'none' | 'agent_select' | 'buy_phase' | 'live_round' | 'post_game';

  interface Props {
    phase: Phase;
    map: string;
    pinned: boolean;
    ontogglepin: () => void;
    onopensettings: () => void;
  }

  let { phase, map, pinned, ontogglepin, onopensettings }: Props = $props();

  const PHASE_LABELS: Record<Phase, string> = {
    none:         'IDLE',
    agent_select: 'AGENT SELECT',
    buy_phase:    'BUY PHASE',
    live_round:   'LIVE',
    post_game:    'POST GAME',
  };

  const PHASE_COLORS: Record<Phase, string> = {
    none:         '#555566',
    agent_select: '#4fc3f7',
    buy_phase:    '#facc15',
    live_round:   '#ff4655',
    post_game:    '#22c55e',
  };

  const label = $derived(PHASE_LABELS[phase]);
  const color = $derived(PHASE_COLORS[phase]);
  const inGame = $derived(phase !== 'none');

  function hexAlpha(hex: string, a: number): string {
    const r = parseInt(hex.slice(1, 3), 16);
    const g = parseInt(hex.slice(3, 5), 16);
    const b = parseInt(hex.slice(5, 7), 16);
    return `rgba(${r},${g},${b},${a})`;
  }

  const pillBg = $derived(hexAlpha(color, 0.12));
  const pillBorder = $derived(hexAlpha(color, 0.3));

  async function close() {
    try {
      // close_dashboard command added in Phase 3B; silent no-op until then
      await invoke('close_dashboard');
    } catch { /* dev or command not yet registered */ }
  }
</script>

<div class="phasebar">
  <div class="left">
    <span class="pill" style="color:{color}; background:{pillBg}; border-color:{pillBorder}">
      {#if phase === 'live_round'}<span class="pulse" style="background:{color}"></span>{/if}
      {label}
    </span>
    {#if inGame && map}
      <span class="map">{map}</span>
    {/if}
  </div>

  <div class="right">
    <button class="icon-btn" onclick={onopensettings} title="Account & API settings">
      <Settings size={15} />
    </button>
    <button class="icon-btn" class:active={pinned} onclick={ontogglepin}
      title={pinned ? 'Unpin window' : 'Pin window open'}>
      {#if pinned}<Pin size={15} />{:else}<PinOff size={15} />{/if}
    </button>
    <button class="icon-btn close" onclick={close} title="Close">
      <X size={15} />
    </button>
  </div>
</div>

<style>
  .phasebar {
    height: var(--vt-phasebar-h);
    background: var(--vt-bg-0);
    border-bottom: 1px solid var(--vt-border);
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 var(--vt-space-4);
    flex-shrink: 0;
    user-select: none;
    -webkit-app-region: drag;
  }

  .left { display: flex; align-items: center; gap: var(--vt-space-3); }
  .right { display: flex; align-items: center; gap: var(--vt-space-1); -webkit-app-region: no-drag; }

  .pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 0.12em;
    padding: 3px 10px;
    border: 1px solid;
    border-radius: 999px;
  }

  .pulse {
    width: 6px; height: 6px;
    border-radius: 50%;
    animation: blink 1.2s ease-in-out infinite;
  }

  @keyframes blink { 0%, 100% { opacity: 1; } 50% { opacity: 0.2; } }

  .map { font-size: 12px; color: var(--vt-text-muted); font-weight: 500; }

  .icon-btn {
    background: transparent;
    border: none;
    color: var(--vt-text-muted);
    cursor: pointer;
    padding: 6px;
    border-radius: var(--vt-radius);
    display: flex;
    align-items: center;
    transition: color 0.15s, background 0.15s;
    -webkit-app-region: no-drag;
  }
  .icon-btn:hover { color: var(--vt-text); background: var(--vt-bg-2); }
  .icon-btn.active { color: var(--vt-accent); }
  .icon-btn.close:hover { color: var(--vt-red); }
</style>
