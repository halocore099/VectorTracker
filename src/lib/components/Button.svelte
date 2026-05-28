<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    variant?: 'primary' | 'secondary' | 'ghost';
    size?: 'sm' | 'md';
    disabled?: boolean;
    type?: 'button' | 'submit';
    onclick?: (e: MouseEvent) => void;
    children?: Snippet;
  }

  let {
    variant = 'primary',
    size = 'md',
    disabled = false,
    type = 'button',
    onclick,
    children,
  }: Props = $props();
</script>

<button class="btn btn-{variant} btn-{size}" {type} {disabled} {onclick}>
  {@render children?.()}
</button>

<style>
  .btn {
    border: none;
    border-radius: var(--vt-radius);
    cursor: pointer;
    font-family: var(--vt-font);
    font-weight: 600;
    letter-spacing: 0.02em;
    transition: opacity 0.15s, background 0.15s, border-color 0.15s;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--vt-space-1);
    white-space: nowrap;
  }
  .btn:disabled { opacity: 0.4; cursor: not-allowed; }

  .btn-sm { padding: 4px 10px; font-size: 12px; }
  .btn-md { padding: 7px 16px; font-size: 13px; }

  .btn-primary { background: var(--vt-accent); color: #fff; }
  .btn-primary:hover:not(:disabled) { opacity: 0.85; }

  .btn-secondary {
    background: var(--vt-bg-3);
    color: var(--vt-text);
    border: 1px solid var(--vt-border);
  }
  .btn-secondary:hover:not(:disabled) { border-color: rgba(255, 255, 255, 0.2); }

  .btn-ghost { background: transparent; color: var(--vt-text); }
  .btn-ghost:hover:not(:disabled) { background: var(--vt-bg-3); }
</style>
