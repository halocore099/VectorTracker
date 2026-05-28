<script lang="ts">
  // Demo page — shows all overlay components with mock state, no Tauri needed
  import { onMount } from 'svelte';

  type Rec = 'FullBuy' | 'HalfBuy' | 'Save' | 'Eco';

  const COLORS: Record<Rec, string> = {
    FullBuy: '#4ade80',
    HalfBuy: '#facc15',
    Save: '#fb923c',
    Eco: '#f87171',
  };

  function creditColor(c: number) {
    return c >= 3900 ? '#4ade80' : c >= 2500 ? '#facc15' : '#f87171';
  }

  const scenarios: { label: string; rec: Rec; credits: number[]; hint: boolean }[] = [
    { label: 'Full Buy', rec: 'FullBuy', credits: [4200, 3900, 4500, 4100, 3800], hint: true },
    { label: 'Half Buy', rec: 'HalfBuy', credits: [3100, 2800, 2600, 3200, 2900], hint: true },
    { label: 'Save', rec: 'Save', credits: [2100, 1800, 1600, 2200, 1900], hint: false },
    { label: 'Eco', rec: 'Eco', credits: [800, 600, 1200, 900, 700], hint: false },
  ];

  const callouts = [
    { name: 'A Main', x: 0.72, y: 0.38 },
    { name: 'A Site', x: 0.78, y: 0.28 },
    { name: 'CT Spawn', x: 0.62, y: 0.55 },
    { name: 'Mid', x: 0.50, y: 0.50 },
    { name: 'Market', x: 0.45, y: 0.42 },
    { name: 'B Main', x: 0.28, y: 0.38 },
    { name: 'B Site', x: 0.22, y: 0.28 },
    { name: 'Attacker Spawn', x: 0.50, y: 0.82 },
  ];

  const MINIMAP = { size: 230 };

  let activeScenario = $state(0);
  let showCallouts = $state(true);
  let showGhostNudge = $state(true);
  let dragging = $state(false);

  let econPos = $state({ x: 20, y: 440 });
  let ghostPos = $state({ x: 20, y: 340 });
  let dragTarget: 'econ' | 'ghost' | null = null;
  let dragOffset = { x: 0, y: 0 };

  function startDrag(target: 'econ' | 'ghost', e: MouseEvent) {
    dragTarget = target;
    const pos = target === 'econ' ? econPos : ghostPos;
    dragOffset = { x: e.clientX - pos.x, y: e.clientY - pos.y };
    dragging = true;
  }

  function onMove(e: MouseEvent) {
    if (!dragTarget) return;
    const next = { x: e.clientX - dragOffset.x, y: e.clientY - dragOffset.y };
    if (dragTarget === 'econ') econPos = next;
    else ghostPos = next;
  }

  function stopDrag() { dragTarget = null; dragging = false; }
</script>

<svelte:window onmousemove={onMove} onmouseup={stopDrag} />

<div class="demo-root" class:dragging>

  <!-- Overlay canvas -->
  <div class="overlay-canvas">
    <div class="canvas-label">Overlay (1920×1080 game view)</div>

    <!-- Minimap mockup -->
    <div class="minimap" style="width:{MINIMAP.size}px; height:{MINIMAP.size}px;">
      <div class="minimap-label">MINIMAP</div>
      {#if showCallouts}
        {#each callouts as c}
          <span class="callout-label" style="left:{c.x * MINIMAP.size}px; top:{c.y * MINIMAP.size}px;">
            {c.name}
          </span>
        {/each}
      {/if}
    </div>

    <!-- Economy Advisor widget -->
    <div
      class="economy-advisor interactive"
      style="left:{econPos.x}px; top:{econPos.y}px;"
      onmousedown={(e) => startDrag('econ', e)}
      role="region"
      aria-label="Economy Advisor"
    >
      <div class="rec" style="color:{COLORS[scenarios[activeScenario].rec]}">{scenarios[activeScenario].rec.replace(/([A-Z])/g, ' $1').trim()}</div>
      {#if scenarios[activeScenario].hint}
        <div class="hint">Full buy available next round</div>
      {/if}
      <div class="credits">
        {#each scenarios[activeScenario].credits as c}
          <span style="color:{creditColor(c)}">{c}</span>
        {/each}
      </div>
    </div>

    <!-- Ghost Round Nudge -->
    {#if showGhostNudge}
      <div
        class="ghost-nudge interactive"
        style="left:{ghostPos.x}px; top:{ghostPos.y}px;"
        onmousedown={(e) => startDrag('ghost', e)}
        role="region"
        aria-label="Ghost Round Nudge"
      >
        ⚠ 3+ first deaths on A Main — consider a different approach
      </div>
    {/if}
  </div>

  <!-- Controls sidebar -->
  <div class="controls">
    <h3>Demo Controls</h3>

    <div class="control-group">
      <div class="group-label">Economy Scenario</div>
      {#each scenarios as s, i}
        <button
          class="scenario-btn"
          class:active={activeScenario === i}
          style="--c:{COLORS[s.rec]}"
          onclick={() => activeScenario = i}
        >{s.label}</button>
      {/each}
    </div>

    <div class="control-group">
      <div class="group-label">Plugins</div>
      <label><input type="checkbox" bind:checked={showCallouts}> Map Callouts (Alt held)</label>
      <label><input type="checkbox" bind:checked={showGhostNudge}> Ghost Nudge</label>
    </div>

    <div class="control-group">
      <div class="group-label">Layout</div>
      <p class="hint-text">Drag the Economy Advisor and Ghost Nudge widgets on the canvas to test positioning.</p>
    </div>

    <div class="control-group">
      <div class="group-label">Other pages</div>
      <a href="/settings" class="page-link">→ Settings window</a>
    </div>
  </div>
</div>

<style>
  :global(body) { background: #111; color: #ece8e1; font-family: 'Inter', system-ui, sans-serif; overflow: hidden; }

  .demo-root {
    display: flex;
    height: 100vh;
    gap: 0;
  }

  .demo-root.dragging { user-select: none; cursor: grabbing; }

  /* Canvas */
  .overlay-canvas {
    flex: 1;
    position: relative;
    background: url('data:image/svg+xml,<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><rect width="40" height="40" fill="%23111"/><path d="M0 0h40v40" fill="none" stroke="%23222" stroke-width="1"/></svg>');
    overflow: hidden;
    border-right: 1px solid #333;
  }

  .canvas-label {
    position: absolute;
    top: 8px;
    left: 50%;
    transform: translateX(-50%);
    font-size: 11px;
    color: #555;
    pointer-events: none;
  }

  /* Minimap */
  .minimap {
    position: absolute;
    top: 20px;
    left: 20px;
    background: rgba(20, 20, 40, 0.85);
    border: 1px solid #334;
    border-radius: 2px;
  }
  .minimap-label {
    position: absolute;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    font-size: 10px;
    color: #445;
    pointer-events: none;
  }
  .callout-label {
    position: absolute;
    transform: translate(-50%, -50%);
    font-size: 10px;
    font-weight: 600;
    color: #ece8e1;
    background: rgba(0,0,0,0.75);
    padding: 1px 4px;
    border-radius: 3px;
    white-space: nowrap;
  }

  /* Economy Advisor */
  .economy-advisor {
    position: absolute;
    background: rgba(0,0,0,0.75);
    border: 1px solid #334;
    border-radius: 4px;
    padding: 8px 12px;
    min-width: 160px;
    font-size: 13px;
    cursor: grab;
    user-select: none;
  }
  .economy-advisor:active { cursor: grabbing; }
  .rec { font-weight: 700; font-size: 15px; margin-bottom: 4px; }
  .hint { color: #ece8e1; opacity: 0.7; font-size: 11px; margin-bottom: 4px; }
  .credits { display: flex; gap: 6px; font-variant-numeric: tabular-nums; }

  /* Ghost Nudge */
  .ghost-nudge {
    position: absolute;
    background: rgba(0,0,0,0.75);
    border: 1px solid #ff4655;
    border-radius: 4px;
    padding: 6px 14px;
    font-size: 13px;
    color: #ff4655;
    white-space: nowrap;
    cursor: grab;
    user-select: none;
  }

  /* Controls sidebar */
  .controls {
    width: 260px;
    background: #181818;
    padding: 20px 16px;
    overflow-y: auto;
    flex-shrink: 0;
  }
  .controls h3 { margin-bottom: 16px; font-size: 14px; }

  .control-group {
    margin-bottom: 20px;
  }
  .group-label {
    font-size: 11px;
    text-transform: uppercase;
    opacity: 0.5;
    margin-bottom: 8px;
    letter-spacing: 0.05em;
  }

  .scenario-btn {
    display: block;
    width: 100%;
    margin-bottom: 6px;
    padding: 6px 10px;
    background: #222;
    border: 1px solid #333;
    border-radius: 4px;
    color: #ece8e1;
    text-align: left;
    cursor: pointer;
    font-size: 13px;
    transition: border-color 0.15s;
  }
  .scenario-btn.active { border-color: var(--c); color: var(--c); }
  .scenario-btn:hover { border-color: #555; }

  .controls label { display: block; margin-bottom: 8px; font-size: 13px; cursor: pointer; }
  .controls input[type=checkbox] { margin-right: 6px; }

  .hint-text { font-size: 12px; color: #888; line-height: 1.5; }

  .page-link {
    display: block;
    font-size: 13px;
    color: #ff4655;
    text-decoration: none;
    padding: 6px 0;
  }
  .page-link:hover { text-decoration: underline; }
</style>
