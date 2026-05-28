<script lang="ts">
  interface Props {
    checked?: boolean;
    label?: string;
    onchange?: (value: boolean) => void;
  }

  let { checked = $bindable(false), label, onchange }: Props = $props();

  function handle() {
    checked = !checked;
    onchange?.(checked);
  }
</script>

<label class="toggle-wrap interactive">
  <span
    class="track"
    class:on={checked}
    onclick={handle}
    onkeydown={(e) => e.key === 'Enter' && handle()}
    role="switch"
    aria-checked={checked}
    tabindex="0"
  >
    <span class="knob"></span>
  </span>
  {#if label}<span class="label">{label}</span>{/if}
</label>

<style>
  .toggle-wrap {
    display: inline-flex;
    align-items: center;
    gap: var(--vt-space-2);
    cursor: pointer;
    user-select: none;
  }

  .track {
    width: 36px;
    height: 20px;
    background: var(--vt-bg-3);
    border: 1px solid var(--vt-border);
    border-radius: 10px;
    position: relative;
    transition: background 0.2s, border-color 0.2s;
    flex-shrink: 0;
    outline: none;
  }
  .track:focus-visible { outline: 2px solid var(--vt-accent); outline-offset: 2px; }
  .track.on { background: var(--vt-accent); border-color: var(--vt-accent); }

  .knob {
    position: absolute;
    top: 2px;
    left: 2px;
    width: 14px;
    height: 14px;
    background: #fff;
    border-radius: 50%;
    transition: left 0.2s;
    box-shadow: var(--vt-shadow-sm);
  }
  .track.on .knob { left: 18px; }

  .label { font-size: 13px; color: var(--vt-text); }
</style>
