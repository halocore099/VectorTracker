<script lang="ts">
  import Card from '$lib/components/Card.svelte';
</script>

<div class="page">
  <h1>Shop</h1>
  <Card padding="var(--vt-space-6)">
    <div class="coming-soon">
      <div class="icon">⬡</div>
      <p>Shop coming soon</p>
      <p class="muted">Your Valorant daily store and bundles will appear here once API access is configured in Settings.</p>
    </div>
  </Card>
</div>

<style>
  .page { display: flex; flex-direction: column; gap: var(--vt-space-4); max-width: 900px; }
  h1 { font-size: 22px; font-weight: 800; margin-bottom: var(--vt-space-2); }
  .coming-soon { display: flex; flex-direction: column; align-items: center; gap: var(--vt-space-3); padding: var(--vt-space-4) 0; }
  .icon { font-size: 36px; color: var(--vt-text-muted); }
  .coming-soon p { font-size: 16px; font-weight: 600; }
  .muted { color: var(--vt-text-muted); font-size: 13px; max-width: 380px; text-align: center; }
</style>
