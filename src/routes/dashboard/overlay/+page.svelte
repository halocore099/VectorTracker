<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import Card from '$lib/components/Card.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import Button from '$lib/components/Button.svelte';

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
    riot_id: string;
    riot_tag: string;
    riot_region: string;
    riot_api_key: string;
    henrik_api_key: string;
  }

  let config: UserConfig | null = $state(null);
  let saved = $state(false);

  onMount(async () => {
    try {
      config = await invoke<UserConfig>('get_config');
    } catch (e) {
      console.error(e);
    }
  });

  async function save() {
    if (!config) return;
    try {
      await invoke('set_config', { config });
      saved = true;
      setTimeout(() => (saved = false), 2000);
    } catch (e) {
      console.error(e);
    }
  }
</script>

<div class="page">
  <h1>Overlay</h1>

  {#if config}
    <section>
      <h2>Plugins</h2>
      <Card>
        <div class="toggle-list">
          <div class="toggle-row">
            <div>
              <div class="toggle-label">Economy Advisor</div>
              <div class="toggle-desc">Shows buy recommendation during buy phase</div>
            </div>
            <Toggle bind:checked={config.plugins.economy_advisor} />
          </div>
          <div class="divider"></div>
          <div class="toggle-row">
            <div>
              <div class="toggle-label">Map Callouts</div>
              <div class="toggle-desc">Hold Alt to show callout labels on minimap</div>
            </div>
            <Toggle bind:checked={config.plugins.map_callouts} />
          </div>
          <div class="divider"></div>
          <div class="toggle-row">
            <div>
              <div class="toggle-label">Ghost Round Tracker</div>
              <div class="toggle-desc">Warns after {config.plugins.ghost_round_threshold} consecutive first deaths at the same site</div>
            </div>
            <Toggle bind:checked={config.plugins.ghost_round} />
          </div>
        </div>
      </Card>
    </section>

    <section>
      <h2>CSS Marketplace</h2>
      <Card padding="var(--vt-space-6)">
        <p class="muted center">Community themes coming soon. Install custom CSS themes to change the overlay look.</p>
      </Card>
    </section>

    <div class="save-row">
      <Button onclick={save}>{saved ? '✓ Saved' : 'Save Changes'}</Button>
    </div>
  {:else}
    <p class="muted">Loading...</p>
  {/if}
</div>

<style>
  .page { display: flex; flex-direction: column; gap: var(--vt-space-5); max-width: 640px; }
  h1 { font-size: 22px; font-weight: 800; margin-bottom: var(--vt-space-2); }
  h2 { font-size: 13px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.06em; color: var(--vt-text-muted); margin-bottom: var(--vt-space-3); }
  .muted { color: var(--vt-text-muted); font-size: 13px; }
  .center { text-align: center; }

  .toggle-list { display: flex; flex-direction: column; }
  .toggle-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--vt-space-4);
    padding: var(--vt-space-4);
  }
  .toggle-label { font-size: 14px; font-weight: 600; margin-bottom: 2px; }
  .toggle-desc { font-size: 12px; color: var(--vt-text-muted); }
  .divider { height: 1px; background: var(--vt-border); margin: 0 var(--vt-space-4); }

  .save-row { display: flex; }
</style>
