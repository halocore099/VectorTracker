<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import Card from '$lib/components/Card.svelte';
  import Button from '$lib/components/Button.svelte';

  interface UserConfig {
    premium: boolean;
    active_theme: string;
    plugins: { economy_advisor: boolean; map_callouts: boolean; ghost_round: boolean; callout_keybind: string; ghost_round_threshold: number; };
    riot_id: string;
    riot_tag: string;
    riot_region: string;
    riot_api_key: string;
    henrik_api_key: string;
  }

  const THEMES = ['default', 'dark', 'minimal'];
  const REGIONS = ['na', 'eu', 'ap', 'kr', 'latam', 'br'];

  let config: UserConfig | null = $state(null);
  let saved = $state(false);

  onMount(async () => {
    try {
      config = await invoke<UserConfig>('get_config');
    } catch {
      config = {
        premium: false, active_theme: 'default',
        plugins: { economy_advisor: true, map_callouts: true, ghost_round: true, callout_keybind: 'Alt', ghost_round_threshold: 3 },
        riot_id: '', riot_tag: '', riot_region: 'na', riot_api_key: '', henrik_api_key: '',
      };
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
  <h1>Settings</h1>

  {#if config}
    <section>
      <h2>Riot Account</h2>
      <Card>
        <div class="form">
          <div class="field-row">
            <label for="riot-id">Riot ID</label>
            <input id="riot-id" bind:value={config.riot_id} placeholder="YourName" />
          </div>
          <div class="field-row">
            <label for="riot-tag">Tagline</label>
            <input id="riot-tag" bind:value={config.riot_tag} placeholder="NA1" />
          </div>
          <div class="field-row">
            <label for="region">Region</label>
            <select id="region" bind:value={config.riot_region}>
              {#each REGIONS as r}<option value={r}>{r.toUpperCase()}</option>{/each}
            </select>
          </div>
        </div>
      </Card>
    </section>

    <section>
      <h2>API Keys</h2>
      <Card>
        <div class="form">
          <div class="field-row">
            <label for="riot-key">Riot API Key</label>
            <input id="riot-key" type="password" bind:value={config.riot_api_key} placeholder="RGAPI-..." />
          </div>
          <div class="field-row">
            <label for="henrik-key">Henrik API Key <span class="optional">(optional)</span></label>
            <input id="henrik-key" type="password" bind:value={config.henrik_api_key} placeholder="HEN-..." />
          </div>
          <p class="hint">Get a Riot API key at <strong>developer.riotgames.com</strong>. Henrik key increases rate limits.</p>
        </div>
      </Card>
    </section>

    <section>
      <h2>Appearance</h2>
      <Card>
        <div class="form">
          <div class="field-row">
            <label for="theme">Theme</label>
            <select id="theme" bind:value={config.active_theme}>
              {#each THEMES as t}<option value={t}>{t.charAt(0).toUpperCase() + t.slice(1)}</option>{/each}
            </select>
          </div>
        </div>
      </Card>
    </section>

    <section>
      <h2>Keybinds</h2>
      <Card>
        <div class="form">
          <div class="field-row">
            <label for="callout-key">Callout overlay key</label>
            <input id="callout-key" bind:value={config.plugins.callout_keybind} style="width:80px" />
          </div>
          <div class="field-row">
            <label for="ghost-threshold">Ghost round threshold</label>
            <input id="ghost-threshold" type="number" min="2" max="10" bind:value={config.plugins.ghost_round_threshold} style="width:80px" />
          </div>
        </div>
      </Card>
    </section>

    <div class="save-row">
      <Button onclick={save}>{saved ? '✓ Saved' : 'Save Settings'}</Button>
    </div>
  {:else}
    <p class="muted">Loading...</p>
  {/if}
</div>

<style>
  .page { display: flex; flex-direction: column; gap: var(--vt-space-5); max-width: 560px; }
  h1 { font-size: 22px; font-weight: 800; margin-bottom: var(--vt-space-2); }
  h2 { font-size: 13px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.06em; color: var(--vt-text-muted); margin-bottom: var(--vt-space-3); }
  .muted { color: var(--vt-text-muted); font-size: 13px; }

  .form { display: flex; flex-direction: column; gap: var(--vt-space-3); padding: var(--vt-space-4); }
  .field-row { display: flex; align-items: center; gap: var(--vt-space-4); }
  label { font-size: 13px; font-weight: 600; width: 160px; flex-shrink: 0; }
  input, select {
    flex: 1;
    background: var(--vt-bg-3);
    border: 1px solid var(--vt-border);
    border-radius: var(--vt-radius);
    color: var(--vt-text);
    font-family: var(--vt-font);
    font-size: 13px;
    padding: 6px 10px;
    outline: none;
  }
  input:focus, select:focus { border-color: var(--vt-accent); }

  .optional { font-weight: 400; color: var(--vt-text-muted); }
  .hint { font-size: 12px; color: var(--vt-text-muted); line-height: 1.5; }
  .save-row { display: flex; }
</style>
