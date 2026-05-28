<script lang="ts">
  import { onMount } from 'svelte';

  export let theme: string = 'default';

  let styleEl: HTMLStyleElement;

  async function loadTheme(name: string) {
    try {
      const res = await fetch(`/themes/${name}/theme.css`);
      const css = await res.text();
      styleEl.textContent = css;
    } catch {
      console.error(`Theme "${name}" not found, using default vars`);
    }
  }

  onMount(() => {
    styleEl = document.createElement('style');
    styleEl.id = 'vt-theme';
    document.head.appendChild(styleEl);
    loadTheme(theme);
  });

  $: if (styleEl) loadTheme(theme);
</script>
