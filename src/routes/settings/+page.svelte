<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';

  interface PluginConfig {
    economy_advisor: boolean;
    map_callouts: boolean;
    ghost_round: boolean;
    callout_keybind: string;
    ghost_round_threshold: number;
  }
  interface UserConfig {
    premium: boolean;
    active_theme: string;
    plugins: PluginConfig;
  }

  let config: UserConfig | null = $state(null);
  const themes = ['default', 'dark', 'minimal'];

  const DEFAULT_CONFIG: UserConfig = {
    premium: false,
    active_theme: 'default',
    plugins: { economy_advisor: true, map_callouts: true, ghost_round: true, callout_keybind: 'Alt', ghost_round_threshold: 3 },
  };

  onMount(async () => {
    try {
      config = await invoke<UserConfig>('get_config');
    } catch {
      config = DEFAULT_CONFIG;
    }
  });

  async function save() {
    if (!config) return;
    await invoke('set_config', { config });
  }
</script>

{#if config}
  <div class="settings">
    <h2>Vector Tracker Settings</h2>

    <section>
      <h3>Theme</h3>
      <select bind:value={config.active_theme}>
        {#each themes as t}<option value={t}>{t}</option>{/each}
      </select>
    </section>

    <section>
      <h3>Plugins</h3>
      <label><input type="checkbox" bind:checked={config.plugins.economy_advisor}> Economy Advisor</label>
      <label><input type="checkbox" bind:checked={config.plugins.map_callouts}> Map Callouts</label>
      <label><input type="checkbox" bind:checked={config.plugins.ghost_round}> Ghost Round Tracker</label>
    </section>

    <section>
      <h3>Keybinds</h3>
      <label>Callout overlay key: <input bind:value={config.plugins.callout_keybind}></label>
    </section>

    <section>
      <h3>Ghost Round Threshold</h3>
      <input type="number" min="2" max="10" bind:value={config.plugins.ghost_round_threshold}>
    </section>

    <button onclick={save} class="interactive">Save</button>
  </div>
{/if}

<style>
  :global(body) { background: #1a1a2e; color: #ece8e1; font-family: 'Inter', system-ui, sans-serif; }
  .settings { padding: 24px; max-width: 500px; }
  h2 { margin-bottom: 16px; }
  section { margin-bottom: 16px; }
  h3 { margin-bottom: 8px; font-size: 13px; opacity: 0.7; text-transform: uppercase; }
  label { display: block; margin-bottom: 6px; }
  button { margin-top: 8px; padding: 8px 20px; background: #ff4655; border: none; border-radius: 4px; color: #fff; cursor: pointer; }
</style>
