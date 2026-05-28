<script lang="ts">
  import ThemeEngine from '$lib/ThemeEngine.svelte';
  let activeTheme = 'default';
</script>

<ThemeEngine theme={activeTheme} />

<main>
  <!-- Plugin components mount here in Tasks 7-9 -->
</main>

<style>
  main {
    width: 100vw;
    height: 100vh;
    position: relative;
    background: transparent;
  }
</style>
