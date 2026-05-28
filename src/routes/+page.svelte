<script lang="ts">
  import ThemeEngine from '$lib/ThemeEngine.svelte';
  import EconomyAdvisor from '../plugins/EconomyAdvisor.svelte';
  import CalloutOverlay from '../plugins/CalloutOverlay.svelte';
  let activeTheme = 'default';
</script>

<ThemeEngine theme={activeTheme} />

<main>
  <EconomyAdvisor />
  <CalloutOverlay />
</main>

<style>
  main {
    width: 100vw;
    height: 100vh;
    position: relative;
    background: transparent;
  }
</style>
