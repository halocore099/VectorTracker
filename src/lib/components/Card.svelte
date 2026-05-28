<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    padding?: string;
    class?: string;
    children?: Snippet;
  }

  let { padding = 'var(--vt-space-4)', class: cls = '', children }: Props = $props();
</script>

<div class="card {cls}" style="padding:{padding}">
  {@render children?.()}
</div>

<style>
  .card {
    background: var(--vt-bg-2);
    border: 1px solid var(--vt-border);
    border-radius: var(--vt-radius-lg);
    box-shadow: var(--vt-shadow-sm);
  }
</style>
