<script lang="ts">
  interface Props {
    value: string;
    label: string;
    color?: string;
  }

  let { value, label, color = 'var(--vt-text)' }: Props = $props();
</script>

<div class="stat-card">
  <div class="value" style="color:{color}">{value}</div>
  <div class="label">{label}</div>
</div>

<style>
  .stat-card { display: flex; flex-direction: column; gap: 2px; }
  .value { font-size: 22px; font-weight: 700; font-variant-numeric: tabular-nums; line-height: 1; }
  .label {
    font-size: 11px;
    color: var(--vt-text-muted);
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
</style>
