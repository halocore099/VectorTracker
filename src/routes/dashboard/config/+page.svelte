<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import Card from '$lib/components/Card.svelte';
  import Toggle from '$lib/components/Toggle.svelte';

  interface UserConfig {
    riot_id: string;
    riot_tag: string;
    riot_region: string;
    riot_api_key: string;
    henrik_api_key: string;
    premium: boolean;
    active_theme: string;
    plugins: {
      economy_advisor: boolean;
      map_callouts: boolean;
      ghost_round: boolean;
      callout_keybind: string;
      ghost_round_threshold: number;
    };
  }

  let config: UserConfig | null = $state(null);
  let saving = $state(false);
  let saved = $state(false);
  let autoSurface = $state(true);
  let allyRanksEnabled = $state(true);

  const PLUGINS = [
    { key: 'economy',  field: 'economy_advisor' as keyof UserConfig['plugins'], label: 'Economy Advisor', desc: 'Team buy recommendations at buy phase' },
    { key: 'callouts', field: 'map_callouts'    as keyof UserConfig['plugins'], label: 'Map Callouts',     desc: 'Hold Alt to show callout labels' },
    { key: 'ghost',    field: 'ghost_round'     as keyof UserConfig['plugins'], label: 'Ghost Round',      desc: 'Nudge after 3+ first deaths on same site' },
  ];

  onMount(async () => {
    try {
      config = await invoke<UserConfig>('get_config');
    } catch (e) {
      console.error('Failed to load config:', e);
    }
    autoSurface = localStorage.getItem('vt-auto-surface') !== 'false';
    allyRanksEnabled = localStorage.getItem('vt-plugin-ally-ranks') !== 'false';
  });

  async function save() {
    if (!config) return;
    saving = true;
    try {
      await invoke('set_config', { config });
      saved = true;
      setTimeout(() => (saved = false), 2000);
    } catch (e) {
      console.error('Failed to save config:', e);
    } finally {
      saving = false;
    }
  }

  function setAutoSurface(v: boolean) {
    autoSurface = v;
    localStorage.setItem('vt-auto-surface', String(v));
  }

  function setAllyRanks(v: boolean) {
    allyRanksEnabled = v;
    localStorage.setItem('vt-plugin-ally-ranks', String(v));
  }
</script>

<div class="page">
  <section>
    <h2>Account</h2>
    {#if config}
      <Card padding="var(--vt-space-4) var(--vt-space-5)">
        <div class="form">
          <div class="field-row">
            <div class="field">
              <label for="riot-id">Riot ID</label>
              <input id="riot-id" type="text" bind:value={config.riot_id} placeholder="YourName" />
            </div>
            <div class="field field-sm">
              <label for="riot-tag">Tag</label>
              <input id="riot-tag" type="text" bind:value={config.riot_tag} placeholder="NA1" />
            </div>
          </div>
          <div class="field">
            <label for="region">Region</label>
            <select id="region" bind:value={config.riot_region}>
              <option value="na">NA</option>
              <option value="eu">EU</option>
              <option value="ap">AP</option>
              <option value="kr">KR</option>
              <option value="latam">LATAM</option>
              <option value="br">BR</option>
            </select>
          </div>
          <div class="field">
            <label for="riot-api-key">
              Riot API Key <span class="muted">(optional — direct Riot API access)</span>
            </label>
            <input id="riot-api-key" type="password" bind:value={config.riot_api_key} placeholder="RGAPI-…" />
          </div>
          <div class="field">
            <label for="henrik-key">
              Henrik API Key <span class="muted">(optional — raises rate limits)</span>
            </label>
            <input id="henrik-key" type="password" bind:value={config.henrik_api_key} placeholder="hdev-…" />
          </div>
          <div class="save-row">
            <button class="save-btn" onclick={save} disabled={saving}>
              {saving ? 'Saving…' : saved ? 'Saved ✓' : 'Save'}
            </button>
          </div>
        </div>
      </Card>
    {:else}
      <p class="muted">Loading…</p>
    {/if}
  </section>

  <section>
    <h2>Overlay Plugins</h2>
    <div class="plugin-list">
      {#if config}
        {#each PLUGINS as plugin (plugin.key)}
          <Card padding="var(--vt-space-3) var(--vt-space-4)">
            <div class="plugin-row">
              <div>
                <div class="plugin-name">{plugin.label}</div>
                <div class="plugin-desc muted">{plugin.desc}</div>
              </div>
              <Toggle
                checked={config.plugins[plugin.field] as boolean}
                onchange={(v) => {
                  if (config) (config.plugins[plugin.field] as boolean) = v;
                  save();
                }}
              />
            </div>
          </Card>
        {/each}
      {/if}
      <Card padding="var(--vt-space-3) var(--vt-space-4)">
        <div class="plugin-row">
          <div>
            <div class="plugin-name">Ally Ranks</div>
            <div class="plugin-desc muted">Show ally ranks during agent select</div>
          </div>
          <Toggle checked={allyRanksEnabled} onchange={setAllyRanks} />
        </div>
      </Card>
    </div>
  </section>

  <section>
    <h2>Behavior</h2>
    <Card padding="var(--vt-space-3) var(--vt-space-4)">
      <div class="plugin-row">
        <div>
          <div class="plugin-name">Auto-surface</div>
          <div class="plugin-desc muted">Show window automatically at agent select and post-game</div>
        </div>
        <Toggle checked={autoSurface} onchange={setAutoSurface} />
      </div>
    </Card>
  </section>
</div>

<style>
  .page { display: flex; flex-direction: column; gap: var(--vt-space-5); max-width: 720px; }

  h2 {
    font-size: 11px; font-weight: 700;
    text-transform: uppercase; letter-spacing: 0.1em;
    color: var(--vt-text-muted);
    margin-bottom: var(--vt-space-3);
  }

  .form { display: flex; flex-direction: column; gap: var(--vt-space-3); }
  .field-row { display: grid; grid-template-columns: 1fr 120px; gap: var(--vt-space-3); }
  .field { display: flex; flex-direction: column; gap: var(--vt-space-1); }

  label { font-size: 12px; font-weight: 600; color: var(--vt-text-muted); }

  input, select {
    background: var(--vt-bg-3);
    border: 1px solid var(--vt-border);
    border-radius: var(--vt-radius);
    color: var(--vt-text);
    font-family: var(--vt-font);
    font-size: 13px;
    padding: var(--vt-space-2) var(--vt-space-3);
    outline: none;
    transition: border-color 0.15s;
  }
  input:focus, select:focus { border-color: var(--vt-accent); }

  .save-row { display: flex; justify-content: flex-end; }
  .save-btn {
    background: var(--vt-accent); color: white;
    border: none; border-radius: var(--vt-radius);
    font-size: 13px; font-weight: 700;
    padding: var(--vt-space-2) var(--vt-space-5);
    cursor: pointer; transition: opacity 0.15s;
  }
  .save-btn:hover:not(:disabled) { opacity: 0.85; }
  .save-btn:disabled { opacity: 0.6; cursor: default; }

  .plugin-list { display: flex; flex-direction: column; gap: var(--vt-space-2); }
  .plugin-row { display: flex; align-items: center; justify-content: space-between; gap: var(--vt-space-4); }
  .plugin-name { font-size: 14px; font-weight: 600; }
  .plugin-desc { font-size: 12px; margin-top: 2px; }

  .muted { color: var(--vt-text-muted); }
</style>
