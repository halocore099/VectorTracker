<script lang="ts">
  import { Radio, BarChart2, User, Wrench, Settings2 } from '@lucide/svelte';
  import type { Component } from 'svelte';

  interface Tab {
    path: string;
    label: string;
    Icon: Component<{ size?: number }>;
  }

  const TABS: Tab[] = [
    { path: '/dashboard/live',    label: 'Live',    Icon: Radio },
    { path: '/dashboard/match',   label: 'Match',   Icon: BarChart2 },
    { path: '/dashboard/profile', label: 'Profile', Icon: User },
    { path: '/dashboard/tools',   label: 'Tools',   Icon: Wrench },
    { path: '/dashboard/config',  label: 'Config',  Icon: Settings2 },
  ];

  interface Props {
    currentPath: string;
  }

  let { currentPath }: Props = $props();
</script>

<nav class="bottomnav">
  {#each TABS as tab (tab.path)}
    <a href={tab.path} class="tab" class:active={currentPath.startsWith(tab.path)}>
      <tab.Icon size={18} />
      <span class="label">{tab.label}</span>
    </a>
  {/each}
</nav>

<style>
  .bottomnav {
    height: var(--vt-bottomnav-h);
    background: var(--vt-bg-0);
    border-top: 1px solid var(--vt-border);
    display: flex;
    align-items: stretch;
    flex-shrink: 0;
  }

  .tab {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 3px;
    text-decoration: none;
    color: var(--vt-text-muted);
    font-size: 10px;
    font-weight: 600;
    letter-spacing: 0.04em;
    border-top: 2px solid transparent;
    transition: color 0.15s, background 0.15s;
  }

  .tab:hover { color: var(--vt-text); background: var(--vt-bg-2); }

  .tab.active {
    color: var(--vt-accent);
    border-top-color: var(--vt-accent);
    background: rgba(255, 70, 85, 0.06);
  }

  .label { line-height: 1; }
</style>
