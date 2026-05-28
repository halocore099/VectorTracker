<script lang="ts">
  import { page } from '$app/stores';
  import NavItem from '$lib/components/NavItem.svelte';
  import type { Snippet } from 'svelte';

  let { children }: { children: Snippet } = $props();
  let collapsed = $state(false);

  const path = $derived($page.url.pathname);
</script>

<svelte:head>
  <style>
    body {
      background: var(--vt-bg-1) !important;
      overflow: auto !important;
      pointer-events: auto !important;
    }
  </style>
</svelte:head>

<div class="shell" class:collapsed>
  <aside class="sidebar">
    <div class="logo">
      {#if !collapsed}<span class="logo-text">VT</span>{:else}<span>▶</span>{/if}
    </div>

    <nav class="nav">
      <NavItem href="/dashboard/home"     label="Home"       icon="⌂" active={path === '/dashboard/home'}     {collapsed} />
      <NavItem href="/dashboard/live"     label="Live Match" icon="◉" active={path === '/dashboard/live'}     {collapsed} />
      <NavItem href="/dashboard/history"  label="History"    icon="≡" active={path === '/dashboard/history'}  {collapsed} />
      <NavItem href="/dashboard/overlay"  label="Overlay"    icon="⧉" active={path === '/dashboard/overlay'}  {collapsed} />
      <NavItem href="/dashboard/shop"     label="Shop"       icon="⬡" active={path === '/dashboard/shop'}     {collapsed} />
      <NavItem href="/dashboard/settings" label="Settings"   icon="⚙" active={path === '/dashboard/settings'} {collapsed} />
    </nav>

    <button class="collapse-btn" onclick={() => (collapsed = !collapsed)}>
      {collapsed ? '›' : '‹'}
    </button>
  </aside>

  <main class="content">
    {@render children()}
  </main>
</div>

<style>
  :global(html) { height: 100%; }

  .shell {
    display: flex;
    height: 100vh;
    background: var(--vt-bg-1);
    color: var(--vt-text);
    font-family: var(--vt-font);
    overflow: hidden;
  }

  .sidebar {
    width: 200px;
    background: var(--vt-bg-0);
    border-right: 1px solid var(--vt-border);
    display: flex;
    flex-direction: column;
    padding: var(--vt-space-3);
    gap: var(--vt-space-1);
    flex-shrink: 0;
    transition: width 0.2s;
  }
  .shell.collapsed .sidebar { width: 56px; }

  .logo {
    padding: var(--vt-space-2) var(--vt-space-3);
    margin-bottom: var(--vt-space-3);
    font-size: 18px;
    font-weight: 900;
    color: var(--vt-accent);
    letter-spacing: 0.05em;
  }
  .logo-text { white-space: nowrap; }

  .nav { display: flex; flex-direction: column; gap: 2px; flex: 1; }

  .collapse-btn {
    background: transparent;
    border: 1px solid var(--vt-border);
    border-radius: var(--vt-radius);
    color: var(--vt-text-muted);
    cursor: pointer;
    padding: 4px;
    font-size: 14px;
    line-height: 1;
    align-self: flex-end;
    transition: color 0.15s;
    margin-top: var(--vt-space-2);
  }
  .collapse-btn:hover { color: var(--vt-text); }

  .content {
    flex: 1;
    overflow-y: auto;
    padding: var(--vt-space-6);
    background: var(--vt-bg-1);
  }
</style>
