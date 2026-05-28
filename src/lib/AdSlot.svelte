<script lang="ts">
  export let width: number = 300;
  export let height: number = 60;
  export let premium: boolean = false;
  export let slot: string = '';
</script>

{#if !premium}
  <div
    class="ad-slot interactive"
    style="width:{width}px; height:{height}px;"
    data-slot={slot}
  >
    <!-- Ad network script mounts here in Phase 3 -->
  </div>
{/if}

<style>
  .ad-slot {
    background: rgba(0,0,0,0.2);
    border: 1px dashed rgba(255,255,255,0.1);
    border-radius: var(--vt-radius);
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
  }
</style>
