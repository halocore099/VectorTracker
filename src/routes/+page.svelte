<script lang="ts">
  import ThemeEngine from '$lib/ThemeEngine.svelte';
  import EconomyAdvisor from '../plugins/EconomyAdvisor.svelte';
  let activeTheme = 'default';
</script>

<ThemeEngine theme={activeTheme} />

<main>
  <EconomyAdvisor />
</main>

<style>
  main {
    width: 100vw;
    height: 100vh;
    position: relative;
    background: transparent;
  }
</style>
